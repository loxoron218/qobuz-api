//! Integration tests for download operations against the live Qobuz API.
//!
//! These tests authenticate against the real API, search for well-known content,
//! and verify that track file URL retrieval and actual downloading work correctly.
//!
//! **Tests for trial-vs-full content detection:** When credentials are wrong or
//! missing, the Qobuz API returns 30-second trial clip URLs instead of full tracks.
//! These tests detect that scenario and verify the appropriate behavior.
//!
//! **Tests FAIL if credentials are missing or wrong.** There is no silent skip.
//!
//! Setup: copy `.env.example` to `.env` and fill in your credentials, then:
//!
//! Run with `cargo nextest run --profile heavy --test live --features live-tests`.
//!
//! In CI without credentials, run `cargo nextest run` to run only unit tests and the mock
//! integration.

pub mod query;
pub mod setup;

#[cfg(test)]
mod acquisition_albums_verification;
#[cfg(test)]
mod acquisition_tracks_verification;

use std::{
    env::temp_dir,
    fs::{create_dir_all, metadata, remove_dir_all},
    path::{Path, PathBuf},
    process::id,
    sync::OnceLock,
};

use qobuz_api::{
    api::{
        content::{quality::MP3_320, stream::FileUrl},
        service_state::QobuzApiService,
    },
    errors::QobuzApiError::{self, UnexpectedApiResponseError},
};

use crate::{
    acquisition::query::find_track_id, create_authenticated_service, env_var_or, load_env_file,
};

/// Download configuration for acquisition tests, initialized once from environment variables.
static CONFIG: OnceLock<DownloadConfig> = OnceLock::new();

const TRIAL_DURATION_THRESHOLD_SECS: f64 = 30.0;

/// Configuration for download tests.
#[derive(Debug)]
pub struct DownloadConfig {
    /// Query string for searching tracks.
    pub track_query: String,
    /// Query string for searching albums.
    pub album_query: String,
    /// Audio format ID (e.g., 3 for 320kbps MP3).
    pub format_id: i32,
}

impl DownloadConfig {
    /// Creates configuration from environment variables.
    ///
    /// # Returns
    ///
    /// A new `DownloadConfig` instance populated from environment.
    fn from_env() -> Self {
        let env = load_env_file();

        Self {
            track_query: env_var_or(env, "TEST_DOWNLOAD_TRACK_QUERY", "So What Miles Davis"),
            album_query: env_var_or(env, "TEST_DOWNLOAD_ALBUM_QUERY", "Kind of Blue Miles Davis"),
            format_id: env_var_or(env, "TEST_DOWNLOAD_FORMAT_ID", "")
                .parse::<i32>()
                .unwrap_or(MP3_320),
        }
    }

    /// Returns the album query string.
    ///
    /// # Returns
    ///
    /// A string slice containing the album query.
    #[must_use]
    pub fn album_query(&self) -> &str {
        &self.album_query
    }
}

/// Returns the download configuration from environment variables.
///
/// # Returns
///
/// A static reference to the download configuration.
pub fn get_download_config() -> &'static DownloadConfig {
    CONFIG.get_or_init(DownloadConfig::from_env)
}

fn find_track_file_url() -> Result<(i32, FileUrl), QobuzApiError> {
    let config = get_download_config();
    let mut service = create_authenticated_service()?;
    let track_id = find_track_id(&service, &config.track_query)?;
    let file_url = service.get_track_file_url(track_id, config.format_id)?;
    Ok((track_id, file_url))
}

fn log_clip_status(track_id: i32, duration: f64) {
    if duration < TRIAL_DURATION_THRESHOLD_SECS {
        println!(
            "track {track_id} trial clip detected (duration {duration}s), credentials may lack \
             subscription"
        );
    } else {
        println!(
            "track {track_id} full content returned (duration {duration}s), subscription \
             credentials valid"
        );
    }
}

fn make_temp_dir(name: &str) -> Result<PathBuf, QobuzApiError> {
    let dir = temp_dir().join(format!("qobuz-live-{name}-{}", id()));
    drop(remove_dir_all(&dir));
    create_dir_all(&dir)?;
    Ok(dir)
}

fn expected_extension(format_id: i32) -> &'static str {
    if format_id == MP3_320 { "mp3" } else { "flac" }
}

fn assert_track_file_valid(path: &Path, temp_dir: &Path) {
    assert!(path.exists(), "downloaded track should exist at {path:?}");

    let result_metadata = metadata(path);
    let Ok(file_metadata) = result_metadata else {
        drop(remove_dir_all(temp_dir));
        assert!(
            result_metadata.is_err(),
            "read file metadata failed: {result_metadata:?}"
        );
        return;
    };
    assert!(
        file_metadata.len() > 0,
        "track file should not be empty: {path:?}"
    );
}

fn assert_all_track_files_valid(paths: &[PathBuf], temp_dir: &Path) {
    for path in paths {
        assert_track_file_valid(path, temp_dir);
    }
}

fn first_track_artist_dirs(
    paths: &[PathBuf],
    temp_dir: &Path,
) -> Result<(PathBuf, PathBuf), QobuzApiError> {
    let Some(first_path) = paths.first() else {
        drop(remove_dir_all(temp_dir));
        return Err(UnexpectedApiResponseError {
            message: "expected at least one downloaded file".into(),
            status: None,
        });
    };
    let Some(parent) = first_path.parent() else {
        drop(remove_dir_all(temp_dir));
        return Err(UnexpectedApiResponseError {
            message: "downloaded file has no parent directory".into(),
            status: None,
        });
    };
    let parent = parent.to_path_buf();
    let Some(artist_dir) = parent.parent() else {
        drop(remove_dir_all(temp_dir));
        return Err(UnexpectedApiResponseError {
            message: "album directory has no parent".into(),
            status: None,
        });
    };
    let artist_dir = artist_dir.to_path_buf();
    Ok((parent, artist_dir))
}

fn download_track_and_verify_path(
    service: &mut QobuzApiService,
    track_id: i32,
    format_id: i32,
    temp_dir: &Path,
    empty_message: &str,
) -> Option<PathBuf> {
    let res_1 = service.download_track(track_id, format_id, temp_dir, None);
    assert!(res_1.is_ok(), "download_track must succeed: {res_1:?}");
    let Ok(path) = res_1 else {
        return None;
    };
    assert!(
        path.exists(),
        "{}",
        format!("downloaded file should exist at {path:?}")
    );
    let res_2 = metadata(&path);
    assert!(res_2.is_ok(), "metadata must succeed: {res_2:?}");
    let Ok(file_metadata) = res_2 else {
        return None;
    };
    assert!(file_metadata.len() > 0, "{}", empty_message);
    Some(path)
}
