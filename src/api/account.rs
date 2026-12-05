//! Account API operations.

use serde::{Deserialize, Serialize};

use crate::client::ZrokClient;
use crate::error::Result;

/// Request to change the account password (`POST /api/v2/changePassword`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangePasswordRequest {
    /// Email address of the account.
    pub email: String,
    /// Current password.
    pub old_password: String,
    /// New password.
    pub new_password: String,
}

/// Invitation request (`POST /api/v2/invite`).
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InviteRequest {
    /// Email address to invite.
    pub email: String,
    /// Invite token, required by services configured with
    /// [`requires_invite_token`](crate::api::metadata::Configuration::requires_invite_token).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invite_token: Option<String>,
}

/// Login request (`POST /api/v2/login`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginRequest {
    /// Email address of the account.
    pub email: String,
    /// Password of the account.
    pub password: String,
}

/// Request to regenerate the account token (`POST /api/v2/regenerateAccountToken`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RegenerateAccountTokenRequest {
    /// Email address of the account.
    pub email_address: String,
}

/// Response with the regenerated account token.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RegenerateAccountTokenResponse {
    /// The new account token.
    pub account_token: String,
}

/// Registration request (`POST /api/v2/register`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterRequest {
    /// Registration token received by email after an invitation.
    pub register_token: String,
    /// New password for the account.
    pub password: String,
}

/// Response with the account token of the freshly registered account.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RegisterResponse {
    /// The account token used to authenticate API calls.
    pub account_token: String,
}

/// Password reset request (`POST /api/v2/resetPassword`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResetPasswordRequest {
    /// Reset token received by email.
    pub reset_token: String,
    /// New password for the account.
    pub password: String,
}

/// Password reset request creation (`POST /api/v2/resetPasswordRequest`).
///
/// Named after the `resetPasswordRequest` operation to match the generated
/// clients of the official SDKs.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResetPasswordRequestRequest {
    /// Email address of the account.
    pub email_address: String,
}

/// Registration token verification request (`POST /api/v2/verify`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyRequest {
    /// Registration token received by email.
    pub register_token: String,
}

/// Response with the email address of a registration token.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct VerifyResponse {
    /// Email address the registration token was issued to.
    pub email: String,
}

/// Account operations: invitations, login, registration and password management.
///
/// Access these through [`ZrokClient::account`](crate::ZrokClient::account).
#[derive(Clone, Debug)]
pub struct AccountApi {
    pub(crate) client: ZrokClient,
}

impl AccountApi {
    pub(crate) fn new(client: ZrokClient) -> Self {
        Self { client }
    }

    /// Changes the password of an authenticated account
    /// (`POST /api/v2/changePassword`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the old password is wrong.
    pub async fn change_password(&self, body: &ChangePasswordRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::POST, "changePassword", body)
            .await
    }

    /// Invites a new account (`POST /api/v2/invite`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails, the invitation already exists
    /// or the service requires an invite token that was not provided.
    pub async fn invite(&self, body: &InviteRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::POST, "invite", body)
            .await
    }

    /// Logs in with email and password (`POST /api/v2/login`).
    ///
    /// Returns the account token, which can be used with
    /// [`ZrokClient::with_token`](crate::ZrokClient::with_token).
    ///
    /// # Errors
    ///
    /// Returns an error if the credentials are invalid.
    pub async fn login(&self, body: &LoginRequest) -> Result<String> {
        self.client.send(reqwest::Method::POST, "login", body).await
    }

    /// Regenerates the account token of an authenticated account
    /// (`POST /api/v2/regenerateAccountToken`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the account is unknown.
    pub async fn regenerate_account_token(
        &self,
        body: &RegenerateAccountTokenRequest,
    ) -> Result<RegenerateAccountTokenResponse> {
        self.client
            .send(reqwest::Method::POST, "regenerateAccountToken", body)
            .await
    }

    /// Registers a new account from a registration token
    /// (`POST /api/v2/register`).
    ///
    /// # Errors
    ///
    /// Returns an error if the registration token is unknown or expired.
    pub async fn register(&self, body: &RegisterRequest) -> Result<RegisterResponse> {
        self.client
            .send(reqwest::Method::POST, "register", body)
            .await
    }

    /// Resets the account password from a reset token
    /// (`POST /api/v2/resetPassword`).
    ///
    /// # Errors
    ///
    /// Returns an error if the reset token is unknown or expired.
    pub async fn reset_password(&self, body: &ResetPasswordRequest) -> Result<()> {
        self.client
            .send_empty(reqwest::Method::POST, "resetPassword", body)
            .await
    }

    /// Requests a password reset email for an account
    /// (`POST /api/v2/resetPasswordRequest`).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn reset_password_request(&self, email: impl Into<String>) -> Result<()> {
        self.client
            .send_empty(
                reqwest::Method::POST,
                "resetPasswordRequest",
                &ResetPasswordRequestRequest {
                    email_address: email.into(),
                },
            )
            .await
    }

    /// Verifies a registration token before registering
    /// (`POST /api/v2/verify`).
    ///
    /// Returns the email address the token was issued to.
    ///
    /// # Errors
    ///
    /// Returns an error if the registration token is unknown.
    pub async fn verify(&self, register_token: impl Into<String>) -> Result<VerifyResponse> {
        self.client
            .send(
                reqwest::Method::POST,
                "verify",
                &VerifyRequest {
                    register_token: register_token.into(),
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
            .with_token("token-123")
    }

    #[tokio::test]
    async fn invite_sends_optional_token() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST).path("/api/v2/invite").json_body(
                serde_json::json!({ "email": "dev@example.com", "inviteToken": "tok-1" }),
            );
            then.status(201).body("");
        });

        test_client(&server)
            .account()
            .invite(&InviteRequest {
                email: "dev@example.com".to_string(),
                invite_token: Some("tok-1".to_string()),
            })
            .await
            .expect("invite succeeds");
        mock.assert();
    }

    #[tokio::test]
    async fn login_returns_the_account_token() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/login")
                .json_body(serde_json::json!({ "email": "dev@example.com", "password": "secret" }));
            then.status(200)
                .json_body(serde_json::json!("account-token"));
        });

        let token = test_client(&server)
            .account()
            .login(&LoginRequest {
                email: "dev@example.com".to_string(),
                password: "secret".to_string(),
            })
            .await
            .expect("login response");
        assert_eq!(token, "account-token");
        mock.assert();
    }

    #[tokio::test]
    async fn register_returns_the_account_token() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST).path("/api/v2/register").json_body(
                serde_json::json!({ "registerToken": "reg-1", "password": "new-secret" }),
            );
            then.status(200)
                .json_body(serde_json::json!({ "accountToken": "fresh-token" }));
        });

        let response = test_client(&server)
            .account()
            .register(&RegisterRequest {
                register_token: "reg-1".to_string(),
                password: "new-secret".to_string(),
            })
            .await
            .expect("register response");
        assert_eq!(response.account_token, "fresh-token");
        mock.assert();
    }

    #[tokio::test]
    async fn verify_returns_the_token_email() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/verify")
                .json_body(serde_json::json!({ "registerToken": "reg-1" }));
            then.status(200)
                .json_body(serde_json::json!({ "email": "dev@example.com" }));
        });

        let response = test_client(&server)
            .account()
            .verify("reg-1")
            .await
            .expect("verify response");
        assert_eq!(response.email, "dev@example.com");
        mock.assert();
    }

    #[tokio::test]
    async fn regenerate_account_token_sends_email_address() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/regenerateAccountToken")
                .json_body(serde_json::json!({ "emailAddress": "dev@example.com" }));
            then.status(200)
                .json_body(serde_json::json!({ "accountToken": "rotated-token" }));
        });

        let response = test_client(&server)
            .account()
            .regenerate_account_token(&RegenerateAccountTokenRequest {
                email_address: "dev@example.com".to_string(),
            })
            .await
            .expect("regenerate response");
        assert_eq!(response.account_token, "rotated-token");
        mock.assert();
    }

    #[tokio::test]
    async fn reset_password_request_sends_email_address() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/api/v2/resetPasswordRequest")
                .json_body(serde_json::json!({ "emailAddress": "dev@example.com" }));
            then.status(201).body("");
        });

        test_client(&server)
            .account()
            .reset_password_request("dev@example.com")
            .await
            .expect("reset request succeeds");
        mock.assert();
    }
}
