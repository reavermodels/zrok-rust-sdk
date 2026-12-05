//! Async Rust SDK for the [zrok](https://zrok.io) controller REST API.
//!
//! `zrok-rs` implements the `api/v2` control-plane API served by zrok >= 2.0
//! controllers: account, admin, agent, environment, metadata and share operations.

/// Base path of the zrok v2 REST API, appended to the controller endpoint.
pub const API_PATH: &str = "/api/v2";

#[cfg(test)]
mod tests {
    #[test]
    fn api_path_is_v2() {
        assert_eq!(super::API_PATH, "/api/v2");
    }
}
