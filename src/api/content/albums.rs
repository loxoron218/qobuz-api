//! Album search and browse operations.

use crate::{
    api::{
        content::{
            get_by_id,
            records::{Album, AlbumSearchResponse, ItemSearchResult},
            search,
        },
        service_state::QobuzApiService,
    },
    errors::QobuzApiError,
};

/// Searches for albums matching the query.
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
/// A paginated `ItemSearchResult` containing matching albums.
///
/// # Errors
///
/// Returns a `QobuzApiError` if not authenticated or the API request fails.
pub async fn search_albums(
    service: &QobuzApiService,
    query: &str,
    limit: Option<i32>,
    offset: Option<i32>,
) -> Result<ItemSearchResult<Box<Album>>, QobuzApiError> {
    let resp: AlbumSearchResponse = search(service, "/album/search", query, limit, offset).await?;
    Ok(resp.albums)
}

/// Retrieves album details by ID.
///
/// # Arguments
///
/// * `service` - Authenticated API service
/// * `album_id` - Album identifier
/// * `extra` - Optional extra fields to include (e.g., `"track_ids"`)
///
/// # Returns
///
/// The album details.
///
/// # Errors
///
/// Returns a `QobuzApiError` if not authenticated or the API request fails.
pub async fn get_album(
    service: &QobuzApiService,
    album_id: &str,
    extra: Option<&str>,
) -> Result<Album, QobuzApiError> {
    get_by_id(service, "/album/get", "album_id", album_id, extra).await
}

#[cfg(test)]
mod tests {

    use crate::{
        api::{
            content::{
                albums::{get_album, search_albums},
                records::Album,
            },
            dev_server::setup_mock_runtime_service,
        },
        errors::QobuzApiError::UnexpectedApiResponseError,
    };

    fn exercise_search_albums_deserializes_results() -> Option<()> {
        let body = r#"{"albums":{"items":[{"id":"123","title":"Test Album"}],"total":1}}"#;
        let (_, service, rt) = setup_mock_runtime_service(200, body)?;
        let res_4 = rt.block_on(search_albums(&service, "Test", Some(5), None));
        assert!(res_4.is_ok(), "block_on must succeed: {res_4:?}");
        let Ok(result) = res_4 else {
            return None;
        };
        assert!(
            result.items.is_some(),
            "search_albums_deserializes_results missing items"
        );
        let items = result.items?;
        assert!(
            items.len() == 1,
            "{}",
            format!("expected one album: {:?} != {:?}", items.len(), 1)
        );
        assert!(
            items.first().and_then(|i| i.title.as_deref()) == Some("Test Album"),
            "{}",
            format!(
                "unexpected album title: {:?} != {:?}",
                items.first().and_then(|i| i.title.as_deref()),
                Some("Test Album")
            )
        );
        Some(())
    }

    fn exercise_search_albums_empty_results() -> Option<()> {
        let body = r#"{"albums":{"items":[],"total":0}}"#;
        let (_, service, rt) = setup_mock_runtime_service(200, body)?;
        let res_4 = rt.block_on(search_albums(&service, "Nonexistent", None, None));
        assert!(res_4.is_ok(), "block_on must succeed: {res_4:?}");
        let Ok(result) = res_4 else {
            return None;
        };
        assert!(
            result.items.is_some(),
            "search_albums_empty_results missing items"
        );
        let items = result.items?;
        assert!(items.is_empty(), "{}", "expected empty search results");
        Some(())
    }

    fn exercise_search_albums_error_response() -> Option<()> {
        let body = r#"{"status":"error","code":400,"message":"Bad request"}"#;
        let (_, service, rt) = setup_mock_runtime_service(400, body)?;
        let result = rt.block_on(search_albums(&service, "Test", None, None));
        assert!(
            result.is_err(),
            "{}",
            format!("expected error response: {result:?}")
        );
        Some(())
    }

    fn exercise_get_album_by_id() -> Option<()> {
        let body = r#"{"id":"sr6843","title":"Kind of Blue","tracks_count":5}"#;
        let (_, service, rt) = setup_mock_runtime_service(200, body)?;
        let res_4 = rt.block_on(get_album(&service, "sr6843", None));
        assert!(res_4.is_ok(), "block_on must succeed: {res_4:?}");
        let Ok(album) = res_4 else {
            return None;
        };
        assert!(
            album.title.as_deref() == Some("Kind of Blue"),
            "{}",
            format!(
                "unexpected album title: {:?} != {:?}",
                album.title.as_deref(),
                Some("Kind of Blue")
            )
        );
        assert!(
            album.tracks_count == Some(5),
            "{}",
            format!(
                "unexpected tracks count: {:?} != {:?}",
                album.tracks_count,
                Some(5)
            )
        );
        Some(())
    }

    fn exercise_get_album_with_extra_param() -> Option<()> {
        let body = r#"{"id":"sr6843","title":"Kind of Blue","track_ids":[1,2,3]}"#;
        let (_, service, rt) = setup_mock_runtime_service(200, body)?;
        let res_4 = rt.block_on(get_album(&service, "sr6843", Some("track_ids")));
        assert!(res_4.is_ok(), "block_on must succeed: {res_4:?}");
        let Ok(album) = res_4 else {
            return None;
        };
        let res_5 = album.track_ids.ok_or_else(|| UnexpectedApiResponseError {
            message: "get_album_with_extra_param missing ids".into(),
            status: None,
        });
        assert!(res_5.is_ok(), "ok_or_else must succeed: {res_5:?}");
        let Ok(ids) = res_5 else {
            return None;
        };
        assert!(
            ids == vec![1, 2, 3],
            "{}",
            format!("unexpected track ids: {ids:?} != {:?}", vec![1, 2, 3])
        );
        Some(())
    }

    fn exercise_get_album_not_found() -> Option<()> {
        let body = r#"{"status":"error","code":404,"message":"Album not found"}"#;
        let (_, service, rt) = setup_mock_runtime_service(404, body)?;
        let result = rt.block_on(get_album(&service, "nonexistent", None));
        assert!(
            result.is_err(),
            "{}",
            format!("expected not-found error: {result:?}")
        );
        Some(())
    }

    #[test]
    fn extension_for_format_maps_types() {
        assert!(
            Album::extension_for_format(5) == "mp3",
            "{}",
            format!(
                "MP3 should map to mp3: {:?} != {:?}",
                Album::extension_for_format(5),
                "mp3"
            )
        );
        assert!(
            Album::extension_for_format(6) == "flac",
            "{}",
            format!(
                "FLAC should map to flac: {:?} != {:?}",
                Album::extension_for_format(6),
                "flac"
            )
        );
        assert!(
            Album::extension_for_format(27) == "flac",
            "{}",
            format!(
                "hi-res should map to flac: {:?} != {:?}",
                Album::extension_for_format(27),
                "flac"
            )
        );
    }

    #[test]
    fn search_albums_deserializes_results() {
        assert!(
            exercise_search_albums_deserializes_results().is_some(),
            "search_albums_deserializes_results must verify"
        );
    }

    #[test]
    fn search_albums_empty_results() {
        assert!(
            exercise_search_albums_empty_results().is_some(),
            "search_albums_empty_results must verify"
        );
    }

    #[test]
    fn search_albums_error_response() {
        assert!(
            exercise_search_albums_error_response().is_some(),
            "search_albums_error_response must verify"
        );
    }

    #[test]
    fn get_album_by_id() {
        assert!(
            exercise_get_album_by_id().is_some(),
            "get_album_by_id must verify"
        );
    }

    #[test]
    fn get_album_with_extra_param() {
        assert!(
            exercise_get_album_with_extra_param().is_some(),
            "get_album_with_extra_param must verify"
        );
    }

    #[test]
    fn get_album_not_found() {
        assert!(
            exercise_get_album_not_found().is_some(),
            "get_album_not_found must verify"
        );
    }
}
