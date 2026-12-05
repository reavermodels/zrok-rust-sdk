//! Metadata API operations.

use serde::{Deserialize, Serialize};

use crate::client::ZrokClient;
use crate::error::Result;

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

/// Metadata operations: configuration, overview, account and environment
/// details, share/access/environment listings, metrics and sparklines.
#[derive(Clone, Debug)]
pub struct MetadataApi {
    pub(crate) client: ZrokClient,
}

impl MetadataApi {
    pub(crate) fn new(client: ZrokClient) -> Self {
        Self { client }
    }

    /// Returns the public configuration of the controller (`GET /api/v2/configuration`).
    ///
    /// This call does not require authentication.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the controller rejects it.
    pub async fn configuration(&self) -> Result<Configuration> {
        self.client.get("configuration").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use httpmock::prelude::*;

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
}
