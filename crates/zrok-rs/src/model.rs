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
