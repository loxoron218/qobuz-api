//! Catalog search: searches all content types simultaneously.

use tokio::try_join;

use crate::{
    api::{
        content::{
            albums::search_albums, artists::search_artists, playlists::search_playlists,
            records::SearchResult, tracks::search_tracks,
        },
        service_state::QobuzApiService,
    },
    errors::QobuzApiError,
};

/// Searches all content types (albums, artists, tracks, playlists).
///
/// Returns grouped results for each content type.
///
/// # Arguments
///
/// * `service` - Authenticated API service
/// * `query` - Search query string
/// * `limit` - Maximum number of results per content type
/// * `offset` - Pagination offset
///
/// # Returns
///
/// A `SearchResult` with grouped results for each content type.
///
/// # Errors
///
/// Returns a `QobuzApiError` if any of the parallel search requests fails.
pub async fn search_catalog(
    service: &QobuzApiService,
    query: &str,
    limit: Option<i32>,
    offset: Option<i32>,
) -> Result<SearchResult, QobuzApiError> {
    let (albums, artists, tracks, playlists) = try_join!(
        search_albums(service, query, limit, offset),
        search_artists(service, query, limit, offset),
        search_tracks(service, query, limit, offset),
        search_playlists(service, query, limit, offset),
    )?;

    Ok(SearchResult {
        albums: Some(albums),
        artists: Some(artists),
        tracks: Some(tracks),
        playlists: Some(playlists),
    })
}

#[cfg(test)]
mod tests {

    use crate::api::{
        content::catalog::search_catalog, dev_server::setup_mock_runtime_service_with_requests,
    };

    fn exercise_search_catalog_groups_all_types() -> Option<()> {
        let body = r#"{"albums":{"items":[],"total":0},"artists":{"items":[],"total":0},"tracks":{"items":[],"total":0},"playlists":{"items":[],"total":0}}"#;
        let (_, service, rt) = setup_mock_runtime_service_with_requests(200, body, 16)?;
        let res_4 = rt.block_on(search_catalog(&service, "Test", Some(5), None));
        assert!(res_4.is_ok(), "block_on must succeed: {res_4:?}");
        let Ok(result) = res_4 else {
            return None;
        };
        assert!(result.albums.is_some(), "{}", "expected albums group");
        assert!(result.artists.is_some(), "{}", "expected artists group");
        assert!(result.tracks.is_some(), "{}", "expected tracks group");
        assert!(result.playlists.is_some(), "{}", "expected playlists group");
        Some(())
    }

    fn exercise_search_catalog_error_stops_all() -> Option<()> {
        let body = r#"{"status":"error","code":500,"message":"Fail"}"#;
        let (_, service, rt) = setup_mock_runtime_service_with_requests(500, body, 16)?;
        let result = rt.block_on(search_catalog(&service, "fail", None, None));
        assert!(
            result.is_err(),
            "{}",
            format!("expected catalog error: {result:?}")
        );
        Some(())
    }

    #[test]
    fn search_catalog_groups_all_types() {
        assert!(
            exercise_search_catalog_groups_all_types().is_some(),
            "search_catalog_groups_all_types must verify"
        );
    }

    #[test]
    fn search_catalog_error_stops_all() {
        assert!(
            exercise_search_catalog_error_stops_all().is_some(),
            "search_catalog_error_stops_all must verify"
        );
    }
}
