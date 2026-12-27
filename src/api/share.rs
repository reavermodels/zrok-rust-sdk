//! Share API operations.

use serde::{Deserialize, Serialize};

use crate::client::ZrokClient;
use crate::error::Result;
use crate::model::{
    AUTH_SCHEME_BASIC, AUTH_SCHEME_NONE, AUTH_SCHEME_OAUTH, AuthUser, BackendMode, Name,
    NameSelection, PermissionMode, ShareMode,
};

/// Request to create a private access to a share (`POST /api/v2/access`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccessRequest {
    /// Ziti identity of the environment that accesses the share.
    #[serde(rename = "envZId")]
    pub env_zid: String,
    /// Token of the share to access.
    pub share_token: String,
    /// Local address the share is bound to, e.g. `127.0.0.1:9191`.
    pub bind_address: String,
    /// Optional description for the access.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Response of a successful access creation.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AccessResponse {
    /// Token of the private frontend created for the access.
    pub frontend_token: String,
    /// Backend mode of the accessed share.
    pub backend_mode: String,
}

/// Request to update an existing access (`PATCH /api/v2/access`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAccessRequest {
    /// Token of the private frontend to update.
    pub frontend_token: String,
    /// New bind address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bind_address: Option<String>,
    /// New description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Request to create a share (`POST /api/v2/share`).
///
/// Fields beyond the ones taken by [`ShareRequest::new`] are optional and
/// left out of the request body unless set, with two exceptions that the
/// controller requires and that [`ShareRequest::new`] therefore always sets:
/// `authScheme` (the official SDKs always send it; the controller rejects an
/// unknown or missing scheme with `error parsing auth scheme`) and
/// `permissionMode` (the official `zrok2` CLI defaults to `closed`, matching
/// the controller's own default).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShareRequest {
    /// Ziti identity of the environment hosting the share.
    #[serde(rename = "envZId")]
    pub env_zid: String,
    /// Visibility of the share.
    pub share_mode: ShareMode,
    /// Names to register for the share.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_selections: Option<Vec<NameSelection>>,
    /// Token of an existing private share to re-attach to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private_share_token: Option<String>,
    /// Backend handling the share.
    pub backend_mode: BackendMode,
    /// Backend target: a URL for `proxy`, a path for `web`/`drive`, etc.
    pub target: String,
    /// Authentication scheme: `none`, `basic` or `oauth`. Always sent; use
    /// [`ShareRequest::with_basic_auth`] or [`ShareRequest::with_oauth`] to
    /// switch it away from `none` together with its credentials.
    pub auth_scheme: Option<String>,
    /// Basic-auth users for the share.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub basic_auth_users: Option<Vec<AuthUser>>,
    /// OAuth provider for the share, e.g. `google` or `github`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oauth_provider: Option<String>,
    /// Email domains allowed by the OAuth check.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oauth_email_domains: Option<Vec<String>>,
    /// Interval the OAuth check refreshes at, e.g. `1h`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oauth_refresh_interval: Option<String>,
    /// Access policy of the share. Always sent; the official `zrok2` CLI
    /// defaults to `closed` and opts in with `--open`.
    pub permission_mode: Option<PermissionMode>,
    /// Accounts allowed to access the share when the permission mode is closed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_grants: Option<Vec<String>>,
}

impl ShareRequest {
    /// Creates a share request with the mandatory fields, mirroring the
    /// official zrok tooling: `authScheme` defaults to `none` and
    /// `permissionMode` to `closed` (both are always sent; the controller
    /// rejects a missing auth scheme and the official CLI keeps closed
    /// shares unless `--open` is passed).
    #[must_use]
    pub fn new(
        env_zid: impl Into<String>,
        share_mode: ShareMode,
        backend_mode: BackendMode,
        target: impl Into<String>,
    ) -> Self {
        Self {
            env_zid: env_zid.into(),
            share_mode,
            name_selections: None,
            private_share_token: None,
            backend_mode,
            target: target.into(),
            auth_scheme: Some(AUTH_SCHEME_NONE.to_string()),
            basic_auth_users: None,
            oauth_provider: None,
            oauth_email_domains: None,
            oauth_refresh_interval: None,
            permission_mode: Some(PermissionMode::Closed),
            access_grants: None,
        }
    }

    /// Protects the share with HTTP basic auth, mirroring the official SDKs:
    /// sets `authScheme` to `basic` and the given users. Each entry is a
    /// `username:password` pair, as in `zrok2 share public --basic-auth`.
    pub fn with_basic_auth(mut self, users: impl IntoIterator<Item = AuthUser>) -> Self {
        self.auth_scheme = Some(AUTH_SCHEME_BASIC.to_string());
        self.basic_auth_users = Some(users.into_iter().collect());
        self
    }

    /// Protects the share with OAuth, mirroring the official SDKs: sets
    /// `authScheme` to `oauth` and the given provider (e.g. `github` or
    /// `google`), optional email domain patterns and refresh interval.
    pub fn with_oauth(
        mut self,
        provider: impl Into<String>,
        email_domains: Option<Vec<String>>,
        refresh_interval: Option<String>,
    ) -> Self {
        self.auth_scheme = Some(AUTH_SCHEME_OAUTH.to_string());
        self.oauth_provider = Some(provider.into());
        self.oauth_email_domains = email_domains;
        self.oauth_refresh_interval = refresh_interval;
        self
    }

    /// Opens the share to any account, mirroring `zrok2 share --open`: sets
    /// `permissionMode` to `open`. Shares are `closed` by default.
    pub fn with_open_permission(mut self) -> Self {
        self.permission_mode = Some(PermissionMode::Open);
        self
    }

    /// Restricts the share to the given accounts, mirroring
    /// `zrok2 share --closed --access-grant`: sets `permissionMode` to
    /// `closed` and the accounts in the access grants.
    pub fn with_access_grants(
        mut self,
        grants: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.permission_mode = Some(PermissionMode::Closed);
        self.access_grants = Some(grants.into_iter().map(Into::into).collect());
        self
    }
}

/// Response of a successful share creation.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ShareResponse {
    /// Public frontend endpoints the share is reachable at.
    pub frontend_proxy_endpoints: Vec<String>,
    /// Token of the created share.
    pub share_token: String,
}

/// Request to update the access grants of a share (`PATCH /api/v2/share`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateShareRequest {
    /// Token of the share to update.
    pub share_token: String,
    /// Accounts to add to the access grants.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub add_access_grants: Option<Vec<String>>,
    /// Accounts to remove from the access grants.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remove_access_grants: Option<Vec<String>>,
}

/// Request to register a share name (`POST /api/v2/share/name`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateShareNameRequest {
    /// Token of the namespace to register the name in.
    pub namespace_token: String,
    /// The share name.
    pub name: String,
}

/// Request to update a share name (`PATCH /api/v2/share/name`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateShareNameRequest {
    /// Token of the namespace the name belongs to.
    pub namespace_token: String,
    /// The share name.
    pub name: String,
    /// `true` reserves the name, `false` releases it.
    pub reserved: bool,
}

/// Request to delete a share name (`DELETE /api/v2/share/name`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteShareNameRequest {
    /// Token of the namespace the name belongs to.
    pub namespace_token: String,
    /// The share name.
    pub name: String,
}

/// A namespace a share name can be registered in
/// (item of `GET /api/v2/share/namespaces`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ShareNamespace {
    /// Token of the namespace.
    pub namespace_token: String,
    /// Name of the namespace.
    pub name: String,
    /// Description of the namespace.
    pub description: String,
}

/// Request to remove a private access (`DELETE /api/v2/unaccess`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnaccessRequest {
    /// Token of the private frontend to remove.
    pub frontend_token: String,
    /// Ziti identity of the environment that owns the access.
    #[serde(rename = "envZId")]
    pub env_zid: String,
    /// Token of the accessed share.
    pub share_token: String,
}

/// Request to remove a share (`DELETE /api/v2/unshare`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnshareRequest {
    /// Ziti identity of the environment that owns the share.
    #[serde(rename = "envZId")]
    pub env_zid: String,
    /// Token of the share to remove.
    pub share_token: String,
}

/// Share operations: creating, updating and removing shares and private
/// accesses, plus named-share management.
///
/// Access these through [`ZrokClient::share`](crate::ZrokClient::share).
#[derive(Clone, Debug)]
pub struct ShareApi {
    pub(crate) client: ZrokClient,
}

impl ShareApi {
    pub(crate) fn new(client: ZrokClient) -> Self {
        Self { client }
    }

    /// Creates a private access to a share (`POST /api/v2/access`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the share is unknown.
    pub async fn access(&self, body: &AccessRequest) -> Result<AccessResponse> {
        self.client
            .send(reqwest::Method::POST, "access", body)
            .await
    }

    /// Updates the bind address or description of a private access
    /// (`PATCH /api/v2/access`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the access is unknown.
    pub async fn update_access(&self, body: &UpdateAccessRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::PATCH, "access", body)
            .await
    }

    /// Creates a share (`POST /api/v2/share`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails, the environment is unknown or
    /// the controller rejects the share configuration.
    pub async fn share(&self, body: &ShareRequest) -> Result<ShareResponse> {
        self.client.send(reqwest::Method::POST, "share", body).await
    }

    /// Updates the access grants of a share (`PATCH /api/v2/share`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the share is unknown.
    pub async fn update_share(&self, body: &UpdateShareRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::PATCH, "share", body)
            .await
    }

    /// Registers a share name in a namespace (`POST /api/v2/share/name`).
    ///
    /// # Errors
    ///
    /// Returns an error if the namespace is unknown or the name is taken.
    pub async fn create_share_name(&self, body: &CreateShareNameRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::POST, "share/name", body)
            .await
    }

    /// Reserves or releases a share name (`PATCH /api/v2/share/name`).
    ///
    /// # Errors
    ///
    /// Returns an error if the name is unknown.
    pub async fn update_share_name(&self, body: &UpdateShareNameRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::PATCH, "share/name", body)
            .await
    }

    /// Deletes a share name (`DELETE /api/v2/share/name`).
    ///
    /// # Errors
    ///
    /// Returns an error if the name is unknown or still attached to a share.
    pub async fn delete_share_name(&self, body: &DeleteShareNameRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::DELETE, "share/name", body)
            .await
    }

    /// Lists all share names (`GET /api/v2/share/names`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn list_all_names(&self) -> Result<Vec<Name>> {
        self.client.get("share/names").await
    }

    /// Lists the share names of a namespace
    /// (`GET /api/v2/share/names/{namespaceToken}`).
    ///
    /// # Errors
    ///
    /// Returns an error if the namespace is unknown.
    pub async fn list_names_for_namespace(&self, namespace_token: &str) -> Result<Vec<Name>> {
        self.client
            .get(&format!("share/names/{namespace_token}"))
            .await
    }

    /// Lists the namespaces share names can be registered in
    /// (`GET /api/v2/share/namespaces`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn list_share_namespaces(&self) -> Result<Vec<ShareNamespace>> {
        self.client.get("share/namespaces").await
    }

    /// Removes a private access (`DELETE /api/v2/unaccess`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the access is unknown.
    pub async fn unaccess(&self, body: &UnaccessRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::DELETE, "unaccess", body)
            .await
    }

    /// Removes a share (`DELETE /api/v2/unshare`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the share is unknown.
    pub async fn unshare(&self, body: &UnshareRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::DELETE, "unshare", body)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use httpmock::prelude::*;

    fn test_client(server: &MockServer) -> ZrokClient {
        ZrokClient::new(server.base_url())
            .expect("valid endpoint")
            .with_token("token-123")
    }

    #[tokio::test]
    async fn share_sends_request_and_decodes_response() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/share")
                .json_body(serde_json::json!({
                    "envZId": "zid-1234",
                    "shareMode": "public",
                    "backendMode": "proxy",
                    "target": "http://localhost:8080",
                    "authScheme": "none",
                    "permissionMode": "closed"
                }));
            then.status(201)
                .header("content-type", crate::client::ZROK_MEDIA_TYPE)
                .json_body(serde_json::json!({
                    "frontendProxyEndpoints": ["https://share.example.com"],
                    "shareToken": "shr-1234"
                }));
        });

        let response = test_client(&server)
            .share()
            .share(&ShareRequest::new(
                "zid-1234",
                ShareMode::Public,
                BackendMode::Proxy,
                "http://localhost:8080",
            ))
            .await
            .expect("share response");

        assert_eq!(response.share_token, "shr-1234");
        assert_eq!(
            response.frontend_proxy_endpoints,
            ["https://share.example.com"]
        );
        mock.assert();
    }

    #[tokio::test]
    async fn share_sends_optional_fields_when_set() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/share")
                .json_body(serde_json::json!({
                    "envZId": "zid-1234",
                    "shareMode": "private",
                    "backendMode": "proxy",
                    "target": "http://localhost:8080",
                    "authScheme": "basic",
                    "basicAuthUsers": [ { "username": "user", "password": "pass" } ],
                    "permissionMode": "closed",
                    "accessGrants": ["dev@example.com"]
                }));
            then.status(201).json_body(serde_json::json!({
                "frontendProxyEndpoints": [],
                "shareToken": "shr-5678"
            }));
        });

        let request = ShareRequest::new(
            "zid-1234",
            ShareMode::Private,
            BackendMode::Proxy,
            "http://localhost:8080",
        )
        .with_basic_auth(vec![AuthUser {
            username: "user".to_string(),
            password: "pass".to_string(),
        }])
        .with_access_grants(vec!["dev@example.com"]);
        test_client(&server)
            .share()
            .share(&request)
            .await
            .expect("share response");
        mock.assert();
    }

    #[tokio::test]
    async fn share_with_oauth_sets_scheme_and_provider() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/share")
                .json_body(serde_json::json!({
                    "envZId": "zid-1234",
                    "shareMode": "public",
                    "backendMode": "proxy",
                    "target": "http://localhost:8080",
                    "authScheme": "oauth",
                    "oauthProvider": "github",
                    "oauthEmailDomains": ["example.com"],
                    "oauthRefreshInterval": "24h",
                    "permissionMode": "open"
                }));
            then.status(201).json_body(serde_json::json!({
                "frontendProxyEndpoints": ["https://share.example.com"],
                "shareToken": "shr-oauth"
            }));
        });

        let request = ShareRequest::new(
            "zid-1234",
            ShareMode::Public,
            BackendMode::Proxy,
            "http://localhost:8080",
        )
        .with_oauth(
            "github",
            Some(vec!["example.com".to_string()]),
            Some("24h".to_string()),
        )
        .with_open_permission();
        test_client(&server)
            .share()
            .share(&request)
            .await
            .expect("share response");
        mock.assert();
    }

    #[tokio::test]
    async fn access_creates_a_private_frontend() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/access")
                .json_body(serde_json::json!({
                    "envZId": "zid-1234",
                    "shareToken": "shr-1234",
                    "bindAddress": "127.0.0.1:9191"
                }));
            then.status(201).json_body(serde_json::json!({
                "frontendToken": "fe-1234",
                "backendMode": "proxy"
            }));
        });

        let response = test_client(&server)
            .share()
            .access(&AccessRequest {
                env_zid: "zid-1234".to_string(),
                share_token: "shr-1234".to_string(),
                bind_address: "127.0.0.1:9191".to_string(),
                description: None,
            })
            .await
            .expect("access response");

        assert_eq!(response.frontend_token, "fe-1234");
        assert_eq!(response.backend_mode, "proxy");
        mock.assert();
    }

    #[tokio::test]
    async fn unshare_sends_delete_with_body() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(DELETE)
                .path("/api/v2/unshare")
                .json_body(serde_json::json!({ "envZId": "zid-1234", "shareToken": "shr-1234" }));
            then.status(200).body("");
        });

        test_client(&server)
            .share()
            .unshare(&UnshareRequest {
                env_zid: "zid-1234".to_string(),
                share_token: "shr-1234".to_string(),
            })
            .await
            .expect("unshare succeeds");
        mock.assert();
    }

    #[tokio::test]
    async fn update_share_updates_access_grants() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(PATCH)
                .path("/api/v2/share")
                .json_body(serde_json::json!({
                    "shareToken": "shr-1234",
                    "addAccessGrants": ["dev@example.com"],
                    "removeAccessGrants": ["other@example.com"]
                }));
            then.status(200).body("");
        });

        test_client(&server)
            .share()
            .update_share(&UpdateShareRequest {
                share_token: "shr-1234".to_string(),
                add_access_grants: Some(vec!["dev@example.com".to_string()]),
                remove_access_grants: Some(vec!["other@example.com".to_string()]),
            })
            .await
            .expect("update succeeds");
        mock.assert();
    }

    #[tokio::test]
    async fn list_all_names_decodes_the_collection() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET).path("/api/v2/share/names");
            then.status(200).json_body(serde_json::json!([
                {
                    "namespaceToken": "ns-1",
                    "namespaceName": "team",
                    "name": "demo",
                    "shareToken": "shr-1234",
                    "reserved": true,
                    "createdAt": 1_764_900_000
                }
            ]));
        });

        let names = test_client(&server)
            .share()
            .list_all_names()
            .await
            .expect("names");
        assert_eq!(names.len(), 1);
        assert_eq!(names[0].name, "demo");
        assert_eq!(names[0].namespace_name, "team");
        assert!(names[0].reserved);
        mock.assert();
    }

    #[tokio::test]
    async fn list_names_for_namespace_uses_the_path_parameter() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET).path("/api/v2/share/names/ns-1");
            then.status(200).json_body(serde_json::json!([]));
        });

        let names = test_client(&server)
            .share()
            .list_names_for_namespace("ns-1")
            .await
            .expect("names");
        assert!(names.is_empty());
        mock.assert();
    }

    #[tokio::test]
    async fn create_share_name_sends_namespace_and_name() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/share/name")
                .json_body(serde_json::json!({ "namespaceToken": "ns-1", "name": "demo" }));
            then.status(201).body("");
        });

        test_client(&server)
            .share()
            .create_share_name(&CreateShareNameRequest {
                namespace_token: "ns-1".to_string(),
                name: "demo".to_string(),
            })
            .await
            .expect("name created");
        mock.assert();
    }
}
