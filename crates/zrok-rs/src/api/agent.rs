//! Agent API operations.

use crate::client::ZrokClient;

/// Remote agent operations: enrollment, ping, remote shares and accesses,
/// status and health checks executed by the agent of an environment.
#[derive(Clone, Debug)]
pub struct AgentApi {
    pub(crate) client: ZrokClient,
}

impl AgentApi {
    pub(crate) fn new(client: ZrokClient) -> Self {
        Self { client }
    }
}
