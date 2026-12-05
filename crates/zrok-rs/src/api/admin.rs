//! Admin API operations.

use crate::client::ZrokClient;

/// Controller administration: accounts, frontends, identities, namespaces,
/// organizations, invite tokens, limit classes and interstitial grants.
///
/// These calls require an admin token.
#[derive(Clone, Debug)]
pub struct AdminApi {
    pub(crate) client: ZrokClient,
}

impl AdminApi {
    pub(crate) fn new(client: ZrokClient) -> Self {
        Self { client }
    }
}
