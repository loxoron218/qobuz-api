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

#[cfg(test)]
mod tests {
    use qobuz_api::{
        api::content::records::{Album, Artist, Playlist, Track},
        errors::QobuzApiError::{self, ResourceNotFoundError, UnexpectedApiResponseError},
    };

    use crate::{
        acquisition::query::{get_album_by_query, get_artist_by_query},
        browse::get_browse_ids,
        create_authenticated_service, init_logging, require,
    };

    #[test]
    fn init() {
        init_logging();
    }

    #[test]
    fn live_get_album_returns_real_data() -> Result<(), QobuzApiError> {
        let ids = get_browse_ids();
        let service = create_authenticated_service()?;
        let album = get_album_by_query(&service, &ids.album, None)?;
        let album_id = album
            .id
            .as_deref()
            .ok_or_else(|| UnexpectedApiResponseError {
                message: "live_get_album_returns_real_data missing album_id".into(),
                status: None,
            })?;
        let album: Album = service.get_album(album_id, None)?;
        require(
            album.title.is_some(),
            format!("get_album should return a title, got: {album:?}"),
        )?;
        require(album.id.is_some(), "get_album should return an ID".into())?;
        Ok(())
    }

    #[test]
    fn live_get_album_with_extra_track_ids() -> Result<(), QobuzApiError> {
        let ids = get_browse_ids();
        let service = create_authenticated_service()?;
        let album = get_album_by_query(&service, &ids.album, Some("track_ids"))?;
        let track_ids = album
            .track_ids
            .as_ref()
            .ok_or_else(|| UnexpectedApiResponseError {
                message: format!(
                    "get_album with extra=track_ids should return track_ids, got: {album:?}"
                ),
                status: None,
            })?;
        require(
            !track_ids.is_empty(),
            "album should have at least one track ID".into(),
        )?;
        Ok(())
    }

    #[test]
    fn live_get_artist_returns_real_data() -> Result<(), QobuzApiError> {
        let ids = get_browse_ids();
        let service = create_authenticated_service()?;
        let artist = get_artist_by_query(&service, &ids.artist, None)?;
        let artist_id = artist.id.ok_or_else(|| UnexpectedApiResponseError {
            message: "live_get_artist_returns_real_data missing artist_id".into(),
            status: None,
        })?;
        let artist: Artist = service.get_artist(artist_id, None)?;
        require(
            artist.name.is_some(),
            format!("get_artist should return a name, got: {artist:?}"),
        )?;
        Ok(())
    }

    #[test]
    fn live_get_track_returns_real_data() -> Result<(), QobuzApiError> {
        let ids = get_browse_ids();
        let service = create_authenticated_service()?;
        let search = service.search_tracks(&ids.track, Some(1), None)?;
        let items = search.items.ok_or_else(|| UnexpectedApiResponseError {
            message: "live_get_track_returns_real_data missing items".into(),
            status: None,
        })?;
        let first = items.first().ok_or_else(|| UnexpectedApiResponseError {
            message: "live_get_track_returns_real_data missing first".into(),
            status: None,
        })?;
        let track_id = first.id.ok_or_else(|| UnexpectedApiResponseError {
            message: "live_get_track_returns_real_data missing track_id".into(),
            status: None,
        })?;
        let track: Track = service.get_track(track_id)?;
        require(
            track.title.is_some(),
            format!("get_track should return a title, got: {track:?}"),
        )?;
        require(
            track.duration.is_some(),
            "get_track should return duration".into(),
        )?;
        Ok(())
    }

    #[test]
    fn live_get_track_has_album_and_artist_metadata() -> Result<(), QobuzApiError> {
        let ids = get_browse_ids();
        let service = create_authenticated_service()?;
        let search = service.search_tracks(&ids.track, Some(5), None)?;
        let items = search.items.ok_or_else(|| UnexpectedApiResponseError {
            message: "live_get_track_has_album_and_artist_metadata missing items".into(),
            status: None,
        })?;
        let track_with_album = items
            .iter()
            .find(|t| t.album.is_some() && t.performer.is_some())
            .ok_or_else(|| UnexpectedApiResponseError {
                message: "live_get_track_has_album_and_artist_metadata missing track_with_album"
                    .into(),
                status: None,
            })?;
        let track_id = track_with_album
            .id
            .ok_or_else(|| UnexpectedApiResponseError {
                message: "live_get_track_has_album_and_artist_metadata missing track_id".into(),
                status: None,
            })?;
        let track: Track = service.get_track(track_id)?;
        require(
            track.album.is_some(),
            "track should have album metadata".into(),
        )?;
        require(
            track.performer.is_some(),
            "track should have performer metadata".into(),
        )?;
        Ok(())
    }

    #[test]
    fn live_get_playlist_returns_real_data() -> Result<(), QobuzApiError> {
        let ids = get_browse_ids();
        let service = create_authenticated_service()?;
        let search = service.search_playlists(&ids.playlist, Some(1), None)?;
        let items = search
            .items
            .as_ref()
            .ok_or_else(|| UnexpectedApiResponseError {
                message: "live_get_playlist_returns_real_data missing items".into(),
                status: None,
            })?;
        let first = items.first().ok_or_else(|| UnexpectedApiResponseError {
            message: "live_get_playlist_returns_real_data missing first".into(),
            status: None,
        })?;
        let playlist_id = first
            .id
            .as_deref()
            .ok_or_else(|| UnexpectedApiResponseError {
                message: "live_get_playlist_returns_real_data missing playlist_id".into(),
                status: None,
            })?;
        let playlist: Playlist = service.get_playlist(playlist_id, None)?;
        require(
            playlist.name.is_some(),
            format!("get_playlist should return a name, got: {playlist:?}"),
        )?;
        Ok(())
    }

    #[test]
    fn live_get_release_list_returns_albums() -> Result<(), QobuzApiError> {
        let ids = get_browse_ids();
        let service = create_authenticated_service()?;
        let search = service.search_artists(&ids.release_list_artist, Some(1), None)?;
        let items = search.items.ok_or_else(|| UnexpectedApiResponseError {
            message: "live_get_release_list_returns_albums missing items".into(),
            status: None,
        })?;
        let first = items.first().ok_or_else(|| UnexpectedApiResponseError {
            message: "live_get_release_list_returns_albums missing first".into(),
            status: None,
        })?;
        let artist_id = first.id.ok_or_else(|| UnexpectedApiResponseError {
            message: "live_get_release_list_returns_albums missing artist_id".into(),
            status: None,
        })?;
        let releases = service.get_release_list(artist_id, Some(5), None)?;
        let release_items = releases.items.ok_or_else(|| UnexpectedApiResponseError {
            message: "live_get_release_list_returns_albums missing release_items".into(),
            status: None,
        })?;
        require(
            !release_items.is_empty(),
            "get_release_list should return at least one album".into(),
        )?;
        require(
            release_items.iter().any(|a| a.title.is_some()),
            "At least one release should have a title".into(),
        )?;
        Ok(())
    }

    #[test]
    fn live_browse_nonexistent_album_returns_error() -> Result<(), QobuzApiError> {
        let service = create_authenticated_service()?;
        let result = service.get_album("999999999999", None);
        require(
            result.is_err(),
            format!("get_album with nonexistent ID should return error, got: {result:?}"),
        )?;
        let error = result.err().ok_or_else(|| UnexpectedApiResponseError {
            message: "live_browse_nonexistent_album_returns_error expected error missing".into(),
            status: None,
        })?;
        require(
            matches!(error, ResourceNotFoundError { .. }),
            format!("unexpected error variant: {error:?}"),
        )?;
        Ok(())
    }

    #[test]
    fn live_browse_nonexistent_track_returns_error() -> Result<(), QobuzApiError> {
        let service = create_authenticated_service()?;
        let result = service.get_track(999_999_999);
        require(
            result.is_err(),
            format!("get_track with nonexistent ID should return error, got: {result:?}"),
        )?;
        let error = result.err().ok_or_else(|| UnexpectedApiResponseError {
            message: "live_browse_nonexistent_track_returns_error expected error missing".into(),
            status: None,
        })?;
        require(
            matches!(error, ResourceNotFoundError { .. }),
            format!("unexpected error variant: {error:?}"),
        )?;
        Ok(())
    }
}
