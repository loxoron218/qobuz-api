//! Tests for `persistence`.

use std::{
    env::temp_dir,
    fs::{create_dir_all, remove_dir_all},
    path::PathBuf,
    sync::atomic::AtomicBool,
};

use {reqwest::Response, tokio::runtime::Runtime};

use crate::{
    api::{
        content::{
            cover::fetch_track_cover,
            persistence::{
                DOWNLOAD_RETRY_BASE_DELAY_MS, MAX_DOWNLOAD_RETRIES, attempt_download,
                is_retryable_network_error, save_track_to_disk, write_response_to_file,
            },
            quality::MP3_320,
            stream::get_track_file_url,
        },
        dev_server::{MockServer, make_service, setup_mock_service},
    },
    errors::{
        DownloadStage::Acquire,
        QobuzApiError::{self, AuthenticationError, Canceled, DownloadError},
    },
    metadata::extractor::ComprehensiveMetadata,
};

fn test_dir(name: &str) -> Result<PathBuf, QobuzApiError> {
    let dir = temp_dir().join(format!("qobuz-persistence-{name}"));
    drop(remove_dir_all(&dir));
    create_dir_all(&dir)?;
    Ok(dir)
}

fn mock_stream_response() -> Result<(PathBuf, Runtime, Response), QobuzApiError> {
    let server = MockServer::start(200, "audio-bytes")?;
    let service = make_service(&server.base_url())?;
    let rt = Runtime::new()?;
    let response = rt.block_on(service.http_client().get_with_auth(
        &format!("{}/stream", service.base_url()),
        "token",
        None,
    ))?;
    let dir = test_dir("stream")?;
    Ok((dir, rt, response))
}

fn setup_mock_stream() -> Option<(PathBuf, Runtime, Response)> {
    let res_1 = mock_stream_response();
    assert!(
        res_1.is_ok(),
        "mock_stream_response must succeed: {res_1:?}"
    );
    let Ok(stream) = res_1 else {
        return None;
    };
    Some(stream)
}

fn exercise_file_url_requires_auth() -> Option<()> {
    let (_, service) = setup_mock_service(200, "{}", false)?;
    let res_3 = Runtime::new();
    assert!(res_3.is_ok(), "Runtime::new must succeed: {res_3:?}");
    let Ok(rt) = res_3 else {
        return None;
    };
    let result = rt.block_on(get_track_file_url(&service, 1, MP3_320));
    assert!(
        matches!(result, Err(AuthenticationError { .. })),
        "{}",
        format!("expected AuthenticationError: {result:?}")
    );
    Some(())
}

fn exercise_write_response_to_file_saves_bytes() -> Option<()> {
    let (dir, rt, response) = setup_mock_stream()?;
    let path = dir.join("out.bin");
    let res_2 = rt.block_on(write_response_to_file(response, &path, false, None));
    assert!(res_2.is_ok(), "block_on must succeed: {res_2:?}");
    assert!(path.exists(), "{}", "output file should exist");
    drop(remove_dir_all(&dir));
    Some(())
}

fn exercise_save_track_to_disk_creates_file() -> Option<()> {
    let (dir, rt, response) = setup_mock_stream()?;
    let res_2 = rt.block_on(save_track_to_disk(response, 7, &dir, MP3_320, false, None));
    assert!(res_2.is_ok(), "block_on must succeed: {res_2:?}");
    let Ok(path) = res_2 else {
        return None;
    };
    assert!(path.exists(), "{}", "saved file should exist");
    drop(remove_dir_all(&dir));
    Some(())
}

fn exercise_fetch_cover_returns_none_without_url() -> Option<()> {
    let (_, service) = setup_mock_service(200, "{}", true)?;
    let meta = ComprehensiveMetadata::default();
    let res_3 = Runtime::new();
    assert!(res_3.is_ok(), "new must succeed: {res_3:?}");
    let Ok(rt) = res_3 else {
        return None;
    };
    let cover = rt.block_on(fetch_track_cover(&service, &meta, "token"));
    assert!(cover.is_none(), "{}", "expected no cover without URL");
    Some(())
}

fn exercise_attempt_download_errors_without_url() -> Option<()> {
    let body = r#"{"track_id":1}"#;
    let (_, service) = setup_mock_service(200, body, true)?;
    let res_3 = test_dir("no-url");
    assert!(res_3.is_ok(), "test_dir must succeed: {res_3:?}");
    let Ok(dir) = res_3 else {
        return None;
    };
    let path = dir.join("track.mp3");
    let res_4 = Runtime::new();
    assert!(res_4.is_ok(), "new must succeed: {res_4:?}");
    let Ok(rt) = res_4 else {
        return None;
    };
    let cancel: Option<&AtomicBool> = None;
    let result = rt.block_on(attempt_download(&service, 1, MP3_320, &path, cancel));
    assert!(
        result.is_err(),
        "{}",
        format!("expected error without URL: {result:?}")
    );
    drop(remove_dir_all(&dir));
    Some(())
}

#[test]
fn retry_constants_are_sensible() {
    let retries = MAX_DOWNLOAD_RETRIES;
    assert!(retries > 0, "{}", "retries should be positive");
    let base_delay = DOWNLOAD_RETRY_BASE_DELAY_MS;
    assert!(base_delay > 0, "{}", "base delay should be positive");
}

#[test]
fn non_network_error_is_not_retryable() {
    let err = Canceled;
    assert!(
        !is_retryable_network_error(&err),
        "{}",
        "canceled should not retry"
    );
    let err = DownloadError {
        message: "boom".to_string(),
        stage: Acquire,
    };
    assert!(
        !is_retryable_network_error(&err),
        "{}",
        "download should not retry"
    );
}

#[test]
fn file_url_requires_auth() {
    assert!(
        exercise_file_url_requires_auth().is_some(),
        "file_url_requires_auth must verify"
    );
}

#[test]
fn write_response_to_file_saves_bytes() {
    assert!(
        exercise_write_response_to_file_saves_bytes().is_some(),
        "write_response_to_file_saves_bytes must verify"
    );
}

#[test]
fn save_track_to_disk_creates_file() {
    assert!(
        exercise_save_track_to_disk_creates_file().is_some(),
        "save_track_to_disk_creates_file must verify"
    );
}

#[test]
fn fetch_cover_returns_none_without_url() {
    assert!(
        exercise_fetch_cover_returns_none_without_url().is_some(),
        "fetch_cover_returns_none_without_url must verify"
    );
}

#[test]
fn attempt_download_errors_without_url() {
    assert!(
        exercise_attempt_download_errors_without_url().is_some(),
        "attempt_download_errors_without_url must verify"
    );
}
