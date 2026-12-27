//! Shared model types used by several API groups.

use serde::{Deserialize, Serialize};

/// Visibility of a share (`shareMode`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ShareMode {
    /// Public shares are reachable through the public frontend of the service.
    #[serde(rename = "public")]
    #[default]
    Public,
    /// Private shares require an explicit access to be reachable.
    #[serde(rename = "private")]
    Private,
}

impl std::fmt::Display for ShareMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Public => "public",
            Self::Private => "private",
        })
    }
}

impl std::str::FromStr for ShareMode {
    type Err = String;

    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        match value {
            "public" => Ok(Self::Public),
            "private" => Ok(Self::Private),
            other => Err(format!("unknown share mode '{other}'")),
        }
    }
}

/// Backend handling a share (`backendMode`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BackendMode {
    /// Reverse proxy for HTTP(S) targets.
    #[serde(rename = "proxy")]
    #[default]
    Proxy,
    /// Static web site served from a local directory.
    #[serde(rename = "web")]
    Web,
    /// Raw TCP tunnel.
    #[serde(rename = "tcpTunnel")]
    TcpTunnel,
    /// Raw UDP tunnel.
    #[serde(rename = "udpTunnel")]
    UdpTunnel,
    /// Caddy data plane integration.
    #[serde(rename = "caddy")]
    Caddy,
    /// WebDAV drive serving a local directory.
    #[serde(rename = "drive")]
    Drive,
    /// SOCKS proxy.
    #[serde(rename = "socks")]
    Socks,
}

impl std::fmt::Display for BackendMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            Self::Proxy => "proxy",
            Self::Web => "web",
            Self::TcpTunnel => "tcpTunnel",
            Self::UdpTunnel => "udpTunnel",
            Self::Caddy => "caddy",
            Self::Drive => "drive",
            Self::Socks => "socks",
        };
        f.write_str(value)
    }
}

impl std::str::FromStr for BackendMode {
    type Err = String;

    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        match value {
            "proxy" => Ok(Self::Proxy),
            "web" => Ok(Self::Web),
            "tcpTunnel" => Ok(Self::TcpTunnel),
            "udpTunnel" => Ok(Self::UdpTunnel),
            "caddy" => Ok(Self::Caddy),
            "drive" => Ok(Self::Drive),
            "socks" => Ok(Self::Socks),
            other => Err(format!("unknown backend mode '{other}'")),
        }
    }
}

/// Access policy of a share (`permissionMode`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PermissionMode {
    /// Anyone can access the share.
    #[serde(rename = "open")]
    #[default]
    Open,
    /// Only accounts listed in the access grants can access the share.
    #[serde(rename = "closed")]
    Closed,
}

impl std::fmt::Display for PermissionMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Open => "open",
            Self::Closed => "closed",
        })
    }
}

impl std::str::FromStr for PermissionMode {
    type Err = String;

    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        match value {
            "open" => Ok(Self::Open),
            "closed" => Ok(Self::Closed),
            other => Err(format!("unknown permission mode '{other}'")),
        }
    }
}

/// Authentication schemes a share can use (`authScheme`), mirroring the
/// official zrok SDKs. The controller requires a known scheme on every
/// `POST /share` (an empty value is rejected with `error parsing auth
/// scheme`), so [`ShareRequest::new`](crate::ShareRequest::new) always sends
/// [`AUTH_SCHEME_NONE`].
pub const AUTH_SCHEME_NONE: &str = "none";
/// HTTP basic authentication (`authScheme: "basic"`).
pub const AUTH_SCHEME_BASIC: &str = "basic";
/// OAuth authentication (`authScheme: "oauth"`).
pub const AUTH_SCHEME_OAUTH: &str = "oauth";

/// A named share (`name`): a memorable address bound to a share token.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Name {
    /// Token of the namespace the name belongs to.
    pub namespace_token: String,
    /// Name of the namespace.
    pub namespace_name: String,
    /// The share name.
    pub name: String,
    /// Token of the share the name is bound to.
    pub share_token: String,
    /// Whether the name is reserved (kept when the share is released).
    pub reserved: bool,
    /// Creation time of the name, in milliseconds since the Unix epoch.
    pub created_at: i64,
}

/// Selection of a share name within a namespace (`nameSelection`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NameSelection {
    /// Token of the namespace to register the name in.
    pub namespace_token: String,
    /// The share name.
    pub name: String,
}

/// Credentials of a basic-auth user of a share (`authUser`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthUser {
    /// User name.
    pub username: String,
    /// Password.
    pub password: String,
}

/// One activity sample of a sparkline (`sparkDataSample`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SparkDataSample {
    /// Bytes received in the sample period.
    pub rx: f64,
    /// Bytes transmitted in the sample period.
    pub tx: f64,
}

/// Activity sparkline data (`sparkData`).
pub type SparkData = Vec<SparkDataSample>;

/// An environment enabled for an account (`environment`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Environment {
    /// Description given when the environment was enabled.
    pub description: String,
    /// Host name reported when the environment was enabled.
    pub host: String,
    /// Address the environment connects from.
    pub address: String,
    /// Ziti identity of the environment (the `envZId` used by other calls).
    #[serde(rename = "zId")]
    pub z_id: String,
    /// Whether a remote agent is enrolled for the environment.
    pub remote_agent: bool,
    /// Recent activity of the environment.
    pub activity: SparkData,
    /// Whether the environment is currently limited by a limit class.
    pub limited: bool,
    /// Creation time, in milliseconds since the Unix epoch.
    pub created_at: i64,
    /// Last update time, in milliseconds since the Unix epoch.
    pub updated_at: i64,
}

/// A private frontend bound to a share (`frontend`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Frontend {
    /// Numeric identifier of the frontend.
    pub id: i64,
    /// Token of the frontend.
    pub frontend_token: String,
    /// Token of the accessed share.
    pub share_token: String,
    /// Backend mode of the accessed share.
    pub backend_mode: String,
    /// Local address the share is bound to.
    pub bind_address: String,
    /// Description of the access.
    pub description: String,
    /// Ziti identity of the environment owning the frontend.
    #[serde(rename = "zId")]
    pub z_id: String,
    /// Creation time, in milliseconds since the Unix epoch.
    pub created_at: i64,
    /// Last update time, in milliseconds since the Unix epoch.
    pub updated_at: i64,
}

/// A share with full details (`share`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Share {
    /// Token of the share.
    pub share_token: String,
    /// Ziti identity of the share.
    #[serde(rename = "zId")]
    pub z_id: String,
    /// Ziti identity of the environment owning the share.
    #[serde(rename = "envZId")]
    pub env_zid: String,
    /// Share mode (`public` or `private`).
    pub share_mode: String,
    /// Backend mode of the share.
    pub backend_mode: String,
    /// Endpoints the share is reachable at.
    pub frontend_endpoints: Vec<String>,
    /// Backend target of the share.
    pub target: String,
    /// Recent activity of the share.
    pub activity: SparkData,
    /// Whether the share is currently limited by a limit class.
    pub limited: bool,
    /// Creation time, in milliseconds since the Unix epoch.
    pub created_at: i64,
    /// Last update time, in milliseconds since the Unix epoch.
    pub updated_at: i64,
}

/// An environment together with its frontends and shares
/// (`environmentAndResources`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct EnvironmentAndResources {
    /// The environment.
    pub environment: Environment,
    /// Private frontends of the environment.
    pub frontends: Vec<Frontend>,
    /// Shares of the environment.
    pub shares: Vec<Share>,
}

/// Summary of an environment from a listing (`environmentSummary`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct EnvironmentSummary {
    /// Ziti identity of the environment.
    #[serde(rename = "envZId")]
    pub env_zid: String,
    /// Description of the environment.
    pub description: String,
    /// Host name reported when the environment was enabled.
    pub host: String,
    /// Address the environment connects from.
    pub address: String,
    /// Whether a remote agent is enrolled for the environment.
    pub remote_agent: bool,
    /// Number of active shares in the environment.
    pub share_count: i64,
    /// Number of active accesses in the environment.
    pub access_count: i64,
    /// Whether the environment is currently limited by a limit class.
    pub limited: bool,
    /// Creation time, in milliseconds since the Unix epoch.
    pub created_at: i64,
    /// Last update time, in milliseconds since the Unix epoch.
    pub updated_at: i64,
}

/// Summary of a share from a listing (`shareSummary`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ShareSummary {
    /// Token of the share.
    pub share_token: String,
    /// Ziti identity of the share.
    #[serde(rename = "zId")]
    pub z_id: String,
    /// Ziti identity of the environment owning the share.
    #[serde(rename = "envZId")]
    pub env_zid: String,
    /// Share mode (`public` or `private`).
    pub share_mode: String,
    /// Backend mode of the share.
    pub backend_mode: String,
    /// Endpoints the share is reachable at.
    pub frontend_endpoints: Vec<String>,
    /// Backend target of the share.
    pub target: String,
    /// Whether the share is currently limited by a limit class.
    pub limited: bool,
    /// Creation time, in milliseconds since the Unix epoch.
    pub created_at: i64,
    /// Last update time, in milliseconds since the Unix epoch.
    pub updated_at: i64,
}

/// Summary of a private access from a listing (`accessSummary`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AccessSummary {
    /// Numeric identifier of the access.
    pub id: i64,
    /// Token of the private frontend.
    pub frontend_token: String,
    /// Ziti identity of the environment owning the access.
    #[serde(rename = "envZId")]
    pub env_zid: String,
    /// Token of the accessed share.
    pub share_token: String,
    /// Backend mode of the accessed share.
    pub backend_mode: String,
    /// Local address the share is bound to.
    pub bind_address: String,
    /// Description of the access.
    pub description: String,
    /// Whether the access is currently limited by a limit class.
    pub limited: bool,
    /// Creation time, in milliseconds since the Unix epoch.
    pub created_at: i64,
    /// Last update time, in milliseconds since the Unix epoch.
    pub updated_at: i64,
}

/// Metrics of an account, environment or share (`metrics`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Metrics {
    /// Scope the metrics were collected for (`account`, `environment`, `share`).
    pub scope: String,
    /// Identifier of the scoped resource.
    pub id: String,
    /// Duration of the metrics period, in seconds.
    pub period: f64,
    /// Samples of the metrics period.
    pub samples: Vec<MetricsSample>,
}

/// One metrics sample (`metricsSample`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MetricsSample {
    /// Bytes received in the sample period.
    pub rx: f64,
    /// Bytes transmitted in the sample period.
    pub tx: f64,
    /// Timestamp of the sample, in seconds since the Unix epoch.
    pub timestamp: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enums_serialize_to_api_values() {
        assert_eq!(serde_json::to_value(ShareMode::Private).unwrap(), "private");
        assert_eq!(
            serde_json::to_value(BackendMode::TcpTunnel).unwrap(),
            "tcpTunnel"
        );
        assert_eq!(
            serde_json::to_value(PermissionMode::Closed).unwrap(),
            "closed"
        );
    }

    #[test]
    fn enums_parse_from_api_values() {
        let mode: ShareMode = "public".parse().expect("valid share mode");
        assert_eq!(mode, ShareMode::Public);
        let backend: BackendMode = "udpTunnel".parse().expect("valid backend mode");
        assert_eq!(backend, BackendMode::UdpTunnel);
        assert!("bogus".parse::<BackendMode>().is_err());
        assert_eq!(backend.to_string(), "udpTunnel");
        assert_eq!(
            serde_json::from_value::<PermissionMode>(serde_json::json!("open")).unwrap(),
            PermissionMode::Open
        );
    }
}
