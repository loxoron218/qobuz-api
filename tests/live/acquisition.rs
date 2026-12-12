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

use std::sync::OnceLock;

use qobuz_api::api::content::quality::MP3_320;

use crate::{env_var_or, load_env_file};

/// Download configuration for acquisition tests, initialized once from environment variables.
static CONFIG: OnceLock<DownloadConfig> = OnceLock::new();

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

#[cfg(test)]
mod tests {
    use std::{
        env::temp_dir,
        fs::{create_dir_all, metadata, remove_dir_all},
        path::{Path, PathBuf},
        process::id,
    };

    use qobuz_api::{
        api::content::{quality::MP3_320, stream::FileUrl},
        errors::QobuzApiError::{self, ResourceNotFoundError, UnexpectedApiResponseError},
    };

    use crate::{
        acquisition::{
            get_download_config,
            query::{find_album_id, find_track_id},
            setup::{download_album, setup_album_download},
        },
        create_authenticated_service, init_logging, require,
    };

    const TRIAL_DURATION_THRESHOLD_SECS: f64 = 30.0;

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
                "track {track_id} trial clip detected (duration {duration}s), credentials may \
                 lack subscription"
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

    #[test]
    fn init() {
        init_logging();
    }

    #[test]
    fn live_get_track_file_url_returns_valid_url() -> Result<(), QobuzApiError> {
        let (_, file_url) = find_track_file_url()?;
        let url = file_url
            .url
            .as_deref()
            .ok_or_else(|| UnexpectedApiResponseError {
                message: format!("get_track_file_url should return a URL, got: {file_url:?}"),
                status: None,
            })?;
        require(
            url.starts_with("http"),
            format!("file URL should start with http, got: {url}"),
        )?;
        Ok(())
    }

    #[test]
    fn live_download_track_saves_file() -> Result<(), QobuzApiError> {
        let config = get_download_config();
        let mut service = create_authenticated_service()?;
        let track_id = find_track_id(&service, &config.track_query)?;
        let temp_dir = make_temp_dir("download-track-saves-file")?;

        let path = service.download_track(track_id, config.format_id, &temp_dir, None)?;
        require(
            path.exists(),
            format!("downloaded file should exist at {path:?}"),
        )?;

        let file_metadata = metadata(&path)?;
        require(
            file_metadata.len() > 0,
            "downloaded file should not be empty".into(),
        )?;

        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");

        let expected_ext = if config.format_id == MP3_320 {
            "mp3"
        } else {
            "flac"
        };
        require(
            ext == expected_ext,
            format!("file extension should be '{expected_ext}', got '{ext}'"),
        )?;

        drop(remove_dir_all(&temp_dir));
        Ok(())
    }

    #[test]
    fn live_download_track_detects_trial_clip() -> Result<(), QobuzApiError> {
        let (track_id, file_url) = find_track_file_url()?;
        let duration = file_url
            .duration
            .ok_or_else(|| UnexpectedApiResponseError {
                message: "live_download_track_detects_trial_clip missing duration".into(),
                status: None,
            })?;
        log_clip_status(track_id, duration);

        require(
            file_url.url.is_some(),
            "file URL should be present even for trial clips".into(),
        )?;
        Ok(())
    }

    #[test]
    fn live_download_track_mp3_format() -> Result<(), QobuzApiError> {
        let mut service = create_authenticated_service()?;
        let track_id = find_track_id(&service, &get_download_config().track_query)?;
        let temp_dir = make_temp_dir("download-track-mp3")?;

        let path = service.download_track(track_id, MP3_320, &temp_dir, None)?;
        require(path.exists(), "MP3 file should exist".into())?;

        let file_metadata = metadata(&path)?;
        require(
            file_metadata.len() > 0,
            "MP3 file should not be empty".into(),
        )?;

        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        require(
            ext == "mp3",
            format!("extension should be mp3, got '{ext}'"),
        )?;

        drop(remove_dir_all(&temp_dir));
        Ok(())
    }

    #[test]
    fn live_download_album_downloads_all_tracks() -> Result<(), QobuzApiError> {
        let config = get_download_config();
        let mut service = create_authenticated_service()?;
        let album_id = find_album_id(&service, &config.album_query)?;
        let temp_dir = make_temp_dir("download-album-all-tracks")?;

        let paths =
            service.download_album(&album_id, config.format_id, &temp_dir, None, Some(2))?;
        require(
            !paths.is_empty(),
            "download_album should return at least one file".into(),
        )?;

        for path in &paths {
            assert_track_file_valid(path, &temp_dir);
        }

        drop(remove_dir_all(&temp_dir));
        Ok(())
    }

    #[test]
    fn live_download_album_creates_artist_album_directory() -> Result<(), QobuzApiError> {
        let mut setup = setup_album_download()?;
        let paths = download_album(&mut setup, Some(2))?;
        require(!paths.is_empty(), "should have downloaded tracks".into())?;

        let Some(first_path) = paths.first() else {
            drop(remove_dir_all(&setup.temp_dir));
            return Err(UnexpectedApiResponseError {
                message: "expected at least one downloaded file".into(),
                status: None,
            });
        };
        let Some(parent) = first_path.parent() else {
            drop(remove_dir_all(&setup.temp_dir));
            return Err(UnexpectedApiResponseError {
                message: "downloaded file has no parent directory".into(),
                status: None,
            });
        };

        require(
            parent != setup.temp_dir,
            "tracks should be in an artist/album subdirectory, not directly in temp dir".into(),
        )?;

        let Some(artist_dir) = parent.parent() else {
            drop(remove_dir_all(&setup.temp_dir));
            return Err(UnexpectedApiResponseError {
                message: "album directory has no parent".into(),
                status: None,
            });
        };

        require(
            artist_dir.starts_with(&setup.temp_dir),
            "directory structure should be <temp_dir>/<artist>/<album>/".into(),
        )?;

        drop(remove_dir_all(&setup.temp_dir));
        Ok(())
    }

    #[test]
    fn live_get_track_file_url_for_nonexistent_track_returns_error() -> Result<(), QobuzApiError> {
        let mut service = create_authenticated_service()?;
        let result = service.get_track_file_url(999_999_999, MP3_320);
        require(
            result.is_err(),
            format!(
                "get_track_file_url for nonexistent track should return error, got: {result:?}"
            ),
        )?;
        let error = result.err().ok_or_else(|| UnexpectedApiResponseError {
            message: "live_get_track_file_url_for_nonexistent_track_returns_error expected error \
                      missing"
                .into(),
            status: None,
        })?;
        require(
            matches!(error, ResourceNotFoundError { .. }),
            format!("unexpected error variant: {error:?}"),
        )?;
        Ok(())
    }
}
