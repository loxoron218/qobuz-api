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

    use crate::api::{
        content::{
            playlists::{get_playlist, search_playlists},
            records::{Playlist, PlaylistOwner, User},
        },
        dev_server::setup_mock_runtime_service,
    };

    fn exercise_search_playlists_deserializes_results() -> Option<()> {
        let body = r#"{"playlists":{"items":[{"id":"pl1","name":"Jazz Mix"}],"total":1}}"#;
        let (_, service, rt) = setup_mock_runtime_service(200, body)?;
        let res_4 = rt.block_on(search_playlists(&service, "Jazz", Some(5), None));
        assert!(res_4.is_ok(), "block_on must succeed: {res_4:?}");
        let Ok(result) = res_4 else {
            return None;
        };
        assert!(
            result.items.is_some(),
            "search_playlists_deserializes_results missing items"
        );
        let items = result.items?;
        assert!(
            items.len() == 1,
            "{}",
            format!("expected one playlist: {:?} != {:?}", items.len(), 1)
        );
        assert!(
            items.first().and_then(|i| i.name.as_deref()) == Some("Jazz Mix"),
            "{}",
            format!(
                "unexpected playlist name: {:?} != {:?}",
                items.first().and_then(|i| i.name.as_deref()),
                Some("Jazz Mix")
            )
        );
        Some(())
    }

    fn exercise_search_playlists_empty_results() -> Option<()> {
        let body = r#"{"playlists":{"items":[],"total":0}}"#;
        let (_, service, rt) = setup_mock_runtime_service(200, body)?;
        let res_4 = rt.block_on(search_playlists(&service, "Nothing", None, None));
        assert!(res_4.is_ok(), "block_on must succeed: {res_4:?}");
        let Ok(result) = res_4 else {
            return None;
        };
        assert!(
            result.items.is_some(),
            "search_playlists_empty_results missing items"
        );
        let items = result.items?;
        assert!(items.is_empty(), "{}", "expected empty search results");
        Some(())
    }

    fn exercise_get_playlist_by_id() -> Option<()> {
        let body = r#"{"id":"pl42","name":"My Playlist","tracks_count":10}"#;
        let (_, service, rt) = setup_mock_runtime_service(200, body)?;
        let res_4 = rt.block_on(get_playlist(&service, "pl42", None));
        assert!(res_4.is_ok(), "block_on must succeed: {res_4:?}");
        let Ok(playlist) = res_4 else {
            return None;
        };
        assert!(
            playlist.name.as_deref() == Some("My Playlist"),
            "{}",
            format!(
                "unexpected playlist name: {:?} != {:?}",
                playlist.name.as_deref(),
                Some("My Playlist")
            )
        );
        let res_5 = rt.block_on(get_playlist(&service, "pl42", Some("tracks")));
        assert!(res_5.is_ok(), "block_on must succeed: {res_5:?}");
        let Ok(playlist) = res_5 else {
            return None;
        };
        assert!(
            playlist.name.as_deref() == Some("My Playlist"),
            "{}",
            format!(
                "unexpected playlist name: {:?} != {:?}",
                playlist.name.as_deref(),
                Some("My Playlist")
            )
        );
        assert!(
            playlist.tracks_count == Some(10),
            "{}",
            format!(
                "unexpected tracks count: {:?} != {:?}",
                playlist.tracks_count,
                Some(10)
            )
        );
        Some(())
    }

    fn exercise_search_playlists_error_response() -> Option<()> {
        let body = r#"{"status":"error","code":401,"message":"Unauthorized"}"#;
        let (_, service, rt) = setup_mock_runtime_service(401, body)?;
        let result = rt.block_on(search_playlists(&service, "fail", None, None));
        assert!(
            result.is_err(),
            "{}",
            format!("expected error response: {result:?}")
        );
        Some(())
    }

    fn exercise_get_playlist_not_found() -> Option<()> {
        let body = r#"{"status":"error","code":404,"message":"Playlist not found"}"#;
        let (_, service, rt) = setup_mock_runtime_service(404, body)?;
        let result = rt.block_on(get_playlist(&service, "nonexistent", None));
        assert!(
            result.is_err(),
            "{}",
            format!("expected not-found error: {result:?}")
        );
        Some(())
    }

    #[test]
    fn creator_name_prefers_display() {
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
        assert!(
            playlist.creator_name() == Some("Creator"),
            "{}",
            format!(
                "should prefer creator: {:?} != {:?}",
                playlist.creator_name(),
                Some("Creator")
            )
        );
    }

    #[test]
    fn best_image_url_prefers_banner() {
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
        assert!(
            playlist.best_image_url(true).as_deref() == Some("large.jpg"),
            "{}",
            format!(
                "large should prefer banner: {:?} != {:?}",
                playlist.best_image_url(true).as_deref(),
                Some("large.jpg")
            )
        );
        assert!(
            playlist.best_image_url(false).as_deref() == Some("mini.jpg"),
            "{}",
            format!(
                "thumbnail should prefer mini: {:?} != {:?}",
                playlist.best_image_url(false).as_deref(),
                Some("mini.jpg")
            )
        );
    }

    #[test]
    fn search_playlists_deserializes_results() {
        assert!(
            exercise_search_playlists_deserializes_results().is_some(),
            "search_playlists_deserializes_results must verify"
        );
    }

    #[test]
    fn search_playlists_empty_results() {
        assert!(
            exercise_search_playlists_empty_results().is_some(),
            "search_playlists_empty_results must verify"
        );
    }

    #[test]
    fn get_playlist_by_id() {
        assert!(
            exercise_get_playlist_by_id().is_some(),
            "get_playlist_by_id must verify"
        );
    }

    #[test]
    fn search_playlists_error_response() {
        assert!(
            exercise_search_playlists_error_response().is_some(),
            "search_playlists_error_response must verify"
        );
    }

    #[test]
    fn get_playlist_not_found() {
        assert!(
            exercise_get_playlist_not_found().is_some(),
            "get_playlist_not_found must verify"
        );
    }
}
