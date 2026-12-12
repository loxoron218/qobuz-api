//! Request retry and download tests.

use {reqwest::Response, tokio::runtime::Runtime};

use crate::{
    api::{
        dev_server::{MockServer, SequentialMockServer, make_service},
        requests::{download_stream, retry_with_backoff},
        service_state::QobuzApiService,
    },
    errors::{
        QobuzApiError::{self, UnexpectedApiResponseError},
        diagnostics::require,
    },
};

fn rate_limit_response() -> (u16, String) {
    (
        429,
        r#"{"status":"error","message":"rate limited"}"#.to_string(),
    )
}

fn make_test_request(service: &QobuzApiService) -> Result<Response, QobuzApiError> {
    let rt = Runtime::new()?;
    let client = service.http_client();
    rt.block_on(retry_with_backoff(
        client,
        &format!("{}/test", service.base_url()),
        "token",
    ))
}

#[test]
fn rate_limit_retry_exhausts_retries() -> Result<(), QobuzApiError> {
    let server = SequentialMockServer::start(vec![
        rate_limit_response(),
        rate_limit_response(),
        rate_limit_response(),
        rate_limit_response(),
    ])?;
    let service = make_service(&server.base_url())?;
    let result = make_test_request(&service);
    require(
        result.is_err(),
        format!("expected rate-limit error: {result:?}"),
    )?;
    let Err(err) = result else {
        return Err(UnexpectedApiResponseError {
            message: "expected error".into(),
            status: None,
        });
    };
    require(
        format!("{err}").contains("Rate limited"),
        format!("unexpected error message: {err:?}"),
    )?;
    Ok(())
}

#[test]
fn rate_limit_retry_succeeds_after_backoff() -> Result<(), QobuzApiError> {
    let server = SequentialMockServer::start(vec![
        rate_limit_response(),
        rate_limit_response(),
        (
            200,
            r#"{"url":"https://example.com/file.flac"}"#.to_string(),
        ),
    ])?;
    let service = make_service(&server.base_url())?;
    let result = make_test_request(&service)?;
    require(
        result.status().is_success(),
        format!("expected success status: {:?}", result.status()),
    )?;
    Ok(())
}

#[test]
fn download_stream_succeeds_on_ok() -> Result<(), QobuzApiError> {
    let server = MockServer::start(200, "bytes")?;
    let service = make_service(&server.base_url())?;
    let rt = Runtime::new()?;
    let response = rt.block_on(download_stream(
        service.http_client(),
        &format!("{}/file", service.base_url()),
        "token",
        None,
    ))?;
    require(
        response.status().is_success(),
        "expected success status".into(),
    )?;
    Ok(())
}

#[test]
fn download_stream_errors_on_not_found() -> Result<(), QobuzApiError> {
    let server = MockServer::start(404, "missing")?;
    let service = make_service(&server.base_url())?;
    let rt = Runtime::new()?;
    let result = rt.block_on(download_stream(
        service.http_client(),
        &format!("{}/file", service.base_url()),
        "token",
        None,
    ));
    require(
        result.is_err(),
        format!("expected not-found error: {result:?}"),
    )?;
    Ok(())
}
