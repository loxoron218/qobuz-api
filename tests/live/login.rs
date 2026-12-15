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
    use qobuz_api::errors::QobuzApiError::{ApiErrorResponse, AuthenticationError};

    use crate::login::{create_service, require_user_credentials, validate_credentials};

    fn verify_env_authentication() -> Option<()> {
        let res_1 = validate_credentials();
        assert!(
            res_1.is_ok(),
            "validate_credentials must succeed: {res_1:?}"
        );
        let res_2 = create_service();
        assert!(
            res_2.is_ok(),
            "verify_env_authentication create_service must succeed: {res_2:?}"
        );
        let Ok(mut service) = res_2 else {
            return None;
        };
        let res_3 = service.authenticate_with_env();
        assert!(
            res_3.is_ok(),
            "authenticate_with_env must succeed: {res_3:?}"
        );
        let res_4 = service.require_auth_token();
        assert!(res_4.is_ok(), "require_auth_token must succeed: {res_4:?}");
        let Ok(token) = res_4 else {
            return None;
        };
        assert!(!token.is_empty(), "Auth token should not be empty");
        Some(())
    }

    fn exercise_live_email_password_login_succeeds() -> Option<()> {
        let res_1 = require_user_credentials();
        assert!(
            res_1.is_ok(),
            "require_user_credentials must succeed: {res_1:?}"
        );
        let Ok(creds) = res_1 else {
            return None;
        };
        assert!(
            creds.email.is_some() && creds.password.is_some(),
            "This test requires QOBUZ_EMAIL (or QOBUZ_USERNAME) and QOBUZ_PASSWORD in .env. \
             Alternatively, this test is not applicable to token-only auth setups: {:?} {:?}",
            creds.email,
            creds.password
        );
        let (Some(email), Some(password)) = (&creds.email, &creds.password) else {
            return None;
        };
        let res_3 = create_service();
        assert!(
            res_3.is_ok(),
            "live_email_password_login_succeeds create_service must succeed: {res_3:?}"
        );
        let Ok(mut service) = res_3 else {
            return None;
        };
        let res_4 = service.login(email, password);
        assert!(res_4.is_ok(), "login must succeed: {res_4:?}");
        let res_5 = service.require_auth_token();
        assert!(res_5.is_ok(), "require_auth_token must succeed: {res_5:?}");
        let Ok(token) = res_5 else {
            return None;
        };
        assert!(!token.is_empty(), "Auth token should not be empty");
        Some(())
    }

    fn exercise_live_email_password_wrong_credentials_fail() -> Option<()> {
        let res_1 = validate_credentials();
        assert!(
            res_1.is_ok(),
            "validate_credentials must succeed: {res_1:?}"
        );
        let res_2 = create_service();
        assert!(
            res_2.is_ok(),
            "live_email_password_wrong_credentials_fail create_service must succeed: {res_2:?}"
        );
        let Ok(mut service) = res_2 else {
            return None;
        };
        let result = service.login("nonexistent@example.com", "wrongpassword123");
        assert!(
            result.is_err(),
            "{}",
            format!("Login with wrong credentials should fail: {result:?}")
        );
        let res_2 = result.err();
        assert!(
            res_2.is_some(),
            "live_email_password_wrong_credentials_fail expected error missing"
        );
        let error = res_2?;
        assert!(
            matches!(error, ApiErrorResponse { .. } | AuthenticationError { .. }),
            "{}",
            format!(
                "Wrong credentials should return ApiErrorResponse or AuthenticationError, got: \
                 {error:?}"
            )
        );
        Some(())
    }

    fn exercise_live_token_login_succeeds() -> Option<()> {
        let res_1 = require_user_credentials();
        assert!(
            res_1.is_ok(),
            "require_user_credentials must succeed: {res_1:?}"
        );
        let Ok(creds) = res_1 else {
            return None;
        };
        assert!(
            creds.user_id.is_some() && creds.user_auth_token.is_some(),
            "This test requires QOBUZ_USER_ID and QOBUZ_USER_AUTH_TOKEN in .env. Alternatively, \
             this test is not applicable to email/password-only auth setups: {:?} {:?}",
            creds.user_id,
            creds.user_auth_token
        );
        let (Some(user_id), Some(auth_token)) = (&creds.user_id, &creds.user_auth_token) else {
            return None;
        };
        let res_3 = create_service();
        assert!(
            res_3.is_ok(),
            "live_token_login_succeeds create_service must succeed: {res_3:?}"
        );
        let Ok(mut service) = res_3 else {
            return None;
        };
        let res_4 = service.login_with_token(user_id, auth_token);
        assert!(res_4.is_ok(), "login_with_token must succeed: {res_4:?}");
        let token = match service.require_auth_token() {
            Ok(token) => token,
            Err(err) => {
                let message = err.to_string();
                assert!(
                    message.is_empty(),
                    "require_auth_token must succeed: {message}"
                );
                return None;
            }
        };
        assert!(!token.is_empty(), "Auth token should not be empty");
        Some(())
    }

    fn exercise_live_env_auth_succeeds() -> Option<()> {
        verify_env_authentication()?;
        Some(())
    }

    fn exercise_live_service_new_reads_env_and_authenticates() -> Option<()> {
        verify_env_authentication()?;
        Some(())
    }

    #[test]
    fn live_email_password_login_succeeds() {
        assert!(
            exercise_live_email_password_login_succeeds().is_some(),
            "live_email_password_login_succeeds must verify"
        );
    }

    #[test]
    fn live_email_password_wrong_credentials_fail() {
        assert!(
            exercise_live_email_password_wrong_credentials_fail().is_some(),
            "live_email_password_wrong_credentials_fail must verify"
        );
    }

    #[test]
    fn live_token_login_succeeds() {
        assert!(
            exercise_live_token_login_succeeds().is_some(),
            "live_token_login_succeeds must verify"
        );
    }

    #[test]
    fn live_env_auth_succeeds() {
        assert!(
            exercise_live_env_auth_succeeds().is_some(),
            "live_env_auth_succeeds must verify"
        );
    }

    #[test]
    fn live_service_new_reads_env_and_authenticates() {
        assert!(
            exercise_live_service_new_reads_env_and_authenticates().is_some(),
            "live_service_new_reads_env_and_authenticates must verify"
        );
    }
}
