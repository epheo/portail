//! Gateway validation: TLS certificateRef resolution against the Secret
//! reflector store, and the listener/Gateway condition computation that
//! feeds status (Accepted / ResolvedRefs / Programmed reasons).
//!
//! Certificates are REALLY parsed here (`tls::validate_cert_key_pair` — the
//! same rustls path the data plane uses), so a Secret whose PEM cannot be
//! served never reaches `ResolvedRefs=True`. Resolution happens once; both
//! the config build and the status conditions consume its result.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use gateway_api::gateways::{Gateway, GatewayListeners};
use gateway_api::referencegrants::v1beta1::ReferenceGrant;
use k8s_openapi::api::core::v1::Secret;
use kube::runtime::reflector::{ObjectRef, Store};

use crate::kubernetes::addresses::NETWORK_ADDRESS_TYPE;
use crate::kubernetes::converters::{secret_ref_key, CertData};
#[cfg(test)]
use crate::kubernetes::reads;
use crate::kubernetes::reads::Recorded;
use crate::kubernetes::reconciler::{listener_conflicts, listener_is_served};
use crate::kubernetes::reference_grants::is_reference_allowed;
use crate::kubernetes::status;
use crate::logging::warn;

/// Why a certificateRef could not be resolved. Maps 1:1 to the listener
/// `ResolvedRefs` condition reason.
#[derive(Debug)]
pub(super) enum CertRefError {
    /// Cross-namespace ref without a ReferenceGrant → `RefNotPermitted`.
    NotPermitted(String),
    /// Missing Secret, missing tls.crt/tls.key, or PEM the real rustls
    /// parse/key-load rejects → `InvalidCertificateRef`.
    Invalid(String),
}

impl CertRefError {
    pub fn reason(&self) -> &'static str {
        match self {
            CertRefError::NotPermitted(_) => "RefNotPermitted",
            CertRefError::Invalid(_) => "InvalidCertificateRef",
        }
    }
    pub fn message(&self) -> &str {
        match self {
            CertRefError::NotPermitted(m) | CertRefError::Invalid(m) => m,
        }
    }
}

/// Outcome of resolving every certificateRef on a Gateway: PEM bytes for the
/// refs to serve, the first error for each ref that did not validate. A ref
/// can be in both: a bad rotation serves its last good pair, unresolved.
pub(super) struct ResolvedCerts {
    pub valid: CertData,
    /// What is wrong with a Secret itself, whoever refers to it.
    pub errors: HashMap<(String, String), CertRefError>,
    /// A listener's ref its referrer may not make, by (listener, Secret).
    /// Per listener: a Secret the Gateway may use is not a ListenerSet's
    /// of another namespace to use too.
    pub denied: HashMap<(String, (String, String)), CertRefError>,
}

/// Whether `gateway` wants the clients of `listener` to show a certificate.
/// The data plane asks for none: served, the listener would let anyone in.
fn wants_client_certs(gateway: &Gateway, listener: &GatewayListeners) -> bool {
    let frontend = gateway.spec.tls.as_ref().and_then(|t| t.frontend.as_ref());
    let Some(frontend) = frontend.filter(|_| listener.protocol == "HTTPS") else {
        return false;
    };
    let mut per_port = frontend.per_port.iter().flatten();
    match per_port.find(|p| p.port == listener.port) {
        // It replaces the default, so one without validation turns it off.
        Some(own) => own.tls.validation.is_some(),
        None => frontend.default.validation.is_some(),
    }
}

/// `gateway` as the data plane may serve it: without the listeners that want
/// client certificates, and with each listener's denied refs left out, so
/// that a Secret another listener may use never reaches it.
pub(super) fn served_gateway<'g>(
    gateway: &'g Gateway,
    certs: &ResolvedCerts,
) -> std::borrow::Cow<'g, Gateway> {
    let refused = |l: &GatewayListeners| wants_client_certs(gateway, l);
    if certs.denied.is_empty() && !gateway.spec.listeners.iter().any(refused) {
        return std::borrow::Cow::Borrowed(gateway);
    }
    let mut served = gateway.clone();
    served.spec.listeners.retain(|l| !refused(l));
    for listener in &mut served.spec.listeners {
        let name = listener.name.clone();
        let gw_ns = kube::ResourceExt::namespace(gateway).unwrap_or_else(|| "default".to_string());
        if let Some(refs) = listener
            .tls
            .as_mut()
            .and_then(|tls| tls.certificate_refs.as_mut())
        {
            refs.retain(|r| {
                secret_ref_key(r, &gw_ns)
                    .is_none_or(|key| !certs.denied.contains_key(&(name.clone(), key)))
            });
        }
    }
    std::borrow::Cow::Owned(served)
}

/// The last pair each TLS Secret validated with, by (name, namespace), with
/// its UID. A rotation to PEM that fails to load keeps serving that pair,
/// on a data plane started since too. A Secret deleted, or created again
/// under its name, was not rotated: it keeps nothing.
#[derive(Default)]
pub(super) struct LastGoodCerts(Mutex<HashMap<(String, String), LastGood>>);

struct LastGood {
    uid: String,
    pair: (Vec<u8>, Vec<u8>),
}

impl LastGoodCerts {
    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<(String, String), LastGood>> {
        self.0.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Make `pair`, validated from `secret`, the last good one of `key`,
    /// when `secret` is still the object `store` holds. Passes of Gateways
    /// sharing a Secret run concurrently: one that read an older version
    /// must not overwrite a newer pair, which a bad rotation would lose.
    fn record(
        &self,
        key: &(String, String),
        secret: &Secret,
        pair: &(Vec<u8>, Vec<u8>),
        store: &Store<Secret>,
    ) {
        let Some(uid) = secret.metadata.uid.clone() else {
            return;
        };
        // Check and insert under one lock: a newer pass that recorded
        // first found the store at its version, so this read sees that one
        // or a later one.
        let mut last_good = self.lock();
        let current = store.get(&ObjectRef::new(&key.0).within(&key.1));
        if current.is_some_and(|c| {
            c.metadata.uid == secret.metadata.uid
                && c.metadata.resource_version == secret.metadata.resource_version
        }) {
            let pair = pair.clone();
            last_good.insert(key.clone(), LastGood { uid, pair });
        }
    }

    /// Keep only the Secrets some Gateway of `gateways` or ListenerSet of
    /// `sets` references. A pair whose Secret no listener names any more
    /// would otherwise outlive every Gateway that served it.
    pub(super) fn retain_referenced(
        &self,
        gateways: &[Arc<Gateway>],
        sets: &[Arc<gateway_api::listenersets::ListenerSet>],
    ) {
        let mut referenced: HashSet<(String, String)> = gateways
            .iter()
            .flat_map(|gw| {
                let ns = gw.metadata.namespace.as_deref().unwrap_or("default");
                gw.spec
                    .listeners
                    .iter()
                    .filter_map(|l| l.tls.as_ref()?.certificate_refs.as_ref())
                    .flatten()
                    .filter_map(move |r| secret_ref_key(r, ns))
            })
            .collect();
        for set in sets {
            let ns = set.metadata.namespace.as_deref().unwrap_or("default");
            let refs = set
                .spec
                .listeners
                .iter()
                .filter_map(|l| l.tls.as_ref()?.certificate_refs.as_ref())
                .flatten();
            for r in refs {
                let core = r.group.as_deref().is_none_or(str::is_empty)
                    && r.kind.as_deref().is_none_or(|k| k == "Secret");
                if core {
                    referenced.insert((r.name.clone(), r.namespace.clone().unwrap_or(ns.into())));
                }
            }
        }
        self.lock().retain(|key, _| referenced.contains(key));
    }
}

fn missing_secret(secret_ns: &str, name: &str) -> CertRefError {
    CertRefError::Invalid(format!(
        "Secret {}/{} not found or missing tls.crt/tls.key",
        secret_ns, name
    ))
}

/// Resolve one certificateRef to its PEM bytes. Pure — the Secret lookup and
/// the ReferenceGrant decision happen at the caller; this validates what was
/// found, including the full rustls parse + key load.
pub(super) fn resolve_cert_ref(
    secret: Option<&Secret>,
    cross_ns_allowed: bool,
    secret_ns: &str,
    name: &str,
) -> Result<(Vec<u8>, Vec<u8>), CertRefError> {
    if !cross_ns_allowed {
        return Err(CertRefError::NotPermitted(format!(
            "Cross-namespace certificate ref {}/{} not allowed by ReferenceGrant",
            secret_ns, name
        )));
    }
    let Some(secret) = secret else {
        return Err(missing_secret(secret_ns, name));
    };
    let (cert, key) = secret
        .data
        .as_ref()
        .and_then(|data| {
            Some((
                data.get("tls.crt")?.0.clone(),
                data.get("tls.key")?.0.clone(),
            ))
        })
        .ok_or_else(|| missing_secret(secret_ns, name))?;
    crate::proxy::tls::validate_cert_key_pair(&cert, &key)
        .map_err(|e| CertRefError::Invalid(format!("Secret {}/{}: {}", secret_ns, name, e)))?;
    Ok((cert, key))
}

/// Resolve TLS certificates for a Gateway from the reflector Secret store.
/// Iterates all listeners, checks cross-namespace ReferenceGrant permissions,
/// looks up Secrets, and validates each pair with the real rustls parse.
/// A pair that validates becomes its Secret's last good one in `last_good`.
pub(super) fn resolve_gateway_certs(
    gateway: &Gateway,
    gw_ns: &str,
    reference_grants: &Recorded<ReferenceGrant>,
    store_secrets: &Store<Secret>,
    last_good: &LastGoodCerts,
) -> ResolvedCerts {
    let mut resolved = ResolvedCerts {
        valid: CertData::new(),
        errors: HashMap::new(),
        denied: HashMap::new(),
    };
    for listener in &gateway.spec.listeners {
        let Some(tls) = &listener.tls else { continue };
        let Some(cert_refs) = &tls.certificate_refs else {
            continue;
        };
        // Whose ReferenceGrants count: a ListenerSet's listener refers from
        // its set, in the set's namespace.
        let (referrer_kind, referrer_ns) =
            match crate::kubernetes::listener_sets::owner(&listener.name) {
                Some(owner) => ("ListenerSet", owner.namespace),
                None => ("Gateway", gw_ns),
            };
        // validate_gateway reports the refs of another group or kind.
        for (cert_ref, key) in cert_refs
            .iter()
            .filter_map(|r| Some((r, secret_ref_key(r, gw_ns)?)))
        {
            let secret_ns = key.1.as_str();
            let permitted = secret_ns == referrer_ns
                || is_reference_allowed(
                    reference_grants,
                    "gateway.networking.k8s.io",
                    referrer_kind,
                    referrer_ns,
                    "",
                    "Secret",
                    secret_ns,
                    &cert_ref.name,
                );
            if !permitted {
                let e = resolve_cert_ref(None, false, secret_ns, &cert_ref.name).unwrap_err();
                warn!(
                    "Certificate ref {}/{} of listener {}: {}",
                    secret_ns,
                    cert_ref.name,
                    listener.name,
                    e.message()
                );
                resolved.denied.insert((listener.name.clone(), key), e);
                continue;
            }
            if resolved.valid.contains_key(&key) || resolved.errors.contains_key(&key) {
                continue; // same Secret referenced by several listeners
            }
            let secret_ref = ObjectRef::<Secret>::new(&cert_ref.name).within(secret_ns);
            let secret = store_secrets.get(&secret_ref);

            let uid = secret.as_ref().and_then(|s| s.metadata.uid.clone());
            // Permitted: decided above, for this listener's referrer.
            match resolve_cert_ref(secret.as_deref(), true, secret_ns, &cert_ref.name) {
                Ok(pair) => {
                    if let Some(secret) = &secret {
                        last_good.record(&key, secret, &pair, store_secrets);
                    }
                    resolved.valid.insert(key, pair);
                }
                Err(e) => {
                    // Not permitted says nothing about the Secret: another
                    // Gateway may still serve its last good pair.
                    let kept = match &e {
                        CertRefError::NotPermitted(_) => None,
                        CertRefError::Invalid(_) => {
                            let mut last_good = last_good.lock();
                            match last_good.get(&key) {
                                Some(last) if uid.as_ref() == Some(&last.uid) => {
                                    Some(last.pair.clone())
                                }
                                _ => {
                                    last_good.remove(&key);
                                    None
                                }
                            }
                        }
                    };
                    warn!(
                        "Certificate ref {}/{}: {}{}",
                        secret_ns,
                        cert_ref.name,
                        e.message(),
                        if kept.is_some() {
                            "; serving its last good certificate"
                        } else {
                            ""
                        }
                    );
                    if let Some(pair) = kept {
                        resolved.valid.insert(key.clone(), pair);
                    }
                    resolved.errors.insert(key, e);
                }
            }
        }
    }
    resolved
}

/// Validate Gateway listeners and compute gateway-level acceptance.
pub(super) fn validate_gateway(
    gateway: &Gateway,
    gw_ns: &str,
    certs: &ResolvedCerts,
) -> (
    HashMap<String, status::ListenerStatus>,
    status::GatewayCondition,
) {
    let mut listener_statuses: HashMap<String, status::ListenerStatus> = HashMap::new();
    // As `served_gateway` leaves them: a refused listener conflicts with none.
    let mut standing = gateway.spec.listeners.clone();
    standing.retain(|l| !wants_client_certs(gateway, l));
    let conflicts = listener_conflicts(&standing);

    let supported_protocols = ["HTTP", "HTTPS", "TLS", "TCP", "UDP"];

    for listener in &gateway.spec.listeners {
        let mut ls = status::ListenerStatus::default();
        let mut refs_failed = false;

        if !supported_protocols.contains(&listener.protocol.as_str()) {
            ls.accepted = false;
            ls.accepted_reason = "UnsupportedProtocol".into();
            ls.accepted_message = format!("Protocol '{}' is not supported", listener.protocol);
        } else if !listener_is_served(listener) {
            // A TLS mode the implementation does not serve
            // (TLSRouteListenerTerminateNotSupported).
            ls.accepted = false;
            ls.accepted_reason = "UnsupportedValue".into();
            ls.accepted_message =
                "TLS listeners are served in Passthrough mode only; an HTTPS listener terminates"
                    .into();
        } else if wants_client_certs(gateway, listener) {
            ls.accepted = false;
            ls.accepted_reason = "UnsupportedValue".into();
            ls.accepted_message = "spec.tls.frontend asks for client certificates, which are not \
                 supported: not served, rather than served without the check"
                .into();
        } else if let Some(&reason) = conflicts.get(listener.name.as_str()) {
            let message = if reason == "ProtocolConflict" {
                "Listener port shared with another listener using different protocol"
            } else {
                "Listener not distinct from another on its port"
            };
            ls.accepted = false;
            ls.accepted_reason = reason.into();
            ls.accepted_message = message.into();
            ls.conflicted = true;
            ls.conflicted_reason = reason.into();
            ls.conflicted_message = message.into();
        } else {
            ls.accepted = true;
            ls.accepted_reason = "Accepted".into();
            ls.accepted_message = "Listener accepted".into();
        }

        // Validate TLS certificateRefs for HTTPS/TLS listeners
        if let Some(tls) = &listener.tls {
            if let Some(cert_refs) = &tls.certificate_refs {
                for cert_ref in cert_refs {
                    let Some(key) = secret_ref_key(cert_ref, gw_ns) else {
                        refs_failed = true;
                        ls.resolved_refs_reason = "InvalidCertificateRef".into();
                        ls.resolved_refs_message = format!(
                            "Unsupported certificateRef group/kind: {}/{}",
                            cert_ref.group.as_deref().unwrap_or(""),
                            cert_ref.kind.as_deref().unwrap_or("Secret")
                        );
                        continue;
                    };

                    // Resolution (ReferenceGrant check + Secret lookup + real
                    // rustls parse) ran once in resolve_gateway_certs; the
                    // condition just reports its outcome.
                    let denied = certs.denied.get(&(listener.name.clone(), key.clone()));
                    if let Some(err) = denied.or_else(|| certs.errors.get(&key)) {
                        refs_failed = true;
                        ls.resolved_refs_reason = err.reason().into();
                        ls.resolved_refs_message = err.message().to_string();
                    }
                }
            }
        } else if matches!(listener.protocol.as_str(), "HTTPS" | "TLS") {
            refs_failed = true;
            ls.resolved_refs_reason = "InvalidCertificateRef".into();
            ls.resolved_refs_message = "HTTPS/TLS listener requires TLS configuration".into();
        }

        // A listener it cannot serve takes no kind at all
        // (TLSRouteListenerTerminateNotSupported), as no route attaches there.
        let served: &[&str] = if listener_is_served(listener) {
            status::route_kinds_for_protocol(&listener.protocol)
        } else {
            &[]
        };
        // Check allowedRoutes.kinds validity and compute supportedKinds
        if let Some(allowed_routes) = &listener.allowed_routes {
            if let Some(kinds) = &allowed_routes.kinds {
                // Only the kinds its protocol takes, as routes attach: a TLS
                // listener takes no TCPRoute
                // (TLSRouteListenerPassthroughSupportedKinds).
                let mut supported = Vec::new();
                let mut has_invalid = false;
                for k in kinds {
                    let group = k.group.as_deref().unwrap_or("gateway.networking.k8s.io");
                    let kind_str = &k.kind;
                    if group == "gateway.networking.k8s.io" && served.contains(&kind_str.as_str()) {
                        supported.push(serde_json::json!({
                            "group": "gateway.networking.k8s.io",
                            "kind": kind_str,
                        }));
                    } else {
                        has_invalid = true;
                    }
                }
                ls.supported_kinds = supported;
                if has_invalid {
                    refs_failed = true;
                    ls.resolved_refs_reason = "InvalidRouteKinds".into();
                    ls.resolved_refs_message =
                        "One or more route kinds in allowedRoutes are not supported".into();
                }
            } else {
                ls.supported_kinds = status::supported_kinds_of(served);
            }
        } else {
            ls.supported_kinds = status::supported_kinds_of(served);
        }

        // Only now: the kinds it names are not what is wrong with it.
        if wants_client_certs(gateway, listener) {
            ls.supported_kinds.clear();
        }

        if !refs_failed {
            ls.resolved_refs = true;
            ls.resolved_refs_reason = "ResolvedRefs".into();
            ls.resolved_refs_message = "All references resolved".into();
        }

        // Reconcile turns this False again while the listener is not bound.
        if ls.accepted && ls.resolved_refs {
            ls.programmed = true;
            ls.programmed_reason = "Programmed".into();
            ls.programmed_message = "Programmed".into();
        } else {
            ls.programmed = false;
            // A conflict says so on Programmed too (ListenerSet conformance
            // asks it of a set's listener; a Gateway's says the same).
            ls.programmed_reason = if ls.conflicted {
                ls.conflicted_reason.clone()
            } else {
                "Invalid".into()
            };
            ls.programmed_message = if !ls.accepted {
                "Listener not programmed due to acceptance failure".into()
            } else {
                "Listener has unresolved references".into()
            };
        }

        listener_statuses.insert(listener.name.clone(), ls);
    }

    // Gateway-level acceptance. An invalid listener stays a LISTENER
    // condition — its siblings keep serving and the Gateway stays Accepted
    // unless every listener is rejected.
    let mut cond =
        status::GatewayCondition::ok("Accepted", "Gateway accepted by portail controller");

    if let Some(addresses) = &gateway.spec.addresses {
        for addr in addresses {
            let addr_type = addr.r#type.as_deref().unwrap_or("IPAddress");
            match addr_type {
                "IPAddress" | "Hostname" => {}
                t if t == NETWORK_ADDRESS_TYPE => {}
                _ => {
                    cond = status::GatewayCondition {
                        ok: false,
                        reason: "UnsupportedAddress".to_string(),
                        message: format!(
                            "Unsupported address type '{}' in spec.addresses",
                            addr_type
                        ),
                    };
                    break;
                }
            }
        }
    }

    // The Gateway's own listeners: a ListenerSet's speak in its own status.
    let own = |name: &str| crate::kubernetes::listener_sets::owner(name).is_none();
    let mut own_statuses = listener_statuses
        .iter()
        .filter(|(name, _)| own(name))
        .peekable();
    let has_own = own_statuses.peek().is_some();
    if cond.ok && has_own && own_statuses.all(|(_, ls)| !ls.accepted) {
        cond = status::GatewayCondition {
            ok: false,
            reason: "ListenersNotValid".to_string(),
            message: "All listeners are rejected due to conflicts or errors".to_string(),
        };
    } else if cond.ok {
        // Gateway API, Listener: a Gateway with Conflicted listeners MUST
        // carry ListenersNotValid, accepted or not.
        let mut rejected: Vec<String> = gateway
            .spec
            .listeners
            .iter()
            .filter(|l| own(&l.name))
            .filter_map(|l| {
                let ls = listener_statuses.get(&l.name).filter(|ls| !ls.accepted)?;
                Some(format!("{} ({})", l.name, ls.accepted_reason))
            })
            .collect();
        if !rejected.is_empty() {
            rejected.sort();
            cond = status::GatewayCondition::ok(
                "ListenersNotValid",
                &format!(
                    "Listeners not accepted: {}; the others are",
                    rejected.join(", ")
                ),
            );
        }
    }

    (listener_statuses, cond)
}

#[cfg(test)]
mod tests {
    use super::super::testkit::{self, apply, Pipeline};
    use super::*;
    use crate::proxy::tls::test_util::generate_test_cert;
    use gateway_api::gateways::{
        GatewayListeners, GatewayListenersTls, GatewayListenersTlsCertificateRefs,
        GatewayListenersTlsMode, GatewaySpec,
    };
    use k8s_openapi::ByteString;
    use kube::core::ObjectMeta;
    use kube::runtime::reflector::store::Writer;
    use kube::runtime::watcher;
    use std::collections::BTreeMap;

    fn tls_secret(name: &str, ns: &str, cert: &[u8], key: &[u8]) -> Secret {
        Secret {
            metadata: ObjectMeta {
                name: Some(name.into()),
                namespace: Some(ns.into()),
                ..Default::default()
            },
            data: Some(BTreeMap::from([
                ("tls.crt".to_string(), ByteString(cert.to_vec())),
                ("tls.key".to_string(), ByteString(key.to_vec())),
            ])),
            ..Default::default()
        }
    }

    fn https_gateway(cert_name: &str) -> Gateway {
        Gateway {
            metadata: ObjectMeta {
                name: Some("gw".into()),
                namespace: Some("default".into()),
                ..Default::default()
            },
            spec: GatewaySpec {
                gateway_class_name: "portail".into(),
                listeners: vec![GatewayListeners {
                    name: "https".into(),
                    port: 443,
                    protocol: "HTTPS".into(),
                    hostname: None,
                    tls: Some(GatewayListenersTls {
                        mode: Some(GatewayListenersTlsMode::Terminate),
                        certificate_refs: Some(vec![GatewayListenersTlsCertificateRefs {
                            name: cert_name.into(),
                            ..Default::default()
                        }]),
                        ..Default::default()
                    }),
                    allowed_routes: None,
                }],
                ..Default::default()
            },
            status: None,
        }
    }

    #[test]
    fn resolve_cert_ref_missing_secret_is_invalid() {
        let err = resolve_cert_ref(None, true, "default", "no-such").unwrap_err();
        assert_eq!(err.reason(), "InvalidCertificateRef");
        assert!(err.message().contains("not found"));
    }

    #[test]
    fn resolve_cert_ref_cross_ns_without_grant_is_not_permitted() {
        let err = resolve_cert_ref(None, false, "other", "cert").unwrap_err();
        assert_eq!(err.reason(), "RefNotPermitted");
    }

    #[test]
    fn resolve_cert_ref_missing_key_is_invalid() {
        let mut secret = tls_secret("cert", "default", b"x", b"y");
        secret.data.as_mut().unwrap().remove("tls.key");
        let err = resolve_cert_ref(Some(&secret), true, "default", "cert").unwrap_err();
        assert_eq!(err.reason(), "InvalidCertificateRef");
    }

    /// Regression for the closed status gap: PEM that passes the old
    /// substring check ("BEGIN CERTIFICATE" present) but fails the real
    /// rustls parse must be Invalid — it previously reached
    /// ResolvedRefs=True while the data plane silently skipped the cert.
    #[test]
    fn resolve_cert_ref_substring_passing_garbage_is_invalid() {
        let fake_cert = b"-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----\n";
        let fake_key = b"-----BEGIN PRIVATE KEY-----\nAAAA\n-----END PRIVATE KEY-----\n";
        let secret = tls_secret("fake", "default", fake_cert, fake_key);
        let err = resolve_cert_ref(Some(&secret), true, "default", "fake").unwrap_err();
        assert_eq!(err.reason(), "InvalidCertificateRef");
    }

    #[test]
    fn resolve_cert_ref_valid_pair_ok() {
        let Some((cert, key)) = generate_test_cert("ok.example.com") else {
            return; // openssl unavailable
        };
        let secret = tls_secret("ok", "default", &cert, &key);
        let (c, k) = resolve_cert_ref(Some(&secret), true, "default", "ok").unwrap();
        assert_eq!((c, k), (cert, key));
    }

    #[test]
    fn validate_gateway_propagates_cert_error_into_resolved_refs() {
        let gw = https_gateway("bad-cert");
        let mut certs = ResolvedCerts {
            valid: CertData::new(),
            errors: HashMap::new(),
            denied: HashMap::new(),
        };
        certs.errors.insert(
            ("bad-cert".into(), "default".into()),
            CertRefError::Invalid(
                "Secret default/bad-cert: Failed to parse certificate PEM".into(),
            ),
        );
        let (listeners, gw_cond) = validate_gateway(&gw, "default", &certs);
        let ls = &listeners["https"];
        assert!(!ls.resolved_refs);
        assert_eq!(ls.resolved_refs_reason, "InvalidCertificateRef");
        assert!(!ls.programmed, "unresolved refs must block Programmed");
        assert!(
            gw_cond.ok,
            "listener-level failure keeps the Gateway Accepted"
        );
    }

    #[test]
    fn validate_gateway_valid_cert_resolves() {
        let gw = https_gateway("good");
        let mut certs = ResolvedCerts {
            valid: CertData::new(),
            errors: HashMap::new(),
            denied: HashMap::new(),
        };
        certs
            .valid
            .insert(("good".into(), "default".into()), (vec![1], vec![2]));
        let (listeners, _) = validate_gateway(&gw, "default", &certs);
        let ls = &listeners["https"];
        assert!(ls.resolved_refs && ls.programmed);
    }

    #[test]
    fn validate_gateway_https_without_tls_config() {
        let mut gw = https_gateway("unused");
        gw.spec.listeners[0].tls = None;
        let certs = ResolvedCerts {
            valid: CertData::new(),
            errors: HashMap::new(),
            denied: HashMap::new(),
        };
        let (listeners, _) = validate_gateway(&gw, "default", &certs);
        let ls = &listeners["https"];
        assert!(!ls.resolved_refs);
        assert_eq!(ls.resolved_refs_reason, "InvalidCertificateRef");
    }

    /// An HTTP listener takes GRPCRoute beside HTTPRoute, and lists both
    /// when its allowedRoutes asks for both.
    #[test]
    fn an_http_listener_takes_grpcroute() {
        use gateway_api::gateways::{
            GatewayListenersAllowedRoutes, GatewayListenersAllowedRoutesKinds,
        };
        let mut gw = https_gateway("unused");
        gw.spec.listeners[0].tls = None;
        gw.spec.listeners[0].protocol = "HTTP".into();
        gw.spec.listeners[0].allowed_routes = Some(GatewayListenersAllowedRoutes {
            kinds: Some(vec![
                GatewayListenersAllowedRoutesKinds {
                    group: None,
                    kind: "HTTPRoute".into(),
                },
                GatewayListenersAllowedRoutesKinds {
                    group: None,
                    kind: "GRPCRoute".into(),
                },
            ]),
            namespaces: None,
        });
        let certs = ResolvedCerts {
            valid: CertData::new(),
            errors: HashMap::new(),
            denied: HashMap::new(),
        };
        let (listeners, _) = validate_gateway(&gw, "default", &certs);
        let ls = &listeners["https"];
        assert!(ls.resolved_refs, "{}", ls.resolved_refs_message);
        let kinds: Vec<_> = ls
            .supported_kinds
            .iter()
            .map(|k| k["kind"].clone())
            .collect();
        assert_eq!(kinds, ["HTTPRoute", "GRPCRoute"]);
    }

    /// A TLS listener lists the TLSRoute it takes and refuses a TCPRoute
    /// asked of it: no TCPRoute ever attaches there.
    #[test]
    fn a_tls_listener_supports_tlsroute_only() {
        use gateway_api::gateways::{
            GatewayListenersAllowedRoutes, GatewayListenersAllowedRoutesKinds,
        };
        let mut gw = https_gateway("unused");
        gw.spec.listeners = vec![GatewayListeners {
            tls: Some(GatewayListenersTls {
                mode: Some(GatewayListenersTlsMode::Passthrough),
                ..Default::default()
            }),
            allowed_routes: Some(GatewayListenersAllowedRoutes {
                kinds: Some(
                    ["TCPRoute", "TLSRoute"]
                        .map(|kind| GatewayListenersAllowedRoutesKinds {
                            group: None,
                            kind: kind.into(),
                        })
                        .to_vec(),
                ),
                namespaces: None,
            }),
            ..listener("tls-passthrough", 443, "TLS", None)
        }];
        let certs = ResolvedCerts {
            valid: CertData::new(),
            errors: HashMap::new(),
            denied: HashMap::new(),
        };
        let (listeners, _) = validate_gateway(&gw, "default", &certs);
        let ls = &listeners["tls-passthrough"];
        assert!(ls.accepted);
        assert!(!ls.resolved_refs);
        assert_eq!(ls.resolved_refs_reason, "InvalidRouteKinds");
        let kinds: Vec<_> = ls
            .supported_kinds
            .iter()
            .map(|k| k["kind"].clone())
            .collect();
        assert_eq!(kinds, ["TLSRoute"]);
    }

    /// Listener isolation: an unsupported-protocol listener gets its own
    /// UnsupportedProtocol condition; a valid sibling keeps the Gateway
    /// Accepted. All-invalid downgrades the Gateway with ListenersNotValid.
    #[test]
    fn validate_gateway_unsupported_protocol_isolated_per_listener() {
        let mut gw = https_gateway("unused");
        gw.spec.listeners[0].tls = None;
        gw.spec.listeners[0].protocol = "HTTP".into();
        gw.spec.listeners.push(GatewayListeners {
            name: "grpc".into(),
            port: 9090,
            protocol: "GRPC".into(),
            hostname: None,
            tls: None,
            allowed_routes: None,
        });
        let certs = ResolvedCerts {
            valid: CertData::new(),
            errors: HashMap::new(),
            denied: HashMap::new(),
        };
        let (listeners, gw_cond) = validate_gateway(&gw, "default", &certs);
        let bad = &listeners["grpc"];
        assert!(!bad.accepted && !bad.programmed);
        assert_eq!(bad.accepted_reason, "UnsupportedProtocol");
        assert!(listeners["https"].accepted);
        assert!(gw_cond.ok, "valid sibling keeps the Gateway Accepted");

        gw.spec.listeners.remove(0);
        let (_, gw_cond) = validate_gateway(&gw, "default", &certs);
        assert!(!gw_cond.ok);
        assert_eq!(gw_cond.reason, "ListenersNotValid");
    }

    #[test]
    fn validate_gateway_protocol_conflict() {
        let mut gw = https_gateway("unused");
        gw.spec.listeners[0].tls = None;
        gw.spec.listeners[0].protocol = "HTTP".into();
        gw.spec.listeners.push(GatewayListeners {
            name: "tcp".into(),
            port: 443,
            protocol: "TCP".into(),
            hostname: None,
            tls: None,
            allowed_routes: None,
        });
        let certs = ResolvedCerts {
            valid: CertData::new(),
            errors: HashMap::new(),
            denied: HashMap::new(),
        };
        let (listeners, gw_cond) = validate_gateway(&gw, "default", &certs);
        assert!(listeners.values().all(|ls| ls.conflicted && !ls.accepted));
        assert!(
            !gw_cond.ok,
            "all listeners rejected -> Gateway not accepted"
        );
    }

    fn listener(name: &str, port: i32, protocol: &str, hostname: Option<&str>) -> GatewayListeners {
        GatewayListeners {
            name: name.into(),
            port,
            protocol: protocol.into(),
            hostname: hostname.map(str::to_string),
            tls: None,
            allowed_routes: None,
        }
    }

    /// Listeners sharing a port and protocol must differ by hostname, and
    /// TCP and UDP have none: two on one port are both Conflicted. They
    /// used to be accepted, and only protocol mismatches were caught.
    #[test]
    fn same_protocol_listeners_on_one_port_conflict() {
        let mut gw = https_gateway("unused");
        gw.spec.listeners = vec![
            listener("tcp-a", 5432, "TCP", None),
            listener("tcp-b", 5432, "TCP", None),
            listener("dns-a", 53, "UDP", None),
            listener("dns-b", 53, "UDP", None),
            listener("web", 80, "HTTP", Some("a.example.com")),
            listener("web-dup", 80, "HTTP", Some("a.example.com")),
            listener("web-other", 80, "HTTP", Some("b.example.com")),
        ];
        let certs = ResolvedCerts {
            valid: CertData::new(),
            errors: HashMap::new(),
            denied: HashMap::new(),
        };
        let (listeners, gw_cond) = validate_gateway(&gw, "default", &certs);
        for name in ["tcp-a", "tcp-b", "dns-a", "dns-b", "web", "web-dup"] {
            let ls = &listeners[name];
            assert!(ls.conflicted && !ls.accepted, "{name}");
            assert_eq!(ls.conflicted_reason, "HostnameConflict", "{name}");
        }
        assert!(listeners["web-other"].accepted, "distinct by hostname");

        // Some listeners rejected: still Accepted, but ListenersNotValid.
        assert!(gw_cond.ok);
        assert_eq!(gw_cond.reason, "ListenersNotValid");
        assert!(gw_cond.message.contains("tcp-a (HostnameConflict)"));
    }

    /// TCP and UDP listeners on one port are distinct by protocol and each
    /// binds its own socket: Gateway API v1.4.1 GatewaySpec.listeners,
    /// Compatible Listeners. They were ProtocolConflict, so DNS on 53 over
    /// both took neither. Two UDP listeners on a port still conflict.
    #[test]
    fn tcp_and_udp_listeners_share_a_port() {
        let mut gw = https_gateway("unused");
        gw.spec.listeners = vec![
            listener("dns-tcp", 53, "TCP", None),
            listener("dns-udp", 53, "UDP", None),
            listener("web", 8080, "HTTP", None),
            listener("quic", 8080, "UDP", None),
        ];
        let certs = ResolvedCerts {
            valid: CertData::new(),
            errors: HashMap::new(),
            denied: HashMap::new(),
        };
        let (listeners, gw_cond) = validate_gateway(&gw, "default", &certs);
        for name in ["dns-tcp", "dns-udp", "web", "quic"] {
            let ls = &listeners[name];
            assert!(ls.accepted && !ls.conflicted && ls.programmed, "{name}");
        }
        assert!(gw_cond.ok);
        assert_eq!(gw_cond.reason, "Accepted");

        gw.spec
            .listeners
            .push(listener("dns-udp-b", 53, "UDP", None));
        let (listeners, _) = validate_gateway(&gw, "default", &certs);
        for name in ["dns-udp", "dns-udp-b"] {
            assert_eq!(
                listeners[name].conflicted_reason, "HostnameConflict",
                "{name}"
            );
        }
        assert!(
            listeners["dns-tcp"].accepted,
            "its UDP siblings' conflict is theirs"
        );
    }

    /// One socket serves HTTPS and TLS on a port, told apart by SNI, so
    /// they conflict only on a shared hostname. Both were ProtocolConflict,
    /// and nothing bound the port.
    #[test]
    fn https_and_tls_share_a_port_by_hostname() {
        let mut gw = https_gateway("unused");
        let passthrough = GatewayListeners {
            tls: Some(GatewayListenersTls {
                mode: Some(GatewayListenersTlsMode::Passthrough),
                ..Default::default()
            }),
            ..listener("db", 443, "TLS", Some("db.example.com"))
        };
        gw.spec.listeners[0].name = "web".into();
        gw.spec.listeners[0].hostname = Some("web.example.com".into());
        gw.spec.listeners.push(passthrough);
        let certs = ResolvedCerts {
            valid: CertData::new(),
            errors: HashMap::new(),
            denied: HashMap::new(),
        };
        let (listeners, gw_cond) = validate_gateway(&gw, "default", &certs);
        for name in ["web", "db"] {
            let ls = &listeners[name];
            assert!(ls.accepted && !ls.conflicted, "{name}");
        }
        assert!(gw_cond.ok);
        assert_eq!(gw_cond.reason, "Accepted");

        gw.spec.listeners[1].hostname = Some("web.example.com".into());
        gw.spec.listeners.push(listener("plain", 443, "HTTP", None));
        let (listeners, _) = validate_gateway(&gw, "default", &certs);
        for name in ["web", "db", "plain"] {
            assert!(listeners[name].conflicted, "{name}");
        }
        assert_eq!(listeners["plain"].conflicted_reason, "ProtocolConflict");
    }

    /// The status written for an unserved listener lists no kind either,
    /// allowedRoutes or not: the protocol fallback skips it.
    #[test]
    fn an_unserved_listener_is_written_without_kinds() {
        let terminate = GatewayListeners {
            tls: Some(GatewayListenersTls {
                mode: Some(GatewayListenersTlsMode::Terminate),
                ..Default::default()
            }),
            ..listener("db", 443, "TLS", Some("web.example.com"))
        };
        let mut gw = https_gateway("unused");
        gw.spec.listeners = vec![terminate.clone()];
        let certs = ResolvedCerts {
            valid: CertData::new(),
            errors: HashMap::new(),
            denied: HashMap::new(),
        };
        let (listeners, _) = validate_gateway(&gw, "default", &certs);
        let entry = status::listener_entry(&terminate, &listeners["db"], 0, Some(1));
        assert_eq!(entry["supportedKinds"], serde_json::json!([]));
    }

    /// The data plane serves a TLS listener in Passthrough mode only: a
    /// Terminate one was Accepted and Programmed, its TLSRoutes forwarded
    /// raw, and it shared its port with HTTPS as one family. It is rejected
    /// alone and takes no part in conflicts, like an unsupported TCP
    /// listener (GatewaySpec.listeners).
    #[test]
    fn a_tls_terminate_listener_is_rejected_alone() {
        let mut gw = https_gateway("unused");
        gw.spec.listeners[0].name = "web".into();
        gw.spec.listeners[0].hostname = Some("web.example.com".into());
        let terminate = GatewayListeners {
            tls: Some(GatewayListenersTls {
                mode: Some(GatewayListenersTlsMode::Terminate),
                certificate_refs: Some(vec![GatewayListenersTlsCertificateRefs {
                    name: "unused".into(),
                    ..Default::default()
                }]),
                ..Default::default()
            }),
            ..listener("db", 443, "TLS", Some("web.example.com"))
        };
        gw.spec.listeners.push(terminate);
        let certs = ResolvedCerts {
            valid: CertData::new(),
            errors: HashMap::new(),
            denied: HashMap::new(),
        };
        let (listeners, gw_cond) = validate_gateway(&gw, "default", &certs);
        let db = &listeners["db"];
        assert!(!db.accepted && !db.programmed && !db.conflicted);
        assert_eq!(db.accepted_reason, "UnsupportedValue");
        assert!(db.supported_kinds.is_empty(), "{:?}", db.supported_kinds);
        assert!(
            db.accepted_message.contains("Passthrough"),
            "{}",
            db.accepted_message
        );
        let web = &listeners["web"];
        assert!(web.accepted && !web.conflicted);
        assert!(gw_cond.ok);
    }

    /// An HTTPS listener whose clients must show a certificate is refused and
    /// reaches no data plane: it was served to anyone, Programmed. A port's
    /// own entry replaces the default; other protocols are untouched.
    #[test]
    fn a_listener_that_wants_client_certificates_is_refused() {
        let validation = serde_json::json!({
            "validation": {"caCertificateRefs": [{"group": "", "kind": "ConfigMap", "name": "ca"}]}
        });
        let refused = |frontend: serde_json::Value| {
            let mut gw = https_gateway("unused");
            gw.spec.listeners = vec![
                listener("a", 443, "HTTPS", Some("a.test")),
                listener("b", 8443, "HTTPS", None),
                listener("sni", 443, "TLS", Some("a.test")),
                listener("http", 80, "HTTP", None),
            ];
            gw.spec.listeners[2].tls = Some(GatewayListenersTls {
                mode: Some(GatewayListenersTlsMode::Passthrough),
                ..Default::default()
            });
            let tls = serde_json::json!({ "frontend": frontend });
            gw.spec.tls = Some(serde_json::from_value(tls).unwrap());
            let certs = ResolvedCerts {
                valid: CertData::new(),
                errors: HashMap::new(),
                denied: HashMap::new(),
            };
            let (statuses, gw_cond) = validate_gateway(&gw, "default", &certs);
            assert!(gw_cond.ok);
            let served = served_gateway(&gw, &certs);
            let mut refused = Vec::new();
            for l in &gw.spec.listeners {
                let ls = &statuses[&l.name];
                let kept = served.spec.listeners.iter().any(|s| s.name == l.name);
                if ls.accepted_reason == "UnsupportedValue" {
                    assert!(!ls.accepted && !ls.programmed && !kept, "{}", l.name);
                    assert!(ls.accepted_message.contains("client certificates"));
                    refused.push(l.name.clone());
                } else {
                    assert!(kept, "{}", l.name);
                }
            }
            // `a`'s hostname is free once `a` is refused.
            assert_eq!(statuses["sni"].conflicted, !refused.contains(&"a".into()));
            refused
        };
        let none = serde_json::json!({});
        assert_eq!(
            refused(serde_json::json!({ "default": validation })),
            ["a", "b"]
        );
        let off_on_443 = serde_json::json!({
            "default": validation, "perPort": [{"port": 443, "tls": none}],
        });
        assert_eq!(refused(off_on_443), ["b"]);
        let only_443 = serde_json::json!({
            "default": none, "perPort": [{"port": 443, "tls": validation}],
        });
        assert_eq!(refused(only_443), ["a"]);
        assert!(refused(serde_json::json!({ "default": none })).is_empty());
    }

    /// A Secret in the store as the apiserver holds it: with its UID.
    fn stored(writer: &mut Writer<Secret>, uid: &str, ns: &str, pair: &(Vec<u8>, Vec<u8>)) {
        let mut secret = tls_secret("cert", ns, &pair.0, &pair.1);
        secret.metadata.uid = Some(uid.into());
        writer.apply_watcher_event(&watcher::Event::Apply(secret));
    }

    fn garbage() -> (Vec<u8>, Vec<u8>) {
        (
            b"-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----\n".to_vec(),
            b"-----BEGIN PRIVATE KEY-----\nAAAA\n-----END PRIVATE KEY-----\n".to_vec(),
        )
    }

    /// `https_gateway` with its ref to Secret `cert` in `ns`.
    fn gateway_with_cert_in(ns: &str) -> Gateway {
        let mut gw = https_gateway("cert");
        let tls = gw.spec.listeners[0].tls.as_mut().unwrap();
        tls.certificate_refs.as_mut().unwrap()[0].namespace = Some(ns.into());
        gw
    }

    /// Gateways of `default` may reference Secrets of `certs`.
    fn secret_grant() -> ReferenceGrant {
        use gateway_api::referencegrants::v1beta1::{
            ReferenceGrantFrom, ReferenceGrantSpec, ReferenceGrantTo,
        };
        ReferenceGrant {
            metadata: ObjectMeta {
                name: Some("gateways-read-certs".into()),
                namespace: Some("certs".into()),
                ..Default::default()
            },
            spec: ReferenceGrantSpec {
                from: vec![ReferenceGrantFrom {
                    group: "gateway.networking.k8s.io".into(),
                    kind: "Gateway".into(),
                    namespace: "default".into(),
                }],
                to: vec![ReferenceGrantTo {
                    group: "".into(),
                    kind: "Secret".into(),
                    name: None,
                }],
            },
        }
    }

    fn cert_key(ns: &str) -> (String, String) {
        ("cert".into(), ns.into())
    }

    /// How many certificateRefs the HTTPS listener of `gw` reaches the data
    /// plane with. The listener itself always does, with no ref left: left
    /// out, its SNI would fall to a catch-all sibling's cert.
    fn carried_refs(gw: &Gateway, resolved: &ResolvedCerts) -> usize {
        let served = served_gateway(gw, resolved);
        let config =
            crate::kubernetes::converters::convert_gateway(&served, &resolved.valid).unwrap();
        let [https] = config.listeners.as_slice() else {
            panic!("the HTTPS listener is sent: {:?}", config.listeners);
        };
        https.tls.as_ref().unwrap().certificate_refs.len()
    }

    /// A TLS Secret at `resource_version`, in `default`.
    fn secret_at(uid: &str, resource_version: &str, pair: &(Vec<u8>, Vec<u8>)) -> Secret {
        let mut secret = tls_secret("cert", "default", &pair.0, &pair.1);
        secret.metadata.uid = Some(uid.into());
        secret.metadata.resource_version = Some(resource_version.into());
        secret
    }

    /// Passes of two Gateways sharing a Secret run concurrently: the one
    /// that read an older version, recording last, keeps the newer pair.
    /// It overwrote it, and a bad rotation then served the older cert.
    #[test]
    fn an_older_read_never_overwrites_the_last_good_pair() {
        let (Some(old), Some(new)) = (
            generate_test_cert("app.example.com"),
            generate_test_cert("app.example.com"),
        ) else {
            return; // openssl unavailable
        };
        let (older, newer) = (
            secret_at("uid-1", "10", &old),
            secret_at("uid-1", "11", &new),
        );
        let mut secrets = Writer::<Secret>::default();
        secrets.apply_watcher_event(&watcher::Event::Apply(newer.clone()));
        let (store, last) = (secrets.as_reader(), LastGoodCerts::default());
        let key = cert_key("default");

        last.record(&key, &newer, &new, &store);
        last.record(&key, &older, &old, &store);

        let rotated = secret_at("uid-1", "12", &garbage());
        secrets.apply_watcher_event(&watcher::Event::Apply(rotated));
        let resolved = resolve_gateway_certs(
            &https_gateway("cert"),
            "default",
            &reads::grants([]),
            &store,
            &last,
        );
        assert_eq!(resolved.valid.get(&key), Some(&new));
    }

    /// A revoked ReferenceGrant or a deleted Secret resolves no pair at
    /// all. The ref still reached the data plane, without PEM, and it took
    /// that unchanged set of refs for a bad rotation: it kept serving the
    /// cert.
    /// A ListenerSet's listener refers from its set: a Secret the Gateway
    /// may use in its own namespace is not the set's to use from another,
    /// without a grant to the set. The Gateway keeps it.
    #[test]
    fn a_listener_set_of_another_namespace_needs_its_own_grant() {
        let Some(good) = generate_test_cert("app.example.com") else {
            return; // openssl unavailable
        };
        let mut secrets = Writer::<Secret>::default();
        stored(&mut secrets, "uid-1", "default", &good);
        let (store, last) = (secrets.as_reader(), LastGoodCerts::default());
        let gw = https_gateway("cert");
        let set: gateway_api::listenersets::ListenerSet =
            serde_json::from_value(serde_json::json!({
                "metadata": {"name": "web", "namespace": "team"},
                "spec": {
                    "parentRef": {"name": "gw", "namespace": "default"},
                    "listeners": [{"name": "https", "port": 8443, "protocol": "HTTPS",
                        "hostname": "team.example.com",
                        "tls": {"certificateRefs": [{"name": "cert", "namespace": "default"}]}}],
                },
            }))
            .unwrap();
        let merged = crate::kubernetes::listener_sets::merged(&gw, [&set]);
        let resolved = resolve_gateway_certs(&merged, "default", &reads::grants([]), &store, &last);
        let key = cert_key("default");
        assert_eq!(resolved.valid.get(&key), Some(&good), "the Gateway's own");
        let denied = &resolved.denied[&("ls/team/web/https".to_string(), key.clone())];
        assert_eq!(denied.reason(), "RefNotPermitted");
        let (listeners, _) = validate_gateway(&merged, "default", &resolved);
        assert!(listeners["https"].resolved_refs);
        assert_eq!(
            listeners["ls/team/web/https"].resolved_refs_reason,
            "RefNotPermitted"
        );
        let served = served_gateway(&merged, &resolved);
        let refs = |name: &str| {
            served
                .spec
                .listeners
                .iter()
                .find(|l| l.name == name)
                .and_then(|l| l.tls.as_ref()?.certificate_refs.as_ref())
                .map_or(0, Vec::len)
        };
        assert_eq!((refs("https"), refs("ls/team/web/https")), (1, 0));
    }

    #[test]
    fn a_revoked_grant_or_a_deleted_secret_resolves_nothing() {
        let Some(good) = generate_test_cert("app.example.com") else {
            return; // openssl unavailable
        };
        let mut secrets = Writer::<Secret>::default();
        stored(&mut secrets, "uid-1", "certs", &good);
        let (store, last) = (secrets.as_reader(), LastGoodCerts::default());
        let gw = gateway_with_cert_in("certs");
        let grants = reads::grants([secret_grant()]);
        let key = cert_key("certs");

        let resolved = resolve_gateway_certs(&gw, "default", &grants, &store, &last);
        assert_eq!(resolved.valid.get(&key), Some(&good));
        assert_eq!(carried_refs(&gw, &resolved), 1);

        let resolved = resolve_gateway_certs(&gw, "default", &reads::grants([]), &store, &last);
        assert!(resolved.valid.is_empty(), "revoked grant");
        let denied = &resolved.denied[&("https".to_string(), key.clone())];
        assert_eq!(denied.reason(), "RefNotPermitted");
        assert_eq!(carried_refs(&gw, &resolved), 0, "revoked grant");

        let mut deleted = tls_secret("cert", "certs", &good.0, &good.1);
        deleted.metadata.uid = Some("uid-1".into());
        secrets.apply_watcher_event(&watcher::Event::Delete(deleted));
        let resolved = resolve_gateway_certs(&gw, "default", &grants, &store, &last);
        assert!(resolved.valid.is_empty(), "deleted Secret");
        assert_eq!(resolved.errors[&key].reason(), "InvalidCertificateRef");
        assert_eq!(carried_refs(&gw, &resolved), 0, "deleted Secret");

        stored(&mut secrets, "uid-1", "certs", &garbage());
        let resolved = resolve_gateway_certs(&gw, "default", &grants, &store, &last);
        assert!(resolved.valid.is_empty(), "the deletion forgot the pair");
    }

    /// A Secret rotated to PEM that fails to load keeps serving its last
    /// good pair, unresolved; only that Secret, by UID, ever gets it back.
    #[test]
    fn a_bad_rotation_serves_the_last_good_pair_unresolved() {
        let (Some(good), Some(next)) = (
            generate_test_cert("app.example.com"),
            generate_test_cert("app.example.com"),
        ) else {
            return; // openssl unavailable
        };
        let mut secrets = Writer::<Secret>::default();
        let (store, last) = (secrets.as_reader(), LastGoodCerts::default());
        let gw = https_gateway("cert");
        let key = cert_key("default");
        let resolve = || resolve_gateway_certs(&gw, "default", &reads::grants([]), &store, &last);

        stored(&mut secrets, "uid-1", "default", &good);
        assert_eq!(resolve().valid.get(&key), Some(&good));

        stored(&mut secrets, "uid-1", "default", &garbage());
        let resolved = resolve();
        assert_eq!(resolved.valid.get(&key), Some(&good), "the last good pair");
        assert_eq!(resolved.errors[&key].reason(), "InvalidCertificateRef");
        let (listeners, _) = validate_gateway(&gw, "default", &resolved);
        assert!(!listeners["https"].resolved_refs);
        assert_eq!(
            listeners["https"].resolved_refs_reason,
            "InvalidCertificateRef"
        );

        stored(&mut secrets, "uid-2", "default", &garbage());
        assert!(resolve().valid.is_empty(), "another Secret under its name");
        stored(&mut secrets, "uid-1", "default", &garbage());
        assert!(resolve().valid.is_empty(), "forgotten with the old UID");

        stored(&mut secrets, "uid-2", "default", &next);
        assert_eq!(resolve().valid.get(&key), Some(&next));
        stored(&mut secrets, "uid-2", "default", &garbage());
        assert_eq!(resolve().valid.get(&key), Some(&next));
    }

    /// A certificateRef of another kind never resolves the Secret that
    /// shares its name: it was served, though reported unresolved.
    #[test]
    fn a_ref_of_another_kind_never_resolves_a_secret() {
        let Some(good) = generate_test_cert("app.example.com") else {
            return; // openssl unavailable
        };
        let mut secrets = Writer::<Secret>::default();
        stored(&mut secrets, "uid-1", "default", &good);
        let mut gw = https_gateway("cert");
        let tls = gw.spec.listeners[0].tls.as_mut().unwrap();
        tls.certificate_refs.as_mut().unwrap()[0].kind = Some("ConfigMap".into());

        let resolved = resolve_gateway_certs(
            &gw,
            "default",
            &reads::grants([]),
            &secrets.as_reader(),
            &LastGoodCerts::default(),
        );
        assert!(resolved.valid.is_empty());
        let (listeners, _) = validate_gateway(&gw, "default", &resolved);
        assert!(!listeners["https"].resolved_refs);
        let config = crate::kubernetes::converters::convert_gateway(&gw, &resolved.valid).unwrap();
        let tls = config.listeners[0].tls.as_ref().unwrap();
        assert!(tls.certificate_refs.is_empty());
    }

    /// Only the Secrets some Gateway references keep their last good pair.
    #[test]
    fn last_good_certs_keep_only_referenced_secrets() {
        let last = LastGoodCerts::default();
        for ns in ["default", "certs"] {
            last.0.lock().unwrap().insert(
                cert_key(ns),
                LastGood {
                    uid: "uid".into(),
                    pair: garbage(),
                },
            );
        }
        last.retain_referenced(&[Arc::new(gateway_with_cert_in("certs"))], &[]);
        let kept: Vec<_> = last.0.lock().unwrap().keys().cloned().collect();
        assert_eq!(kept, vec![cert_key("certs")]);

        last.retain_referenced(&[], &[]);
        assert!(last.0.lock().unwrap().is_empty());
    }

    const SNI: &str = "app.example.com";

    /// Far past a loopback handshake: only a hung one reaches it.
    const HANDSHAKE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);

    /// The cert the data plane on `port` presents for `sni`, or why it
    /// presents none.
    async fn presented(port: u16, sni: &str) -> Result<Vec<u8>, String> {
        let config = rustls::ClientConfig::builder()
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(crate::proxy::backend_pool::NoVerifier))
            .with_no_client_auth();
        let tcp = tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .map_err(|e| e.to_string())?;
        let name = rustls::pki_types::ServerName::try_from(sni.to_string()).unwrap();
        let handshake = tokio_rustls::TlsConnector::from(Arc::new(config)).connect(name, tcp);
        match tokio::time::timeout(HANDSHAKE_TIMEOUT, handshake).await {
            Ok(Ok(tls)) => Ok(tls.get_ref().1.peer_certificates().unwrap()[0].to_vec()),
            Ok(Err(e)) => Err(e.to_string()),
            Err(_) => Err("handshake timed out".into()),
        }
    }

    fn der(pem: &[u8]) -> Vec<u8> {
        use rustls::pki_types::pem::PemObject;
        rustls::pki_types::CertificateDer::from_pem_slice(pem)
            .unwrap()
            .to_vec()
    }

    /// The pipeline's Gateway with its HTTPS listener on `port`, its cert
    /// Secret `cert` in `ns`.
    fn pipeline_gateway(port: u16, ns: &str) -> Gateway {
        let mut gw = testkit::gateway("gw", 1);
        gw.spec.listeners = gateway_with_cert_in(ns).spec.listeners;
        gw.spec.listeners[0].port = port.into();
        gw
    }

    /// Condition `kind` of `listener` in the last status write of the
    /// pipeline's Gateway.
    fn condition(p: &Pipeline, listener: &str, kind: &str) -> serde_json::Value {
        let patch = p.api.status_patch("gateways", "gw").unwrap();
        let listener = patch["status"]["listeners"]
            .as_array()
            .unwrap()
            .iter()
            .find(|l| l["name"] == listener)
            .unwrap();
        listener["conditions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["type"] == kind)
            .unwrap()
            .clone()
    }

    /// Listener `name` of what the hub serves for `gw` keeps its TLS
    /// config, with no certificateRef left.
    fn served_without_refs(p: &Pipeline, gw: &Gateway, name: &str) {
        let served = p.served(gw).unwrap();
        let listener = served
            .config
            .gateway
            .listeners
            .iter()
            .find(|l| l.name == name)
            .unwrap_or_else(|| panic!("{name} is served"));
        assert!(listener.tls.as_ref().unwrap().certificate_refs.is_empty());
    }

    /// Accepted True, ResolvedRefs False for `reason`: the listener stays,
    /// its refs do not resolve.
    fn unresolved(p: &Pipeline, listener: &str, reason: &str) {
        assert_eq!(condition(p, listener, "Accepted")["status"], "True");
        let resolved_refs = condition(p, listener, "ResolvedRefs");
        assert_eq!(resolved_refs["status"], "False", "{resolved_refs}");
        assert_eq!(resolved_refs["reason"], reason);
    }

    /// A revoked ReferenceGrant refuses the listener's SNI in the pass
    /// that sees it. The data plane kept the cert, as for a bad rotation.
    #[tokio::test]
    async fn a_revoked_reference_grant_refuses_the_sni_at_once() {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let Some(good) = generate_test_cert(SNI) else {
            return; // openssl unavailable
        };
        let port = crate::proxy::data_plane::test_ports::wildcard();
        let mut p = Pipeline::new();
        stored(&mut p.cluster.secrets, "uid-1", "certs", &good);
        apply(&mut p.cluster.reference_grants, secret_grant());
        let gw = pipeline_gateway(port, "certs");
        apply(&mut p.cluster.gateways, gw.clone());
        p.pass(&gw).await.unwrap();
        assert_eq!(presented(port, SNI).await, Ok(der(&good.0)));

        p.cluster
            .reference_grants
            .apply_watcher_event(&watcher::Event::Delete(secret_grant()));
        p.api.clear();
        p.pass(&gw).await.unwrap();
        let after = presented(port, SNI).await;
        assert!(after.is_err(), "served after the revoke: {after:?}");
        unresolved(&p, "https", "RefNotPermitted");
        served_without_refs(&p, &gw, "https");
    }

    /// A deleted Secret refuses the listener's SNI in the pass that sees
    /// it; the data plane kept the cert, as for a bad rotation.
    #[tokio::test]
    async fn a_deleted_secret_refuses_the_sni_at_once() {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let Some(good) = generate_test_cert(SNI) else {
            return; // openssl unavailable
        };
        let port = crate::proxy::data_plane::test_ports::wildcard();
        let mut p = Pipeline::new();
        stored(&mut p.cluster.secrets, "uid-1", "default", &good);
        let gw = pipeline_gateway(port, "default");
        apply(&mut p.cluster.gateways, gw.clone());
        p.pass(&gw).await.unwrap();
        assert_eq!(presented(port, SNI).await, Ok(der(&good.0)));

        let mut deleted = tls_secret("cert", "default", &good.0, &good.1);
        deleted.metadata.uid = Some("uid-1".into());
        p.cluster
            .secrets
            .apply_watcher_event(&watcher::Event::Delete(deleted));
        p.api.clear();
        p.pass(&gw).await.unwrap();
        let after = presented(port, SNI).await;
        assert!(after.is_err(), "served after the delete: {after:?}");
        unresolved(&p, "https", "InvalidCertificateRef");
        served_without_refs(&p, &gw, "https");
    }

    /// A hostname listener whose grant is revoked refuses its SNI beside a
    /// catch-all HTTPS sibling on its port: the SNI is its by listener
    /// precedence, so the sibling's cert must not answer it. Left out of
    /// the snapshot, the listener would hand its SNI to the sibling.
    #[tokio::test]
    async fn a_revoked_hostname_listener_never_falls_to_a_catch_all_sibling() {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let (Some(own), Some(sibling)) = (generate_test_cert(SNI), generate_test_cert("any"))
        else {
            return; // openssl unavailable
        };
        let port = crate::proxy::data_plane::test_ports::wildcard();
        let mut p = Pipeline::new();
        stored(&mut p.cluster.secrets, "uid-1", "certs", &own);
        let mut fallback = tls_secret("fallback", "default", &sibling.0, &sibling.1);
        fallback.metadata.uid = Some("uid-2".into());
        apply(&mut p.cluster.secrets, fallback);
        apply(&mut p.cluster.reference_grants, secret_grant());
        let mut gw = pipeline_gateway(port, "certs");
        gw.spec.listeners[0].hostname = Some(SNI.into());
        let mut catch_all = https_gateway("fallback").spec.listeners.remove(0);
        catch_all.name = "catch-all".into();
        catch_all.port = port.into();
        gw.spec.listeners.push(catch_all);
        apply(&mut p.cluster.gateways, gw.clone());
        p.pass(&gw).await.unwrap();
        assert_eq!(presented(port, SNI).await, Ok(der(&own.0)));
        assert_eq!(
            presented(port, "other.example.com").await,
            Ok(der(&sibling.0))
        );

        p.cluster
            .reference_grants
            .apply_watcher_event(&watcher::Event::Delete(secret_grant()));
        p.api.clear();
        p.pass(&gw).await.unwrap();
        let after = presented(port, SNI).await;
        assert!(after.is_err(), "served after the revoke: {after:?}");
        assert_eq!(
            presented(port, "other.example.com").await,
            Ok(der(&sibling.0)),
            "the sibling still serves"
        );
        unresolved(&p, "https", "RefNotPermitted");
        served_without_refs(&p, &gw, "https");
    }

    /// A bad rotation keeps the last good cert served, ResolvedRefs False,
    /// and the snapshot carries it: a data plane that starts after the
    /// rotation serves it too. The snapshot carried no cert at all.
    #[tokio::test]
    async fn a_bad_rotation_serves_the_last_good_cert() {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let Some(good) = generate_test_cert(SNI) else {
            return; // openssl unavailable
        };
        let port = crate::proxy::data_plane::test_ports::wildcard();
        let mut p = Pipeline::new();
        stored(&mut p.cluster.secrets, "uid-1", "default", &good);
        let gw = pipeline_gateway(port, "default");
        apply(&mut p.cluster.gateways, gw.clone());
        p.pass(&gw).await.unwrap();
        assert_eq!(presented(port, SNI).await, Ok(der(&good.0)));

        stored(&mut p.cluster.secrets, "uid-1", "default", &garbage());
        p.api.clear();
        p.pass(&gw).await.unwrap();
        assert_eq!(presented(port, SNI).await, Ok(der(&good.0)));
        unresolved(&p, "https", "InvalidCertificateRef");
        let served = p.served(&gw).unwrap();
        let certs: Vec<&[u8]> = served
            .certificates
            .iter()
            .map(|c| c.cert_pem.as_bytes())
            .collect();
        assert_eq!(certs, vec![good.0.as_slice()]);
    }

    /// TCP and UDP listeners on one port both bind, with nothing else on
    /// it. Alone: a child another test spawns holds this process's probe
    /// sockets until its exec, and a bind right after the probe fails.
    #[test]
    fn tcp_and_udp_listeners_on_one_port_both_bind() {
        if !crate::proxy::test_util::in_own_process(
            module_path!(),
            "tcp_and_udp_listeners_on_one_port_both_bind",
        ) {
            return;
        }
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                let port = loop {
                    let port = crate::proxy::data_plane::test_ports::wildcard();
                    if std::net::UdpSocket::bind(("0.0.0.0", port)).is_ok() {
                        break port;
                    }
                };
                let mut p = Pipeline::new();
                let mut gw = testkit::gateway("gw", 1);
                gw.spec.listeners = vec![
                    listener("dns-tcp", port.into(), "TCP", None),
                    listener("dns-udp", port.into(), "UDP", None),
                ];
                apply(&mut p.cluster.gateways, gw.clone());
                p.pass(&gw).await.unwrap();

                assert!(std::net::TcpStream::connect(("127.0.0.1", port)).is_ok());
                assert!(
                    std::net::UdpSocket::bind(("0.0.0.0", port)).is_err(),
                    "the UDP port is the data plane's"
                );
                let patch = p.api.status_patch("gateways", "gw").unwrap();
                for listener in patch["status"]["listeners"].as_array().unwrap() {
                    let programmed = listener["conditions"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|c| c["type"] == "Programmed")
                        .unwrap();
                    assert_eq!(programmed["status"], "True", "{listener}");
                }
            });
    }
}
