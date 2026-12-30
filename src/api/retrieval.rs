//! Download delegates for the central API service.

#[cfg(test)]
mod retrieval_verification;
use std::{
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

use crate::{
    api::{
        block_on_with_refresh,
        content::{
            bundle::download_album,
            discography::download_artist,
            mixtape::download_playlist,
            stream::{FileUrl, get_track_file_url},
            tracks::download_track,
        },
        service_state::QobuzApiService,
    },
    errors::QobuzApiError,
    metadata::config::MetadataConfig,
};

impl QobuzApiService {
    /// Gets the download URL for a track at the specified quality (`track_id`, `format_id`
    /// with 5=MP3, 6=FLAC 16-bit, 7=FLAC 24-bit/96kHz, 27=FLAC 24-bit/192kHz).
    ///
    /// # Arguments
    ///
    /// * `track_id` - Track identifier
    /// * `format_id` - Quality format ID
    ///
    /// # Returns
    ///
    /// The track's download URL and format information.
    ///
    /// # Errors
    ///
    /// Returns a `QobuzApiError` if not authenticated, the request fails, or refresh fails.
    pub fn get_track_file_url(
        &mut self,
        track_id: i32,
        format_id: i32,
    ) -> Result<FileUrl, QobuzApiError> {
        block_on_with_refresh(self, "get_track_file_url", &async |service| {
            get_track_file_url(service, track_id, format_id).await
        })
    }

    /// Downloads a single track with cancellation support.
    ///
    /// # Arguments
    ///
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
    /// Returns a `QobuzApiError` if URL retrieval, download, I/O fails, refresh fails, or
    /// `Canceled` if cancelled.
    pub fn download_track_cancellable(
        &mut self,
        track_id: i32,
        format_id: i32,
        output_dir: &Path,
        config: Option<&MetadataConfig>,
        cancel: Option<&AtomicBool>,
    ) -> Result<PathBuf, QobuzApiError> {
        block_on_with_refresh(self, "download_track", &async |service| {
            download_track(service, track_id, format_id, output_dir, config, cancel).await
        })
    }

    /// Downloads all tracks in an album with cancellation support.
    ///
    /// # Arguments
    ///
    /// * `album_id` - Album identifier
    /// * `format_id` - Quality format ID
    /// * `output_dir` - Base output directory for downloaded files
    /// * `metadata_config` - Optional metadata configuration for tagging
    /// * `concurrency` - Maximum number of concurrent downloads
    /// * `cancel` - Optional cancellation flag
    ///
    /// # Returns
    ///
    /// A vector of paths to the downloaded track files.
    ///
    /// # Errors
    ///
    /// Returns a `QobuzApiError` if album retrieval, downloads, refresh, or I/O fails.
    pub fn download_album_cancellable(
        &mut self,
        album_id: &str,
        format_id: i32,
        output_dir: &Path,
        metadata_config: Option<&MetadataConfig>,
        concurrency: Option<usize>,
        cancel: Option<&AtomicBool>,
    ) -> Result<Vec<PathBuf>, QobuzApiError> {
        block_on_with_refresh(self, "download_album", &async |service| {
            download_album(
                service,
                album_id,
                format_id,
                output_dir,
                metadata_config,
                concurrency,
                cancel,
            )
            .await
        })
    }

    /// Downloads all albums by an artist with cancellation support.
    ///
    /// # Arguments
    ///
    /// * `artist_id` - Artist identifier
    /// * `format_id` - Quality format ID
    /// * `output_dir` - Base output directory (subdirectories created per album)
    /// * `config` - Optional metadata configuration for tagging
    /// * `max_concurrency` - Maximum number of concurrent track downloads per album
    /// * `cancel` - Optional cancellation flag
    ///
    /// # Returns
    ///
    /// A vector of paths to all downloaded track files.
    ///
    /// # Errors
    ///
    /// Returns a `QobuzApiError` if artist retrieval, downloads, refresh, or I/O fails.
    pub fn download_artist_cancellable(
        &mut self,
        artist_id: i32,
        format_id: i32,
        output_dir: &Path,
        config: Option<&MetadataConfig>,
        max_concurrency: Option<usize>,
        cancel: Option<&AtomicBool>,
    ) -> Result<Vec<PathBuf>, QobuzApiError> {
        block_on_with_refresh(self, "download_artist", &async |service| {
            download_artist(
                service,
                artist_id,
                format_id,
                output_dir,
                config,
                max_concurrency,
                cancel,
            )
            .await
        })
    }

    /// Downloads all tracks in a playlist with cancellation support.
    ///
    /// # Arguments
    ///
    /// * `playlist_id` - Playlist identifier
    /// * `format_id` - Quality format ID
    /// * `output_dir` - Base output directory (playlist name subdirectory is created)
    /// * `config` - Optional metadata configuration for tagging
    /// * `cancel` - Optional cancellation flag
    ///
    /// # Returns
    ///
    /// A vector of paths to all downloaded track files.
    ///
    /// # Errors
    ///
    /// Returns a `QobuzApiError` if playlist retrieval, downloads, refresh, or I/O fails.
    pub fn download_playlist_cancellable(
        &mut self,
        playlist_id: &str,
        format_id: i32,
        output_dir: &Path,
        config: Option<&MetadataConfig>,
        cancel: Option<&AtomicBool>,
    ) -> Result<Vec<PathBuf>, QobuzApiError> {
        block_on_with_refresh(self, "download_playlist", &async |service| {
            download_playlist(service, playlist_id, format_id, output_dir, config, cancel).await
        })
    }

    /// Downloads a single track with cancellation support.
    ///
    /// # Arguments
    ///
    /// * `track_id` - Track identifier
    /// * `format_id` - Quality format ID
    /// * `output_dir` - Directory to save the downloaded file
    /// * `config` - Optional metadata configuration for tagging
    ///
    /// # Returns
    ///
    /// The path to the downloaded file.
    ///
    /// # Errors
    ///
    /// Returns a `QobuzApiError` if URL retrieval, download, I/O fails, or `Canceled` if cancelled.
    pub fn download_track(
        &mut self,
        track_id: i32,
        format_id: i32,
        output_dir: &Path,
        config: Option<&MetadataConfig>,
    ) -> Result<PathBuf, QobuzApiError> {
        self.download_track_cancellable(track_id, format_id, output_dir, config, None)
    }

    /// Downloads an album.
    ///
    /// # Arguments
    ///
    /// * `album_id` - Album identifier
    /// * `format_id` - Quality format ID
    /// * `output_dir` - Base output directory for downloaded files
    /// * `config` - Optional metadata configuration for tagging
    /// * `concurrency` - Maximum number of concurrent track downloads
    ///
    /// # Returns
    ///
    /// A vector of paths to the downloaded track files.
    ///
    /// # Errors
    ///
    /// Returns a `QobuzApiError` if album retrieval, track download, or I/O fails.
    pub fn download_album(
        &mut self,
        album_id: &str,
        format_id: i32,
        output_dir: &Path,
        config: Option<&MetadataConfig>,
        concurrency: Option<usize>,
    ) -> Result<Vec<PathBuf>, QobuzApiError> {
        self.download_album_cancellable(album_id, format_id, output_dir, config, concurrency, None)
    }

    /// Downloads all albums by an artist.
    ///
    /// # Arguments
    ///
    /// * `artist_id` - Artist identifier
    /// * `format_id` - Quality format ID
    /// * `output_dir` - Base output directory for downloaded files
    /// * `config` - Optional metadata configuration for tagging
    /// * `concurrency` - Maximum number of concurrent track downloads per album
    ///
    /// # Returns
    ///
    /// A vector of paths to the downloaded track files.
    ///
    /// # Errors
    ///
    /// Returns a `QobuzApiError` if artist release list retrieval or any album download fails.
    pub fn download_artist(
        &mut self,
        artist_id: i32,
        format_id: i32,
        output_dir: &Path,
        config: Option<&MetadataConfig>,
        concurrency: Option<usize>,
    ) -> Result<Vec<PathBuf>, QobuzApiError> {
        self.download_artist_cancellable(
            artist_id,
            format_id,
            output_dir,
            config,
            concurrency,
            None,
        )
    }

    /// Downloads all tracks in a playlist.
    ///
    /// # Arguments
    ///
    /// * `playlist_id` - Playlist identifier
    /// * `format_id` - Quality format ID
    /// * `output_dir` - Base output directory for downloaded files
    /// * `config` - Optional metadata configuration for tagging
    ///
    /// # Returns
    ///
    /// A vector of paths to the downloaded track files.
    ///
    /// # Errors
    ///
    /// Returns a `QobuzApiError` if playlist retrieval, directory creation, or any track download
    /// fails.
    pub fn download_playlist(
        &mut self,
        playlist_id: &str,
        format_id: i32,
        output_dir: &Path,
        config: Option<&MetadataConfig>,
    ) -> Result<Vec<PathBuf>, QobuzApiError> {
        self.download_playlist_cancellable(playlist_id, format_id, output_dir, config, None)
    }
}
