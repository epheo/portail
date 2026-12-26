//! Trait abstractions for Gateway API parent and backend reference types.
//!
//! Reduces boilerplate with macros — all four route types (HTTP, TCP, TLS, UDP)
//! share identical field layouts for parentRefs and backendRefs.

use gateway_api::experimental::grpcroutes::v1::*;
use gateway_api::experimental::httproutes::v1::*;
use gateway_api::experimental::tcproutes::v1::*;
use gateway_api::experimental::tlsroutes::v1::*;
use gateway_api::experimental::udproutes::v1::*;

// ---------------------------------------------------------------------------
// ParentRefAccess — abstracts over HTTPRouteParentRefs, TCPRouteParentRefs, etc.
// ---------------------------------------------------------------------------

pub(crate) trait ParentRefAccess {
    fn ref_name(&self) -> &str;
    fn ref_section_name(&self) -> Option<&str>;
    fn ref_group(&self) -> Option<&str>;
    fn ref_kind(&self) -> Option<&str>;
    fn ref_namespace(&self) -> Option<&str>;
    fn ref_port(&self) -> Option<i32>;
}

macro_rules! impl_parent_ref_access {
    ($ty:ty) => {
        impl ParentRefAccess for $ty {
            fn ref_name(&self) -> &str {
                &self.name
            }
            fn ref_section_name(&self) -> Option<&str> {
                self.section_name.as_deref()
            }
            fn ref_group(&self) -> Option<&str> {
                self.group.as_deref()
            }
            fn ref_kind(&self) -> Option<&str> {
                self.kind.as_deref()
            }
            fn ref_namespace(&self) -> Option<&str> {
                self.namespace.as_deref()
            }
            fn ref_port(&self) -> Option<i32> {
                self.port
            }
        }
    };
}

impl_parent_ref_access!(HttpRouteParentRefs);
impl_parent_ref_access!(GrpcRouteParentRefs);
impl_parent_ref_access!(TcpRouteParentRefs);
impl_parent_ref_access!(TlsRouteParentRefs);
impl_parent_ref_access!(UdpRouteParentRefs);

// ---------------------------------------------------------------------------
// BackendRefAccess — abstracts over the backend ref types of every route kind
// ---------------------------------------------------------------------------

pub(crate) trait BackendRefAccess {
    fn br_name(&self) -> &str;
    fn br_namespace(&self) -> Option<&str>;
    fn br_port(&self) -> Option<i32>;
    fn br_weight(&self) -> Option<i32>;
    fn br_group(&self) -> Option<&str>;
    fn br_kind(&self) -> Option<&str>;
}

macro_rules! impl_backend_ref_access {
    ($ty:ty) => {
        impl BackendRefAccess for $ty {
            fn br_name(&self) -> &str {
                &self.name
            }
            fn br_namespace(&self) -> Option<&str> {
                self.namespace.as_deref()
            }
            fn br_port(&self) -> Option<i32> {
                self.port
            }
            fn br_weight(&self) -> Option<i32> {
                self.weight
            }
            fn br_group(&self) -> Option<&str> {
                self.group.as_deref()
            }
            fn br_kind(&self) -> Option<&str> {
                self.kind.as_deref()
            }
        }
    };
}

impl_backend_ref_access!(HttpRouteRulesBackendRefs);
impl_backend_ref_access!(GrpcRouteRulesBackendRefs);
impl_backend_ref_access!(TcpRouteRulesBackendRefs);
impl_backend_ref_access!(TlsRouteRulesBackendRefs);
impl_backend_ref_access!(UdpRouteRulesBackendRefs);

// ---------------------------------------------------------------------------
// Utility functions operating on ParentRefAccess
// ---------------------------------------------------------------------------

/// What a route's parentRef names of one Gateway's pass.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Named {
    Gateway,
    /// One of the ListenerSets naming the Gateway, by (namespace, name).
    Set(String, String),
}

/// What a route may attach to in one Gateway's pass: the Gateway, and the
/// ListenerSets naming it, admitted or not (a ref to one not admitted is
/// answered, not ignored).
#[derive(Clone, Copy)]
pub(crate) struct Parents<'a> {
    pub gateway_name: &'a str,
    pub gateway_ns: &'a str,
    pub sets: &'a [(String, String)],
}

impl Parents<'_> {
    /// What `pr`, a ref of a route in `route_ns`, names of these.
    pub(crate) fn named<T: ParentRefAccess>(&self, pr: &T, route_ns: &str) -> Option<Named> {
        if pr
            .ref_group()
            .is_some_and(|g| g != "gateway.networking.k8s.io")
        {
            return None;
        }
        let ns = pr.ref_namespace().unwrap_or(route_ns);
        match pr.ref_kind().unwrap_or("Gateway") {
            "Gateway" => (pr.ref_name() == self.gateway_name && ns == self.gateway_ns)
                .then_some(Named::Gateway),
            "ListenerSet" => self
                .sets
                .iter()
                .any(|(set_ns, set)| set_ns == ns && set == pr.ref_name())
                .then(|| Named::Set(ns.to_string(), pr.ref_name().to_string())),
            _ => None,
        }
    }

    /// Whether any parentRef of a route in `route_ns` names one of these.
    pub(crate) fn targeted<T: ParentRefAccess>(
        &self,
        parent_refs: &Option<Vec<T>>,
        route_ns: &str,
    ) -> bool {
        parent_refs
            .iter()
            .flatten()
            .any(|pr| self.named(pr, route_ns).is_some())
    }
}

/// Whether merged listener `listener` is of the object `named` names.
pub(crate) fn listener_of(named: &Named, listener: &str) -> bool {
    match (named, crate::kubernetes::listener_sets::owner(listener)) {
        (Named::Gateway, None) => true,
        (Named::Set(ns, set), Some(owner)) => owner.namespace == ns && owner.set == set,
        _ => false,
    }
}
