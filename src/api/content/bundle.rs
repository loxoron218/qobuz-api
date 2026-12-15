//! Album download operations with concurrent track fetching and metadata embedding.

use std::{
    fs::{create_dir_all, metadata},
    future::poll_fn,
    iter::repeat_with,
    path::{Path, PathBuf},
    pin::Pin,
    sync::atomic::AtomicBool,
    task::{
        Context,
        Poll::{self, Pending, Ready},
    },
};

use tokio::sync::Semaphore;

use crate::{
    api::{
        content::{
            albums::get_album, check_cancel, fetch_with_cancel, persistence::save_track_to_disk,
            records::Album, stream::get_track_file_url_raw, tracks::get_track,
        },
        requests::{RequestAuth, download_stream},
        service_state::QobuzApiService,
    },
    errors::{
        DownloadStage::{TaskJoin, UrlResolve},
        QobuzApiError::{self, DownloadError},
    },
    metadata::{
        config::{MetadataConfig, MetadataField::CoverArt},
        embedder::embed_metadata_batch,
        extractor::{best_cover_url, extract_comprehensive_metadata},
    },
    sanitize::sanitize_filename,
};

/// Prepares the output directory for an album download.
///
/// Extracts artist name and album title from the album, sanitizes them, and creates
/// the `{output_dir}/{artist}/{album_title}/` directory structure.
///
/// # Arguments
///
/// * `album` - Album containing artist name, title, and track IDs
/// * `output_dir` - Base output directory
///
/// # Returns
///
/// A tuple of `(track_ids, dir_path)` where:
/// - `track_ids`: List of track IDs from the album
/// - `dir_path`: The created output directory path
///
/// # Errors
///
/// Returns a `QobuzApiError` if the album directory cannot be created.
fn prepare_album_directory(
    album: &Album,
    output_dir: &Path,
) -> Result<(Vec<i32>, PathBuf), QobuzApiError> {
    let artist_name = album
        .artist
        .as_ref()
        .and_then(|a| a.name.as_deref())
        .unwrap_or("Unknown Artist");

    let album_title = album.title.as_deref().unwrap_or("Unknown Album");

    let dir = output_dir
        .join(sanitize_filename(artist_name))
        .join(sanitize_filename(album_title));

    create_dir_all(&dir)?;

    let track_ids = album.track_ids.clone().unwrap_or_default();

    Ok((track_ids, dir))
}

/// Downloads all tracks in an album concurrently, returning their file paths.
///
/// Runs one future per track concurrently, bounded by a semaphore (`service`, `track_ids`,
/// `format_id`, `dir`, `concurrency`, `cancel`).
///
/// # Errors
///
/// Returns a `QobuzApiError` if authentication, track download, or file write fails.
async fn download_album_tracks(
    service: &QobuzApiService,
    track_ids: &[i32],
    format_id: i32,
    dir: &Path,
    concurrency: Option<usize>,
    cancel: Option<&AtomicBool>,
) -> Result<Vec<PathBuf>, QobuzApiError> {
    let max_concurrent = concurrency.unwrap_or(4);
    let semaphore = Semaphore::new(max_concurrent);
    let semaphore_ref = &semaphore;
    let mut futures = Vec::new();

    for &track_id in track_ids {
        check_cancel(cancel)?;

        let dir_clone = dir.to_path_buf();
        let service_client = QobuzApiService::http_client_ref(&service.app_id)?;
        let app_id = service.app_id.clone();
        let app_secret = service.app_secret.clone();
        let token = service.require_auth_token()?.to_string();
        let base_url = service.base_url().to_string();

        let future = async move {
            let permit = semaphore_ref.acquire().await.map_err(|e| DownloadError {
                message: format!("Semaphore error: {e}"),
                stage: TaskJoin,
            })?;

            let auth = RequestAuth {
                app_id: &app_id,
                app_secret: &app_secret,
                user_auth_token: &token,
            };

            let file_url =
                get_track_file_url_raw(&*service_client, &base_url, &auth, track_id, format_id)
                    .await?;

            let url = file_url.url.ok_or_else(|| DownloadError {
                message: format!("No download URL for track {track_id}"),
                stage: UrlResolve,
            })?;

            let (offset, range) = detect_resume_offset(&dir_clone, track_id, format_id);

            let response =
                download_stream(&*service_client, &url, &token, range.as_deref()).await?;

            let resumed = offset.is_some() && response.status().as_u16() == 206;
            warn_if_not_resumed(offset.is_some(), resumed, track_id);

            let path =
                save_track_to_disk(response, track_id, &dir_clone, format_id, resumed, cancel)
                    .await?;

            println!(
                "Track downloaded: track_id={track_id} format_id={format_id} path={} \
                 resumed={resumed}",
                path.display()
            );

            drop(permit);
            Ok::<PathBuf, QobuzApiError>(path)
        };

        futures.push(Box::pin(future));
    }

    check_cancel(cancel)?;

    let mut slots: Vec<Option<Result<PathBuf, QobuzApiError>>> =
        repeat_with(|| None).take(futures.len()).collect();
    poll_fn(|cx| poll_track_slots(&mut slots, &mut futures, cx))
        .await
        .map_err(|e| {
            eprintln!("ERROR: Track download failed: {e}");
            e
        })?;
    let mut results = Vec::with_capacity(slots.len());
    for slot in slots.into_iter().flatten() {
        results.push(slot?);
    }
    Ok(results)
}

/// Polls each track future once, completing when every slot is filled or on the first error.
///
/// # Errors
///
/// Returns `Ready(Err(..))` carrying the first track download error encountered.
fn poll_track_slots<F>(
    slots: &mut [Option<Result<PathBuf, QobuzApiError>>],
    futures: &mut [Pin<Box<F>>],
    cx: &mut Context<'_>,
) -> Poll<Result<(), QobuzApiError>>
where
    F: Future<Output = Result<PathBuf, QobuzApiError>>,
{
    for (slot, future) in slots.iter_mut().zip(futures.iter_mut()) {
        if slot.is_some() {
            continue;
        }
        match future.as_mut().poll(cx) {
            Ready(Ok(path)) => *slot = Some(Ok(path)),
            Ready(Err(error)) => return Ready(Err(error)),
            Pending => {}
        }
    }
    if slots.iter().all(Option::is_some) {
        Ready(Ok(()))
    } else {
        Pending
    }
}

/// Embeds metadata into downloaded album tracks.
///
/// Downloads cover art, fetches track metadata, and embeds it into each file.
///
/// # Arguments
///
/// * `service` - Authenticated API service for fetching track metadata
/// * `album` - Album used as fallback metadata source
/// * `track_ids` - Slice of track IDs matching the results order
/// * `results` - Downloaded file paths, one per track ID
/// * `config` - Metadata configuration controlling which fields to embed
///
/// # Returns
///
/// `Ok(())` on success.
///
/// # Errors
///
/// Returns a `QobuzApiError` if track metadata retrieval or embedding fails.
async fn embed_album_metadata(
    service: &QobuzApiService,
    album: &Album,
    track_ids: &[i32],
    results: &[PathBuf],
    config: &MetadataConfig,
) -> Result<(), QobuzApiError> {
    let cover_data = download_cover_data(service, album, config).await?;

    let mut file_metas = Vec::new();
    for (&track_id, path) in track_ids.iter().zip(results.iter()) {
        let track = get_track(service, track_id).await?;
        let mut meta = extract_comprehensive_metadata(&track, Some(album), None);
        meta.cover_art_data.clone_from(&cover_data);
        file_metas.push((path.clone(), meta));
    }

    for result in embed_metadata_batch(&file_metas, config) {
        result?;
    }

    Ok(())
}

/// Downloads all tracks in an album concurrently.
///
/// Creates `{output_dir}/{artist}/{album_title}/` directory structure.
/// Uses `tokio::sync::Semaphore` for bounded concurrency.
///
/// # Arguments
///
/// * `service` - Authenticated API service
/// * `album_id` - Album identifier
/// * `format_id` - Quality format ID (5=MP3, 6=FLAC 16-bit, 7=FLAC 24-bit/96kHz, 27=FLAC
///   24-bit/192kHz)
/// * `output_dir` - Base output directory for downloaded files
/// * `config` - Optional metadata configuration for tagging
/// * `concurrency` - Maximum number of concurrent downloads
/// * `cancel` - Optional cancellation flag checked during the download
///
/// # Returns
///
/// A vector of paths to the downloaded track files.
///
/// # Errors
///
/// Returns a `QobuzApiError` if album retrieval, track download, or I/O fails.
pub async fn download_album(
    service: &QobuzApiService,
    album_id: &str,
    format_id: i32,
    output_dir: &Path,
    config: Option<&MetadataConfig>,
    concurrency: Option<usize>,
    cancel: Option<&AtomicBool>,
) -> Result<Vec<PathBuf>, QobuzApiError> {
    let album =
        fetch_with_cancel(cancel, || get_album(service, album_id, Some("track_ids"))).await?;

    let (track_ids, dir) = prepare_album_directory(&album, output_dir)?;

    let results =
        download_album_tracks(service, &track_ids, format_id, &dir, concurrency, cancel).await?;

    println!(
        "Album download complete: album_id={album_id} count={}",
        results.len()
    );

    if let Some(cfg) = config {
        embed_album_metadata(service, &album, &track_ids, &results, cfg).await?;
    }

    Ok(results)
}

/// Detects a partial file on disk and returns the byte offset and Range header value for resumable
/// downloads.
///
/// Checks if a partial file exists for the given track and format, and if so, returns the
/// byte offset (file size) and a formatted Range header string for the HTTP request.
///
/// # Arguments
///
/// * `dir` - Directory containing the track file
/// * `track_id` - Track identifier
/// * `format_id` - Quality format ID (e.g., 5=MP3, 6=FLAC 16-bit, 7=FLAC 24-bit/96kHz)
///
/// # Returns
///
/// A tuple of `(offset, range)` where:
/// - `offset`: The byte position to resume from (file size), or `None` if no partial file exists
/// - `range`: The `Range` HTTP header value (e.g., `"bytes=1234567-"`), or `None`
fn detect_resume_offset(
    dir: &Path,
    track_id: i32,
    format_id: i32,
) -> (Option<u64>, Option<String>) {
    let ext = Album::extension_for_format(format_id);
    let existing_path = dir.join(format!("{track_id:02}.{ext}"));
    let offset = existing_path
        .exists()
        .then(|| match metadata(&existing_path) {
            Ok(m) if m.len() > 0 => Some(m.len()),
            _ => None,
        })
        .flatten();
    let range = offset.map(|s| format!("bytes={s}-"));
    (offset, range)
}

/// Warns if a Range request was made but the server responded with 200 instead of 206.
///
/// This indicates the server does not support resumable downloads, so the full file
/// will be re-downloaded from byte 0.
///
/// # Arguments
///
/// * `had_offset` - Whether we attempted to resume (found a partial file)
/// * `resumed` - Whether the server responded with 206 Partial Content
/// * `track_id` - Track identifier for logging
fn warn_if_not_resumed(had_offset: bool, resumed: bool, track_id: i32) {
    if had_offset && !resumed {
        let message = format!(
            "Server did not support Range request for track_id={track_id}, re-downloading full \
             file"
        );
        eprintln!("WARN: {message}");
    }
}

/// Downloads cover art data for an album if cover art metadata is enabled.
///
/// # Arguments
///
/// * `service` - Authenticated API service
/// * `album` - Album containing cover art URL
/// * `config` - Metadata configuration controlling field embedding
///
/// # Returns
///
/// Cover art image bytes, or `None` if cover art is disabled or unavailable.
///
/// # Errors
///
/// Returns a `QobuzApiError` if not authenticated.
async fn download_cover_data(
    service: &QobuzApiService,
    album: &Album,
    config: &MetadataConfig,
) -> Result<Option<Vec<u8>>, QobuzApiError> {
    if !config.is_enabled(CoverArt) {
        return Ok(None);
    }
    let Some(url) = album.image.as_ref().and_then(best_cover_url) else {
        return Ok(None);
    };
    let token = service.require_auth_token()?;
    let resp = match service.http_client().get_with_auth(&url, token, None).await {
        Ok(r) => r,
        Err(e) => {
            eprintln!("ERROR: Cover art download failed: {e}");
            return Ok(None);
        }
    };
    match resp.bytes().await {
        Err(e) => {
            eprintln!("ERROR: Failed to read cover art bytes: {e}");
            Ok(None)
        }
        Ok(b) => Ok(Some(b.to_vec())),
    }
}
