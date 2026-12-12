//! Download and credential test setup helpers.

use std::{env::temp_dir, fs::create_dir_all, path::PathBuf, process::id};

use qobuz_api::{api::service_state::QobuzApiService, errors::QobuzApiError};

use crate::{
    acquisition::{get_download_config, query::find_album_id},
    create_authenticated_service,
};

/// Setup for album download tests.
#[derive(Debug)]
pub struct AlbumDownloadSetup {
    /// Authenticated API service.
    pub service: QobuzApiService,
    /// Album ID to download.
    pub album_id: String,
    /// Temporary directory for downloaded files.
    pub temp_dir: PathBuf,
    /// Audio format ID.
    pub format_id: i32,
}

/// Sets up an album download test.
///
/// # Returns
///
/// The album download setup if successful.
///
/// # Errors
///
/// Returns a `QobuzApiError` if authentication fails or the album cannot be found.
pub fn setup_album_download() -> Result<AlbumDownloadSetup, QobuzApiError> {
    let config = get_download_config();
    let service = create_authenticated_service()?;
    let album_id = find_album_id(&service, config.album_query())?;
    let temp_dir = temp_dir().join(format!("qobuz-live-album-download-{}", id()));
    create_dir_all(&temp_dir)?;

    println!("Downloading album {album_id} to {}", temp_dir.display());

    Ok(AlbumDownloadSetup {
        service,
        album_id,
        temp_dir,
        format_id: config.format_id,
    })
}

/// Downloads an album using the provided setup.
///
/// # Arguments
///
/// * `setup` - The album download setup
/// * `max_tracks` - Optional maximum number of tracks to download
///
/// # Returns
///
/// A vector of downloaded file paths.
///
/// # Errors
///
/// Returns a `QobuzApiError` if the album download fails.
pub fn download_album(
    setup: &mut AlbumDownloadSetup,
    max_tracks: Option<usize>,
) -> Result<Vec<PathBuf>, QobuzApiError> {
    setup.service.download_album(
        &setup.album_id,
        setup.format_id,
        &setup.temp_dir,
        None,
        max_tracks,
    )
}
