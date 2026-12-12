//! Track search, browse, and download operations.

use std::{
    fs::create_dir_all,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering::Relaxed},
    time::Duration,
};

use tokio::time::sleep;

use crate::{
    api::{
        content::{
            cover::fetch_track_cover,
            get_by_id,
            persistence::{
                DOWNLOAD_RETRY_BASE_DELAY_MS, MAX_DOWNLOAD_RETRIES, attempt_download,
                is_retryable_network_error,
            },
            records::{Album, ItemSearchResult, Track, TrackSearchResponse},
            search,
        },
        service_state::QobuzApiService,
    },
    errors::QobuzApiError::{self, Canceled},
    metadata::{
        config::MetadataConfig, embedder::embed_metadata_in_file,
        extractor::extract_comprehensive_metadata,
    },
    sanitize::sanitize_filename,
};

/// Searches for tracks matching the query.
///
/// # Arguments
///
/// * `service` - Authenticated API service
/// * `query` - Search query string
/// * `limit` - Maximum number of results to return
/// * `offset` - Pagination offset
///
/// # Returns
///
/// A paginated `ItemSearchResult` containing matching tracks.
///
/// # Errors
///
/// Returns a `QobuzApiError` if not authenticated or the API request fails.
pub async fn search_tracks(
    service: &QobuzApiService,
    query: &str,
    limit: Option<i32>,
    offset: Option<i32>,
) -> Result<ItemSearchResult<Box<Track>>, QobuzApiError> {
    let resp: TrackSearchResponse = search(service, "/track/search", query, limit, offset).await?;
    Ok(resp.tracks)
}

/// Retrieves track details by ID.
///
/// # Arguments
///
/// * `service` - Authenticated API service
/// * `track_id` - Track identifier
///
/// # Returns
///
/// The track details.
///
/// # Errors
///
/// Returns a `QobuzApiError` if not authenticated or the API request fails.
pub async fn get_track(service: &QobuzApiService, track_id: i32) -> Result<Track, QobuzApiError> {
    get_by_id(service, "/track/get", "track_id", track_id, None).await
}

/// Downloads a single track to the specified directory.
///
/// Retries up to [`MAX_DOWNLOAD_RETRIES`] times on transient network errors,
/// resuming from the partial file on disk via HTTP Range requests.
///
/// # Arguments
///
/// * `service` - Authenticated API service
/// * `track_id` - Track identifier
/// * `format_id` - Quality format ID
/// * `output_dir` - Directory to save the downloaded file
/// * `config` - Optional metadata configuration for tagging
/// * `cancel` - Optional cancellation flag checked during the download
///
/// # Returns
///
/// The path to the downloaded file.
///
/// # Errors
///
/// Returns a `QobuzApiError` if URL retrieval, download, or I/O fails.
pub async fn download_track(
    service: &QobuzApiService,
    track_id: i32,
    format_id: i32,
    output_dir: &Path,
    config: Option<&MetadataConfig>,
    cancel: Option<&AtomicBool>,
) -> Result<PathBuf, QobuzApiError> {
    if cancel.is_some_and(|c| c.load(Relaxed)) {
        return Err(Canceled);
    }

    let track = get_track(service, track_id).await?;

    if cancel.is_some_and(|c| c.load(Relaxed)) {
        return Err(Canceled);
    }

    let ext = Album::extension_for_format(format_id);
    let track_num = track.track_number.unwrap_or(track_id);
    let title = track.title.as_deref().unwrap_or("Unknown");
    let safe_name = sanitize_filename(&format!("{track_num:02}. {title}"));
    let filename = format!("{safe_name}.{ext}");

    create_dir_all(output_dir)?;
    let path = output_dir.join(&filename);

    let mut resumed = false;

    for attempt in 0..=MAX_DOWNLOAD_RETRIES {
        if cancel.is_some_and(|c| c.load(Relaxed)) {
            return Err(Canceled);
        }

        match attempt_download(service, track_id, format_id, &path, cancel).await {
            Ok(r) => {
                resumed = r;
                break;
            }
            Err(e) if is_retryable_network_error(&e) && attempt < MAX_DOWNLOAD_RETRIES => {
                let delay = DOWNLOAD_RETRY_BASE_DELAY_MS.saturating_mul(2u64.pow(attempt));
                let message = format!(
                    "Download failed, retrying with resume: track_id={track_id} attempt={attempt} \
                     delay_ms={delay} path={} error={e}",
                    path.display()
                );
                eprintln!("WARN: {message}");
                sleep(Duration::from_millis(delay)).await;
            }
            Err(e) => return Err(e),
        }
    }

    if cancel.is_some_and(|c| c.load(Relaxed)) {
        return Err(Canceled);
    }

    println!(
        "Track downloaded: track_id={track_id} format_id={format_id} path={} resumed={resumed}",
        path.display()
    );

    if let Some(cfg) = config {
        let token = service.require_auth_token()?;
        let album_info = track.album.as_ref().map(AsRef::as_ref);
        let mut meta = extract_comprehensive_metadata(&track, album_info, None);

        meta.cover_art_data = fetch_track_cover(service, &meta, token).await;
        embed_metadata_in_file(&path, &meta, cfg)?;
    }

    Ok(path)
}

#[cfg(test)]
mod tests {
    use std::{
        env::temp_dir,
        fs::{create_dir_all, remove_dir_all, write},
        path::PathBuf,
    };

    use tokio::runtime::Runtime;

    use crate::{
        api::{
            content::{
                persistence::detect_partial_file,
                tracks::{get_track, search_tracks},
            },
            dev_server::{MockServer, make_service},
        },
        errors::{
            QobuzApiError::{self, UnexpectedApiResponseError},
            diagnostics::require,
        },
    };

    fn test_dir(name: &str) -> Result<PathBuf, QobuzApiError> {
        let dir = temp_dir().join(format!("qobuz-tracks-{name}"));
        drop(remove_dir_all(&dir));
        create_dir_all(&dir)?;
        Ok(dir)
    }

    #[test]
    fn search_tracks_deserializes_results() -> Result<(), QobuzApiError> {
        let body = r#"{"tracks":{"items":[{"id":1,"title":"So What"}],"total":1}}"#;
        let server = MockServer::start(200, body)?;
        let service = make_service(&server.base_url())?;
        let rt = Runtime::new()?;
        let result = rt.block_on(search_tracks(&service, "So What", Some(5), None))?;
        let items = result.items.ok_or_else(|| UnexpectedApiResponseError {
            message: "search_tracks_deserializes_results missing items".into(),
            status: None,
        })?;
        require(items.len() == 1, "expected one track".into())?;
        require(
            items.first().and_then(|i| i.title.as_deref()) == Some("So What"),
            format!("unexpected track title: {items:?}"),
        )?;
        Ok(())
    }

    #[test]
    fn search_tracks_empty_results() -> Result<(), QobuzApiError> {
        let body = r#"{"tracks":{"items":[],"total":0}}"#;
        let server = MockServer::start(200, body)?;
        let service = make_service(&server.base_url())?;
        let rt = Runtime::new()?;
        let result = rt.block_on(search_tracks(&service, "Nothing", None, None))?;
        let items = result.items.ok_or_else(|| UnexpectedApiResponseError {
            message: "search_tracks_empty_results missing items".into(),
            status: None,
        })?;
        require(items.is_empty(), "expected empty search results".into())?;
        Ok(())
    }

    #[test]
    fn get_track_by_id() -> Result<(), QobuzApiError> {
        let body = r#"{"id":42,"title":"Blue in Green"}"#;
        let server = MockServer::start(200, body)?;
        let service = make_service(&server.base_url())?;
        let rt = Runtime::new()?;
        let track = rt.block_on(get_track(&service, 42))?;
        require(
            track.title.as_deref() == Some("Blue in Green"),
            format!("unexpected track title: {:?}", track.title),
        )?;
        Ok(())
    }

    #[test]
    fn search_tracks_error_response() -> Result<(), QobuzApiError> {
        let body = r#"{"status":"error","code":500,"message":"Server error"}"#;
        let server = MockServer::start(500, body)?;
        let service = make_service(&server.base_url())?;
        let rt = Runtime::new()?;
        let result = rt.block_on(search_tracks(&service, "fail", None, None));
        require(
            result.is_err(),
            format!("expected error response: {result:?}"),
        )?;
        Ok(())
    }

    #[test]
    fn get_track_not_found() -> Result<(), QobuzApiError> {
        let body = r#"{"status":"error","code":404,"message":"Track not found"}"#;
        let server = MockServer::start(404, body)?;
        let service = make_service(&server.base_url())?;
        let rt = Runtime::new()?;
        let result = rt.block_on(get_track(&service, 99999));
        require(
            result.is_err(),
            format!("expected not-found error: {result:?}"),
        )?;
        Ok(())
    }

    #[test]
    fn detect_partial_file_returns_none_for_missing() -> Result<(), QobuzApiError> {
        let dir = test_dir("missing")?;
        let path = dir.join("nonexistent.flac");
        require(
            detect_partial_file(&path).is_none(),
            "missing file should yield None".into(),
        )?;
        drop(remove_dir_all(&dir));
        Ok(())
    }

    #[test]
    fn detect_partial_file_returns_size_for_existing() -> Result<(), QobuzApiError> {
        let dir = test_dir("existing")?;
        let path = dir.join("partial.flac");
        write(&path, b"hello world")?;
        let size = detect_partial_file(&path);
        require(
            size == Some(11),
            format!("partial file should report its size: {size:?}"),
        )?;
        drop(remove_dir_all(&dir));
        Ok(())
    }

    #[test]
    fn detect_partial_file_returns_none_for_empty() -> Result<(), QobuzApiError> {
        let dir = test_dir("empty")?;
        let path = dir.join("empty.flac");
        write(&path, b"")?;
        require(
            detect_partial_file(&path).is_none(),
            "empty file should yield None".into(),
        )?;
        drop(remove_dir_all(&dir));
        Ok(())
    }
}
