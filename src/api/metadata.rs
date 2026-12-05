//! Metadata API operations.

use serde::{Deserialize, Serialize};

use crate::client::ZrokClient;
use crate::error::Result;
use crate::model::{
    AccessSummary, Environment, EnvironmentAndResources, EnvironmentSummary, Metrics, Name, Share,
    ShareSummary,
};

/// Public configuration of a zrok controller service.
///
/// Returned by [`MetadataApi::configuration`]; fields the controller omits
/// default to empty values.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Configuration {
    /// Version reported by the controller, e.g. `v2.0.11 [d8e5316d]`.
    pub version: String,
    /// Link to the terms of use.
    pub tou_link: String,
    /// Link used to create new accounts.
    pub new_account_link: String,
    /// Whether the service accepts open invitations.
    pub invites_open: bool,
    /// Whether an invite token is required to create accounts.
    pub requires_invite_token: bool,
    /// Contact address used to request invite tokens.
    pub invite_token_contact: String,
}

/// Filters accepted by `GET /api/v2/environments` (`listEnvironments`).
///
/// All fields are optional; unset filters are left out of the query string.
/// See the endpoint documentation for the accepted `shareCount` and
/// `accessCount` operators (e.g. `">0"`, `">=5"`) and the date format
/// (RFC3339).
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListEnvironmentsParams {
    /// Case-insensitive substring match on the description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Case-insensitive substring match on the host.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// Exact match on the address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// Whether a remote agent is enrolled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_agent: Option<bool>,
    /// Whether the environment has active shares.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_shares: Option<bool>,
    /// Whether the environment has active accesses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_accesses: Option<bool>,
    /// Whether the environment has activity within `activity_duration`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_activity: Option<bool>,
    /// Inverse of `has_activity`: environments without recent activity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle: Option<bool>,
    /// Share count filter with operator, e.g. `">0"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub share_count: Option<String>,
    /// Access count filter with operator, e.g. `">=5"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_count: Option<String>,
    /// Created at or after this RFC3339 datetime (inclusive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_after: Option<String>,
    /// Created at or before this RFC3339 datetime (inclusive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_before: Option<String>,
    /// Updated at or after this RFC3339 datetime (inclusive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_after: Option<String>,
    /// Updated at or before this RFC3339 datetime (inclusive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_before: Option<String>,
    /// Timeframe of the activity filters, e.g. `"24h"` (maximum `"720h"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_duration: Option<String>,
}

/// Response of `GET /api/v2/environments` (`listEnvironments`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct EnvironmentsList {
    /// Environments matching the filters.
    pub environments: Vec<EnvironmentSummary>,
}

/// Filters accepted by `GET /api/v2/shares` (`listShares`).
///
/// All fields are optional; unset filters are left out of the query string.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListSharesParams {
    /// Filter by the ziti identity of the environment.
    #[serde(rename = "envZId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env_zid: Option<String>,
    /// Filter by share mode (`public` or `private`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub share_mode: Option<String>,
    /// Filter by backend mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backend_mode: Option<String>,
    /// Substring match on the share token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub share_token: Option<String>,
    /// Substring match on the backend target.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// Filter by permission mode (`open` or `closed`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_mode: Option<String>,
    /// Whether the shares have recent activity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_activity: Option<bool>,
    /// Inverse of `has_activity`: shares without recent activity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle: Option<bool>,
    /// Timeframe of the activity filters, e.g. `"24h"` (maximum `"720h"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_duration: Option<String>,
    /// Created at or after this RFC3339 datetime (inclusive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_after: Option<String>,
    /// Created at or before this RFC3339 datetime (inclusive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_before: Option<String>,
    /// Updated at or after this RFC3339 datetime (inclusive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_after: Option<String>,
    /// Updated at or before this RFC3339 datetime (inclusive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_before: Option<String>,
}

/// Response of `GET /api/v2/shares` (`listShares`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SharesList {
    /// Shares matching the filters.
    pub shares: Vec<ShareSummary>,
}

/// Filters accepted by `GET /api/v2/accesses` (`listAccesses`).
///
/// All fields are optional; unset filters are left out of the query string.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListAccessesParams {
    /// Filter by the ziti identity of the environment.
    #[serde(rename = "envZId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env_zid: Option<String>,
    /// Filter by the token of the accessed share.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub share_token: Option<String>,
    /// Substring match on the bind address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bind_address: Option<String>,
    /// Substring match on the description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Created at or after this RFC3339 datetime (inclusive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_after: Option<String>,
    /// Created at or before this RFC3339 datetime (inclusive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_before: Option<String>,
    /// Updated at or after this RFC3339 datetime (inclusive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_after: Option<String>,
    /// Updated at or before this RFC3339 datetime (inclusive).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_before: Option<String>,
}

/// Response of `GET /api/v2/accesses` (`listAccesses`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AccessesList {
    /// Accesses matching the filters.
    pub accesses: Vec<AccessSummary>,
}

/// Client version check request (`POST /api/v2/clientVersionCheck`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientVersionCheckRequest {
    /// Version of the client, e.g. `0.1.0`.
    pub client_version: String,
}

/// Member of an organization (`email` + `admin` flag).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct OrganizationMember {
    /// Email address of the member.
    pub email: String,
    /// Whether the member administers the organization.
    pub admin: bool,
}

/// Response of the organization member listings.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ListOrganizationMembersResponse {
    /// Members of the organization.
    pub members: Vec<OrganizationMember>,
}

/// An organization the account belongs to (`membership`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Membership {
    /// Token of the organization.
    pub organization_token: String,
    /// Description of the organization.
    pub description: String,
    /// Whether the account administers the organization.
    pub admin: bool,
}

/// Response of `GET /api/v2/memberships` (`listMemberships`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ListMembershipsResponse {
    /// Organizations the account belongs to.
    pub memberships: Vec<Membership>,
}

/// Namespace summary included in an overview.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct OverviewNamespace {
    /// Token of the namespace.
    pub namespace_token: String,
    /// Name of the namespace.
    pub name: String,
    /// Description of the namespace.
    pub description: String,
}

/// Overview of an account (`overview`): its environments, shares, accesses,
/// namespaces and names.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Overview {
    /// Whether the account is currently limited by a limit class.
    pub account_limited: bool,
    /// Environments with their frontends and shares.
    pub environments: Vec<EnvironmentAndResources>,
    /// Namespaces available to the account.
    pub namespaces: Vec<OverviewNamespace>,
    /// Share names available to the account.
    pub names: Vec<Name>,
}

/// Sparklines request (`POST /api/v2/sparklines`).
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GetSparklinesRequest {
    /// Whether sparkline data for the whole account is included.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<bool>,
    /// Ziti identities of the environments to include.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environments: Option<Vec<String>>,
    /// Tokens of the shares to include.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares: Option<Vec<String>>,
}

/// Sparklines response (`POST /api/v2/sparklines`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct GetSparklinesResponse {
    /// Sparkline data for the requested scopes.
    pub sparklines: Vec<Metrics>,
}

/// Response of `GET /api/v2/versions` (`versionInventory`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct VersionInventoryResponse {
    /// Version of the controller.
    pub controller_version: String,
}

/// Optional `duration` query parameter of the metrics endpoints.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct MetricsParams<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    duration: Option<&'a str>,
}

/// Metadata operations: configuration, overview, account and environment
/// details, share/access/environment listings, metrics and sparklines.
///
/// Access these through [`ZrokClient::metadata`](crate::ZrokClient::metadata).
#[derive(Clone, Debug)]
pub struct MetadataApi {
    pub(crate) client: ZrokClient,
}

impl MetadataApi {
    pub(crate) fn new(client: ZrokClient) -> Self {
        Self { client }
    }

    /// Returns the public configuration of the controller
    /// (`GET /api/v2/configuration`).
    ///
    /// This call does not require authentication.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn configuration(&self) -> Result<Configuration> {
        self.client.get("configuration").await
    }

    /// Checks whether the client version is compatible with the controller
    /// (`POST /api/v2/clientVersionCheck`).
    ///
    /// # Errors
    ///
    /// Returns an error if the controller considers the version incompatible.
    pub async fn client_version_check(&self, body: &ClientVersionCheckRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::POST, "clientVersionCheck", body)
            .await
    }

    /// Lists the environments of the account
    /// (`GET /api/v2/detail/account`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn get_account_detail(&self) -> Result<Vec<Environment>> {
        self.client.get("detail/account").await
    }

    /// Returns an environment with its frontends and shares
    /// (`GET /api/v2/detail/environment/{envZId}`).
    ///
    /// # Errors
    ///
    /// Returns an error if the environment is unknown.
    pub async fn get_environment_detail(&self, env_zid: &str) -> Result<EnvironmentAndResources> {
        self.client
            .get(&format!("detail/environment/{env_zid}"))
            .await
    }

    /// Lists environments with summary information and filters
    /// (`GET /api/v2/environments`).
    ///
    /// Use [`ListEnvironmentsParams::default`] to list everything.
    ///
    /// # Errors
    ///
    /// Returns an error if the filters are invalid or the request fails.
    pub async fn list_environments(
        &self,
        params: &ListEnvironmentsParams,
    ) -> Result<EnvironmentsList> {
        self.client.get_query("environments", params).await
    }

    /// Lists shares with summary information and filters
    /// (`GET /api/v2/shares`).
    ///
    /// Use [`ListSharesParams::default`] to list everything.
    ///
    /// # Errors
    ///
    /// Returns an error if the filters are invalid or the request fails.
    pub async fn list_shares(&self, params: &ListSharesParams) -> Result<SharesList> {
        self.client.get_query("shares", params).await
    }

    /// Lists private accesses with summary information and filters
    /// (`GET /api/v2/accesses`).
    ///
    /// Use [`ListAccessesParams::default`] to list everything.
    ///
    /// # Errors
    ///
    /// Returns an error if the filters are invalid or the request fails.
    pub async fn list_accesses(&self, params: &ListAccessesParams) -> Result<AccessesList> {
        self.client.get_query("accesses", params).await
    }

    /// Returns a private frontend by its numeric identifier
    /// (`GET /api/v2/detail/frontend/{frontendId}`).
    ///
    /// # Errors
    ///
    /// Returns an error if the frontend is unknown.
    pub async fn get_frontend_detail(&self, frontend_id: i64) -> Result<crate::model::Frontend> {
        self.client
            .get(&format!("detail/frontend/{frontend_id}"))
            .await
    }

    /// Returns a share with full details by its token
    /// (`GET /api/v2/detail/share/{shareToken}`).
    ///
    /// # Errors
    ///
    /// Returns an error if the share is unknown.
    pub async fn get_share_detail(&self, share_token: &str) -> Result<Share> {
        self.client
            .get(&format!("detail/share/{share_token}"))
            .await
    }

    /// Lists the members of an organization
    /// (`GET /api/v2/members/{organizationToken}`).
    ///
    /// # Errors
    ///
    /// Returns an error if the organization is unknown.
    pub async fn list_org_members(
        &self,
        organization_token: &str,
    ) -> Result<ListOrganizationMembersResponse> {
        self.client
            .get(&format!("members/{organization_token}"))
            .await
    }

    /// Lists the organizations the account belongs to
    /// (`GET /api/v2/memberships`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn list_memberships(&self) -> Result<ListMembershipsResponse> {
        self.client.get("memberships").await
    }

    /// Returns the overview of the account: environments, shares, accesses,
    /// namespaces and names (`GET /api/v2/overview`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn overview(&self) -> Result<Overview> {
        self.client.get("overview").await
    }

    /// Returns the overview of a member account of an organization
    /// (`GET /api/v2/overview/{organizationToken}/{accountEmail}`).
    ///
    /// # Errors
    ///
    /// Returns an error if the organization or the member account is unknown.
    pub async fn org_account_overview(
        &self,
        organization_token: &str,
        account_email: &str,
    ) -> Result<Overview> {
        self.client
            .get(&format!("overview/{organization_token}/{account_email}"))
            .await
    }

    /// Returns account metrics (`GET /api/v2/metrics/account`).
    ///
    /// # Errors
    ///
    /// Returns an error if the duration is invalid or the request fails.
    pub async fn get_account_metrics(&self, duration: Option<&str>) -> Result<Metrics> {
        self.client
            .get_query("metrics/account", &MetricsParams { duration })
            .await
    }

    /// Returns environment metrics (`GET /api/v2/metrics/environment/{envId}`).
    ///
    /// # Errors
    ///
    /// Returns an error if the environment is unknown or the duration is invalid.
    pub async fn get_environment_metrics(
        &self,
        env_id: &str,
        duration: Option<&str>,
    ) -> Result<Metrics> {
        self.client
            .get_query(
                &format!("metrics/environment/{env_id}"),
                &MetricsParams { duration },
            )
            .await
    }

    /// Returns share metrics (`GET /api/v2/metrics/share/{shareToken}`).
    ///
    /// # Errors
    ///
    /// Returns an error if the share is unknown or the duration is invalid.
    pub async fn get_share_metrics(
        &self,
        share_token: &str,
        duration: Option<&str>,
    ) -> Result<Metrics> {
        self.client
            .get_query(
                &format!("metrics/share/{share_token}"),
                &MetricsParams { duration },
            )
            .await
    }

    /// Returns sparkline data for the account, selected environments and
    /// selected shares (`POST /api/v2/sparklines`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn get_sparklines(
        &self,
        body: &GetSparklinesRequest,
    ) -> Result<GetSparklinesResponse> {
        self.client
            .send(reqwest::Method::POST, "sparklines", body)
            .await
    }

    /// Returns the controller version (`GET /api/v2/versions`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn version_inventory(&self) -> Result<VersionInventoryResponse> {
        self.client.get("versions").await
    }

    /// Returns the controller version (`GET /api/v2/version`).
    ///
    /// # Deprecated
    ///
    /// Deprecated in favor of [`MetadataApi::version_inventory`]; kept for
    /// legacy controllers.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    #[deprecated(since = "0.1.0", note = "use `version_inventory` instead")]
    pub async fn version(&self) -> Result<String> {
        self.client.get("version").await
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
    async fn configuration_maps_all_fields() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET).path("/api/v2/configuration");
            then.status(200)
                .header("content-type", crate::client::ZROK_MEDIA_TYPE)
                .json_body(serde_json::json!({
                    "version": "v2.0.11 [d8e5316d]",
                    "touLink": "https://netfoundry.io/legal-items/",
                    "invitesOpen": true,
                    "inviteTokenContact": "invite@zrok.io"
                }));
        });

        let client = ZrokClient::new(server.base_url()).expect("valid endpoint");
        let configuration = client
            .metadata()
            .configuration()
            .await
            .expect("configuration");

        assert_eq!(configuration.version, "v2.0.11 [d8e5316d]");
        assert_eq!(configuration.tou_link, "https://netfoundry.io/legal-items/");
        assert!(configuration.invites_open);
        assert_eq!(configuration.invite_token_contact, "invite@zrok.io");
        // Fields omitted by the controller fall back to their defaults.
        assert!(!configuration.requires_invite_token);
        assert_eq!(configuration.new_account_link, "");
        mock.assert();
    }

    #[tokio::test]
    async fn overview_decodes_environments_and_names() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET).path("/api/v2/overview");
            then.status(200).json_body(serde_json::json!({
                "accountLimited": false,
                "environments": [
                    {
                        "environment": {
                            "description": "web-1",
                            "host": "worker-a",
                            "address": "10.0.0.1",
                            "zId": "zid-1234",
                            "remoteAgent": false,
                            "activity": [ { "rx": 1024.0, "tx": 512.0 } ],
                            "createdAt": 1_764_900_000,
                            "updatedAt": 1_764_900_100
                        },
                        "frontends": [
                            {
                                "id": 1,
                                "frontendToken": "fe-1234",
                                "shareToken": "shr-1234",
                                "backendMode": "proxy",
                                "bindAddress": "127.0.0.1:9191",
                                "description": "",
                                "zId": "zid-1234",
                                "createdAt": 1_764_900_000,
                                "updatedAt": 1_764_900_100
                            }
                        ],
                        "shares": [
                            {
                                "shareToken": "shr-1234",
                                "zId": "zshr-1234",
                                "envZId": "zid-1234",
                                "shareMode": "public",
                                "backendMode": "proxy",
                                "frontendEndpoints": ["https://share.example.com"],
                                "target": "http://localhost:8080",
                                "activity": [],
                                "limited": false,
                                "createdAt": 1_764_900_000,
                                "updatedAt": 1_764_900_100
                            }
                        ]
                    }
                ],
                "namespaces": [
                    { "namespaceToken": "ns-1", "name": "team", "description": "" }
                ],
                "names": [
                    {
                        "namespaceToken": "ns-1",
                        "namespaceName": "team",
                        "name": "demo",
                        "shareToken": "shr-1234",
                        "reserved": true,
                        "createdAt": 1_764_900_000
                    }
                ]
            }));
        });

        let overview = test_client(&server)
            .metadata()
            .overview()
            .await
            .expect("overview");

        assert!(!overview.account_limited);
        let env = &overview.environments[0];
        assert_eq!(env.environment.z_id, "zid-1234");
        assert_eq!(env.environment.activity[0].rx, 1024.0);
        assert_eq!(env.frontends[0].frontend_token, "fe-1234");
        assert_eq!(env.shares[0].share_token, "shr-1234");
        assert_eq!(env.shares[0].env_zid, "zid-1234");
        assert_eq!(
            env.shares[0].frontend_endpoints,
            ["https://share.example.com"]
        );
        assert_eq!(overview.namespaces[0].name, "team");
        assert_eq!(overview.names[0].name, "demo");
        mock.assert();
    }

    #[tokio::test]
    async fn list_shares_applies_filters() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET)
                .path("/api/v2/shares")
                .query_param("envZId", "zid-1234")
                .query_param("shareMode", "public")
                .query_param("activityDuration", "24h");
            then.status(200).json_body(serde_json::json!({
                "shares": [
                    {
                        "shareToken": "shr-1234",
                        "zId": "zshr-1234",
                        "envZId": "zid-1234",
                        "shareMode": "public",
                        "backendMode": "proxy",
                        "frontendEndpoints": ["https://share.example.com"],
                        "target": "http://localhost:8080",
                        "limited": false,
                        "createdAt": 1_764_900_000,
                        "updatedAt": 1_764_900_100
                    }
                ]
            }));
        });

        let list = test_client(&server)
            .metadata()
            .list_shares(&ListSharesParams {
                env_zid: Some("zid-1234".to_string()),
                share_mode: Some("public".to_string()),
                activity_duration: Some("24h".to_string()),
                ..ListSharesParams::default()
            })
            .await
            .expect("shares");

        assert_eq!(list.shares.len(), 1);
        assert_eq!(list.shares[0].share_token, "shr-1234");
        assert_eq!(
            list.shares[0].frontend_endpoints,
            ["https://share.example.com"]
        );
        mock.assert();
    }

    #[tokio::test]
    async fn list_environments_with_default_params_has_no_filters() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET)
                .path("/api/v2/environments")
                .query_param_missing("envZId");
            then.status(200).json_body(serde_json::json!({
                "environments": [
                    {
                        "envZId": "zid-1234",
                        "description": "web-1",
                        "host": "worker-a",
                        "address": "10.0.0.1",
                        "remoteAgent": false,
                        "shareCount": 2,
                        "accessCount": 1,
                        "limited": false,
                        "createdAt": 1_764_900_000,
                        "updatedAt": 1_764_900_100
                    }
                ]
            }));
        });

        let list = test_client(&server)
            .metadata()
            .list_environments(&ListEnvironmentsParams::default())
            .await
            .expect("environments");

        assert_eq!(list.environments.len(), 1);
        assert_eq!(list.environments[0].env_zid, "zid-1234");
        assert_eq!(list.environments[0].share_count, 2);
        mock.assert();
    }

    #[tokio::test]
    async fn get_share_detail_decodes_the_share() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET).path("/api/v2/detail/share/shr-1234");
            then.status(200).json_body(serde_json::json!({
                "shareToken": "shr-1234",
                "zId": "zshr-1234",
                "envZId": "zid-1234",
                "shareMode": "public",
                "backendMode": "proxy",
                "frontendEndpoints": ["https://share.example.com"],
                "target": "http://localhost:8080",
                "activity": [],
                "limited": false,
                "createdAt": 1_764_900_000,
                "updatedAt": 1_764_900_100
            }));
        });

        let share = test_client(&server)
            .metadata()
            .get_share_detail("shr-1234")
            .await
            .expect("share");
        assert_eq!(share.share_token, "shr-1234");
        assert_eq!(share.env_zid, "zid-1234");
        mock.assert();
    }

    #[tokio::test]
    async fn get_share_metrics_passes_the_duration() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET)
                .path("/api/v2/metrics/share/shr-1234")
                .query_param("duration", "24h");
            then.status(200).json_body(serde_json::json!({
                "scope": "share",
                "id": "shr-1234",
                "period": 86400.0,
                "samples": [ { "rx": 1.5, "tx": 2.5, "timestamp": 1_764_900_000.0 } ]
            }));
        });

        let metrics = test_client(&server)
            .metadata()
            .get_share_metrics("shr-1234", Some("24h"))
            .await
            .expect("metrics");
        assert_eq!(metrics.scope, "share");
        assert_eq!(metrics.period, 86400.0);
        assert_eq!(metrics.samples[0].tx, 2.5);
        mock.assert();
    }

    #[tokio::test]
    async fn version_inventory_returns_the_controller_version() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET).path("/api/v2/versions");
            then.status(200)
                .json_body(serde_json::json!({ "controllerVersion": "v2.0.11 [d8e5316d]" }));
        });

        let version = test_client(&server)
            .metadata()
            .version_inventory()
            .await
            .expect("version inventory");
        assert_eq!(version.controller_version, "v2.0.11 [d8e5316d]");
        mock.assert();
    }

    #[tokio::test]
    async fn memberships_and_org_members_decode() {
        let server = MockServer::start();
        let memberships_mock = server.mock(|when, then| {
            when.method(GET).path("/api/v2/memberships");
            then.status(200).json_body(serde_json::json!({
                "memberships": [ { "organizationToken": "org-1", "description": "team", "admin": true } ]
            }));
        });
        let members_mock = server.mock(|when, then| {
            when.method(GET).path("/api/v2/members/org-1");
            then.status(200).json_body(serde_json::json!({
                "members": [ { "email": "dev@example.com", "admin": false } ]
            }));
        });

        let metadata = test_client(&server).metadata();
        let memberships = metadata.list_memberships().await.expect("memberships");
        assert_eq!(memberships.memberships[0].organization_token, "org-1");
        assert!(memberships.memberships[0].admin);
        let members = metadata.list_org_members("org-1").await.expect("members");
        assert_eq!(members.members[0].email, "dev@example.com");
        assert!(!members.members[0].admin);
        memberships_mock.assert();
        members_mock.assert();
    }

    #[tokio::test]
    async fn client_version_check_reports_incompatibilities() {
        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/clientVersionCheck")
                .json_body(serde_json::json!({ "clientVersion": "0.0.1" }));
            then.status(400)
                .json_body(serde_json::json!("incompatible version"));
        });

        let error = test_client(&server)
            .metadata()
            .client_version_check(&ClientVersionCheckRequest {
                client_version: "0.0.1".to_string(),
            })
            .await
            .expect_err("incompatible");
        assert_eq!(error.status(), Some(reqwest::StatusCode::BAD_REQUEST));
    }
}
