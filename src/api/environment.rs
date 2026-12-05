//! Environment API operations.

use serde::{Deserialize, Serialize};

use crate::client::ZrokClient;
use crate::error::Result;

/// Request to enable a new environment for the account (`POST /api/v2/enable`).
///
/// Both fields are optional; fields left as `None` are omitted from the request.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnableRequest {
    /// Optional description for the environment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional host name reported for the environment, defaults to the system
    /// host name in the official tooling.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
}

/// Response of a successful enable call.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct EnableResponse {
    /// Ziti identity of the new environment; used as `envZId` by other calls.
    pub identity: String,
    /// Ziti identity configuration as a JSON document, stored by the official
    /// tooling under `~/.zrok2` to bring up the data plane.
    pub cfg: String,
}

/// Request to disable an environment (`POST /api/v2/disable`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DisableRequest {
    /// Ziti identity of the environment to disable.
    pub identity: String,
}

/// Environment lifecycle operations: `enable` and `disable`.
///
/// Access these through [`ZrokClient::environment`](crate::ZrokClient::environment).
#[derive(Clone, Debug)]
pub struct EnvironmentApi {
    pub(crate) client: ZrokClient,
}

impl EnvironmentApi {
    pub(crate) fn new(client: ZrokClient) -> Self {
        Self { client }
    }

    /// Enables a new environment for the account (`POST /api/v2/enable`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails, the token is invalid or the
    /// controller rejects the request.
    pub async fn enable(&self, body: &EnableRequest) -> Result<EnableResponse> {
        self.client
            .send(reqwest::Method::POST, "enable", body)
            .await
    }

    /// Disables an environment identified by its ziti identity
    /// (`POST /api/v2/disable`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the controller rejects it,
    /// for example when the environment is unknown.
    pub async fn disable(&self, identity: impl Into<String>) -> Result<()> {
        self.client
            .send_empty(
                reqwest::Method::POST,
                "disable",
                &DisableRequest {
                    identity: identity.into(),
                },
            )
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::Error;
    use httpmock::prelude::*;

    fn test_client(server: &MockServer) -> ZrokClient {
        ZrokClient::new(server.base_url())
            .expect("valid endpoint")
            .with_token("token-123")
    }

    #[tokio::test]
    async fn enable_sends_body_and_decodes_response() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/enable")
                .header("x-token", "token-123")
                .json_body(serde_json::json!({ "description": "web-1", "host": "worker-a" }));
            then.status(201)
                .header("content-type", crate::client::ZROK_MEDIA_TYPE)
                .json_body(serde_json::json!({
                    "identity": "zid-1234",
                    "cfg": "{\"ztAPI\": \"https://ziti.example.com\"}"
                }));
        });

        let response = test_client(&server)
            .environment()
            .enable(&EnableRequest {
                description: Some("web-1".to_string()),
                host: Some("worker-a".to_string()),
            })
            .await
            .expect("enable response");

        assert_eq!(response.identity, "zid-1234");
        assert!(response.cfg.starts_with('{'));
        mock.assert();
    }

    #[test]
    fn enable_request_omits_unset_fields() {
        let body = serde_json::to_value(EnableRequest::default()).expect("serializable");
        assert_eq!(body, serde_json::json!({}));
    }

    #[tokio::test]
    async fn disable_sends_identity() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/disable")
                .json_body(serde_json::json!({ "identity": "zid-1234" }));
            then.status(200).body("");
        });

        test_client(&server)
            .environment()
            .disable("zid-1234")
            .await
            .expect("disable succeeds");
        mock.assert();
    }

    #[tokio::test]
    async fn enable_maps_controller_errors() {
        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(POST).path("/api/v2/enable");
            then.status(401)
                .json_body(serde_json::json!({ "code": 401, "message": "unauthenticated for invalid credentials" }));
        });

        let error = test_client(&server)
            .environment()
            .enable(&EnableRequest::default())
            .await
            .expect_err("unauthorized");
        assert!(matches!(error, Error::Api { .. }));
        assert_eq!(error.status(), Some(reqwest::StatusCode::UNAUTHORIZED));
    }
}
