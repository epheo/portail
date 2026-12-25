#![allow(clippy::too_many_arguments)]
#![allow(clippy::type_complexity)]
pub mod access_log;
pub mod admin;
pub mod cli;
pub mod config;
pub mod config_watcher;
pub mod dataplane;
pub(crate) mod dns;
pub mod kubernetes;
pub mod logging;
pub mod metrics;
pub mod privileges;
pub mod proxy;
pub mod rate_limit;
pub mod routing;
pub mod sync;
