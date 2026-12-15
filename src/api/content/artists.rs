//! Artist search and browse operations.

use crate::{
    api::{
        content::{
            get_by_id, paginated,
            records::{Album, Artist, ArtistSearchResponse, ItemSearchResult},
            search,
        },
        service_state::QobuzApiService,
    },
    errors::QobuzApiError,
};

/// Searches for artists matching the query.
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
/// A paginated `ItemSearchResult` containing matching artists.
///
/// # Errors
///
/// Returns a `QobuzApiError` if not authenticated or the API request fails.
pub async fn search_artists(
    service: &QobuzApiService,
    query: &str,
    limit: Option<i32>,
    offset: Option<i32>,
) -> Result<ItemSearchResult<Box<Artist>>, QobuzApiError> {
    let resp: ArtistSearchResponse =
        search(service, "/artist/search", query, limit, offset).await?;
    Ok(resp.artists)
}

/// Retrieves artist details by ID.
///
/// # Arguments
///
/// * `service` - Authenticated API service
/// * `artist_id` - Artist identifier
/// * `extra` - Optional extra fields to include
///
/// # Returns
///
/// The artist details.
///
/// # Errors
///
/// Returns a `QobuzApiError` if not authenticated or the API request fails.
pub async fn get_artist(
    service: &QobuzApiService,
    artist_id: i32,
    extra: Option<&str>,
) -> Result<Artist, QobuzApiError> {
    get_by_id(service, "/artist/get", "artist_id", artist_id, extra).await
}

/// Retrieves an artist's release list (discography).
///
/// # Arguments
///
/// * `service` - Authenticated API service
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
/// Returns a `QobuzApiError` if not authenticated or the API request fails.
pub async fn get_release_list(
    service: &QobuzApiService,
    artist_id: i32,
    limit: Option<i32>,
    offset: Option<i32>,
) -> Result<ItemSearchResult<Box<Album>>, QobuzApiError> {
    paginated(
        service,
        "/artist/getReleasesList",
        "artist_id",
        artist_id,
        limit,
        offset,
    )
    .await
}

#[cfg(test)]
mod tests {
    use crate::api::{
        content::artists::{get_artist, get_release_list, search_artists},
        dev_server::setup_mock_runtime_service,
    };

    fn exercise_search_artists_deserializes_results() -> Option<()> {
        let body = r#"{"artists":{"items":[{"id":1,"name":"Miles Davis"}],"total":1}}"#;
        let (_, service, rt) = setup_mock_runtime_service(200, body)?;
        let res_4 = rt.block_on(search_artists(&service, "Miles", Some(5), None));
        assert!(res_4.is_ok(), "block_on must succeed: {res_4:?}");
        let Ok(result) = res_4 else {
            return None;
        };
        assert!(
            result.items.is_some(),
            "search_artists_deserializes_results missing items"
        );
        let items = result.items?;
        assert!(
            items.len() == 1,
            "{}",
            format!("expected one artist: {:?} != {:?}", items.len(), 1)
        );
        assert!(
            items.first().and_then(|i| i.name.as_deref()) == Some("Miles Davis"),
            "{}",
            format!(
                "unexpected artist name: {:?} != {:?}",
                items.first().and_then(|i| i.name.as_deref()),
                Some("Miles Davis")
            )
        );
        Some(())
    }

    fn exercise_search_artists_empty_results() -> Option<()> {
        let body = r#"{"artists":{"items":[],"total":0}}"#;
        let (_, service, rt) = setup_mock_runtime_service(200, body)?;
        let res_4 = rt.block_on(search_artists(&service, "Nobody", None, None));
        assert!(res_4.is_ok(), "block_on must succeed: {res_4:?}");
        let Ok(result) = res_4 else {
            return None;
        };
        assert!(
            result.items.is_some(),
            "search_artists_empty_results missing items"
        );
        let items = result.items?;
        assert!(items.is_empty(), "{}", "expected empty search results");
        Some(())
    }

    fn exercise_get_artist_by_id() -> Option<()> {
        let body = r#"{"id":42,"name":"Coltrane"}"#;
        let (_, service, rt) = setup_mock_runtime_service(200, body)?;
        let res_1 = rt.block_on(get_artist(&service, 42, None));
        assert!(res_1.is_ok(), "block_on must succeed: {res_1:?}");
        let Ok(artist) = res_1 else {
            return None;
        };
        assert!(
            artist.name.as_deref() == Some("Coltrane"),
            "{}",
            format!(
                "get_artist_by_id unexpected artist name: {:?} != {:?}",
                artist.name.as_deref(),
                Some("Coltrane")
            )
        );
        Some(())
    }

    fn exercise_get_artist_error_response() -> Option<()> {
        let body = r#"{"status":"error","code":404,"message":"Not found"}"#;
        let (_, service, rt) = setup_mock_runtime_service(404, body)?;
        let result = rt.block_on(get_artist(&service, 99999, None));
        assert!(
            result.is_err(),
            "{}",
            format!("expected error response: {result:?}")
        );
        Some(())
    }

    fn exercise_get_artist_with_extra() -> Option<()> {
        let body = r#"{"id":42,"name":"Coltrane","albums_count":10}"#;
        let (_, service, rt) = setup_mock_runtime_service(200, body)?;
        let res_4 = rt.block_on(get_artist(&service, 42, Some("albums")));
        assert!(res_4.is_ok(), "block_on must succeed: {res_4:?}");
        let Ok(artist) = res_4 else {
            return None;
        };
        assert!(
            artist.name.as_deref() == Some("Coltrane"),
            "{}",
            format!(
                "get_artist_with_extra unexpected artist name: {:?} != {:?}",
                artist.name.as_deref(),
                Some("Coltrane")
            )
        );
        Some(())
    }

    fn exercise_get_release_list_returns_albums() -> Option<()> {
        let body = r#"{"items":[{"id":"a1","title":"A Love Supreme"}],"total":1}"#;
        let (_, service, rt) = setup_mock_runtime_service(200, body)?;
        let res_4 = rt.block_on(get_release_list(&service, 42, Some(5), None));
        assert!(res_4.is_ok(), "block_on must succeed: {res_4:?}");
        let Ok(result) = res_4 else {
            return None;
        };
        assert!(
            result.items.is_some(),
            "get_release_list_returns_albums missing items"
        );
        let items = result.items?;
        assert!(
            items.len() == 1,
            "{}",
            format!(
                "get_release_list_returns_albums expected one release: {:?} != {:?}",
                items.len(),
                1
            )
        );
        assert!(
            items.first().and_then(|i| i.title.as_deref()) == Some("A Love Supreme"),
            "{}",
            format!(
                "unexpected release title: {:?} != {:?}",
                items.first().and_then(|i| i.title.as_deref()),
                Some("A Love Supreme")
            )
        );
        Some(())
    }

    #[test]
    fn search_artists_deserializes_results() {
        assert!(
            exercise_search_artists_deserializes_results().is_some(),
            "search_artists_deserializes_results must verify"
        );
    }

    #[test]
    fn search_artists_empty_results() {
        assert!(
            exercise_search_artists_empty_results().is_some(),
            "search_artists_empty_results must verify"
        );
    }

    #[test]
    fn get_artist_by_id() {
        assert!(
            exercise_get_artist_by_id().is_some(),
            "get_artist_by_id must verify"
        );
    }

    #[test]
    fn get_artist_error_response() {
        assert!(
            exercise_get_artist_error_response().is_some(),
            "get_artist_error_response must verify"
        );
    }

    #[test]
    fn get_artist_with_extra() {
        assert!(
            exercise_get_artist_with_extra().is_some(),
            "get_artist_with_extra must verify"
        );
    }

    #[test]
    fn get_release_list_returns_albums() {
        assert!(
            exercise_get_release_list_returns_albums().is_some(),
            "get_release_list_returns_albums must verify"
        );
    }
}
