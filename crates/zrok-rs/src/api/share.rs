//! Share API operations.

use crate::client::ZrokClient;

/// Share operations: creating, updating and removing shares and private
/// accesses, plus named-share management.
#[derive(Clone, Debug)]
pub struct ShareApi {
    pub(crate) client: ZrokClient,
}

impl ShareApi {
    pub(crate) fn new(client: ZrokClient) -> Self {
        Self { client }
    }
}
