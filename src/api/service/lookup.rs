//! Service delegates for detail lookup operations.

use crate::{
    api::{
        block_on,
        content::{
            albums::get_album,
            artists::{get_artist, get_release_list},
            playlists::get_playlist,
            records::{Album, Artist, ItemSearchResult, Playlist, Track},
            tracks::get_track,
        },
        service_state::QobuzApiService,
    },
    errors::QobuzApiError,
};

impl QobuzApiService {
    /// Retrieves album details by ID.
    ///
    /// # Arguments
    ///
    /// * `album_id` - Album identifier
    /// * `extra` - Optional extra fields to include (e.g., `"track_ids"`)
    ///
    /// # Returns
    ///
    /// The album details.
    ///
    /// # Errors
    ///
    /// Returns a `QobuzApiError` if the API request fails.
    pub fn get_album(&self, album_id: &str, extra: Option<&str>) -> Result<Album, QobuzApiError> {
        block_on(get_album(self, album_id, extra))
    }

    /// Retrieves artist details by ID.
    ///
    /// # Arguments
    ///
    /// * `artist_id` - Artist identifier
    /// * `extra` - Optional extra fields to include
    ///
    /// # Returns
    ///
    /// The artist details.
    ///
    /// # Errors
    ///
    /// Returns a `QobuzApiError` if the API request fails.
    pub fn get_artist(&self, artist_id: i32, extra: Option<&str>) -> Result<Artist, QobuzApiError> {
        block_on(get_artist(self, artist_id, extra))
    }

    /// Retrieves track details by ID.
    ///
    /// # Arguments
    ///
    /// * `track_id` - Track identifier
    ///
    /// # Returns
    ///
    /// The track details.
    ///
    /// # Errors
    ///
    /// Returns a `QobuzApiError` if the API request fails.
    pub fn get_track(&self, track_id: i32) -> Result<Track, QobuzApiError> {
        block_on(get_track(self, track_id))
    }

    /// Retrieves playlist details by ID.
    ///
    /// # Arguments
    ///
    /// * `playlist_id` - Playlist identifier
    /// * `extra` - Optional extra fields to include
    ///
    /// # Returns
    ///
    /// The playlist details.
    ///
    /// # Errors
    ///
    /// Returns a `QobuzApiError` if the API request fails.
    pub fn get_playlist(
        &self,
        playlist_id: &str,
        extra: Option<&str>,
    ) -> Result<Playlist, QobuzApiError> {
        block_on(get_playlist(self, playlist_id, extra))
    }

    /// Retrieves an artist's release list (discography).
    ///
    /// # Arguments
    ///
    /// * `artist_id` - Artist identifier
    /// * `limit` - Maximum number of releases to return
    /// * `offset` - Pagination offset
    ///
    /// # Returns
    ///
    /// A paginated `ItemSearchResult` containing the artist's albums.
    ///
    /// # Errors
    ///
    /// Returns a `QobuzApiError` if the API request fails.
    pub fn get_release_list(
        &self,
        artist_id: i32,
        limit: Option<i32>,
        offset: Option<i32>,
    ) -> Result<ItemSearchResult<Box<Album>>, QobuzApiError> {
        block_on(get_release_list(self, artist_id, limit, offset))
    }
}

#[cfg(test)]
mod tests {
    use crate::api::dev_server::setup_mock_service;

    fn exercise_get_album_delegate_returns_details() -> Option<()> {
        let (_, service) = setup_mock_service(
            200,
            r#"{"id":"sr9999","title":"Blue Train","tracks_count":11}"#,
            true,
        )?;
        let res_3 = service.get_album("sr9999", None);
        assert!(res_3.is_ok(), "get_album must succeed: {res_3:?}");
        let Ok(album) = res_3 else {
            return None;
        };
        assert!(
            album.title.as_deref() == Some("Blue Train"),
            "{}",
            format!("unexpected album title: {:?}", album.title)
        );
        assert!(
            album.tracks_count == Some(11),
            "{}",
            format!("unexpected tracks count: {:?}", album.tracks_count)
        );
        Some(())
    }

    fn exercise_get_artist_delegate_returns_details() -> Option<()> {
        let (_, service) = setup_mock_service(200, r#"{"id":99,"name":"Miles Davis"}"#, true)?;
        let res_3 = service.get_artist(99, None);
        assert!(res_3.is_ok(), "get_artist must succeed: {res_3:?}");
        let Ok(artist) = res_3 else {
            return None;
        };
        assert!(
            artist.name.as_deref() == Some("Miles Davis"),
            "{}",
            format!("unexpected artist name: {:?}", artist.name)
        );
        Some(())
    }

    fn exercise_get_track_delegate_returns_details() -> Option<()> {
        let (_, service) = setup_mock_service(200, r#"{"id":77,"title":"So What"}"#, true)?;
        let res_3 = service.get_track(77);
        assert!(res_3.is_ok(), "get_track must succeed: {res_3:?}");
        let Ok(track) = res_3 else {
            return None;
        };
        assert!(
            track.title.as_deref() == Some("So What"),
            "{}",
            format!("unexpected track title: {:?}", track.title)
        );
        Some(())
    }

    fn exercise_get_playlist_delegate_returns_details() -> Option<()> {
        let (_, service) = setup_mock_service(
            200,
            r#"{"id":"pl7","name":"Late Night","tracks_count":3}"#,
            true,
        )?;
        let res_3 = service.get_playlist("pl7", Some("tracks"));
        assert!(res_3.is_ok(), "get_playlist must succeed: {res_3:?}");
        let Ok(playlist) = res_3 else {
            return None;
        };
        assert!(
            playlist.name.as_deref() == Some("Late Night"),
            "{}",
            format!("unexpected playlist name: {:?}", playlist.name)
        );
        assert!(
            playlist.tracks_count == Some(3),
            "{}",
            format!("unexpected tracks count: {:?}", playlist.tracks_count)
        );
        Some(())
    }

    fn exercise_get_release_list_delegate_returns_albums() -> Option<()> {
        let (_, service) = setup_mock_service(
            200,
            r#"{"items":[{"id":"b2","title":"Kind of Blue"}],"total":1}"#,
            true,
        )?;
        let res_3 = service.get_release_list(99, Some(10), None);
        assert!(res_3.is_ok(), "get_release_list must succeed: {res_3:?}");
        let Ok(result) = res_3 else {
            return None;
        };
        assert!(
            result.total == Some(1),
            "{}",
            format!(
                "get_release_list_delegate expected total 1: {:?} != {:?}",
                result.total,
                Some(1)
            )
        );
        assert!(
            result.items.is_some(),
            "get_release_list_delegate_returns_albums missing items"
        );
        let items = result.items?;
        assert!(
            items.len() == 1,
            "{}",
            format!("expected one release: {:?} != {:?}", items.len(), 1)
        );
        assert!(
            items.first().and_then(|i| i.title.as_deref()) == Some("Kind of Blue"),
            "{}",
            format!("get_release_list_delegate unexpected album title: {items:?}")
        );
        Some(())
    }

    #[test]
    fn get_album_delegate_returns_details() {
        assert!(
            exercise_get_album_delegate_returns_details().is_some(),
            "get_album_delegate_returns_details must verify"
        );
    }

    #[test]
    fn get_artist_delegate_returns_details() {
        assert!(
            exercise_get_artist_delegate_returns_details().is_some(),
            "get_artist_delegate_returns_details must verify"
        );
    }

    #[test]
    fn get_track_delegate_returns_details() {
        assert!(
            exercise_get_track_delegate_returns_details().is_some(),
            "get_track_delegate_returns_details must verify"
        );
    }

    #[test]
    fn get_playlist_delegate_returns_details() {
        assert!(
            exercise_get_playlist_delegate_returns_details().is_some(),
            "get_playlist_delegate_returns_details must verify"
        );
    }

    #[test]
    fn get_release_list_delegate_returns_albums() {
        assert!(
            exercise_get_release_list_delegate_returns_albums().is_some(),
            "get_release_list_delegate_returns_albums must verify"
        );
    }
}
