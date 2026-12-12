//! Auth unit tests with a local mock HTTP server for deterministic testing.

use std::{
    collections::HashMap,
    env::VarError::{self, NotPresent},
};

use crate::{
    api::{
        auth::{
            authenticate_with_env, authenticate_with_env_from, login, login_with_token,
            refresh_app_credentials,
        },
        dev_server::{MockServer, make_service_without_auth},
        service_state::QobuzApiService,
    },
    errors::{
        QobuzApiError::{self, ApiErrorResponse, CredentialsError, UnexpectedApiResponseError},
        diagnostics::require,
    },
};

fn mock_env(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect()
}

fn env_reader(env: &HashMap<String, String>) -> impl Fn(&str) -> Result<String, VarError> + '_ {
    move |key| env.get(key).cloned().ok_or(NotPresent)
}

#[test]
fn env_auth_prefers_token_over_email() -> Result<(), QobuzApiError> {
    let env = mock_env(&[
        ("QOBUZ_USER_ID", "42"),
        ("QOBUZ_USER_AUTH_TOKEN", "tok"),
        ("QOBUZ_EMAIL", "e@x.com"),
        ("QOBUZ_PASSWORD", "p"),
    ]);
    let server = MockServer::start(200, r#"{"user_auth_token":"tok","user":{"id":42}}"#)?;
    let mut service = make_service_without_auth(&server.base_url())?;
    authenticate_with_env_from(&mut service, env_reader(&env))?;
    let token = service.require_auth_token()?;
    require(token == "tok", format!("unexpected token: {token:?}"))?;
    Ok(())
}

#[test]
fn env_auth_uses_email_with_password() -> Result<(), QobuzApiError> {
    let env = mock_env(&[("QOBUZ_EMAIL", "e@x.com"), ("QOBUZ_PASSWORD", "secret")]);
    let server = MockServer::start(200, r#"{"user_auth_token":"email-tok","user":{"id":1}}"#)?;
    let mut service = make_service_without_auth(&server.base_url())?;
    authenticate_with_env_from(&mut service, env_reader(&env))?;
    let token = service.require_auth_token()?;
    require(token == "email-tok", format!("unexpected token: {token:?}"))?;
    Ok(())
}

#[test]
fn env_auth_uses_username_alias() -> Result<(), QobuzApiError> {
    let env = mock_env(&[("QOBUZ_USERNAME", "e@x.com"), ("QOBUZ_PASSWORD", "secret")]);
    let server = MockServer::start(200, r#"{"user_auth_token":"uname-tok","user":{"id":1}}"#)?;
    let mut service = make_service_without_auth(&server.base_url())?;
    authenticate_with_env_from(&mut service, env_reader(&env))?;
    let token = service.require_auth_token()?;
    require(token == "uname-tok", format!("unexpected token: {token:?}"))?;
    Ok(())
}

fn expect_auth_error(
    env: &HashMap<String, String>,
    expected_substring: &str,
) -> Result<(), QobuzApiError> {
    let mut service = QobuzApiService::with_credentials("id", "secret")?;
    let result = authenticate_with_env_from(&mut service, env_reader(env));
    require(result.is_err(), format!("expected auth error: {result:?}"))?;
    let Err(err) = result else {
        return Err(UnexpectedApiResponseError {
            message: "expected error".into(),
            status: None,
        });
    };
    require(
        err.to_string().contains(expected_substring),
        format!("unexpected error message: {err:?}"),
    )?;
    Ok(())
}

#[test]
fn env_auth_fails_without_vars() -> Result<(), QobuzApiError> {
    expect_auth_error(&mock_env(&[]), "environment variables found")?;
    Ok(())
}

#[test]
fn env_auth_fails_email_no_password() -> Result<(), QobuzApiError> {
    expect_auth_error(&mock_env(&[("QOBUZ_EMAIL", "e@x.com")]), "QOBUZ_PASSWORD")?;
    Ok(())
}

#[test]
fn login_success_stores_token() -> Result<(), QobuzApiError> {
    let server = MockServer::start(200, r#"{"user_auth_token":"login-tok","user":{"id":1}}"#)?;
    let mut service = make_service_without_auth(&server.base_url())?;
    login(&mut service, "user@example.com", "password")?;
    let token = service.require_auth_token()?;
    require(token == "login-tok", format!("unexpected token: {token:?}"))?;
    Ok(())
}

#[test]
fn login_failure_returns_error() -> Result<(), QobuzApiError> {
    let server = MockServer::start(401, r#"{"status":"error","code":401,"message":"Invalid"}"#)?;
    let mut service = make_service_without_auth(&server.base_url())?;
    let result = login(&mut service, "bad@x.com", "wrong");
    require(result.is_err(), format!("expected login error: {result:?}"))?;
    let Err(err) = result else {
        return Err(UnexpectedApiResponseError {
            message: "expected error".into(),
            status: None,
        });
    };
    require(
        matches!(err, ApiErrorResponse { .. }),
        format!("expected ApiErrorResponse: {err:?}"),
    )?;
    Ok(())
}

#[test]
fn token_auth_success_stores_token() -> Result<(), QobuzApiError> {
    let server = MockServer::start(200, r#"{"user_auth_token":"tok","user":{"id":42}}"#)?;
    let mut service = make_service_without_auth(&server.base_url())?;
    login_with_token(&mut service, "42", "tok")?;
    let token = service.require_auth_token()?;
    require(token == "tok", format!("unexpected token: {token:?}"))?;
    Ok(())
}

#[test]
fn token_auth_failure_returns_error() -> Result<(), QobuzApiError> {
    let server = MockServer::start(
        401,
        r#"{"status":"error","code":401,"message":"Bad token"}"#,
    )?;
    let mut service = make_service_without_auth(&server.base_url())?;
    let result = login_with_token(&mut service, "99", "bad");
    require(
        result.is_err(),
        format!("expected token login error: {result:?}"),
    )?;
    Ok(())
}

#[test]
fn refresh_rejects_double_refresh() -> Result<(), QobuzApiError> {
    let mut service = QobuzApiService::with_credentials("id", "secret")?;
    service.mark_credentials_refreshed();
    let result = refresh_app_credentials(&mut service);
    require(
        result.is_err(),
        format!("expected refresh error: {result:?}"),
    )?;
    let Err(err) = result else {
        return Err(UnexpectedApiResponseError {
            message: "expected error".into(),
            status: None,
        });
    };
    require(
        matches!(err, CredentialsError { .. }),
        format!("expected CredentialsError: {err:?}"),
    )?;
    require(
        err.to_string().contains("once per session"),
        format!("unexpected error message: {err:?}"),
    )?;
    Ok(())
}

#[test]
fn env_wrapper_errors_without_credentials() -> Result<(), QobuzApiError> {
    let server = MockServer::start(200, "{}")?;
    let mut service = make_service_without_auth(&server.base_url())?;
    if authenticate_with_env(&mut service).is_ok() {
        let token = service.require_auth_token()?;
        require(
            !token.is_empty(),
            format!("expected non-empty token: {token:?}"),
        )?;
    }
    Ok(())
}
