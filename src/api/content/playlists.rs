//! Playlist search and browse operations.

use crate::{
    api::{
        content::{
            get_by_id,
            records::{ItemSearchResult, Playlist, PlaylistSearchResponse},
            search,
        },
        service_state::QobuzApiService,
    },
    errors::QobuzApiError,
};

/// Searches for playlists matching the query.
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
/// A paginated `ItemSearchResult` containing matching playlists.
///
/// # Errors
///
/// Returns a `QobuzApiError` if not authenticated or the API request fails.
pub async fn search_playlists(
    service: &QobuzApiService,
    query: &str,
    limit: Option<i32>,
    offset: Option<i32>,
) -> Result<ItemSearchResult<Box<Playlist>>, QobuzApiError> {
    let resp: PlaylistSearchResponse =
        search(service, "/playlist/search", query, limit, offset).await?;
    Ok(resp.playlists)
}

/// Retrieves playlist details by ID.
///
/// # Arguments
///
/// * `service` - Authenticated API service
/// * `playlist_id` - Playlist identifier
/// * `extra` - Optional extra fields to include
///
/// # Returns
///
/// The playlist details.
///
/// # Errors
///
/// Returns a `QobuzApiError` if not authenticated or the API request fails.
pub async fn get_playlist(
    service: &QobuzApiService,
    playlist_id: &str,
    extra: Option<&str>,
) -> Result<Playlist, QobuzApiError> {
    get_by_id(service, "/playlist/get", "playlist_id", playlist_id, extra).await
}

#[cfg(test)]
mod tests {
    use tokio::runtime::Runtime;

    use crate::{
        api::{
            content::{
                playlists::{get_playlist, search_playlists},
                records::{Playlist, PlaylistOwner, User},
            },
            dev_server::{MockServer, make_service},
        },
        errors::{
            QobuzApiError::{self, UnexpectedApiResponseError},
            diagnostics::require,
        },
    };

    #[test]
    fn creator_name_prefers_display() -> Result<(), QobuzApiError> {
        let playlist = Playlist {
            id: None,
            name: None,
            description: None,
            tracks_count: None,
            duration: None,
            is_public: None,
            creator: Some(User {
                id: None,
                credential: None,
                subscription: None,
                display_name: Some("Creator".to_string()),
            }),
            owner: Some(PlaylistOwner {
                id: None,
                name: Some("Owner".to_string()),
            }),
            image: None,
            image_rectangle: None,
            image_rectangle_mini: None,
            images: None,
            images150: None,
            images300: None,
            tracks: None,
            created_at: None,
            updated_at: None,
        };
        require(
            playlist.creator_name() == Some("Creator"),
            format!(
                "should prefer creator: {:?} != {:?}",
                playlist.creator_name(),
                Some("Creator")
            ),
        )?;
        Ok(())
    }

    #[test]
    fn best_image_url_prefers_banner() -> Result<(), QobuzApiError> {
        let playlist = Playlist {
            id: None,
            name: None,
            description: None,
            tracks_count: None,
            duration: None,
            is_public: None,
            creator: None,
            owner: None,
            image: None,
            image_rectangle: Some(vec!["large.jpg".to_string()]),
            image_rectangle_mini: Some(vec!["mini.jpg".to_string()]),
            images: Some(vec!["small.jpg".to_string()]),
            images150: None,
            images300: None,
            tracks: None,
            created_at: None,
            updated_at: None,
        };
        require(
            playlist.best_image_url(true).as_deref() == Some("large.jpg"),
            format!(
                "large should prefer banner: {:?} != {:?}",
                playlist.best_image_url(true).as_deref(),
                Some("large.jpg")
            ),
        )?;
        require(
            playlist.best_image_url(false).as_deref() == Some("mini.jpg"),
            format!(
                "thumbnail should prefer mini: {:?} != {:?}",
                playlist.best_image_url(false).as_deref(),
                Some("mini.jpg")
            ),
        )?;
        Ok(())
    }

    #[test]
    fn search_playlists_deserializes_results() -> Result<(), QobuzApiError> {
        let body = r#"{"playlists":{"items":[{"id":"pl1","name":"Jazz Mix"}],"total":1}}"#;
        let server = MockServer::start(200, body)?;
        let service = make_service(&server.base_url())?;
        let rt = Runtime::new()?;
        let result = rt.block_on(search_playlists(&service, "Jazz", Some(5), None))?;
        let items = result.items.ok_or_else(|| UnexpectedApiResponseError {
            message: "search_playlists_deserializes_results missing items".into(),
            status: None,
        })?;
        require(
            items.len() == 1,
            format!("expected one playlist: {:?} != {:?}", items.len(), 1),
        )?;
        require(
            items.first().and_then(|i| i.name.as_deref()) == Some("Jazz Mix"),
            format!(
                "unexpected playlist name: {:?} != {:?}",
                items.first().and_then(|i| i.name.as_deref()),
                Some("Jazz Mix")
            ),
        )?;
        Ok(())
    }

    #[test]
    fn search_playlists_empty_results() -> Result<(), QobuzApiError> {
        let body = r#"{"playlists":{"items":[],"total":0}}"#;
        let server = MockServer::start(200, body)?;
        let service = make_service(&server.base_url())?;
        let rt = Runtime::new()?;
        let result = rt.block_on(search_playlists(&service, "Nothing", None, None))?;
        let items = result.items.ok_or_else(|| UnexpectedApiResponseError {
            message: "search_playlists_empty_results missing items".into(),
            status: None,
        })?;
        require(items.is_empty(), "expected empty search results".into())?;
        Ok(())
    }

    #[test]
    fn get_playlist_by_id() -> Result<(), QobuzApiError> {
        let body = r#"{"id":"pl42","name":"My Playlist","tracks_count":10}"#;
        let server = MockServer::start(200, body)?;
        let service = make_service(&server.base_url())?;
        let rt = Runtime::new()?;
        let playlist = rt.block_on(get_playlist(&service, "pl42", None))?;
        require(
            playlist.name.as_deref() == Some("My Playlist"),
            format!(
                "unexpected playlist name: {:?} != {:?}",
                playlist.name.as_deref(),
                Some("My Playlist")
            ),
        )?;
        let playlist = rt.block_on(get_playlist(&service, "pl42", Some("tracks")))?;
        require(
            playlist.name.as_deref() == Some("My Playlist"),
            format!(
                "unexpected playlist name: {:?} != {:?}",
                playlist.name.as_deref(),
                Some("My Playlist")
            ),
        )?;
        require(
            playlist.tracks_count == Some(10),
            format!(
                "unexpected tracks count: {:?} != {:?}",
                playlist.tracks_count,
                Some(10)
            ),
        )?;
        Ok(())
    }

    #[test]
    fn search_playlists_error_response() -> Result<(), QobuzApiError> {
        let body = r#"{"status":"error","code":401,"message":"Unauthorized"}"#;
        let server = MockServer::start(401, body)?;
        let service = make_service(&server.base_url())?;
        let rt = Runtime::new()?;
        let result = rt.block_on(search_playlists(&service, "fail", None, None));
        require(
            result.is_err(),
            format!("expected error response: {result:?}"),
        )?;
        Ok(())
    }

    #[test]
    fn get_playlist_not_found() -> Result<(), QobuzApiError> {
        let body = r#"{"status":"error","code":404,"message":"Playlist not found"}"#;
        let server = MockServer::start(404, body)?;
        let service = make_service(&server.base_url())?;
        let rt = Runtime::new()?;
        let result = rt.block_on(get_playlist(&service, "nonexistent", None));
        require(
            result.is_err(),
            format!("expected not-found error: {result:?}"),
        )?;
        Ok(())
    }
}
