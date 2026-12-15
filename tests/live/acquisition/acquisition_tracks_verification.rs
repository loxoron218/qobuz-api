//! Tests for `acquisition` (part 1).

use std::fs::remove_dir_all;

use qobuz_api::{
    api::content::quality::MP3_320, errors::QobuzApiError::UnexpectedApiResponseError,
};

use crate::{
    acquisition::{
        download_track_and_verify_path, expected_extension, find_track_file_url,
        get_download_config, log_clip_status, make_temp_dir, query::find_track_id,
    },
    create_authenticated_service, init_logging,
};

fn exercise_live_get_track_file_url_returns_valid_url() -> Option<()> {
    let res_1 = find_track_file_url();
    assert!(res_1.is_ok(), "find_track_file_url must succeed: {res_1:?}");
    let Ok((_, file_url)) = res_1 else {
        return None;
    };
    let res_2 = file_url
        .url
        .as_deref()
        .ok_or_else(|| UnexpectedApiResponseError {
            message: format!("get_track_file_url should return a URL, got: {file_url:?}"),
            status: None,
        });
    assert!(res_2.is_ok(), "ok_or_else must succeed: {res_2:?}");
    let Ok(url) = res_2 else {
        return None;
    };
    assert!(
        url.starts_with("http"),
        "{}",
        format!("file URL should start with http, got: {url}")
    );
    Some(())
}

fn exercise_live_download_track_saves_file() -> Option<()> {
    let config = get_download_config();
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_download_track_saves_file create_authenticated_service must succeed: {res_1:?}"
    );
    let Ok(mut service) = res_1 else {
        return None;
    };
    let res_2 = find_track_id(&service, &config.track_query);
    assert!(res_2.is_ok(), "find_track_id must succeed: {res_2:?}");
    let Ok(track_id) = res_2 else {
        return None;
    };
    let res_3 = make_temp_dir("download-track-saves-file");
    assert!(res_3.is_ok(), "make_temp_dir must succeed: {res_3:?}");
    let Ok(temp_dir) = res_3 else {
        return None;
    };

    let path = download_track_and_verify_path(
        &mut service,
        track_id,
        config.format_id,
        &temp_dir,
        "downloaded file should not be empty",
    )?;

    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");

    let expected_ext = expected_extension(config.format_id);
    assert!(
        ext == expected_ext,
        "{}",
        format!("file extension should be '{expected_ext}', got '{ext}'")
    );

    drop(remove_dir_all(&temp_dir));
    Some(())
}

fn exercise_live_download_track_detects_trial_clip() -> Option<()> {
    let res_1 = find_track_file_url();
    assert!(res_1.is_ok(), "find_track_file_url must succeed: {res_1:?}");
    let Ok((track_id, file_url)) = res_1 else {
        return None;
    };
    let res_2 = file_url.duration.ok_or_else(|| UnexpectedApiResponseError {
        message: "live_download_track_detects_trial_clip missing duration".into(),
        status: None,
    });
    assert!(res_2.is_ok(), "ok_or_else must succeed: {res_2:?}");
    let Ok(duration) = res_2 else {
        return None;
    };
    log_clip_status(track_id, duration);

    assert!(
        file_url.url.is_some(),
        "{}",
        "file URL should be present even for trial clips"
    );
    Some(())
}

fn exercise_live_download_track_mp3_format() -> Option<()> {
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_download_track_mp3_format create_authenticated_service must succeed: {res_1:?}"
    );
    let Ok(mut service) = res_1 else {
        return None;
    };
    let res_2 = find_track_id(&service, &get_download_config().track_query);
    assert!(res_2.is_ok(), "find_track_id must succeed: {res_2:?}");
    let Ok(track_id) = res_2 else {
        return None;
    };
    let res_3 = make_temp_dir("download-track-mp3");
    assert!(res_3.is_ok(), "make_temp_dir must succeed: {res_3:?}");
    let Ok(temp_dir) = res_3 else {
        return None;
    };

    let path = download_track_and_verify_path(
        &mut service,
        track_id,
        MP3_320,
        &temp_dir,
        "MP3 file should not be empty",
    )?;

    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    assert!(
        ext == "mp3",
        "{}",
        format!("extension should be mp3, got '{ext}'")
    );

    drop(remove_dir_all(&temp_dir));
    Some(())
}

#[test]
fn live_get_track_file_url_returns_valid_url() {
    assert!(
        exercise_live_get_track_file_url_returns_valid_url().is_some(),
        "live_get_track_file_url_returns_valid_url must verify"
    );
}

#[test]
fn live_download_track_saves_file() {
    assert!(
        exercise_live_download_track_saves_file().is_some(),
        "live_download_track_saves_file must verify"
    );
}

#[test]
fn live_download_track_detects_trial_clip() {
    assert!(
        exercise_live_download_track_detects_trial_clip().is_some(),
        "live_download_track_detects_trial_clip must verify"
    );
}

#[test]
fn live_download_track_mp3_format() {
    assert!(
        exercise_live_download_track_mp3_format().is_some(),
        "live_download_track_mp3_format must verify"
    );
}

#[test]
fn init() {
    init_logging();
}
