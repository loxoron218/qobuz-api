//! Tests for `retrieval`.

use std::{
    env::temp_dir,
    fs::{create_dir_all, remove_dir_all},
    path::PathBuf,
    process::id,
    sync::atomic::AtomicBool,
};

use crate::{
    api::{
        content::quality::{FLAC_16_44, FLAC_24_96, MP3_320},
        dev_server::{MockServer, make_service, make_service_without_auth, setup_mock_service},
        service_state::QobuzApiService,
    },
    errors::QobuzApiError,
};

fn test_dir(name: &str) -> Result<PathBuf, QobuzApiError> {
    let dir = temp_dir().join(format!("qobuz-{name}-{}", id()));
    drop(remove_dir_all(&dir));
    create_dir_all(&dir)?;
    Ok(dir)
}

fn authenticated_service_with_dir() -> Result<(QobuzApiService, PathBuf), QobuzApiError> {
    let server = MockServer::start(200, "{}")?;
    let service = make_service(&server.base_url())?;
    Ok((service, test_dir("auth")?))
}

fn unauthenticated_service_with_dir() -> Result<(QobuzApiService, PathBuf), QobuzApiError> {
    let server = MockServer::start(200, "{}")?;
    let service = make_service_without_auth(&server.base_url())?;
    Ok((service, test_dir("noauth")?))
}

fn setup_service_with_dir(authenticated: bool) -> Option<(QobuzApiService, PathBuf)> {
    let res_1 = if authenticated {
        authenticated_service_with_dir()
    } else {
        unauthenticated_service_with_dir()
    };
    assert!(res_1.is_ok(), "service_with_dir must succeed: {res_1:?}");
    let Ok(pair) = res_1 else {
        return None;
    };
    Some(pair)
}

fn exercise_get_track_file_url_requires_auth() -> Option<()> {
    let (_, mut service) = setup_mock_service(200, "{}", false)?;
    let result = service.get_track_file_url(123, MP3_320);
    assert!(
        result.is_err(),
        "{}",
        format!("expected auth error without token: {result:?}")
    );
    Some(())
}

fn exercise_download_track_cancellable_returns_canceled() -> Option<()> {
    let (mut service, dir) = setup_service_with_dir(true)?;
    let cancel = AtomicBool::new(true);
    let result = service.download_track_cancellable(123, FLAC_16_44, &dir, None, Some(&cancel));
    assert!(
        result.is_err(),
        "{}",
        format!("expected canceled error: {result:?}")
    );
    Some(())
}

fn exercise_download_track_requires_auth() -> Option<()> {
    let (mut service, dir) = setup_service_with_dir(false)?;
    let result = service.download_track(123, FLAC_24_96, &dir, None);
    assert!(
        result.is_err(),
        "{}",
        format!("expected auth error without token: {result:?}")
    );
    Some(())
}

fn exercise_download_album_cancellable_returns_canceled() -> Option<()> {
    let (mut service, dir) = setup_service_with_dir(true)?;
    let cancel = AtomicBool::new(true);
    let result =
        service.download_album_cancellable("abc", MP3_320, &dir, None, None, Some(&cancel));
    assert!(
        result.is_err(),
        "{}",
        format!("expected canceled error: {result:?}")
    );
    Some(())
}

fn exercise_download_album_requires_auth() -> Option<()> {
    let (mut service, dir) = setup_service_with_dir(false)?;
    let result = service.download_album("abc", MP3_320, &dir, None, None);
    assert!(
        result.is_err(),
        "{}",
        format!("expected auth error without token: {result:?}")
    );
    Some(())
}

fn exercise_download_artist_cancellable_returns_canceled() -> Option<()> {
    let (mut service, dir) = setup_service_with_dir(true)?;
    let cancel = AtomicBool::new(true);
    let result = service.download_artist_cancellable(42, MP3_320, &dir, None, None, Some(&cancel));
    assert!(
        result.is_err(),
        "{}",
        format!("expected canceled error: {result:?}")
    );
    Some(())
}

fn exercise_download_artist_requires_auth() -> Option<()> {
    let (mut service, dir) = setup_service_with_dir(false)?;
    let result = service.download_artist(42, MP3_320, &dir, None, None);
    assert!(
        result.is_err(),
        "{}",
        format!("expected auth error without token: {result:?}")
    );
    Some(())
}

fn exercise_download_playlist_cancellable_returns_canceled() -> Option<()> {
    let (mut service, dir) = setup_service_with_dir(true)?;
    let cancel = AtomicBool::new(true);
    let result = service.download_playlist_cancellable("pl123", MP3_320, &dir, None, Some(&cancel));
    assert!(
        result.is_err(),
        "{}",
        format!("expected canceled error: {result:?}")
    );
    Some(())
}

fn exercise_download_playlist_requires_auth() -> Option<()> {
    let (mut service, dir) = setup_service_with_dir(false)?;
    let result = service.download_playlist("pl123", MP3_320, &dir, None);
    assert!(
        result.is_err(),
        "{}",
        format!("expected auth error without token: {result:?}")
    );
    Some(())
}

#[test]
fn get_track_file_url_requires_auth() {
    assert!(
        exercise_get_track_file_url_requires_auth().is_some(),
        "get_track_file_url_requires_auth must verify"
    );
}

#[test]
fn download_track_cancellable_returns_canceled() {
    assert!(
        exercise_download_track_cancellable_returns_canceled().is_some(),
        "download_track_cancellable_returns_canceled must verify"
    );
}

#[test]
fn download_track_requires_auth() {
    assert!(
        exercise_download_track_requires_auth().is_some(),
        "download_track_requires_auth must verify"
    );
}

#[test]
fn download_album_cancellable_returns_canceled() {
    assert!(
        exercise_download_album_cancellable_returns_canceled().is_some(),
        "download_album_cancellable_returns_canceled must verify"
    );
}

#[test]
fn download_album_requires_auth() {
    assert!(
        exercise_download_album_requires_auth().is_some(),
        "download_album_requires_auth must verify"
    );
}

#[test]
fn download_artist_cancellable_returns_canceled() {
    assert!(
        exercise_download_artist_cancellable_returns_canceled().is_some(),
        "download_artist_cancellable_returns_canceled must verify"
    );
}

#[test]
fn download_artist_requires_auth() {
    assert!(
        exercise_download_artist_requires_auth().is_some(),
        "download_artist_requires_auth must verify"
    );
}

#[test]
fn download_playlist_cancellable_returns_canceled() {
    assert!(
        exercise_download_playlist_cancellable_returns_canceled().is_some(),
        "download_playlist_cancellable_returns_canceled must verify"
    );
}

#[test]
fn download_playlist_requires_auth() {
    assert!(
        exercise_download_playlist_requires_auth().is_some(),
        "download_playlist_requires_auth must verify"
    );
}
