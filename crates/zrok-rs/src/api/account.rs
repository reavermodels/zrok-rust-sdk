//! Account API operations.

use crate::client::ZrokClient;

/// Account operations: invitations, login, registration and password management.
///
/// See `specs/src/account.yml` in the zrok repository for the API definition.
#[derive(Clone, Debug)]
pub struct AccountApi {
    pub(crate) client: ZrokClient,
}

impl AccountApi {
    pub(crate) fn new(client: ZrokClient) -> Self {
        Self { client }
    }
}
