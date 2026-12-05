//! Error types for the zrok API client.

/// Result alias for SDK operations.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Errors returned by the zrok API client.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The controller endpoint could not be parsed as a valid URL.
    #[error("invalid controller endpoint: {0}")]
    InvalidEndpoint(String),

    /// The HTTP request failed at the transport level (DNS, connect, TLS, timeout, ...).
    #[error("http request failed: {0}")]
    Http(#[from] reqwest::Error),

    /// The response body did not match the expected schema.
    #[error("failed to decode response body: {0}")]
    Decode(#[from] serde_json::Error),

    /// A typed response was expected, but the controller returned an empty body.
    #[error("unexpected empty response body")]
    EmptyResponse,

    /// The controller rejected the request with a non-success HTTP status.
    #[error("zrok api error ({status}): {message}")]
    Api {
        /// HTTP status code returned by the controller.
        status: reqwest::StatusCode,
        /// Machine-readable error code reported by the controller, when present.
        code: Option<i64>,
        /// Human-readable error message reported by the controller.
        message: String,
    },
}

impl Error {
    /// Returns the HTTP status code of the error response when the controller
    /// rejected the request with a non-success status.
    #[must_use]
    pub fn status(&self) -> Option<reqwest::StatusCode> {
        match self {
            Error::Api { status, .. } => Some(*status),
            _ => None,
        }
    }

    /// Returns `true` when the controller rejected the request with an HTTP status.
    #[must_use]
    pub fn is_api_error(&self) -> bool {
        matches!(self, Error::Api { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_error_carries_status() {
        let error = Error::Api {
            status: reqwest::StatusCode::UNAUTHORIZED,
            code: Some(401),
            message: "unauthenticated for invalid credentials".to_string(),
        };
        assert_eq!(error.status(), Some(reqwest::StatusCode::UNAUTHORIZED));
        assert!(error.is_api_error());
        assert!(error.to_string().contains("unauthenticated"));
    }
}
