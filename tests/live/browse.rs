//! Integration tests for browse/content-detail operations against the live Qobuz API.
//!
//! These tests authenticate against the real API, search for well-known content first,
//! then retrieve detailed metadata by ID — verifying the browse pipeline returns
//! real, non-empty data from Qobuz.
//!
//! **Tests FAIL if credentials are missing or wrong.** There is no silent skip.
//!
//! Setup: copy `.env.example` to `.env` and fill in your credentials, then:
//!
//! Run with `cargo nextest run --profile heavy --test live --features live-tests`.
//!
//! In CI without credentials, run `cargo nextest run` to run only unit tests and the mock
//! integration.

#[cfg(test)]
mod browse_collection_verification;
#[cfg(test)]
mod browse_lookup_verification;
use std::sync::OnceLock;

use crate::{env_var_or, load_env_file};

/// Browse IDs for browse/content-detail tests, initialized once from environment variables.
static BROWSE_IDS: OnceLock<BrowseIds> = OnceLock::new();

/// Test data: IDs and queries configurable via `.env`.
#[derive(Debug)]
pub struct BrowseIds {
    /// Album query string.
    pub album: String,
    /// Artist query string.
    pub artist: String,
    /// Track query string.
    pub track: String,
    /// Playlist query string.
    pub playlist: String,
    /// Release list artist query string.
    pub release_list_artist: String,
}

impl BrowseIds {
    /// Creates IDs from environment variables.
    ///
    /// # Returns
    ///
    /// A new `BrowseIds` instance populated from environment.
    fn from_env() -> Self {
        let env = load_env_file();

        Self {
            album: env_var_or(env, "TEST_BROWSE_ALBUM_QUERY", "Kind of Blue Miles Davis"),
            artist: env_var_or(env, "TEST_BROWSE_ARTIST_QUERY", "Miles Davis"),
            track: env_var_or(env, "TEST_BROWSE_TRACK_QUERY", "So What Miles Davis"),
            playlist: env_var_or(env, "TEST_BROWSE_PLAYLIST_QUERY", "jazz classics"),
            release_list_artist: env_var_or(env, "TEST_BROWSE_RELEASE_LIST_QUERY", "John Coltrane"),
        }
    }
}

/// Returns the browse IDs from environment variables.
///
/// # Returns
///
/// A static reference to the browse IDs.
pub fn get_browse_ids() -> &'static BrowseIds {
    BROWSE_IDS.get_or_init(BrowseIds::from_env)
}
