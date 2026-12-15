//! Request retry and download tests.

use {reqwest::Response, tokio::runtime::Runtime};

use crate::{
    api::{
        dev_server::{SequentialMockServer, make_service, setup_mock_runtime_service},
        requests::{download_stream, retry_with_backoff},
        service_state::QobuzApiService,
    },
    errors::QobuzApiError::{self},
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

fn setup_sequential_service(
    responses: Vec<(u16, String)>,
) -> Option<(SequentialMockServer, QobuzApiService)> {
    let res_1 = SequentialMockServer::start(responses);
    assert!(
        res_1.is_ok(),
        "SequentialMockServer::start must succeed: {res_1:?}"
    );
    let Ok(server) = res_1 else {
        return None;
    };
    assert!(
        !server.base_url().is_empty(),
        "sequential mock server must have a base URL"
    );
    let res_2 = make_service(&server.base_url());
    assert!(res_2.is_ok(), "make_service must succeed: {res_2:?}");
    let Ok(service) = res_2 else {
        return None;
    };
    Some((server, service))
}

fn exercise_rate_limit_retry_exhausts_retries() -> Option<()> {
    let (_, service) = setup_sequential_service(vec![
        rate_limit_response(),
        rate_limit_response(),
        rate_limit_response(),
        rate_limit_response(),
    ])?;
    let result = make_test_request(&service);
    let res_1 = result.err();
    assert!(
        res_1.is_some(),
        "rate_limit_retry_exhausts_retries expected error missing"
    );
    let err = res_1?;
    assert!(
        format!("{err}").contains("Rate limited"),
        "{}",
        format!("unexpected error message: {err:?}")
    );
    Some(())
}

fn exercise_rate_limit_retry_succeeds_after_backoff() -> Option<()> {
    let (_, service) = setup_sequential_service(vec![
        rate_limit_response(),
        rate_limit_response(),
        (
            200,
            r#"{"url":"https://example.com/file.flac"}"#.to_string(),
        ),
    ])?;
    let res_3 = make_test_request(&service);
    assert!(res_3.is_ok(), "make_test_request must succeed: {res_3:?}");
    let Ok(result) = res_3 else {
        return None;
    };
    assert!(
        result.status().is_success(),
        "{}",
        format!("expected success status: {:?}", result.status())
    );
    Some(())
}

fn exercise_download_stream_succeeds_on_ok() -> Option<()> {
    let (_, service, rt) = setup_mock_runtime_service(200, "bytes")?;
    let res_4 = rt.block_on(download_stream(
        service.http_client(),
        &format!("{}/file", service.base_url()),
        "token",
        None,
    ));
    assert!(res_4.is_ok(), "block_on must succeed: {res_4:?}");
    let Ok(response) = res_4 else {
        return None;
    };
    assert!(
        response.status().is_success(),
        "{}",
        "expected success status"
    );
    Some(())
}

fn exercise_download_stream_errors_on_not_found() -> Option<()> {
    let (_, service, rt) = setup_mock_runtime_service(404, "missing")?;
    let result = rt.block_on(download_stream(
        service.http_client(),
        &format!("{}/file", service.base_url()),
        "token",
        None,
    ));
    assert!(
        result.is_err(),
        "{}",
        format!("expected not-found error: {result:?}")
    );
    Some(())
}

#[test]
fn rate_limit_retry_exhausts_retries() {
    assert!(
        exercise_rate_limit_retry_exhausts_retries().is_some(),
        "rate_limit_retry_exhausts_retries must verify"
    );
}

#[test]
fn rate_limit_retry_succeeds_after_backoff() {
    assert!(
        exercise_rate_limit_retry_succeeds_after_backoff().is_some(),
        "rate_limit_retry_succeeds_after_backoff must verify"
    );
}

#[test]
fn download_stream_succeeds_on_ok() {
    assert!(
        exercise_download_stream_succeeds_on_ok().is_some(),
        "download_stream_succeeds_on_ok must verify"
    );
}

#[test]
fn download_stream_errors_on_not_found() {
    assert!(
        exercise_download_stream_errors_on_not_found().is_some(),
        "download_stream_errors_on_not_found must verify"
    );
}
