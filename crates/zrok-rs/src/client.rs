//! Async client for the zrok controller REST API (`api/v2`).

use serde::Serialize;
use serde::de::DeserializeOwned;
use url::Url;

use crate::api::{AccountApi, AdminApi, AgentApi, EnvironmentApi, MetadataApi, ShareApi};
use crate::error::{Error, Result};

/// MIME type consumed and produced by the zrok controller API.
pub const ZROK_MEDIA_TYPE: &str = "application/zrok.v1+json";

/// Name of the HTTP header carrying the account API token.
pub const TOKEN_HEADER: &str = "x-token";

/// Base path of the zrok v2 REST API.
pub const API_PATH: &str = "/api/v2";

/// Default controller endpoint (the zrok.io service).
pub const DEFAULT_ENDPOINT: &str = "https://api-v2.zrok.io";

/// Environment variable that overrides the controller endpoint.
pub const ENDPOINT_ENV: &str = "ZROK2_API_ENDPOINT";

/// Deprecated alias of [`ENDPOINT_ENV`], still honored for compatibility with
/// the official zrok tooling.
pub const ENDPOINT_ENV_LEGACY: &str = "ZROK_API_ENDPOINT";

/// Environment variable holding the account API token used by [`ZrokClient::from_env`].
pub const TOKEN_ENV: &str = "ZROK2_API_TOKEN";

/// Value of the `Accept` header sent with every request.
const ACCEPT: &str = "application/json, application/zrok.v1+json";

/// Async client for the zrok controller REST API (`api/v2`).
///
/// The client is cheap to clone; clones share the underlying HTTP connection
/// pool. API operations are grouped into sub-clients, one per API group of the
/// controller, mirroring the official zrok SDKs:
///
/// * [`ZrokClient::account`] — invitations, login, registration, password management
/// * [`ZrokClient::admin`] — controller administration
/// * [`ZrokClient::agent`] — remote agent operations
/// * [`ZrokClient::environment`] — enable / disable environments
/// * [`ZrokClient::metadata`] — configuration, overview, details, metrics
/// * [`ZrokClient::share`] — shares, accesses and share names
///
/// # Example
///
/// ```no_run
/// # async fn demo() -> Result<(), zrok_rs::Error> {
/// let zrok = zrok_rs::ZrokClient::new("https://api-v2.zrok.io")?
///     .with_token(std::env::var("ZROK2_API_TOKEN").expect("ZROK2_API_TOKEN set"));
/// let configuration = zrok.metadata().configuration().await?;
/// println!("controller version: {}", configuration.version);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug)]
pub struct ZrokClient {
    http: reqwest::Client,
    endpoint: Url,
    token: Option<String>,
}

impl ZrokClient {
    /// Creates a client for a controller endpoint such as `https://api-v2.zrok.io`
    /// or `http://localhost:18080`.
    ///
    /// The [`API_PATH`] suffix (`/api/v2`) is appended to the endpoint unless it
    /// is already present, so both a bare host and a fully qualified API URL are
    /// accepted. A custom path is treated as a mount prefix
    /// (`https://example.com/zrok` becomes `https://example.com/zrok/api/v2`).
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidEndpoint`] if the endpoint is not a valid URL,
    /// and [`Error::Http`] if the underlying HTTP client cannot be built.
    pub fn new(endpoint: impl Into<String>) -> Result<Self> {
        install_crypto_provider();
        Ok(Self {
            http: reqwest::Client::builder().build()?,
            endpoint: normalize_endpoint(&endpoint.into())?,
            token: None,
        })
    }

    /// Creates a client from the environment, mirroring the official zrok
    /// tooling: the controller endpoint is read from [`ENDPOINT_ENV`]
    /// (`ZROK2_API_ENDPOINT`, falling back to the deprecated `ZROK_API_ENDPOINT`),
    /// defaulting to [`DEFAULT_ENDPOINT`]; the account token is read from
    /// [`TOKEN_ENV`] (`ZROK2_API_TOKEN`) when set.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`ZrokClient::new`].
    pub fn from_env() -> Result<Self> {
        let endpoint = std::env::var(ENDPOINT_ENV)
            .or_else(|_| std::env::var(ENDPOINT_ENV_LEGACY))
            .unwrap_or_else(|_| DEFAULT_ENDPOINT.to_string());
        let mut client = Self::new(endpoint)?;
        if let Ok(token) = std::env::var(TOKEN_ENV) {
            let token = token.trim();
            if !token.is_empty() {
                client = client.with_token(token);
            }
        }
        Ok(client)
    }

    /// Sets the account API token used to authenticate requests.
    #[must_use]
    pub fn with_token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
    }

    /// Returns the account API token, when one is configured.
    #[must_use]
    pub fn token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    /// Returns the fully qualified API base URL every request is sent to.
    #[must_use]
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    /// Account API operations (`/changePassword`, `/invite`, `/login`, ...).
    #[must_use]
    pub fn account(&self) -> AccountApi {
        AccountApi::new(self.clone())
    }

    /// Admin API operations (`/account`, `/frontend`, `/namespace`, ...).
    #[must_use]
    pub fn admin(&self) -> AdminApi {
        AdminApi::new(self.clone())
    }

    /// Agent API operations (`/agent/share`, `/agent/access`, ...).
    #[must_use]
    pub fn agent(&self) -> AgentApi {
        AgentApi::new(self.clone())
    }

    /// Environment API operations (`/enable`, `/disable`).
    #[must_use]
    pub fn environment(&self) -> EnvironmentApi {
        EnvironmentApi::new(self.clone())
    }

    /// Metadata API operations (`/configuration`, `/overview`, `/detail/*`, ...).
    #[must_use]
    pub fn metadata(&self) -> MetadataApi {
        MetadataApi::new(self.clone())
    }

    /// Share API operations (`/share`, `/access`, `/unshare`, ...).
    #[must_use]
    pub fn share(&self) -> ShareApi {
        ShareApi::new(self.clone())
    }

    /// Builds a request for an API path, attaching the auth and accept headers.
    fn prepare(&self, method: reqwest::Method, path: &str) -> Result<reqwest::RequestBuilder> {
        let url = self
            .endpoint
            .join(path)
            .map_err(|e| Error::InvalidEndpoint(format!("cannot join '{path}': {e}")))?;
        let mut request = self
            .http
            .request(method, url)
            .header(reqwest::header::ACCEPT, ACCEPT);
        if let Some(token) = &self.token {
            request = request.header(TOKEN_HEADER, token);
        }
        Ok(request)
    }

    /// Sends a `GET` request without query parameters and decodes the typed response.
    pub(crate) async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let response =
            check_status(self.prepare(reqwest::Method::GET, path)?.send().await?).await?;
        decode(response).await
    }

    /// Sends a `GET` request with URL-encoded query parameters and decodes the
    /// typed response.
    pub(crate) async fn get_query<T: DeserializeOwned, Q: Serialize + ?Sized>(
        &self,
        path: &str,
        query: &Q,
    ) -> Result<T> {
        let response = check_status(
            self.prepare(reqwest::Method::GET, path)?
                .query(query)
                .send()
                .await?,
        )
        .await?;
        decode(response).await
    }

    /// Sends a request with a JSON body using the zrok media type and decodes
    /// the typed response.
    pub(crate) async fn send<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        method: reqwest::Method,
        path: &str,
        body: &B,
    ) -> Result<T> {
        let response = check_status(
            with_json_body(self.prepare(method, path)?, body)?
                .send()
                .await?,
        )
        .await?;
        decode(response).await
    }

    /// Sends a request with a JSON body and discards the response body.
    pub(crate) async fn send_empty<B: Serialize + ?Sized>(
        &self,
        method: reqwest::Method,
        path: &str,
        body: &B,
    ) -> Result<()> {
        check_status(
            with_json_body(self.prepare(method, path)?, body)?
                .send()
                .await?,
        )
        .await?;
        Ok(())
    }
}

/// Attaches a request body serialized with the zrok media type.
fn with_json_body<B: Serialize + ?Sized>(
    request: reqwest::RequestBuilder,
    body: &B,
) -> Result<reqwest::RequestBuilder> {
    let bytes = serde_json::to_vec(body)?;
    Ok(request
        .header(reqwest::header::CONTENT_TYPE, ZROK_MEDIA_TYPE)
        .body(bytes))
}

/// Fails the request with a typed error when the controller returned a
/// non-success status, otherwise hands back the response.
async fn check_status(response: reqwest::Response) -> Result<reqwest::Response> {
    if response.status().is_success() {
        return Ok(response);
    }
    let status = response.status();
    let body = response.text().await.unwrap_or_default();
    Err(api_error(status, &body))
}

/// Decodes a success response body into the expected type.
async fn decode<T: DeserializeOwned>(response: reqwest::Response) -> Result<T> {
    let bytes = response.bytes().await?;
    if bytes.is_empty() {
        return Err(Error::EmptyResponse);
    }
    Ok(serde_json::from_slice(&bytes)?)
}

/// Builds an [`Error::Api`] from an error response body.
///
/// The controller usually reports errors as `{"code":401,"message":"..."}`,
/// but a few paths return plain strings or `{"error":"..."}` objects, so every
/// shape is understood.
fn api_error(status: reqwest::StatusCode, body: &str) -> Error {
    #[derive(serde::Deserialize)]
    struct ApiErrorBody {
        code: Option<i64>,
        message: Option<String>,
        error: Option<String>,
    }

    let trimmed = body.trim();
    if !trimmed.is_empty() {
        if let Ok(parsed) = serde_json::from_str::<ApiErrorBody>(trimmed) {
            if let Some(message) = parsed.message.or(parsed.error) {
                return Error::Api {
                    status,
                    code: parsed.code,
                    message,
                };
            }
        }
        if let Ok(message) = serde_json::from_str::<String>(trimmed) {
            return Error::Api {
                status,
                code: None,
                message,
            };
        }
    }
    let message = if trimmed.is_empty() {
        "no error details returned by the controller".to_string()
    } else {
        trimmed.to_string()
    };
    Error::Api {
        status,
        code: None,
        message,
    }
}

/// Normalizes a controller endpoint into an API base URL.
fn normalize_endpoint(endpoint: &str) -> Result<Url> {
    let invalid = |detail: String| Error::InvalidEndpoint(format!("'{endpoint}': {detail}"));

    let trimmed = endpoint.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err(invalid("empty endpoint".to_string()));
    }
    let mut url = Url::parse(trimmed).map_err(|e| invalid(e.to_string()))?;
    if url.scheme() != "http" && url.scheme() != "https" {
        return Err(invalid("scheme must be http or https".to_string()));
    }
    if url.host_str().is_none() {
        return Err(invalid("no host".to_string()));
    }
    url.set_query(None);
    url.set_fragment(None);

    let path = url.path().trim_end_matches('/');
    let base = if path.is_empty() || path.eq_ignore_ascii_case(API_PATH) {
        format!("{API_PATH}/")
    } else if path.to_ascii_lowercase().ends_with(API_PATH) {
        format!("{path}/")
    } else {
        format!("{path}{API_PATH}/")
    };
    url.set_path(&base);
    Ok(url)
}

/// Installs the `ring` crypto provider as the process-wide rustls default.
///
/// `zrok-rs` builds `reqwest` without a TLS provider so applications remain
/// free to select their own; installing `ring` here makes HTTPS work out of
/// the box for applications that have not chosen one. The result is ignored
/// on purpose: an error just means a provider is already installed.
fn install_crypto_provider() {
    // `ring` is deprecated in rustls 0.23 only because it lacks post-quantum
    // key exchange; classic X25519 is secure and keeps the dependency tree
    // cmake-free (required by the aws-lc-rs alternative).
    #[allow(deprecated)]
    let provider = rustls::crypto::ring::default_provider();
    let _ = provider.install_default();
}

#[cfg(test)]
mod tests {
    use super::*;
    use httpmock::prelude::*;
    use serde::Deserialize;

    #[derive(Debug, Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct ProbeResponse {
        account_token: String,
    }

    fn test_client(server: &MockServer) -> ZrokClient {
        ZrokClient::new(server.base_url())
            .expect("mock server URL is valid")
            .with_token("token-123")
    }

    #[test]
    fn normalizes_endpoints() {
        let cases = [
            ("https://api-v2.zrok.io", "https://api-v2.zrok.io/api/v2/"),
            ("https://api-v2.zrok.io/", "https://api-v2.zrok.io/api/v2/"),
            (
                "https://api-v2.zrok.io/api/v2",
                "https://api-v2.zrok.io/api/v2/",
            ),
            ("http://localhost:18080", "http://localhost:18080/api/v2/"),
            (
                "https://example.com/prefix",
                "https://example.com/prefix/api/v2/",
            ),
        ];
        for (endpoint, expected) in cases {
            let client = ZrokClient::new(endpoint).expect("valid endpoint");
            assert_eq!(client.endpoint().as_str(), expected, "endpoint: {endpoint}");
        }

        assert!(matches!(
            ZrokClient::new("not a url"),
            Err(Error::InvalidEndpoint(_))
        ));
    }

    #[test]
    fn from_env_reads_endpoint_and_token() {
        // SAFETY: no other test reads or writes these variables.
        unsafe {
            std::env::set_var(ENDPOINT_ENV, "http://localhost:18080");
            std::env::set_var(TOKEN_ENV, "env-token");
        }
        let client = ZrokClient::from_env().expect("client from env");
        assert_eq!(client.endpoint().as_str(), "http://localhost:18080/api/v2/");
        assert_eq!(client.token(), Some("env-token"));
        unsafe {
            std::env::remove_var(ENDPOINT_ENV);
            std::env::remove_var(TOKEN_ENV);
        }

        unsafe {
            std::env::remove_var(ENDPOINT_ENV);
            std::env::set_var(ENDPOINT_ENV_LEGACY, "http://legacy:1234");
        }
        let client = ZrokClient::from_env().expect("client from legacy env");
        assert_eq!(client.endpoint().as_str(), "http://legacy:1234/api/v2/");
        unsafe {
            std::env::remove_var(ENDPOINT_ENV_LEGACY);
        }

        let client = ZrokClient::from_env().expect("client with defaults");
        assert_eq!(client.endpoint().as_str(), "https://api-v2.zrok.io/api/v2/");
        assert_eq!(client.token(), None);
    }

    #[tokio::test]
    async fn sends_auth_and_accept_headers() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET)
                .path("/api/v2/configuration")
                .header("x-token", "token-123")
                .header("accept", "application/json, application/zrok.v1+json");
            then.status(200)
                .header("content-type", ZROK_MEDIA_TYPE)
                .json_body(serde_json::json!({ "version": "v2.0.11" }));
        });

        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Probe {
            version: String,
        }

        let client = test_client(&server);
        let probe: Probe = client.get("configuration").await.expect("typed response");
        assert_eq!(probe.version, "v2.0.11");
        mock.assert();
    }

    #[tokio::test]
    async fn sends_bodies_with_zrok_media_type() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/login")
                .header("content-type", ZROK_MEDIA_TYPE)
                .json_body(serde_json::json!({ "email": "a@b.c", "password": "secret" }));
            then.status(200).json_body(serde_json::json!("jwt-token"));
        });

        let client = test_client(&server);
        #[derive(serde::Serialize)]
        #[serde(rename_all = "camelCase")]
        struct LoginBody<'a> {
            email: &'a str,
            password: &'a str,
        }
        let token: String = client
            .send(
                reqwest::Method::POST,
                "login",
                &LoginBody {
                    email: "a@b.c",
                    password: "secret",
                },
            )
            .await
            .expect("typed response");
        assert_eq!(token, "jwt-token");
        mock.assert();
    }

    #[tokio::test]
    async fn serializes_query_parameters() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET)
                .path("/api/v2/shares")
                .query_param("envZId", "zid-1")
                .query_param("shareMode", "public");
            then.status(200)
                .json_body(serde_json::json!({ "shares": [] }));
        });

        #[derive(serde::Serialize)]
        #[serde(rename_all = "camelCase")]
        struct SharesQuery<'a> {
            env_z_id: &'a str,
            share_mode: &'a str,
        }

        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct SharesList {
            shares: Vec<String>,
        }

        let client = test_client(&server);
        let list: SharesList = client
            .get_query(
                "shares",
                &SharesQuery {
                    env_z_id: "zid-1",
                    share_mode: "public",
                },
            )
            .await
            .expect("typed response");
        assert!(list.shares.is_empty());
        mock.assert();
    }

    #[tokio::test]
    async fn maps_api_errors() {
        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(GET).path("/api/v2/overview");
            then.status(401)
                .json_body(serde_json::json!({ "code": 401, "message": "unauthenticated for invalid credentials" }));
        });

        let client = test_client(&server);
        let error = client
            .get::<serde_json::Value>("overview")
            .await
            .expect_err("unauthorized");
        let Error::Api {
            status,
            code,
            message,
        } = error
        else {
            panic!("expected an api error, got: {error:?}");
        };
        assert_eq!(status, reqwest::StatusCode::UNAUTHORIZED);
        assert_eq!(code, Some(401));
        assert_eq!(message, "unauthenticated for invalid credentials");
    }

    #[tokio::test]
    async fn handles_empty_responses() {
        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(GET).path("/api/v2/probe");
            then.status(200).body("");
        });
        let client = test_client(&server);
        assert!(matches!(
            client.get::<ProbeResponse>("probe").await,
            Err(Error::EmptyResponse)
        ));
    }

    #[test]
    fn parses_error_body_variants() {
        let status = reqwest::StatusCode::BAD_REQUEST;
        let cases = [
            (
                r#"{"code":400,"message":"bad request"}"#,
                Some(400),
                "bad request",
            ),
            (r#"{"error":"alternative"}"#, None, "alternative"),
            (r#""plain string""#, None, "plain string"),
            ("{}", None, "{}"),
            ("", None, "no error details returned by the controller"),
            ("<html>proxied</html>", None, "<html>proxied</html>"),
        ];
        for (body, code, message) in cases {
            let Error::Api {
                status: s,
                code: c,
                message: m,
            } = api_error(status, body)
            else {
                panic!("expected an api error");
            };
            assert_eq!(s, status, "body: {body}");
            assert_eq!(c, code, "body: {body}");
            assert_eq!(m, message, "body: {body}");
        }
    }
}
