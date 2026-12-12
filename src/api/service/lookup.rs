//! Service delegates for detail lookup operations.

use tokio::runtime::Runtime;

use crate::api::{
    content::{
        albums::get_album,
        artists::{get_artist, get_release_list},
        playlists::get_playlist,
        records::{Album, Artist, ItemSearchResult, Playlist, Track},
        tracks::get_track,
    },
    service_state::QobuzApiService,
};

impl QobuzApiService {
    delegate!(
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
        pub fn get_album(album_id: &str, extra: Option<&str>) -> Album = get_album
    );

    delegate!(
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
        pub fn get_artist(artist_id: i32, extra: Option<&str>) -> Artist = get_artist
    );

    delegate!(
        /// Retrieves track details by ID.
        ///
        /// # Arguments
        ///
        /// * `track_id` - Track identifier
        ///
        /// # Returns
        ///
        /// The track details.
        pub fn get_track(track_id: i32) -> Track = get_track
    );

    delegate!(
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
        pub fn get_playlist(playlist_id: &str, extra: Option<&str>) -> Playlist = get_playlist
    );

    delegate!(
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
        pub fn get_release_list(artist_id: i32, limit: Option<i32>, offset: Option<i32>) -> ItemSearchResult<Box<Album>> = get_release_list
    );
}

#[cfg(test)]
mod tests {
    use crate::{
        api::{
            dev_server::{MockServer, make_service},
            service_state::QobuzApiService,
        },
        errors::{
            QobuzApiError::{self, UnexpectedApiResponseError},
            diagnostics::require,
        },
    };

    #[test]
    fn get_album_delegate_returns_details() -> Result<(), QobuzApiError> {
        let server = MockServer::start(
            200,
            r#"{"id":"sr9999","title":"Blue Train","tracks_count":11}"#,
        )?;
        let service: QobuzApiService = make_service(&server.base_url())?;
        let album = service.get_album("sr9999", None)?;
        require(
            album.title.as_deref() == Some("Blue Train"),
            format!("unexpected album title: {:?}", album.title),
        )?;
        require(
            album.tracks_count == Some(11),
            format!("unexpected tracks count: {:?}", album.tracks_count),
        )?;
        Ok(())
    }

    #[test]
    fn get_artist_delegate_returns_details() -> Result<(), QobuzApiError> {
        let server = MockServer::start(200, r#"{"id":99,"name":"Miles Davis"}"#)?;
        let service = make_service(&server.base_url())?;
        let artist = service.get_artist(99, None)?;
        require(
            artist.name.as_deref() == Some("Miles Davis"),
            format!("unexpected artist name: {:?}", artist.name),
        )?;
        Ok(())
    }

    #[test]
    fn get_track_delegate_returns_details() -> Result<(), QobuzApiError> {
        let server = MockServer::start(200, r#"{"id":77,"title":"So What"}"#)?;
        let service = make_service(&server.base_url())?;
        let track = service.get_track(77)?;
        require(
            track.title.as_deref() == Some("So What"),
            format!("unexpected track title: {:?}", track.title),
        )?;
        Ok(())
    }

    #[test]
    fn get_playlist_delegate_returns_details() -> Result<(), QobuzApiError> {
        let server =
            MockServer::start(200, r#"{"id":"pl7","name":"Late Night","tracks_count":3}"#)?;
        let service = make_service(&server.base_url())?;
        let playlist = service.get_playlist("pl7", Some("tracks"))?;
        require(
            playlist.name.as_deref() == Some("Late Night"),
            format!("unexpected playlist name: {:?}", playlist.name),
        )?;
        require(
            playlist.tracks_count == Some(3),
            format!("unexpected tracks count: {:?}", playlist.tracks_count),
        )?;
        Ok(())
    }

    #[test]
    fn get_release_list_delegate_returns_albums() -> Result<(), QobuzApiError> {
        let server = MockServer::start(
            200,
            r#"{"items":[{"id":"b2","title":"Kind of Blue"}],"total":1}"#,
        )?;
        let service = make_service(&server.base_url())?;
        let result = service.get_release_list(99, Some(10), None)?;
        require(
            result.total == Some(1),
            format!(
                "get_release_list_delegate expected total 1: {:?} != {:?}",
                result.total,
                Some(1)
            ),
        )?;
        let items = result.items.ok_or_else(|| UnexpectedApiResponseError {
            message: "get_release_list_delegate_returns_albums missing items".into(),
            status: None,
        })?;
        require(
            items.len() == 1,
            format!("expected one release: {:?} != {:?}", items.len(), 1),
        )?;
        require(
            items.first().and_then(|i| i.title.as_deref()) == Some("Kind of Blue"),
            format!("get_release_list_delegate unexpected album title: {items:?}"),
        )?;
        Ok(())
    }
}
