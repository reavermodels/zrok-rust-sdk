//! Environment API operations.

use crate::client::ZrokClient;

/// Environment lifecycle operations: `enable` and `disable`.
#[derive(Clone, Debug)]
pub struct EnvironmentApi {
    pub(crate) client: ZrokClient,
}

impl EnvironmentApi {
    pub(crate) fn new(client: ZrokClient) -> Self {
        Self { client }
    }
}
