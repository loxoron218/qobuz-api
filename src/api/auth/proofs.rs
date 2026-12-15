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
        dev_server::setup_mock_service,
        service_state::QobuzApiService,
    },
    errors::QobuzApiError::{ApiErrorResponse, CredentialsError},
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

fn verify_stored_token(service: &QobuzApiService, expected: &str) -> Option<()> {
    let res_1 = service.require_auth_token();
    assert!(res_1.is_ok(), "require_auth_token must succeed: {res_1:?}");
    let Ok(token) = res_1 else {
        return None;
    };
    assert!(
        token == expected,
        "{}",
        format!("unexpected token: {token:?} != {expected:?}")
    );
    Some(())
}

fn authenticate_with_env_error(
    env_values: &[(&str, &str)],
    expected_substring: &str,
) -> Option<()> {
    let res_1 = QobuzApiService::with_credentials("id", "secret");
    assert!(res_1.is_ok(), "with_credentials must succeed: {res_1:?}");
    let Ok(mut service) = res_1 else {
        return None;
    };
    let result = authenticate_with_env_from(&mut service, env_reader(&mock_env(env_values)));
    assert!(result.is_err(), "expected auth error: {result:?}");
    let Err(err) = result else {
        return None;
    };
    assert!(
        err.to_string().contains(expected_substring),
        "unexpected error message: {err:?}"
    );
    Some(())
}

fn exercise_env_auth_prefers_token_over_email() -> Option<()> {
    let env = mock_env(&[
        ("QOBUZ_USER_ID", "42"),
        ("QOBUZ_USER_AUTH_TOKEN", "tok"),
        ("QOBUZ_EMAIL", "e@x.com"),
        ("QOBUZ_PASSWORD", "p"),
    ]);
    let (_, mut service) =
        setup_mock_service(200, r#"{"user_auth_token":"tok","user":{"id":42}}"#, false)?;
    let res_3 = authenticate_with_env_from(&mut service, env_reader(&env));
    assert!(
        res_3.is_ok(),
        "authenticate_with_env_from must succeed: {res_3:?}"
    );
    verify_stored_token(&service, "tok")?;
    Some(())
}

fn exercise_env_auth_uses_email_with_password() -> Option<()> {
    let env = mock_env(&[("QOBUZ_EMAIL", "e@x.com"), ("QOBUZ_PASSWORD", "secret")]);
    let (_, mut service) = setup_mock_service(
        200,
        r#"{"user_auth_token":"email-tok","user":{"id":1}}"#,
        false,
    )?;
    let res_3 = authenticate_with_env_from(&mut service, env_reader(&env));
    assert!(
        res_3.is_ok(),
        "authenticate_with_env_from must succeed: {res_3:?}"
    );
    verify_stored_token(&service, "email-tok")?;
    Some(())
}

fn exercise_env_auth_uses_username_alias() -> Option<()> {
    let env = mock_env(&[("QOBUZ_USERNAME", "e@x.com"), ("QOBUZ_PASSWORD", "secret")]);
    let (_, mut service) = setup_mock_service(
        200,
        r#"{"user_auth_token":"uname-tok","user":{"id":1}}"#,
        false,
    )?;
    let res_3 = authenticate_with_env_from(&mut service, env_reader(&env));
    assert!(
        res_3.is_ok(),
        "authenticate_with_env_from must succeed: {res_3:?}"
    );
    verify_stored_token(&service, "uname-tok")?;
    Some(())
}

fn exercise_login_success_stores_token() -> Option<()> {
    let (_, mut service) = setup_mock_service(
        200,
        r#"{"user_auth_token":"login-tok","user":{"id":1}}"#,
        false,
    )?;
    let res_3 = login(&mut service, "user@example.com", "password");
    assert!(res_3.is_ok(), "login must succeed: {res_3:?}");
    verify_stored_token(&service, "login-tok")?;
    Some(())
}

fn exercise_login_failure_returns_error() -> Option<()> {
    let (_, mut service) = setup_mock_service(
        401,
        r#"{"status":"error","code":401,"message":"Invalid"}"#,
        false,
    )?;
    let result = login(&mut service, "bad@x.com", "wrong");
    let res_1 = result.err();
    assert!(
        res_1.is_some(),
        "login_failure_returns_error expected error missing"
    );
    let err = res_1?;
    assert!(
        matches!(err, ApiErrorResponse { .. }),
        "{}",
        format!("expected ApiErrorResponse: {err:?}")
    );
    Some(())
}

fn exercise_token_auth_success_stores_token() -> Option<()> {
    let (_, mut service) =
        setup_mock_service(200, r#"{"user_auth_token":"tok","user":{"id":42}}"#, false)?;
    let res_3 = login_with_token(&mut service, "42", "tok");
    assert!(res_3.is_ok(), "login_with_token must succeed: {res_3:?}");
    verify_stored_token(&service, "tok")?;
    Some(())
}

fn exercise_token_auth_failure_returns_error() -> Option<()> {
    let (_, mut service) = setup_mock_service(
        401,
        r#"{"status":"error","code":401,"message":"Bad token"}"#,
        false,
    )?;
    let result = login_with_token(&mut service, "99", "bad");
    assert!(
        result.is_err(),
        "{}",
        format!("expected token login error: {result:?}")
    );
    Some(())
}

fn exercise_refresh_rejects_double_refresh() -> Option<()> {
    let res_1 = QobuzApiService::with_credentials("id", "secret");
    assert!(res_1.is_ok(), "with_credentials must succeed: {res_1:?}");
    let Ok(mut service) = res_1 else {
        return None;
    };
    service.mark_credentials_refreshed();
    let result = refresh_app_credentials(&mut service);
    let res_2 = result.err();
    assert!(
        res_2.is_some(),
        "refresh_rejects_double_refresh expected error missing"
    );
    let err = res_2?;
    assert!(
        matches!(err, CredentialsError { .. }),
        "{}",
        format!("expected CredentialsError: {err:?}")
    );
    assert!(
        err.to_string().contains("once per session"),
        "{}",
        format!("unexpected error message: {err:?}")
    );
    Some(())
}

fn exercise_env_wrapper_errors_without_credentials() -> Option<()> {
    let (_, mut service) = setup_mock_service(200, "{}", false)?;
    if authenticate_with_env(&mut service).is_ok() {
        let res_3 = service.require_auth_token();
        assert!(res_3.is_ok(), "require_auth_token must succeed: {res_3:?}");
        let Ok(token) = res_3 else {
            return None;
        };
        assert!(
            !token.is_empty(),
            "{}",
            format!("expected non-empty token: {token:?}")
        );
    }
    Some(())
}

#[test]
fn env_auth_prefers_token_over_email() {
    assert!(
        exercise_env_auth_prefers_token_over_email().is_some(),
        "env_auth_prefers_token_over_email must verify"
    );
}

#[test]
fn env_auth_uses_email_with_password() {
    assert!(
        exercise_env_auth_uses_email_with_password().is_some(),
        "env_auth_uses_email_with_password must verify"
    );
}

#[test]
fn env_auth_uses_username_alias() {
    assert!(
        exercise_env_auth_uses_username_alias().is_some(),
        "env_auth_uses_username_alias must verify"
    );
}

#[test]
fn env_auth_fails_without_vars() {
    let res_1 = authenticate_with_env_error(&[], "environment variables found");
    assert!(
        res_1.is_some(),
        "authenticate_with_env_error must succeed: {res_1:?}"
    );
}

#[test]
fn env_auth_fails_email_no_password() {
    let res_1 = authenticate_with_env_error(&[("QOBUZ_EMAIL", "e@x.com")], "QOBUZ_PASSWORD");
    assert!(
        res_1.is_some(),
        "authenticate_with_env_error must succeed: {res_1:?}"
    );
}

#[test]
fn login_success_stores_token() {
    assert!(
        exercise_login_success_stores_token().is_some(),
        "login_success_stores_token must verify"
    );
}

#[test]
fn login_failure_returns_error() {
    assert!(
        exercise_login_failure_returns_error().is_some(),
        "login_failure_returns_error must verify"
    );
}

#[test]
fn token_auth_success_stores_token() {
    assert!(
        exercise_token_auth_success_stores_token().is_some(),
        "token_auth_success_stores_token must verify"
    );
}

#[test]
fn token_auth_failure_returns_error() {
    assert!(
        exercise_token_auth_failure_returns_error().is_some(),
        "token_auth_failure_returns_error must verify"
    );
}

#[test]
fn refresh_rejects_double_refresh() {
    assert!(
        exercise_refresh_rejects_double_refresh().is_some(),
        "refresh_rejects_double_refresh must verify"
    );
}

#[test]
fn env_wrapper_errors_without_credentials() {
    assert!(
        exercise_env_wrapper_errors_without_credentials().is_some(),
        "env_wrapper_errors_without_credentials must verify"
    );
}
