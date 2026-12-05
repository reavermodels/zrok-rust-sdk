//! Admin API operations.

use serde::{Deserialize, Serialize};

use crate::client::ZrokClient;
use crate::error::Result;
use crate::model::PermissionMode;

/// Request to create an account (`POST /api/v2/account`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAccountRequest {
    /// Email address of the new account.
    pub email: String,
    /// Initial password of the new account.
    pub password: String,
}

/// Response with the account token of a freshly created account.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CreateAccountResponse {
    /// Token of the created account.
    pub account_token: String,
}

/// Request to update an account password (`PATCH /api/v2/account`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAccountPasswordRequest {
    /// Email address of the account.
    pub email: String,
    /// New password of the account.
    pub password: String,
}

/// Request to delete an account (`DELETE /api/v2/account`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteAccountRequest {
    /// Email address of the account.
    pub email: String,
}

/// Request to create a frontend (`POST /api/v2/frontend`).
///
/// The controller expects the `url_template` and `public_name` fields in
/// snake case, unlike the update and list operations.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateFrontendRequest {
    /// Ziti identity the frontend belongs to.
    #[serde(rename = "zId")]
    pub z_id: String,
    /// URL template the frontend serves, e.g. `https://{svcName}.example.com`.
    #[serde(rename = "url_template")]
    pub url_template: String,
    /// Public name of the frontend.
    #[serde(rename = "public_name")]
    pub public_name: String,
    /// Access policy of the frontend.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_mode: Option<PermissionMode>,
    /// Whether the frontend is dynamic.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic: Option<bool>,
}

/// Response with the token of a freshly created frontend.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CreateFrontendResponse {
    /// Token of the created frontend.
    pub frontend_token: String,
}

/// Request to update a frontend (`PATCH /api/v2/frontend`).
///
/// Unlike [`CreateFrontendRequest`], the controller expects the
/// `publicName` and `urlTemplate` fields in camel case here.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateFrontendRequest {
    /// Token of the frontend to update.
    pub frontend_token: String,
    /// New public name of the frontend.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_name: Option<String>,
    /// New URL template of the frontend.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_template: Option<String>,
    /// Whether the frontend is dynamic.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic: Option<bool>,
    /// Whether the `dynamic` field should be updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_set: Option<bool>,
}

/// Request to delete a frontend (`DELETE /api/v2/frontend`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteFrontendRequest {
    /// Token of the frontend to delete.
    pub frontend_token: String,
}

/// Request to grant a frontend to an account (`POST /api/v2/frontend/grant`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddFrontendGrantRequest {
    /// Token of the frontend.
    pub frontend_token: String,
    /// Email address of the account to grant the frontend to.
    pub email: String,
}

/// Request to remove a frontend grant (`DELETE /api/v2/frontend/grant`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteFrontendGrantRequest {
    /// Token of the frontend.
    pub frontend_token: String,
    /// Email address of the account to remove the grant from.
    pub email: String,
}

/// Namespace mapped to a frontend (`GET /api/v2/frontend/namespace/mapping/...`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FrontendNamespaceMapping {
    /// Token of the namespace.
    pub namespace_token: String,
    /// Token of the frontend.
    pub frontend_token: String,
    /// Whether the frontend is the default of the namespace.
    pub is_default: bool,
    /// Creation time, in milliseconds since the Unix epoch.
    pub created_at: i64,
}

/// A frontend as listed by the admin API (`GET /api/v2/frontends`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AdminFrontend {
    /// Token of the frontend.
    pub frontend_token: String,
    /// Ziti identity the frontend belongs to.
    #[serde(rename = "zId")]
    pub z_id: String,
    /// URL template the frontend serves.
    pub url_template: String,
    /// Public name of the frontend.
    pub public_name: String,
    /// Access policy of the frontend (`open` or `closed`).
    pub permission_mode: String,
    /// Whether the frontend is dynamic.
    pub dynamic: bool,
    /// Creation time, in milliseconds since the Unix epoch.
    pub created_at: i64,
    /// Last update time, in milliseconds since the Unix epoch.
    pub updated_at: i64,
}

/// Request to create a ziti identity (`POST /api/v2/identity`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateIdentityRequest {
    /// Name of the identity.
    pub name: String,
}

/// Response of a successful identity creation.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CreateIdentityResponse {
    /// Ziti identity of the created identity.
    pub identity: String,
    /// Ziti identity configuration as a JSON document.
    pub cfg: String,
}

/// Request to delete a ziti identity (`DELETE /api/v2/identity`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteIdentityRequest {
    /// Ziti identity to delete.
    #[serde(rename = "zId")]
    pub z_id: String,
}

/// Request to generate invite tokens (`POST /api/v2/invite/token/generate`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InviteTokenGenerateRequest {
    /// Invite tokens to create.
    pub invite_tokens: Vec<String>,
}

/// Request to create a namespace (`POST /api/v2/namespace`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateNamespaceRequest {
    /// Token the namespace is created for.
    pub token: String,
    /// Name of the namespace.
    pub name: String,
    /// Description of the namespace.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether the namespace accepts names from any account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open: Option<bool>,
}

/// Response with the token of a freshly created namespace.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CreateNamespaceResponse {
    /// Token of the created namespace.
    pub namespace_token: String,
}

/// Request to update a namespace (`PATCH /api/v2/namespace`).
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateNamespaceRequest {
    /// Token of the namespace to update.
    pub namespace_token: String,
    /// New name of the namespace.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// New description of the namespace.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether the namespace accepts names from any account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open: Option<bool>,
    /// Whether the `open` field should be updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_set: Option<bool>,
}

/// Request to delete a namespace (`DELETE /api/v2/namespace`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteNamespaceRequest {
    /// Token of the namespace to delete.
    pub namespace_token: String,
}

/// Request to map a namespace to a frontend
/// (`POST /api/v2/namespace/frontend/mapping`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddNamespaceFrontendMappingRequest {
    /// Token of the namespace.
    pub namespace_token: String,
    /// Token of the frontend.
    pub frontend_token: String,
    /// Whether the frontend is the default of the namespace.
    pub is_default: bool,
}

/// Request to remove a namespace frontend mapping
/// (`DELETE /api/v2/namespace/frontend/mapping`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoveNamespaceFrontendMappingRequest {
    /// Token of the namespace.
    pub namespace_token: String,
    /// Token of the frontend.
    pub frontend_token: String,
}

/// Frontend mapped to a namespace (`GET /api/v2/namespace/frontend/mapping/...`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NamespaceFrontendMapping {
    /// Token of the namespace.
    pub namespace_token: String,
    /// Token of the frontend.
    pub frontend_token: String,
    /// Whether the frontend is the default of the namespace.
    pub is_default: bool,
    /// Creation time, in milliseconds since the Unix epoch.
    pub created_at: i64,
}

/// Request to grant a namespace to an account (`POST /api/v2/namespace/grant`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddNamespaceGrantRequest {
    /// Token of the namespace.
    pub namespace_token: String,
    /// Email address of the account to grant the namespace to.
    pub email: String,
}

/// Request to remove a namespace grant (`DELETE /api/v2/namespace/grant`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoveNamespaceGrantRequest {
    /// Token of the namespace.
    pub namespace_token: String,
    /// Email address of the account to remove the grant from.
    pub email: String,
}

/// A share name as returned by the admin lookup
/// (`GET /api/v2/name/{namespaceToken}/{name}`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct GetNameResponse {
    /// Token of the namespace the name belongs to.
    pub namespace_token: String,
    /// Name of the namespace.
    pub namespace_name: String,
    /// The share name.
    pub name: String,
    /// Email address of the account owning the name.
    pub account_email: String,
    /// Token of the share the name is bound to.
    pub share_token: String,
    /// Whether the name is reserved.
    pub reserved: bool,
    /// Creation time, in milliseconds since the Unix epoch.
    pub created_at: i64,
}

/// A namespace as listed by the admin API (`GET /api/v2/namespaces`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AdminNamespace {
    /// Token of the namespace.
    pub namespace_token: String,
    /// Name of the namespace.
    pub name: String,
    /// Description of the namespace.
    pub description: String,
    /// Whether the namespace accepts names from any account.
    pub open: bool,
    /// Creation time, in milliseconds since the Unix epoch.
    pub created_at: i64,
    /// Last update time, in milliseconds since the Unix epoch.
    pub updated_at: i64,
}

/// Request to create an organization (`POST /api/v2/organization`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateOrganizationRequest {
    /// Description of the organization.
    pub description: String,
}

/// Response with the token of a freshly created organization.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CreateOrganizationResponse {
    /// Token of the created organization.
    pub organization_token: String,
}

/// Request to delete an organization (`DELETE /api/v2/organization`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteOrganizationRequest {
    /// Token of the organization to delete.
    pub organization_token: String,
}

/// Request to add a member to an organization
/// (`POST /api/v2/organization/add`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddOrganizationMemberRequest {
    /// Token of the organization.
    pub organization_token: String,
    /// Email address of the account to add.
    pub email: String,
    /// Whether the new member administers the organization.
    pub admin: bool,
}

/// Request to list the members of an organization
/// (`POST /api/v2/organization/list`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListOrganizationMembersRequest {
    /// Token of the organization.
    pub organization_token: String,
}

/// Request to remove a member from an organization
/// (`POST /api/v2/organization/remove`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoveOrganizationMemberRequest {
    /// Token of the organization.
    pub organization_token: String,
    /// Email address of the member to remove.
    pub email: String,
}

/// An organization as listed by the admin API (`GET /api/v2/organizations`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Organization {
    /// Token of the organization.
    pub organization_token: String,
    /// Description of the organization.
    pub description: String,
}

/// Response of `GET /api/v2/organizations` (`listOrganizations`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ListOrganizationsResponse {
    /// Known organizations.
    pub organizations: Vec<Organization>,
}

/// Request to list the limit classes (`POST /api/v2/limit-class/list`).
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListLimitClassesRequest {
    /// Case-insensitive substring match on the label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// A limit class constraining an account (`limitClass`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LimitClass {
    /// Numeric identifier of the limit class.
    pub id: i64,
    /// Label of the limit class.
    pub label: String,
    /// Backend mode the limit class applies to.
    pub backend_mode: String,
    /// Maximum number of environments (`-1` for unlimited).
    pub environments: i64,
    /// Maximum number of shares (`-1` for unlimited).
    pub shares: i64,
    /// Maximum number of reserved shares (`-1` for unlimited).
    pub reserved_shares: i64,
    /// Maximum number of unique names (`-1` for unlimited).
    pub unique_names: i64,
    /// Maximum number of share frontends (`-1` for unlimited).
    pub share_frontends: i64,
    /// Period the bandwidth limits apply to, in minutes.
    pub period_minutes: i64,
    /// Maximum received bytes per period (`-1` for unlimited).
    pub rx_bytes: i64,
    /// Maximum transmitted bytes per period (`-1` for unlimited).
    pub tx_bytes: i64,
    /// Maximum total bytes per period (`-1` for unlimited).
    pub total_bytes: i64,
    /// Action taken when a limit is hit (`warn` or `limit`).
    pub limit_action: String,
    /// Creation time, in milliseconds since the Unix epoch.
    pub created_at: i64,
    /// Last update time, in milliseconds since the Unix epoch.
    pub updated_at: i64,
}

/// Request to apply or remove limit classes on an account
/// (`POST`/`DELETE /api/v2/applied-limit-class`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyLimitClassesRequest {
    /// Email address of the account.
    pub email: String,
    /// Numeric identifiers of the limit classes.
    pub limit_class_ids: Vec<i64>,
}

/// Request to list the limit classes applied to an account
/// (`POST /api/v2/applied-limit-class/list`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListAppliedLimitClassesRequest {
    /// Email address of the account.
    pub email: String,
}

/// Response of `GET /api/v2/skip-interstitial-grant`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct GetSkipInterstitialGrantResponse {
    /// Email address of the account.
    pub email: String,
    /// Whether the account skips the interstitial.
    pub granted: bool,
}

/// Single-field request bodies of the skip-interstitial endpoints.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct SkipInterstitialRequest<'a> {
    email: &'a str,
}

/// Query parameter of `GET /api/v2/skip-interstitial-grant`.
#[derive(Debug, Clone, Serialize)]
struct SkipInterstitialParams<'a> {
    email: &'a str,
}

/// Controller administration: accounts, frontends, identities, namespaces,
/// organizations, invite tokens, limit classes and interstitial grants.
///
/// These calls require an admin token, i.e. a client created with the
/// controller admin token.
///
/// Access these through [`ZrokClient::admin`](crate::ZrokClient::admin).
#[derive(Clone, Debug)]
pub struct AdminApi {
    pub(crate) client: ZrokClient,
}

impl AdminApi {
    pub(crate) fn new(client: ZrokClient) -> Self {
        Self { client }
    }

    /// Creates an account (`POST /api/v2/account`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the account already exists.
    pub async fn create_account(
        &self,
        body: &CreateAccountRequest,
    ) -> Result<CreateAccountResponse> {
        self.client
            .send(reqwest::Method::POST, "account", body)
            .await
    }

    /// Updates the password of an account (`PATCH /api/v2/account`).
    ///
    /// # Errors
    ///
    /// Returns an error if the account is unknown.
    pub async fn update_account_password(&self, body: &UpdateAccountPasswordRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::PATCH, "account", body)
            .await
    }

    /// Deletes an account (`DELETE /api/v2/account`).
    ///
    /// # Errors
    ///
    /// Returns an error if the account is unknown.
    pub async fn delete_account(&self, email: impl Into<String>) -> Result<()> {
        self.client
            .send_empty(
                reqwest::Method::DELETE,
                "account",
                &DeleteAccountRequest {
                    email: email.into(),
                },
            )
            .await
    }

    /// Creates a frontend (`POST /api/v2/frontend`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the identity is unknown.
    pub async fn create_frontend(
        &self,
        body: &CreateFrontendRequest,
    ) -> Result<CreateFrontendResponse> {
        self.client
            .send(reqwest::Method::POST, "frontend", body)
            .await
    }

    /// Updates a frontend (`PATCH /api/v2/frontend`).
    ///
    /// # Errors
    ///
    /// Returns an error if the frontend is unknown.
    pub async fn update_frontend(&self, body: &UpdateFrontendRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::PATCH, "frontend", body)
            .await
    }

    /// Deletes a frontend (`DELETE /api/v2/frontend`).
    ///
    /// # Errors
    ///
    /// Returns an error if the frontend is unknown.
    pub async fn delete_frontend(&self, frontend_token: impl Into<String>) -> Result<()> {
        self.client
            .send_empty(
                reqwest::Method::DELETE,
                "frontend",
                &DeleteFrontendRequest {
                    frontend_token: frontend_token.into(),
                },
            )
            .await
    }

    /// Grants a frontend to an account (`POST /api/v2/frontend/grant`).
    ///
    /// # Errors
    ///
    /// Returns an error if the frontend or the account is unknown.
    pub async fn add_frontend_grant(&self, body: &AddFrontendGrantRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::POST, "frontend/grant", body)
            .await
    }

    /// Removes a frontend grant (`DELETE /api/v2/frontend/grant`).
    ///
    /// # Errors
    ///
    /// Returns an error if the frontend or the account is unknown.
    pub async fn delete_frontend_grant(&self, body: &DeleteFrontendGrantRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::DELETE, "frontend/grant", body)
            .await
    }

    /// Lists the namespaces mapped to a frontend
    /// (`GET /api/v2/frontend/namespace/mapping/{frontendToken}`).
    ///
    /// # Errors
    ///
    /// Returns an error if the frontend is unknown.
    pub async fn list_frontend_namespace_mappings(
        &self,
        frontend_token: &str,
    ) -> Result<Vec<FrontendNamespaceMapping>> {
        self.client
            .get(&format!("frontend/namespace/mapping/{frontend_token}"))
            .await
    }

    /// Lists all frontends (`GET /api/v2/frontends`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn list_frontends(&self) -> Result<Vec<AdminFrontend>> {
        self.client.get("frontends").await
    }

    /// Creates a ziti identity (`POST /api/v2/identity`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn create_identity(&self, name: impl Into<String>) -> Result<CreateIdentityResponse> {
        self.client
            .send(
                reqwest::Method::POST,
                "identity",
                &CreateIdentityRequest { name: name.into() },
            )
            .await
    }

    /// Deletes a ziti identity (`DELETE /api/v2/identity`).
    ///
    /// # Errors
    ///
    /// Returns an error if the identity is unknown.
    pub async fn delete_identity(&self, z_id: impl Into<String>) -> Result<()> {
        self.client
            .send_empty(
                reqwest::Method::DELETE,
                "identity",
                &DeleteIdentityRequest { z_id: z_id.into() },
            )
            .await
    }

    /// Generates invite tokens (`POST /api/v2/invite/token/generate`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn invite_token_generate(&self, body: &InviteTokenGenerateRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::POST, "invite/token/generate", body)
            .await
    }

    /// Creates a namespace (`POST /api/v2/namespace`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the namespace already exists.
    pub async fn create_namespace(
        &self,
        body: &CreateNamespaceRequest,
    ) -> Result<CreateNamespaceResponse> {
        self.client
            .send(reqwest::Method::POST, "namespace", body)
            .await
    }

    /// Updates a namespace (`PATCH /api/v2/namespace`).
    ///
    /// # Errors
    ///
    /// Returns an error if the namespace is unknown.
    pub async fn update_namespace(&self, body: &UpdateNamespaceRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::PATCH, "namespace", body)
            .await
    }

    /// Deletes a namespace (`DELETE /api/v2/namespace`).
    ///
    /// # Errors
    ///
    /// Returns an error if the namespace is unknown.
    pub async fn delete_namespace(&self, namespace_token: impl Into<String>) -> Result<()> {
        self.client
            .send_empty(
                reqwest::Method::DELETE,
                "namespace",
                &DeleteNamespaceRequest {
                    namespace_token: namespace_token.into(),
                },
            )
            .await
    }

    /// Maps a namespace to a frontend
    /// (`POST /api/v2/namespace/frontend/mapping`).
    ///
    /// # Errors
    ///
    /// Returns an error if the namespace or the frontend is unknown.
    pub async fn add_namespace_frontend_mapping(
        &self,
        body: &AddNamespaceFrontendMappingRequest,
    ) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::POST, "namespace/frontend/mapping", body)
            .await
    }

    /// Removes a namespace frontend mapping
    /// (`DELETE /api/v2/namespace/frontend/mapping`).
    ///
    /// # Errors
    ///
    /// Returns an error if the mapping is unknown.
    pub async fn remove_namespace_frontend_mapping(
        &self,
        body: &RemoveNamespaceFrontendMappingRequest,
    ) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::DELETE, "namespace/frontend/mapping", body)
            .await
    }

    /// Lists the frontends mapped to a namespace
    /// (`GET /api/v2/namespace/frontend/mapping/{namespaceToken}`).
    ///
    /// # Errors
    ///
    /// Returns an error if the namespace is unknown.
    pub async fn list_namespace_frontend_mappings(
        &self,
        namespace_token: &str,
    ) -> Result<Vec<NamespaceFrontendMapping>> {
        self.client
            .get(&format!("namespace/frontend/mapping/{namespace_token}"))
            .await
    }

    /// Grants a namespace to an account (`POST /api/v2/namespace/grant`).
    ///
    /// # Errors
    ///
    /// Returns an error if the namespace or the account is unknown.
    pub async fn add_namespace_grant(&self, body: &AddNamespaceGrantRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::POST, "namespace/grant", body)
            .await
    }

    /// Removes a namespace grant (`DELETE /api/v2/namespace/grant`).
    ///
    /// # Errors
    ///
    /// Returns an error if the namespace or the account is unknown.
    pub async fn remove_namespace_grant(&self, body: &RemoveNamespaceGrantRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::DELETE, "namespace/grant", body)
            .await
    }

    /// Looks a share name up in a namespace
    /// (`GET /api/v2/name/{namespaceToken}/{name}`).
    ///
    /// # Errors
    ///
    /// Returns an error if the name is unknown.
    pub async fn get_name(&self, namespace_token: &str, name: &str) -> Result<GetNameResponse> {
        self.client
            .get(&format!("name/{namespace_token}/{name}"))
            .await
    }

    /// Lists all namespaces (`GET /api/v2/namespaces`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn list_namespaces(&self) -> Result<Vec<AdminNamespace>> {
        self.client.get("namespaces").await
    }

    /// Creates an organization (`POST /api/v2/organization`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn create_organization(
        &self,
        body: &CreateOrganizationRequest,
    ) -> Result<CreateOrganizationResponse> {
        self.client
            .send(reqwest::Method::POST, "organization", body)
            .await
    }

    /// Deletes an organization (`DELETE /api/v2/organization`).
    ///
    /// # Errors
    ///
    /// Returns an error if the organization is unknown.
    pub async fn delete_organization(&self, organization_token: impl Into<String>) -> Result<()> {
        self.client
            .send_empty(
                reqwest::Method::DELETE,
                "organization",
                &DeleteOrganizationRequest {
                    organization_token: organization_token.into(),
                },
            )
            .await
    }

    /// Adds a member to an organization (`POST /api/v2/organization/add`).
    ///
    /// # Errors
    ///
    /// Returns an error if the organization or the member account is unknown.
    pub async fn add_organization_member(&self, body: &AddOrganizationMemberRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::POST, "organization/add", body)
            .await
    }

    /// Lists the members of an organization
    /// (`POST /api/v2/organization/list`).
    ///
    /// # Errors
    ///
    /// Returns an error if the organization is unknown.
    pub async fn list_organization_members(
        &self,
        body: &ListOrganizationMembersRequest,
    ) -> Result<crate::api::metadata::ListOrganizationMembersResponse> {
        self.client
            .send(reqwest::Method::POST, "organization/list", body)
            .await
    }

    /// Removes a member from an organization
    /// (`POST /api/v2/organization/remove`).
    ///
    /// # Errors
    ///
    /// Returns an error if the organization or the member is unknown.
    pub async fn remove_organization_member(
        &self,
        body: &RemoveOrganizationMemberRequest,
    ) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::POST, "organization/remove", body)
            .await
    }

    /// Lists all organizations (`GET /api/v2/organizations`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn list_organizations(&self) -> Result<ListOrganizationsResponse> {
        self.client.get("organizations").await
    }

    /// Lists the limit classes (`POST /api/v2/limit-class/list`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn list_limit_classes(
        &self,
        body: &ListLimitClassesRequest,
    ) -> Result<Vec<LimitClass>> {
        self.client
            .send(reqwest::Method::POST, "limit-class/list", body)
            .await
    }

    /// Applies limit classes to an account (`POST /api/v2/applied-limit-class`).
    ///
    /// # Errors
    ///
    /// Returns an error if the account or a limit class is unknown.
    pub async fn apply_limit_classes(&self, body: &ApplyLimitClassesRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::POST, "applied-limit-class", body)
            .await
    }

    /// Removes applied limit classes from an account
    /// (`DELETE /api/v2/applied-limit-class`).
    ///
    /// # Errors
    ///
    /// Returns an error if the account or a limit class is unknown.
    pub async fn remove_applied_limit_classes(
        &self,
        body: &ApplyLimitClassesRequest,
    ) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::DELETE, "applied-limit-class", body)
            .await
    }

    /// Lists the limit classes applied to an account
    /// (`POST /api/v2/applied-limit-class/list`).
    ///
    /// # Errors
    ///
    /// Returns an error if the account is unknown.
    pub async fn list_applied_limit_classes(
        &self,
        email: impl Into<String>,
    ) -> Result<Vec<LimitClass>> {
        self.client
            .send(
                reqwest::Method::POST,
                "applied-limit-class/list",
                &ListAppliedLimitClassesRequest {
                    email: email.into(),
                },
            )
            .await
    }

    /// Returns whether an account skips the interstitial
    /// (`GET /api/v2/skip-interstitial-grant`).
    ///
    /// # Errors
    ///
    /// Returns an error if the account is unknown.
    pub async fn get_skip_interstitial_grant(
        &self,
        email: &str,
    ) -> Result<GetSkipInterstitialGrantResponse> {
        self.client
            .get_query("skip-interstitial-grant", &SkipInterstitialParams { email })
            .await
    }

    /// Grants the interstitial skip to an account
    /// (`POST /api/v2/skip-interstitial-grant`).
    ///
    /// # Errors
    ///
    /// Returns an error if the account is unknown.
    pub async fn grant_skip_interstitial(&self, email: impl Into<String>) -> Result<()> {
        self.client
            .send_empty(
                reqwest::Method::POST,
                "skip-interstitial-grant",
                &SkipInterstitialRequest {
                    email: &email.into(),
                },
            )
            .await
    }

    /// Revokes the interstitial skip of an account
    /// (`DELETE /api/v2/skip-interstitial-grant`).
    ///
    /// # Errors
    ///
    /// Returns an error if the account is unknown.
    pub async fn revoke_skip_interstitial(&self, email: impl Into<String>) -> Result<()> {
        self.client
            .send_empty(
                reqwest::Method::DELETE,
                "skip-interstitial-grant",
                &SkipInterstitialRequest {
                    email: &email.into(),
                },
            )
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
            .with_token("admin-token")
    }

    #[tokio::test]
    async fn create_account_returns_the_account_token() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/account")
                .json_body(serde_json::json!({ "email": "dev@example.com", "password": "secret" }));
            then.status(201)
                .json_body(serde_json::json!({ "accountToken": "fresh-token" }));
        });

        let response = test_client(&server)
            .admin()
            .create_account(&CreateAccountRequest {
                email: "dev@example.com".to_string(),
                password: "secret".to_string(),
            })
            .await
            .expect("create account response");
        assert_eq!(response.account_token, "fresh-token");
        mock.assert();
    }

    #[tokio::test]
    async fn create_frontend_sends_snake_case_fields() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/frontend")
                .json_body(serde_json::json!({
                    "zId": "zid-1234",
                    "url_template": "https://{svcName}.example.com",
                    "public_name": "frontend-1",
                    "permissionMode": "open",
                    "dynamic": false
                }));
            then.status(201)
                .json_body(serde_json::json!({ "frontendToken": "fe-1234" }));
        });

        let response = test_client(&server)
            .admin()
            .create_frontend(&CreateFrontendRequest {
                z_id: "zid-1234".to_string(),
                url_template: "https://{svcName}.example.com".to_string(),
                public_name: "frontend-1".to_string(),
                permission_mode: Some(PermissionMode::Open),
                dynamic: Some(false),
            })
            .await
            .expect("create frontend response");
        assert_eq!(response.frontend_token, "fe-1234");
        mock.assert();
    }

    #[tokio::test]
    async fn update_frontend_sends_camel_case_fields() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(PATCH)
                .path("/api/v2/frontend")
                .json_body(serde_json::json!({
                    "frontendToken": "fe-1234",
                    "publicName": "frontend-2",
                    "urlTemplate": "https://{svcName}.example.org",
                    "dynamic": true,
                    "dynamicSet": true
                }));
            then.status(200).body("");
        });

        test_client(&server)
            .admin()
            .update_frontend(&UpdateFrontendRequest {
                frontend_token: "fe-1234".to_string(),
                public_name: Some("frontend-2".to_string()),
                url_template: Some("https://{svcName}.example.org".to_string()),
                dynamic: Some(true),
                dynamic_set: Some(true),
            })
            .await
            .expect("update succeeds");
        mock.assert();
    }

    #[tokio::test]
    async fn list_frontends_decodes_the_collection() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET).path("/api/v2/frontends");
            then.status(200).json_body(serde_json::json!([
                {
                    "frontendToken": "fe-1234",
                    "zId": "zid-1234",
                    "urlTemplate": "https://{svcName}.example.com",
                    "publicName": "frontend-1",
                    "permissionMode": "open",
                    "dynamic": false,
                    "createdAt": 1_764_900_000,
                    "updatedAt": 1_764_900_100
                }
            ]));
        });

        let frontends = test_client(&server)
            .admin()
            .list_frontends()
            .await
            .expect("frontends");
        assert_eq!(frontends.len(), 1);
        assert_eq!(frontends[0].frontend_token, "fe-1234");
        assert_eq!(frontends[0].url_template, "https://{svcName}.example.com");
        assert_eq!(frontends[0].public_name, "frontend-1");
        mock.assert();
    }

    #[tokio::test]
    async fn invite_token_generate_sends_the_tokens() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/invite/token/generate")
                .json_body(serde_json::json!({ "inviteTokens": ["invite-1", "invite-2"] }));
            then.status(201).body("");
        });

        test_client(&server)
            .admin()
            .invite_token_generate(&InviteTokenGenerateRequest {
                invite_tokens: vec!["invite-1".to_string(), "invite-2".to_string()],
            })
            .await
            .expect("tokens generated");
        mock.assert();
    }

    #[tokio::test]
    async fn list_limit_classes_decodes_the_limits() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/limit-class/list")
                .json_body(serde_json::json!({ "label": "free" }));
            then.status(200).json_body(serde_json::json!([
                {
                    "id": 7,
                    "label": "free",
                    "backendMode": "proxy",
                    "environments": 2,
                    "shares": 5,
                    "reservedShares": 1,
                    "uniqueNames": 3,
                    "shareFrontends": 4,
                    "periodMinutes": 1440,
                    "rxBytes": 1_000_000,
                    "txBytes": 2_000_000,
                    "totalBytes": 3_000_000,
                    "limitAction": "limit",
                    "createdAt": 1_764_900_000,
                    "updatedAt": 1_764_900_100
                }
            ]));
        });

        let classes = test_client(&server)
            .admin()
            .list_limit_classes(&ListLimitClassesRequest {
                label: Some("free".to_string()),
            })
            .await
            .expect("limit classes");
        assert_eq!(classes.len(), 1);
        assert_eq!(classes[0].id, 7);
        assert_eq!(classes[0].shares, 5);
        assert_eq!(classes[0].total_bytes, 3_000_000);
        mock.assert();
    }

    #[tokio::test]
    async fn apply_and_remove_limit_classes() {
        let server = MockServer::start();
        let apply_mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/applied-limit-class")
                .json_body(serde_json::json!({ "email": "dev@example.com", "limitClassIds": [7] }));
            then.status(200).body("");
        });
        let remove_mock = server.mock(|when, then| {
            when.method(DELETE)
                .path("/api/v2/applied-limit-class")
                .json_body(serde_json::json!({ "email": "dev@example.com", "limitClassIds": [7] }));
            then.status(200).body("");
        });

        let admin = test_client(&server).admin();
        admin
            .apply_limit_classes(&ApplyLimitClassesRequest {
                email: "dev@example.com".to_string(),
                limit_class_ids: vec![7],
            })
            .await
            .expect("apply succeeds");
        admin
            .remove_applied_limit_classes(&ApplyLimitClassesRequest {
                email: "dev@example.com".to_string(),
                limit_class_ids: vec![7],
            })
            .await
            .expect("remove succeeds");
        apply_mock.assert();
        remove_mock.assert();
    }

    #[tokio::test]
    async fn skip_interstitial_grant_round_trip() {
        let server = MockServer::start();
        let get_mock = server.mock(|when, then| {
            when.method(GET)
                .path("/api/v2/skip-interstitial-grant")
                .query_param("email", "dev@example.com");
            then.status(200)
                .json_body(serde_json::json!({ "email": "dev@example.com", "granted": true }));
        });
        let grant_mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/skip-interstitial-grant")
                .json_body(serde_json::json!({ "email": "dev@example.com" }));
            then.status(200).body("");
        });
        let revoke_mock = server.mock(|when, then| {
            when.method(DELETE)
                .path("/api/v2/skip-interstitial-grant")
                .json_body(serde_json::json!({ "email": "dev@example.com" }));
            then.status(200).body("");
        });

        let admin = test_client(&server).admin();
        let grant = admin
            .get_skip_interstitial_grant("dev@example.com")
            .await
            .expect("grant status");
        assert!(grant.granted);
        admin
            .grant_skip_interstitial("dev@example.com")
            .await
            .expect("grant succeeds");
        admin
            .revoke_skip_interstitial("dev@example.com")
            .await
            .expect("revoke succeeds");
        get_mock.assert();
        grant_mock.assert();
        revoke_mock.assert();
    }

    #[tokio::test]
    async fn organization_member_management() {
        let server = MockServer::start();
        let add_mock = server.mock(|when, then| {
            when.method(POST).path("/api/v2/organization/add").json_body(
                serde_json::json!({ "organizationToken": "org-1", "email": "dev@example.com", "admin": false }),
            );
            then.status(201).body("");
        });
        let list_mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/organization/list")
                .json_body(serde_json::json!({ "organizationToken": "org-1" }));
            then.status(200)
                .json_body(serde_json::json!({ "members": [ { "email": "dev@example.com", "admin": false } ] }));
        });

        let admin = test_client(&server).admin();
        admin
            .add_organization_member(&AddOrganizationMemberRequest {
                organization_token: "org-1".to_string(),
                email: "dev@example.com".to_string(),
                admin: false,
            })
            .await
            .expect("member added");
        let members = admin
            .list_organization_members(&ListOrganizationMembersRequest {
                organization_token: "org-1".to_string(),
            })
            .await
            .expect("members");
        assert_eq!(members.members[0].email, "dev@example.com");
        add_mock.assert();
        list_mock.assert();
    }

    #[tokio::test]
    async fn get_name_look_up_by_namespace_and_name() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET).path("/api/v2/name/ns-1/demo");
            then.status(200).json_body(serde_json::json!({
                "namespaceToken": "ns-1",
                "namespaceName": "team",
                "name": "demo",
                "accountEmail": "dev@example.com",
                "shareToken": "shr-1234",
                "reserved": true,
                "createdAt": 1_764_900_000
            }));
        });

        let name = test_client(&server)
            .admin()
            .get_name("ns-1", "demo")
            .await
            .expect("name");
        assert_eq!(name.name, "demo");
        assert_eq!(name.account_email, "dev@example.com");
        assert!(name.reserved);
        mock.assert();
    }
}
