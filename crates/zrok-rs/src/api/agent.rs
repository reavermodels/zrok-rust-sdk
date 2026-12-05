//! Agent API operations.

use serde::{Deserialize, Serialize};

use crate::client::ZrokClient;
use crate::error::Result;
use crate::model::{BackendMode, NameSelection, ShareMode};

/// Remote access request executed by the environment agent
/// (`POST /api/v2/agent/access`).
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteAccessRequest {
    /// Ziti identity of the environment whose agent creates the access.
    #[serde(rename = "envZId")]
    pub env_zid: String,
    /// Token of the share to access.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// Local address the share is bound to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bind_address: Option<String>,
    /// Whether to pick the bind address and port automatically.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_mode: Option<bool>,
    /// Address prefix used in auto mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_address: Option<String>,
    /// First port of the auto mode port range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_start_port: Option<i64>,
    /// Last port of the auto mode port range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_end_port: Option<i64>,
    /// Response headers injected by the agent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_headers: Option<Vec<String>>,
}

/// Response of a successful remote access creation.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RemoteAccessResponse {
    /// Token of the private frontend created for the access.
    pub frontend_token: String,
}

/// Enrollment request (`POST /api/v2/agent/enroll`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnrollRequest {
    /// Ziti identity of the environment to enroll.
    #[serde(rename = "envZId")]
    pub env_zid: String,
}

/// Response of a successful agent enrollment.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct EnrollResponse {
    /// Agent token of the environment.
    pub token: String,
}

/// Ping request (`POST /api/v2/agent/ping`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PingRequest {
    /// Ziti identity of the environment to ping.
    #[serde(rename = "envZId")]
    pub env_zid: String,
}

/// Response of a successful ping.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PingResponse {
    /// Version reported by the agent.
    pub version: String,
}

/// Remote share request executed by the environment agent
/// (`POST /api/v2/agent/share`).
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteShareRequest {
    /// Ziti identity of the environment whose agent creates the share.
    #[serde(rename = "envZId")]
    pub env_zid: String,
    /// Visibility of the share.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub share_mode: Option<ShareMode>,
    /// Token of the share, when re-attaching to an existing one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// Backend target of the share.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// Basic-auth credentials in `user:password` form.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub basic_auth: Option<Vec<String>>,
    /// Names to register for the share.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_selections: Option<Vec<NameSelection>>,
    /// Token of an existing private share to re-attach to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private_share_token: Option<String>,
    /// Backend handling the share.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backend_mode: Option<BackendMode>,
    /// Whether the agent skips TLS verification towards the backend.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insecure: Option<bool>,
    /// OAuth provider for the share, e.g. `google` or `github`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oauth_provider: Option<String>,
    /// Email domains allowed by the OAuth check.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oauth_email_domains: Option<Vec<String>>,
    /// Interval the OAuth check refreshes at, e.g. `1h`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oauth_refresh_interval: Option<String>,
    /// Whether the share is an open share.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open: Option<bool>,
    /// Accounts allowed to access the share.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_grants: Option<Vec<String>>,
}

/// Response of a successful remote share creation.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RemoteShareResponse {
    /// Token of the share.
    pub token: String,
    /// Endpoints the share is reachable at.
    pub frontend_endpoints: Vec<String>,
}

/// HTTP health check request for a remote share
/// (`POST /api/v2/agent/share/http-healthcheck`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShareHttpHealthcheckRequest {
    /// Ziti identity of the environment owning the share.
    #[serde(rename = "envZId")]
    pub env_zid: String,
    /// Token of the share to check.
    pub share_token: String,
    /// HTTP verb used by the check, e.g. `GET`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_verb: Option<String>,
    /// Endpoint path checked on the share.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<String>,
    /// Expected HTTP response status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_http_response: Option<f64>,
    /// Timeout of the check, in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<f64>,
}

/// Response of a share HTTP health check.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ShareHttpHealthcheckResponse {
    /// Whether the check considered the share healthy.
    pub healthy: bool,
    /// Error details when the check failed.
    pub error: String,
}

/// Remote status request (`POST /api/v2/agent/status`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteStatusRequest {
    /// Ziti identity of the environment to report the status of.
    #[serde(rename = "envZId")]
    pub env_zid: String,
}

/// Failure details of a remote share or access.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RemoteStatusFailure {
    /// Identifier of the failure.
    pub id: String,
    /// Number of consecutive failures.
    pub count: i64,
    /// Last error message.
    pub last_error: String,
    /// Next retry time, in RFC3339 format.
    pub next_retry: String,
}

/// A share reported by the agent status.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RemoteStatusShare {
    /// Token of the share.
    pub token: String,
    /// Share mode (`public` or `private`).
    pub share_mode: String,
    /// Backend mode of the share.
    pub backend_mode: String,
    /// Endpoints the share is reachable at.
    pub frontend_endpoints: Vec<String>,
    /// Backend endpoint of the share.
    pub backend_endpoint: String,
    /// Whether the share is open.
    pub open: bool,
    /// Status of the share.
    pub status: String,
    /// Failure details, when the share is failing.
    pub failure: Option<RemoteStatusFailure>,
}

/// An access reported by the agent status.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RemoteStatusAccess {
    /// Token of the private frontend.
    pub frontend_token: String,
    /// Token of the accessed share.
    pub token: String,
    /// Local address the share is bound to.
    pub bind_address: String,
    /// Response headers injected by the agent.
    pub response_headers: Vec<String>,
    /// Status of the access.
    pub status: String,
    /// Failure details, when the access is failing.
    pub failure: Option<RemoteStatusFailure>,
}

/// Response of the agent status (`POST /api/v2/agent/status`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RemoteStatusResponse {
    /// Shares managed by the agent.
    pub shares: Vec<RemoteStatusShare>,
    /// Accesses managed by the agent.
    pub accesses: Vec<RemoteStatusAccess>,
}

/// Remote unaccess request (`POST /api/v2/agent/unaccess`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteUnaccessRequest {
    /// Ziti identity of the environment owning the access.
    #[serde(rename = "envZId")]
    pub env_zid: String,
    /// Token of the private frontend to remove.
    pub frontend_token: String,
}

/// Unenrollment request (`POST /api/v2/agent/unenroll`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnenrollRequest {
    /// Ziti identity of the environment to unenroll.
    #[serde(rename = "envZId")]
    pub env_zid: String,
}

/// Remote unshare request (`POST /api/v2/agent/unshare`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteUnshareRequest {
    /// Ziti identity of the environment owning the share.
    #[serde(rename = "envZId")]
    pub env_zid: String,
    /// Token of the share to remove.
    pub token: String,
}

/// Remote agent operations: enrollment, ping, remote shares and accesses,
/// status and health checks executed by the agent of an environment.
///
/// The controller forwards these calls to the enrolled agent of the
/// environment; when the agent is unreachable the controller replies with
/// `502 Bad Gateway`, surfaced as [`Error::Api`](crate::Error::Api).
///
/// Access these through [`ZrokClient::agent`](crate::ZrokClient::agent).
#[derive(Clone, Debug)]
pub struct AgentApi {
    pub(crate) client: ZrokClient,
}

impl AgentApi {
    pub(crate) fn new(client: ZrokClient) -> Self {
        Self { client }
    }

    /// Creates a private access through the environment agent
    /// (`POST /api/v2/agent/access`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the agent is unreachable.
    pub async fn remote_access(&self, body: &RemoteAccessRequest) -> Result<RemoteAccessResponse> {
        self.client
            .send(reqwest::Method::POST, "agent/access", body)
            .await
    }

    /// Enrolls the environment agent (`POST /api/v2/agent/enroll`).
    ///
    /// # Errors
    ///
    /// Returns an error if the environment is already enrolled.
    pub async fn enroll(&self, env_zid: impl Into<String>) -> Result<EnrollResponse> {
        self.client
            .send(
                reqwest::Method::POST,
                "agent/enroll",
                &EnrollRequest {
                    env_zid: env_zid.into(),
                },
            )
            .await
    }

    /// Pings the environment agent (`POST /api/v2/agent/ping`).
    ///
    /// # Errors
    ///
    /// Returns an error if the agent is unreachable.
    pub async fn ping(&self, env_zid: impl Into<String>) -> Result<PingResponse> {
        self.client
            .send(
                reqwest::Method::POST,
                "agent/ping",
                &PingRequest {
                    env_zid: env_zid.into(),
                },
            )
            .await
    }

    /// Creates a share through the environment agent
    /// (`POST /api/v2/agent/share`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the agent is unreachable.
    pub async fn remote_share(&self, body: &RemoteShareRequest) -> Result<RemoteShareResponse> {
        self.client
            .send(reqwest::Method::POST, "agent/share", body)
            .await
    }

    /// Runs an HTTP health check against a remote share
    /// (`POST /api/v2/agent/share/http-healthcheck`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the agent is unreachable.
    pub async fn share_http_healthcheck(
        &self,
        body: &ShareHttpHealthcheckRequest,
    ) -> Result<ShareHttpHealthcheckResponse> {
        self.client
            .send(reqwest::Method::POST, "agent/share/http-healthcheck", body)
            .await
    }

    /// Returns the shares and accesses managed by the environment agent
    /// (`POST /api/v2/agent/status`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the agent is unreachable.
    pub async fn remote_status(&self, env_zid: impl Into<String>) -> Result<RemoteStatusResponse> {
        self.client
            .send(
                reqwest::Method::POST,
                "agent/status",
                &RemoteStatusRequest {
                    env_zid: env_zid.into(),
                },
            )
            .await
    }

    /// Removes a private access through the environment agent
    /// (`POST /api/v2/agent/unaccess`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the agent is unreachable.
    pub async fn remote_unaccess(&self, body: &RemoteUnaccessRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::POST, "agent/unaccess", body)
            .await
    }

    /// Unenrolls the environment agent (`POST /api/v2/agent/unenroll`).
    ///
    /// # Errors
    ///
    /// Returns an error if the environment is not enrolled.
    pub async fn unenroll(&self, env_zid: impl Into<String>) -> Result<()> {
        self.client
            .send_empty(
                reqwest::Method::POST,
                "agent/unenroll",
                &UnenrollRequest {
                    env_zid: env_zid.into(),
                },
            )
            .await
    }

    /// Removes a share through the environment agent
    /// (`POST /api/v2/agent/unshare`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the agent is unreachable.
    pub async fn remote_unshare(&self, body: &RemoteUnshareRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::POST, "agent/unshare", body)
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
    async fn enroll_sends_env_zid_and_decodes_the_token() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/agent/enroll")
                .json_body(serde_json::json!({ "envZId": "zid-1234" }));
            then.status(200)
                .json_body(serde_json::json!({ "token": "agent-token" }));
        });

        let response = test_client(&server)
            .agent()
            .enroll("zid-1234")
            .await
            .expect("enroll response");
        assert_eq!(response.token, "agent-token");
        mock.assert();
    }

    #[tokio::test]
    async fn ping_returns_the_agent_version() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/agent/ping")
                .json_body(serde_json::json!({ "envZId": "zid-1234" }));
            then.status(200)
                .json_body(serde_json::json!({ "version": "v2.0.11" }));
        });

        let response = test_client(&server)
            .agent()
            .ping("zid-1234")
            .await
            .expect("ping response");
        assert_eq!(response.version, "v2.0.11");
        mock.assert();
    }

    #[tokio::test]
    async fn remote_share_sends_request_and_decodes_response() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/agent/share")
                .json_body(serde_json::json!({
                    "envZId": "zid-1234",
                    "shareMode": "public",
                    "backendMode": "proxy",
                    "target": "http://localhost:8080"
                }));
            then.status(200).json_body(serde_json::json!({
                "token": "shr-1234",
                "frontendEndpoints": ["https://share.example.com"]
            }));
        });

        let response = test_client(&server)
            .agent()
            .remote_share(&RemoteShareRequest {
                env_zid: "zid-1234".to_string(),
                share_mode: Some(ShareMode::Public),
                backend_mode: Some(BackendMode::Proxy),
                target: Some("http://localhost:8080".to_string()),
                ..RemoteShareRequest::default()
            })
            .await
            .expect("remote share response");

        assert_eq!(response.token, "shr-1234");
        assert_eq!(response.frontend_endpoints, ["https://share.example.com"]);
        mock.assert();
    }

    #[tokio::test]
    async fn remote_status_decodes_shares_and_accesses() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/agent/status")
                .json_body(serde_json::json!({ "envZId": "zid-1234" }));
            then.status(200).json_body(serde_json::json!({
                "shares": [
                    {
                        "token": "shr-1234",
                        "shareMode": "public",
                        "backendMode": "proxy",
                        "frontendEndpoints": ["https://share.example.com"],
                        "backendEndpoint": "http://localhost:8080",
                        "open": true,
                        "status": "ACTIVE",
                        "failure": {
                            "id": "err-1",
                            "count": 3,
                            "lastError": "connection refused",
                            "nextRetry": "2026-12-05T00:00:00Z"
                        }
                    }
                ],
                "accesses": [
                    {
                        "frontendToken": "fe-1234",
                        "token": "shr-5678",
                        "bindAddress": "127.0.0.1:9191",
                        "responseHeaders": ["X-Test: 1"],
                        "status": "ACTIVE",
                        "failure": null
                    }
                ]
            }));
        });

        let status = test_client(&server)
            .agent()
            .remote_status("zid-1234")
            .await
            .expect("status");

        let share = &status.shares[0];
        assert_eq!(share.token, "shr-1234");
        assert_eq!(share.status, "ACTIVE");
        assert!(share.failure.is_some());
        assert_eq!(share.failure.as_ref().unwrap().count, 3);
        let access = &status.accesses[0];
        assert_eq!(access.frontend_token, "fe-1234");
        assert!(access.failure.is_none());
        mock.assert();
    }

    #[tokio::test]
    async fn share_http_healthcheck_reports_health() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/agent/share/http-healthcheck")
                .json_body(serde_json::json!({
                    "envZId": "zid-1234",
                    "shareToken": "shr-1234",
                    "httpVerb": "GET",
                    "endpoint": "/health",
                    "expectedHttpResponse": 200.0,
                    "timeoutMs": 5000.0
                }));
            then.status(200)
                .json_body(serde_json::json!({ "healthy": true, "error": "" }));
        });

        let response = test_client(&server)
            .agent()
            .share_http_healthcheck(&ShareHttpHealthcheckRequest {
                env_zid: "zid-1234".to_string(),
                share_token: "shr-1234".to_string(),
                http_verb: Some("GET".to_string()),
                endpoint: Some("/health".to_string()),
                expected_http_response: Some(200.0),
                timeout_ms: Some(5000.0),
            })
            .await
            .expect("healthcheck response");
        assert!(response.healthy);
        mock.assert();
    }

    #[tokio::test]
    async fn unreachable_agents_surface_bad_gateway() {
        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(POST).path("/api/v2/agent/ping");
            then.status(502).json_body(
                serde_json::json!({ "code": 502, "message": "bad gateway; agent not reachable" }),
            );
        });

        let error = test_client(&server)
            .agent()
            .ping("zid-1234")
            .await
            .expect_err("unreachable agent");
        assert!(matches!(error, Error::Api { .. }));
        assert_eq!(error.status(), Some(reqwest::StatusCode::BAD_GATEWAY));
    }
}
