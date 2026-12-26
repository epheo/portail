//! One HTTP route, checked and compiled. Standalone `validate()` and the
//! route-table build call [`compile_http_route`], the Kubernetes route
//! acceptance [`judge_http_route`]: every path judges a route by the same
//! rules, and a table build compiles each regex once, however many hostnames and
//! listeners the route attaches to.

use std::fmt;

use super::types::*;
use crate::routing;

/// Accepted=False reasons of Gateway API v1.4.1 (RouteConditionReason).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RejectReason {
    /// A value this proxy cannot apply.
    UnsupportedValue,
    /// Filters that cannot share one rule.
    IncompatibleFilters,
}

impl RejectReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::UnsupportedValue => "UnsupportedValue",
            Self::IncompatibleFilters => "IncompatibleFilters",
        }
    }
}

/// Why a route is rejected: the spec reason, and the field at fault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteError {
    pub reason: RejectReason,
    pub message: String,
}

impl RouteError {
    pub fn unsupported(message: impl fmt::Display) -> Self {
        Self {
            reason: RejectReason::UnsupportedValue,
            message: message.to_string(),
        }
    }

    pub fn incompatible(message: impl fmt::Display) -> Self {
        Self {
            reason: RejectReason::IncompatibleFilters,
            message: message.to_string(),
        }
    }

    /// Prefix the message with where in the route the error sits.
    pub fn at(mut self, place: impl fmt::Display) -> Self {
        self.message = format!("{}: {}", place, self.message);
        self
    }
}

impl fmt::Display for RouteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for RouteError {}

/// A route in the table's form, but for what DNS decides at build time.
pub(crate) struct CompiledRoute<'a> {
    pub rules: Vec<CompiledRule<'a>>,
}

pub(crate) struct CompiledRule<'a> {
    pub source: &'a HttpRouteRule,
    pub matches: Vec<CompiledMatch>,
    pub filters: Vec<CompiledFilter<'a>>,
    /// Filters of each entry of `source.backend_refs`, in order.
    pub backend_filters: Vec<Vec<routing::HttpFilter>>,
    pub retry: Option<routing::Retry>,
}

pub(crate) enum CompiledFilter<'a> {
    Ready(routing::HttpFilter),
    /// Its address is DNS's to decide, at table build.
    Mirror {
        backend: &'a BackendRef,
        fraction: routing::Fraction,
    },
}

pub(crate) struct CompiledMatch {
    method: Option<String>,
    path_match_type: routing::PathMatchType,
    path: String,
    path_regex: Option<regex::Regex>,
    headers: Vec<routing::HeaderMatch>,
    query_params: Vec<routing::QueryParamMatch>,
}

impl CompiledMatch {
    /// The table rule for this match. Clones share the compiled regexes.
    pub(crate) fn to_rule(
        &self,
        filters: &[routing::HttpFilter],
        backends: &[routing::Backend],
        timeouts: Option<&HttpRouteTimeouts>,
        retry: Option<&routing::Retry>,
    ) -> routing::HttpRouteRule {
        let mut rule = routing::HttpRouteRule::new(
            self.path_match_type.clone(),
            self.path.clone(),
            self.headers.clone(),
            self.query_params.clone(),
            filters.to_vec(),
            backends.to_vec(),
        )
        .with_method(self.method.clone());
        rule.path_regex = self.path_regex.clone();
        if let Some(timeouts) = timeouts {
            rule.request_timeout = timeouts.request;
            rule.backend_request_timeout = timeouts.backend_request;
        }
        rule.retry = retry.cloned();
        rule
    }
}

/// Check every rule of `route` and compile its matches and filters. The
/// first failure rejects the whole route.
pub(crate) fn compile_http_route(route: &HttpRouteConfig) -> Result<CompiledRoute<'_>, RouteError> {
    let rules = route
        .rules
        .iter()
        .enumerate()
        .map(|(i, rule)| compile_rule(rule).map_err(|e| e.at(format_args!("rule {}", i))))
        .collect::<Result<_, _>>()?;
    Ok(CompiledRoute { rules })
}

/// The characters of a gRPC match's service and method: what orders a
/// gRPC rule after its hostname, as Gateway API's GRPCRoute precedence does.
pub(crate) type GrpcRank = (u16, u16);

/// A GRPCRoute as the HTTP route it is matched as: each method match a
/// match on the request's `/{service}/{method}` path. With it, each
/// match's rank, rule by rule; a rule without matches has one, the lowest.
pub(crate) fn grpc_as_http(
    route: &GrpcRouteConfig,
) -> Result<(HttpRouteConfig, Vec<Vec<GrpcRank>>), RouteError> {
    let mut ranks = Vec::with_capacity(route.rules.len());
    let rules = route
        .rules
        .iter()
        .enumerate()
        .map(|(i, rule)| {
            let (http, rule_ranks) = check_grpc_rule(rule)
                .and_then(|()| grpc_rule_as_http(rule))
                .map_err(|e| e.at(format_args!("rule {}", i)))?;
            ranks.push(rule_ranks);
            Ok(http)
        })
        .collect::<Result<_, RouteError>>()?;
    let http = HttpRouteConfig {
        parent_refs: route.parent_refs.clone(),
        hostnames: route.hostnames.clone(),
        rules,
    };
    Ok((http, ranks))
}

/// Fails on its matches alone.
fn grpc_rule_as_http(rule: &GrpcRouteRule) -> Result<(HttpRouteRule, Vec<GrpcRank>), RouteError> {
    let mut ranks = Vec::with_capacity(rule.matches.len().max(1));
    let matches = rule
        .matches
        .iter()
        .enumerate()
        .map(|(j, m)| {
            let (path, rank) =
                grpc_path(m.method.as_ref()).map_err(|e| e.at(format_args!("match {}", j)))?;
            ranks.push(rank);
            Ok(HttpRouteMatch {
                method: None,
                path,
                headers: m.headers.clone(),
                query_params: Vec::new(),
            })
        })
        .collect::<Result<Vec<_>, RouteError>>()?;
    if matches.is_empty() {
        ranks.push((0, 0));
    }
    let http = HttpRouteRule {
        matches,
        filters: rule.filters.clone(),
        backend_refs: rule.backend_refs.clone(),
        timeouts: None,
        retry: None,
    };
    Ok((http, ranks))
}

/// The rules of a route that cannot be applied, by index, and why.
pub(crate) type FailedRules = Vec<(usize, RouteError)>;

/// The table build's checks, rule by rule: a rule fails alone when its
/// matches stand, as they still tell which requests to answer with an error.
/// `Err` is a match that cannot be read. It rejects the whole route: that
/// rule's requests, told from no others, would go by a broader rule.
pub(crate) fn judge_http_route(route: &HttpRouteConfig) -> Result<FailedRules, RouteError> {
    judge(
        &route.rules,
        |rule| compile_rule(rule).map(drop),
        |rule| compile_matches(rule).map(drop),
    )
}

/// As [`judge_http_route`].
pub(crate) fn judge_grpc_route(route: &GrpcRouteConfig) -> Result<FailedRules, RouteError> {
    judge(
        &route.rules,
        |rule| {
            check_grpc_rule(rule)?;
            compile_rule(&grpc_rule_as_http(rule)?.0).map(drop)
        },
        |rule| compile_matches(&grpc_rule_as_http(rule)?.0).map(drop),
    )
}

fn judge<R>(
    rules: &[R],
    check: impl Fn(&R) -> Result<(), RouteError>,
    check_matches: impl Fn(&R) -> Result<(), RouteError>,
) -> Result<FailedRules, RouteError> {
    let mut failed = Vec::new();
    for (i, rule) in rules.iter().enumerate() {
        if let Err(e) = check(rule) {
            check_matches(rule).map_err(|e| e.at(format_args!("rule {}", i)))?;
            failed.push((i, e.at(format_args!("rule {}", i))));
        }
    }
    Ok(failed)
}

fn check_grpc_rule(rule: &GrpcRouteRule) -> Result<(), RouteError> {
    for (i, filter) in rule.filters.iter().enumerate() {
        match filter {
            HttpRouteFilter::RequestHeaderModifier { .. }
            | HttpRouteFilter::ResponseHeaderModifier { .. } => {}
            // Mirrors send HTTP/1 bytes, which a gRPC backend cannot read:
            // copies that fail are no mirror.
            HttpRouteFilter::RequestMirror { .. } => {
                return Err(RouteError::unsupported(format!(
                    "filter {i}: a gRPC rule cannot mirror its requests yet"
                )))
            }
            _ => {
                return Err(RouteError::unsupported(format!(
                    "filter {i}: a gRPC rule takes RequestHeaderModifier \
                     or ResponseHeaderModifier only"
                )))
            }
        }
    }
    check_authority(&rule.filters)?;
    for (i, backend) in rule.backend_refs.iter().enumerate() {
        check_authority(&backend.filters).map_err(|e| e.at(format_args!("backendRef {i}")))?;
    }
    // A Gateway is reached over HTTP/1 behind a PROXY header, and gRPC
    // needs h2 to its backend.
    if let Some(i) = rule.backend_refs.iter().position(BackendRef::is_gateway) {
        return Err(RouteError::unsupported(format!(
            "backendRef {i}: a gRPC rule cannot reach a Gateway backend"
        )));
    }
    Ok(())
}

/// A `Host` the filters set goes out as the call's `:authority`, which no
/// h2 client sends malformed: HTTP/1 leaves such a value to the backend.
fn check_authority(filters: &[HttpRouteFilter]) -> Result<(), RouteError> {
    for (i, filter) in filters.iter().enumerate() {
        let HttpRouteFilter::RequestHeaderModifier { config } = filter else {
            continue;
        };
        for header in &config.set {
            // RFC 9113 8.3.1: no userinfo.
            let good = |v: &str| !v.contains('@') && v.parse::<http::uri::Authority>().is_ok();
            if header.name.eq_ignore_ascii_case("host") && !good(&header.value) {
                // The value stays out: one with a user may hold its password.
                return Err(RouteError::unsupported(format!(
                    "filter {i}: Host must be a host with an optional port in a gRPC rule"
                )));
            }
        }
    }
    Ok(())
}

/// The path match of a gRPC method match, and its rank. A part left out
/// matches any service or method: one path segment.
fn grpc_path(m: Option<&GrpcMethodMatch>) -> Result<(Option<HttpPathMatch>, GrpcRank), RouteError> {
    let Some(m) = m else {
        return Ok((None, (0, 0)));
    };
    let named = |n: &Option<String>| n.as_deref().filter(|n| !n.is_empty()).map(str::to_string);
    let (service, method) = (named(&m.service), named(&m.method));
    let chars = |n: &Option<String>| {
        n.as_deref()
            .map_or(0, |n| n.len().min(u16::MAX.into()) as u16)
    };
    let rank = (chars(&service), chars(&method));
    const ANY: &str = "[^/]+";
    let path = match (&m.match_type, service, method) {
        (_, None, None) => {
            return Err(RouteError::unsupported(
                "a method match names a service or a method",
            ))
        }
        (StringMatchType::Exact, service, method)
            if [&service, &method]
                .iter()
                .any(|n| n.as_deref().is_some_and(|n| n.contains('/'))) =>
        {
            return Err(RouteError::unsupported(
                "an exact service or method has no '/'",
            ))
        }
        (StringMatchType::Exact, Some(service), Some(method)) => HttpPathMatch {
            match_type: HttpPathMatchType::Exact,
            value: format!("/{service}/{method}"),
        },
        (StringMatchType::Exact, service, method) => HttpPathMatch {
            match_type: HttpPathMatchType::RegularExpression,
            value: format!(
                "/{}/{}",
                service.as_deref().map_or(ANY.to_string(), regex::escape),
                method.as_deref().map_or(ANY.to_string(), regex::escape)
            ),
        },
        (StringMatchType::RegularExpression, service, method) => HttpPathMatch {
            match_type: HttpPathMatchType::RegularExpression,
            value: format!(
                "/(?:{})/(?:{})",
                service.as_deref().unwrap_or(ANY),
                method.as_deref().unwrap_or(ANY)
            ),
        },
    };
    Ok((Some(path), rank))
}

fn compile_rule(rule: &HttpRouteRule) -> Result<CompiledRule<'_>, RouteError> {
    check_filter_combination(&rule.filters)?;
    check_prefix_replacement(rule)?;

    // A redirect rule's backendRefs go unused: their filters are not checked.
    let forwards_to = if rule.redirects() {
        &[][..]
    } else {
        &rule.backend_refs[..]
    };
    let backend_filters = forwards_to
        .iter()
        .enumerate()
        .map(|(i, b)| {
            compile_backend_filters(b).map_err(|e| e.at(format_args!("backendRef {}", i)))
        })
        .collect::<Result<_, _>>()?;
    let matches = compile_matches(rule)?;
    let filters = rule
        .filters
        .iter()
        .enumerate()
        .map(|(i, f)| compile_filter(f).map_err(|e| e.at(format_args!("filter {}", i))))
        .collect::<Result<_, _>>()?;

    Ok(CompiledRule {
        source: rule,
        matches,
        filters,
        backend_filters,
        retry: rule
            .retry
            .as_ref()
            .map(compile_retry)
            .transpose()?
            .flatten(),
    })
}

fn compile_matches(rule: &HttpRouteRule) -> Result<Vec<CompiledMatch>, RouteError> {
    // Gateway API v1.4.1 HTTPRouteRule.matches: "If no matches are
    // specified, the default is a prefix path match on "/"".
    let default_match = [HttpRouteMatch::path_prefix("/")];
    let matches = if rule.matches.is_empty() {
        &default_match[..]
    } else {
        &rule.matches[..]
    };
    matches
        .iter()
        .enumerate()
        .map(|(i, m)| compile_match(m).map_err(|e| e.at(format_args!("match {}", i))))
        .collect()
}

/// The most attempts a rule may ask for beyond the first.
pub(crate) const MAX_RETRY_ATTEMPTS: u32 = 100;

/// `None` for a stanza that asks for no attempt beyond the first.
fn compile_retry(retry: &HttpRouteRetry) -> Result<Option<routing::Retry>, RouteError> {
    // What the API allows: a status below 400 is no failure to try again.
    if let Some(code) = retry.codes.iter().find(|code| !(400..=599).contains(*code)) {
        return Err(RouteError::unsupported(format!(
            "retry codes must be 400 to 599, got {code}"
        )));
    }
    // The API sets no ceiling, and each attempt is a connect a client can
    // ask for: without one, a request to backends that all refuse would
    // make as many as the rule says.
    if retry.attempts > MAX_RETRY_ATTEMPTS {
        return Err(RouteError::unsupported(format!(
            "retry attempts above {MAX_RETRY_ATTEMPTS} are not supported, got {}",
            retry.attempts
        )));
    }
    Ok((retry.attempts > 0).then(|| routing::Retry {
        codes: retry.codes.clone().into(),
        attempts: retry.attempts,
        backoff: retry.backoff,
    }))
}

/// Combinations within one rule that would put a malformed message on the
/// wire, or that the spec forbids.
fn check_filter_combination(filters: &[HttpRouteFilter]) -> Result<(), RouteError> {
    check_no_repeats(filters)?;
    let has = |pred: fn(&HttpRouteFilter) -> bool| filters.iter().any(pred);
    if has(|f| matches!(f, HttpRouteFilter::RequestRedirect { .. }))
        && has(|f| matches!(f, HttpRouteFilter::URLRewrite { .. }))
    {
        return Err(RouteError::incompatible(
            "URLRewrite and RequestRedirect are mutually exclusive",
        ));
    }
    super::wire::check_rule_filters(filters).map_err(RouteError::incompatible)
}

/// Gateway API lets only RequestMirror repeat in one filter list. The data
/// plane applies the first filter of any other type and skips the rest.
fn check_no_repeats(filters: &[HttpRouteFilter]) -> Result<(), RouteError> {
    use std::mem::discriminant;

    for (i, f) in filters.iter().enumerate() {
        let repeated = !matches!(f, HttpRouteFilter::RequestMirror { .. })
            && filters[..i]
                .iter()
                .any(|earlier| discriminant(earlier) == discriminant(f));
        if repeated {
            return Err(RouteError::incompatible(format!(
                "filter {}: {} filter cannot be repeated",
                i,
                filter_type(f)
            )));
        }
    }
    Ok(())
}

fn filter_type(f: &HttpRouteFilter) -> &'static str {
    match f {
        HttpRouteFilter::RequestHeaderModifier { .. } => "RequestHeaderModifier",
        HttpRouteFilter::ResponseHeaderModifier { .. } => "ResponseHeaderModifier",
        HttpRouteFilter::RequestRedirect { .. } => "RequestRedirect",
        HttpRouteFilter::URLRewrite { .. } => "URLRewrite",
        HttpRouteFilter::RequestMirror { .. } => "RequestMirror",
        HttpRouteFilter::Cors { .. } => "CORS",
    }
}

/// The data plane splices the request path by the matched prefix: Gateway
/// API allows ReplacePrefixMatch on PathPrefix matches only.
fn check_prefix_replacement(rule: &HttpRouteRule) -> Result<(), RouteError> {
    let replaces_prefix = rule.filters.iter().any(|f| {
        let path = match f {
            HttpRouteFilter::RequestRedirect { config } => config.path.as_ref(),
            HttpRouteFilter::URLRewrite { config } => config.path.as_ref(),
            _ => None,
        };
        matches!(path, Some(HttpURLRewritePath::ReplacePrefixMatch { .. }))
    });
    if !replaces_prefix {
        return Ok(());
    }
    for (i, m) in rule.matches.iter().enumerate() {
        if let Some(p) = &m.path {
            if p.match_type != HttpPathMatchType::PathPrefix {
                return Err(RouteError::incompatible(format!(
                    "match {}: ReplacePrefixMatch requires a PathPrefix path match, got {:?}",
                    i, p.match_type
                )));
            }
        }
    }
    Ok(())
}

/// A redirect beside backendRefs, which the HTTPRoute CRD of Gateway API
/// v1.4.1 refuses ("RequestRedirect filter must not be used together with
/// backendRefs"). Not refused here: config files had them, and refusing
/// failed the whole file at upgrade. The redirect answers; the backendRefs
/// go unused.
pub(crate) fn redirects_beside_backends(rule: &HttpRouteRule) -> bool {
    !rule.backend_refs.is_empty() && rule.redirects()
}

fn compile_match(m: &HttpRouteMatch) -> Result<CompiledMatch, RouteError> {
    if let Some(method) = &m.method {
        // Same alphabet as the wire sniff: a whitelist here would reject
        // routes for the WebDAV methods the data plane forwards.
        if !crate::proxy::method::is_valid_method(method) {
            return Err(RouteError::unsupported(format!(
                "Invalid HTTP method '{}': expected {} to {} letters or '-' as IANA registers them (GET, PROPFIND, MKCALENDAR, ...)",
                method,
                crate::proxy::method::MIN_METHOD_LEN,
                crate::proxy::method::MAX_METHOD_LEN
            )));
        }
    }

    let (path_match_type, path, path_regex) = match &m.path {
        None => (routing::PathMatchType::Prefix, "/".to_string(), None),
        Some(p) if p.match_type == HttpPathMatchType::RegularExpression => (
            routing::PathMatchType::RegularExpression,
            p.value.clone(),
            Some(compile_regex(&p.value, "path")?),
        ),
        Some(p) => {
            if !p.value.starts_with('/') {
                return Err(RouteError::unsupported(format!(
                    "Path match value must start with '/': {}",
                    p.value
                )));
            }
            if p.match_type == HttpPathMatchType::Exact {
                (routing::PathMatchType::Exact, p.value.clone(), None)
            } else {
                // Gateway API v1.4.1 PathPrefix: "When specified, a trailing
                // `/` is ignored", so /abc/ matches /abc. The root stays "/".
                let prefix = match p.value.trim_end_matches('/') {
                    "" => "/",
                    trimmed => trimmed,
                };
                (routing::PathMatchType::Prefix, prefix.to_string(), None)
            }
        }
    };

    let headers = m
        .headers
        .iter()
        .enumerate()
        .map(|(i, h)| compile_header_match(h).map_err(|e| e.at(format_args!("header {}", i))))
        .collect::<Result<_, _>>()?;
    let query_params = m
        .query_params
        .iter()
        .enumerate()
        .map(|(i, q)| compile_query_match(q).map_err(|e| e.at(format_args!("query param {}", i))))
        .collect::<Result<_, _>>()?;

    Ok(CompiledMatch {
        method: m.method.clone(),
        path_match_type,
        path,
        path_regex,
        headers,
        query_params,
    })
}

fn compile_header_match(h: &HttpHeaderMatch) -> Result<routing::HeaderMatch, RouteError> {
    if h.name.is_empty() {
        return Err(RouteError::unsupported("Header match name cannot be empty"));
    }
    if !super::wire::is_header_name(h.name.as_bytes()) {
        return Err(RouteError::unsupported(format!(
            "Header match name '{}' contains invalid characters",
            h.name
        )));
    }
    Ok(routing::HeaderMatch {
        name: h.name.to_ascii_lowercase(),
        matcher: value_matcher(&h.value, &h.match_type, "header match")?,
    })
}

fn compile_query_match(q: &HttpQueryParamMatch) -> Result<routing::QueryParamMatch, RouteError> {
    if q.name.is_empty() {
        return Err(RouteError::unsupported("Query param name cannot be empty"));
    }
    // The data plane splits the query on '&' and '=': such a name never matches.
    if q.name.contains('&') || q.name.contains('=') {
        return Err(RouteError::unsupported(format!(
            "Query param name '{}' must not contain '&' or '='",
            q.name
        )));
    }
    Ok(routing::QueryParamMatch {
        name: q.name.clone(),
        matcher: value_matcher(&q.value, &q.match_type, "query param match")?,
    })
}

fn value_matcher(
    value: &str,
    match_type: &StringMatchType,
    what: &str,
) -> Result<routing::ValueMatcher, RouteError> {
    Ok(match match_type {
        StringMatchType::Exact => routing::ValueMatcher::Exact(value.to_string()),
        StringMatchType::RegularExpression => {
            routing::ValueMatcher::Regex(compile_regex(value, what)?)
        }
    })
}

/// Gateway API leaves the dialect to the implementation: this is the regex
/// crate's. A pattern matches the whole value, as in Envoy-based
/// implementations, so path regex `/api` does not match `/static/api/x`.
fn compile_regex(pattern: &str, what: &str) -> Result<regex::Regex, RouteError> {
    let invalid = |e: &dyn fmt::Display| {
        RouteError::unsupported(format!("Invalid {} regex '{}': {}", what, pattern, e))
    };
    // Parsed alone, then printed back: a stray ')' would close the anchoring
    // group and turn an invalid pattern into a valid one, and a trailing
    // (?x) comment would swallow it. The printed form has no comments.
    let ast = regex_syntax::ast::parse::Parser::new()
        .parse(pattern)
        .map_err(|e| invalid(&e))?;
    let mut alone = String::with_capacity(pattern.len());
    regex_syntax::ast::print::Printer::new()
        .print(&ast, &mut alone)
        .map_err(|e| invalid(&e))?;
    regex::Regex::new(&format!("^(?:{})$", alone)).map_err(|e| invalid(&e))
}

fn compile_filter(f: &HttpRouteFilter) -> Result<CompiledFilter<'_>, RouteError> {
    match f {
        HttpRouteFilter::RequestRedirect { config } => match config.status_code {
            301 | 302 | 303 | 307 | 308 => {}
            code => {
                return Err(RouteError::unsupported(format!(
                    "RequestRedirect status_code must be 301, 302, 303, 307, or 308, got {}",
                    code
                )))
            }
        },
        HttpRouteFilter::RequestMirror { config } => config
            .backend_ref
            .validate()
            .map_err(RouteError::unsupported)?,
        _ => {}
    }
    // Every config path reaches the wire through here: no CR/LF or framing
    // header gets past, validate() or not.
    super::wire::check_filter(f).map_err(RouteError::unsupported)?;
    table_filter(f)
}

fn compile_backend_filters(b: &BackendRef) -> Result<Vec<routing::HttpFilter>, RouteError> {
    check_no_repeats(&b.filters)?;
    b.filters
        .iter()
        .enumerate()
        .map(|(i, f)| compile_backend_filter(f).map_err(|e| e.at(format_args!("filter {}", i))))
        .collect()
}

/// The data plane applies only header modifiers per backend: any other
/// filter there would be accepted and then silently never run.
fn compile_backend_filter(f: &HttpRouteFilter) -> Result<routing::HttpFilter, RouteError> {
    let unsupported = || {
        RouteError::unsupported(
            "only RequestHeaderModifier and ResponseHeaderModifier are supported on a backend ref",
        )
    };
    if !matches!(
        f,
        HttpRouteFilter::RequestHeaderModifier { .. }
            | HttpRouteFilter::ResponseHeaderModifier { .. }
    ) {
        return Err(unsupported());
    }
    super::wire::check_filter(f).map_err(RouteError::unsupported)?;
    match table_filter(f)? {
        CompiledFilter::Ready(filter) => Ok(filter),
        CompiledFilter::Mirror { .. } => Err(unsupported()),
    }
}

/// A checked filter in the table's form.
fn table_filter(f: &HttpRouteFilter) -> Result<CompiledFilter<'_>, RouteError> {
    use std::sync::Arc;

    Ok(CompiledFilter::Ready(match f {
        HttpRouteFilter::RequestHeaderModifier { config } => {
            routing::HttpFilter::RequestHeaderModifier {
                add: Arc::new(config.add.clone()),
                set: Arc::new(first_of_each_name(&config.set)),
                remove: Arc::new(config.remove.clone()),
            }
        }
        HttpRouteFilter::ResponseHeaderModifier { config } => {
            routing::HttpFilter::ResponseHeaderModifier {
                add: Arc::new(config.add.clone()),
                set: Arc::new(first_of_each_name(&config.set)),
                remove: Arc::new(config.remove.clone()),
            }
        }
        HttpRouteFilter::RequestRedirect { config } => routing::HttpFilter::RequestRedirect {
            // Accepted in any case, but the redirect builder compares
            // against lowercase literals to drop default ports.
            scheme: config.scheme.as_deref().map(str::to_ascii_lowercase),
            hostname: config.hostname.clone(),
            port: config.port,
            path: config.path.as_ref().map(routing::URLRewritePath::from),
            status_code: config.status_code,
        },
        HttpRouteFilter::URLRewrite { config } => routing::HttpFilter::URLRewrite {
            hostname: config.hostname.clone(),
            path: config.path.as_ref().map(routing::URLRewritePath::from),
        },
        HttpRouteFilter::Cors { config } => routing::HttpFilter::Cors(Arc::new(
            crate::proxy::cors::Cors::new(config).map_err(RouteError::unsupported)?,
        )),
        HttpRouteFilter::RequestMirror { config } => {
            return Ok(CompiledFilter::Mirror {
                backend: &config.backend_ref,
                fraction: mirror_fraction(config)?,
            })
        }
    }))
}

/// Of the entries naming one header, in any case, the first counts and the
/// others are ignored (HTTPHeader).
fn first_of_each_name(set: &[HttpHeader]) -> Vec<HttpHeader> {
    let mut kept: Vec<HttpHeader> = Vec::with_capacity(set.len());
    for header in set {
        if !kept
            .iter()
            .any(|k| k.name.eq_ignore_ascii_case(&header.name))
        {
            kept.push(header.clone());
        }
    }
    kept
}

/// Gateway API v1.4.1 bounds: percent 0 to 100, or a fraction whose
/// denominator is at least 1 and whose numerator is no larger. Neither
/// set mirrors every request; both set is refused, as the CRD refuses it.
fn mirror_fraction(config: &RequestMirrorConfig) -> Result<routing::Fraction, RouteError> {
    let (numerator, denominator) = match (&config.fraction, config.percent) {
        (Some(_), Some(_)) => {
            return Err(RouteError::unsupported(
                "Only one of percent or fraction may be specified in HTTPRequestMirrorFilter",
            ))
        }
        (Some(f), None) => (f.numerator, f.denominator),
        (None, Some(percent)) => (percent, 100),
        (None, None) => return Ok(routing::Fraction::ALL),
    };
    routing::Fraction::new(numerator, denominator).ok_or_else(|| {
        RouteError::unsupported(format!(
            "RequestMirror share {}/{} is not a fraction of requests: the denominator must be at least 1 and the numerator no larger",
            numerator, denominator
        ))
    })
}

impl From<&HttpURLRewritePath> for routing::URLRewritePath {
    fn from(p: &HttpURLRewritePath) -> Self {
        match p {
            HttpURLRewritePath::ReplaceFullPath { value } => {
                Self::ReplaceFullPath(value.as_str().into())
            }
            HttpURLRewritePath::ReplacePrefixMatch { value } => {
                Self::ReplacePrefixMatch(value.as_str().into())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_regex_is_judged_alone_before_it_is_anchored() {
        // Anchored as is, "/a)(/b" reads ^(?:/a)(/b)$: valid, and wrong.
        let err = compile_regex("/a)(/b", "path").unwrap_err();
        assert_eq!(err.reason, RejectReason::UnsupportedValue);
        assert!(
            err.message.starts_with("Invalid path regex '/a)(/b'"),
            "{}",
            err.message
        );

        // The group keeps an alternation whole: ^/api|/v2$ would match "/x/v2".
        let re = compile_regex("/api|/v[0-9]+", "path").unwrap();
        assert!(re.is_match("/api") && re.is_match("/v2"));
        assert!(!re.is_match("/x/v2") && !re.is_match("/api/x"));
        assert!(compile_regex("^/a.*$", "path").unwrap().is_match("/abc"));
        assert!(compile_regex("(?i)/api", "path").unwrap().is_match("/API"));
    }

    /// Appended as text, the anchor's ")$" sat inside a trailing comment.
    #[test]
    fn an_extended_mode_comment_cannot_swallow_the_anchor() {
        let re = compile_regex("(?x) /api  /v[0-9]+ # API versions", "path").unwrap();
        assert!(re.is_match("/api/v2"));
        assert!(!re.is_match("/api/v2/x") && !re.is_match("/api /v2"));

        // Escaped whitespace and '#' stay literal in (?x).
        let re = compile_regex(r"(?x) a\ b \# c # tail", "header match").unwrap();
        assert!(re.is_match("a b#c"));
        assert!(!re.is_match("ab#c"));
        // Outside (?x), '#' and spaces are literal.
        assert!(compile_regex("a #b", "query param match")
            .unwrap()
            .is_match("a #b"));
    }

    /// HTTP/1 sent both entries, gRPC the last.
    #[test]
    fn the_first_set_entry_of_a_header_counts() {
        for (kind, field) in [
            ("RequestHeaderModifier", "requestHeaderModifier"),
            ("ResponseHeaderModifier", "responseHeaderModifier"),
        ] {
            let entries = serde_json::json!([
                {"name": "X-Dup", "value": "first"},
                {"name": "x-dup", "value": "second"},
                {"name": "X-Other", "value": "kept"},
            ]);
            let filter: HttpRouteFilter = serde_json::from_value(serde_json::json!({
                "type": kind, field: {"set": entries}
            }))
            .unwrap();
            let set = match table_filter(&filter) {
                Ok(CompiledFilter::Ready(
                    routing::HttpFilter::RequestHeaderModifier { set, .. }
                    | routing::HttpFilter::ResponseHeaderModifier { set, .. },
                )) => set,
                _ => panic!("{kind}"),
            };
            let set: Vec<_> = set.iter().map(|h| (&*h.name, &*h.value)).collect();
            assert_eq!(set, [("X-Dup", "first"), ("X-Other", "kept")], "{kind}");
        }
    }

    fn mirror(percent: Option<u32>, fraction: Option<(u32, u32)>) -> RequestMirrorConfig {
        RequestMirrorConfig {
            backend_ref: serde_json::from_str(r#"{"name":"m.svc","port":80}"#).unwrap(),
            percent,
            fraction: fraction.map(|(numerator, denominator)| MirrorFraction {
                numerator,
                denominator,
            }),
        }
    }

    /// The CRD rejects these shares; a file config used to clamp them to
    /// 100%, and a zero denominator left nothing to draw from.
    #[test]
    fn a_mirror_share_outside_the_spec_bounds_is_rejected() {
        for config in [
            mirror(Some(101), None),
            mirror(None, Some((3, 2))),
            mirror(None, Some((0, 0))),
        ] {
            let err = mirror_fraction(&config).unwrap_err();
            assert_eq!(err.reason, RejectReason::UnsupportedValue);
            assert!(
                err.message.starts_with("RequestMirror share"),
                "{}",
                err.message
            );
        }
        let edge = |p, f| mirror_fraction(&mirror(p, f)).unwrap();
        assert_eq!(edge(Some(0), None), routing::Fraction::new(0, 100).unwrap());
        assert_eq!(edge(Some(100), None), routing::Fraction::new(1, 1).unwrap());
        assert_eq!(edge(None, Some((7, 7))), routing::Fraction::ALL);
    }

    fn route_with(rule: serde_json::Value) -> HttpRouteConfig {
        serde_json::from_value(serde_json::json!({
            "hostnames": ["a.example.com"],
            "rules": [rule],
        }))
        .unwrap()
    }

    /// The CRD refuses a mirror with both; a file config took the fraction
    /// and dropped the percent.
    #[test]
    fn a_mirror_with_percent_and_fraction_is_rejected() {
        let route = route_with(serde_json::json!({
            "filters": [{"type": "RequestMirror", "requestMirror": {
                "backendRef": {"name": "m.svc", "port": 80},
                "percent": 50,
                "fraction": {"numerator": 1, "denominator": 1000},
            }}],
            "backendRefs": [{"name": "b.svc", "port": 80}],
        }));
        let err = compile_http_route(&route).err().unwrap();
        assert_eq!(err.reason, RejectReason::UnsupportedValue);
        assert_eq!(
            err.message,
            "rule 0: filter 0: Only one of percent or fraction may be specified in HTTPRequestMirrorFilter"
        );
    }
}
