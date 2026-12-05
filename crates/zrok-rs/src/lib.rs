//! Async Rust SDK for the [zrok](https://zrok.io) controller REST API.
//!
//! `zrok-rs` implements the `api/v2` control plane served by zrok >= 2.0
//! controllers, organized in the same API groups as the official zrok SDKs:
//!
//! * [`ZrokClient::account`] — invitations, login, registration, password management
//! * [`ZrokClient::admin`] — controller administration (frontends, namespaces, organizations, ...)
//! * [`ZrokClient::agent`] — remote agent operations (enroll, remote share/access, status)
//! * [`ZrokClient::environment`] — enable / disable environments
//! * [`ZrokClient::metadata`] — configuration, overview, details, listings, metrics
//! * [`ZrokClient::share`] — create / update / delete shares and accesses, share names
//!
//! # Example
//!
//! ```no_run
//! # async fn demo() -> Result<(), zrok_rs::Error> {
//! let zrok = zrok_rs::ZrokClient::new("https://api-v2.zrok.io")?
//!     .with_token(std::env::var("ZROK2_API_TOKEN").expect("ZROK2_API_TOKEN set"));
//! let configuration = zrok.metadata().configuration().await?;
//! println!("controller version: {}", configuration.version);
//! # Ok(())
//! # }
//! ```
//!
//! This crate covers the zrok control plane. Data-plane connectivity (the
//! OpenZiti overlay used to dial and listen on shares) is out of scope for now;
//! see the repository README for the roadmap.

#![warn(missing_docs)]

pub mod api;
pub mod client;
pub mod error;
mod model;

pub use client::ZrokClient;
pub use error::{Error, Result};
pub use model::*;

pub use api::account::*;
pub use api::admin::*;
pub use api::agent::*;
pub use api::environment::*;
pub use api::metadata::*;
pub use api::share::*;
