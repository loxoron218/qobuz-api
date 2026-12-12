//! Integration tests for authentication against the live Qobuz API.
//!
//! These tests read real credentials from a `.env` file and verify that
//! authentication actually works against the Qobuz API.
//!
//! **Tests FAIL if credentials are missing or wrong.** There is no silent skip.
//!
//! Setup: copy `.env.example` to `.env` and fill in your credentials, then:
//!
//! Run with `cargo nextest run --profile heavy --test live --features live-tests`.
//!
//! In CI without credentials, run `cargo nextest run` to run only unit tests and the mock
//! integration.

use qobuz_api::{
    api::service_state::QobuzApiService,
    errors::{
        CredentialStage::EnvFile,
        QobuzApiError::{self, CredentialsError},
    },
};

use crate::ensure_env_credentials;

/// User credentials loaded from the `.env` file.
#[derive(Debug)]
struct UserCredentials {
    /// Email address or username.
    email: Option<String>,
    /// Password.
    password: Option<String>,
    /// User ID for token-based authentication.
    user_id: Option<String>,
    /// User auth token for token-based authentication.
    user_auth_token: Option<String>,
}

/// Loads and validates user credentials from the environment.
///
/// # Returns
///
/// `Ok(UserCredentials)` with the loaded credentials.
fn require_user_credentials() -> Result<UserCredentials, QobuzApiError> {
    let env_map = ensure_env_credentials()?;

    Ok(UserCredentials {
        email: env_map
            .get("QOBUZ_EMAIL")
            .or_else(|| env_map.get("QOBUZ_USERNAME"))
            .cloned(),
        password: env_map.get("QOBUZ_PASSWORD").cloned(),
        user_id: env_map.get("QOBUZ_USER_ID").cloned(),
        user_auth_token: env_map.get("QOBUZ_USER_AUTH_TOKEN").cloned(),
    })
}

/// Ensures user credentials exist in the environment without loading them.
///
/// # Returns
///
/// `Ok(())` when usable credentials are present.
fn validate_credentials() -> Result<(), QobuzApiError> {
    let credentials = require_user_credentials()?;
    if credentials.email.is_none() && credentials.user_id.is_none() {
        return Err(CredentialsError {
            message: "no usable credentials found".to_string(),
            stage: EnvFile,
        });
    }
    Ok(())
}

/// Creates a `QobuzApiService` using `new()`, which auto-extracts app credentials from the web
/// player (or reads them from `.env` if present).
///
/// # Returns
///
/// A `QobuzApiService` instance.
fn create_service() -> Result<QobuzApiService, QobuzApiError> {
    QobuzApiService::new()
}

#[cfg(test)]
mod tests {
    use qobuz_api::errors::{
        CredentialStage::EnvFile,
        QobuzApiError::{
            self, ApiErrorResponse, AuthenticationError, CredentialsError,
            UnexpectedApiResponseError,
        },
    };

    use crate::{
        login::{create_service, require_user_credentials, validate_credentials},
        require,
    };

    #[test]
    fn live_email_password_login_succeeds() -> Result<(), QobuzApiError> {
        let creds = require_user_credentials()?;
        let (Some(email), Some(password)) = (&creds.email, &creds.password) else {
            return Err(CredentialsError {
                message: format!(
                    "This test requires QOBUZ_EMAIL (or QOBUZ_USERNAME) and QOBUZ_PASSWORD in \
                     .env. Alternatively, this test is not applicable to token-only auth setups: \
                     {:?} {:?}",
                    creds.email, creds.password
                ),
                stage: EnvFile,
            });
        };
        let mut service = create_service()?;
        service.login(email, password)?;
        let token = service.require_auth_token()?;
        require(!token.is_empty(), "Auth token should not be empty".into())?;
        Ok(())
    }

    #[test]
    fn live_email_password_wrong_credentials_fail() -> Result<(), QobuzApiError> {
        validate_credentials()?;
        let mut service = create_service()?;
        let result = service.login("nonexistent@example.com", "wrongpassword123");
        require(
            result.is_err(),
            format!("Login with wrong credentials should fail: {result:?}"),
        )?;
        let error = result.err().ok_or_else(|| UnexpectedApiResponseError {
            message: "live_email_password_wrong_credentials_fail expected error missing".into(),
            status: None,
        })?;
        require(
            matches!(error, ApiErrorResponse { .. } | AuthenticationError { .. }),
            format!(
                "Wrong credentials should return ApiErrorResponse or AuthenticationError, got: \
                 {error:?}"
            ),
        )?;
        Ok(())
    }

    #[test]
    fn live_token_login_succeeds() -> Result<(), QobuzApiError> {
        let creds = require_user_credentials()?;
        let (Some(user_id), Some(auth_token)) = (&creds.user_id, &creds.user_auth_token) else {
            return Err(CredentialsError {
                message: format!(
                    "This test requires QOBUZ_USER_ID and QOBUZ_USER_AUTH_TOKEN in .env. \
                     Alternatively, this test is not applicable to email/password-only auth \
                     setups: {:?} {:?}",
                    creds.user_id, creds.user_auth_token
                ),
                stage: EnvFile,
            });
        };
        let mut service = create_service()?;
        service.login_with_token(user_id, auth_token)?;
        let stored_token = service.require_auth_token()?;
        require(
            !stored_token.is_empty(),
            "Auth token should not be empty".into(),
        )?;
        Ok(())
    }

    #[test]
    fn live_env_auth_succeeds() -> Result<(), QobuzApiError> {
        validate_credentials()?;
        let mut service = create_service()?;
        service.authenticate_with_env()?;
        let token = service.require_auth_token()?;
        require(
            !token.is_empty(),
            "env auth token should not be empty".into(),
        )?;
        Ok(())
    }

    #[test]
    fn live_service_new_reads_env_and_authenticates() -> Result<(), QobuzApiError> {
        validate_credentials()?;
        let mut service = create_service()?;
        service.authenticate_with_env()?;
        let auth_token = service.require_auth_token()?;
        require(
            !auth_token.is_empty(),
            "service env auth token should not be empty".into(),
        )?;
        Ok(())
    }
}
