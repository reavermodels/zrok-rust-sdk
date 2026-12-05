//! API groups of the zrok controller, mirroring the official zrok SDKs.
//!
//! Each sub-client is reached through an accessor on [`ZrokClient`](crate::ZrokClient):
//! [`account`](crate::ZrokClient::account), [`admin`](crate::ZrokClient::admin),
//! [`agent`](crate::ZrokClient::agent), [`environment`](crate::ZrokClient::environment),
//! [`metadata`](crate::ZrokClient::metadata) and [`share`](crate::ZrokClient::share).

pub mod account;
pub mod admin;
pub mod agent;
pub mod environment;
pub mod metadata;
pub mod share;

pub use account::AccountApi;
pub use admin::AdminApi;
pub use agent::AgentApi;
pub use environment::EnvironmentApi;
pub use metadata::MetadataApi;
pub use share::ShareApi;
