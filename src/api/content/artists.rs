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
    use tokio::runtime::Runtime;

    use crate::{
        api::{
            content::artists::{get_artist, get_release_list, search_artists},
            dev_server::{MockServer, make_service},
        },
        errors::{
            QobuzApiError::{self, UnexpectedApiResponseError},
            diagnostics::require,
        },
    };

    #[test]
    fn search_artists_deserializes_results() -> Result<(), QobuzApiError> {
        let body = r#"{"artists":{"items":[{"id":1,"name":"Miles Davis"}],"total":1}}"#;
        let server = MockServer::start(200, body)?;
        let service = make_service(&server.base_url())?;
        let rt = Runtime::new()?;
        let result = rt.block_on(search_artists(&service, "Miles", Some(5), None))?;
        let items = result.items.ok_or_else(|| UnexpectedApiResponseError {
            message: "search_artists_deserializes_results missing items".into(),
            status: None,
        })?;
        require(
            items.len() == 1,
            format!("expected one artist: {:?} != {:?}", items.len(), 1),
        )?;
        require(
            items.first().and_then(|i| i.name.as_deref()) == Some("Miles Davis"),
            format!(
                "unexpected artist name: {:?} != {:?}",
                items.first().and_then(|i| i.name.as_deref()),
                Some("Miles Davis")
            ),
        )?;
        Ok(())
    }

    #[test]
    fn search_artists_empty_results() -> Result<(), QobuzApiError> {
        let body = r#"{"artists":{"items":[],"total":0}}"#;
        let server = MockServer::start(200, body)?;
        let service = make_service(&server.base_url())?;
        let rt = Runtime::new()?;
        let result = rt.block_on(search_artists(&service, "Nobody", None, None))?;
        let items = result.items.ok_or_else(|| UnexpectedApiResponseError {
            message: "search_artists_empty_results missing items".into(),
            status: None,
        })?;
        require(items.is_empty(), "expected empty search results".into())?;
        Ok(())
    }

    #[test]
    fn get_artist_by_id() -> Result<(), QobuzApiError> {
        let body = r#"{"id":42,"name":"Coltrane"}"#;
        let server = MockServer::start(200, body)?;
        let service = make_service(&server.base_url())?;
        let rt = Runtime::new()?;
        let artist = rt.block_on(get_artist(&service, 42, None))?;
        require(
            artist.name.as_deref() == Some("Coltrane"),
            format!(
                "get_artist_by_id unexpected artist name: {:?} != {:?}",
                artist.name.as_deref(),
                Some("Coltrane")
            ),
        )?;
        Ok(())
    }

    #[test]
    fn get_artist_error_response() -> Result<(), QobuzApiError> {
        let body = r#"{"status":"error","code":404,"message":"Not found"}"#;
        let server = MockServer::start(404, body)?;
        let service = make_service(&server.base_url())?;
        let rt = Runtime::new()?;
        let result = rt.block_on(get_artist(&service, 99999, None));
        require(
            result.is_err(),
            format!("expected error response: {result:?}"),
        )?;
        Ok(())
    }

    #[test]
    fn get_artist_with_extra() -> Result<(), QobuzApiError> {
        let body = r#"{"id":42,"name":"Coltrane","albums_count":10}"#;
        let server = MockServer::start(200, body)?;
        let service = make_service(&server.base_url())?;
        let rt = Runtime::new()?;
        let artist = rt.block_on(get_artist(&service, 42, Some("albums")))?;
        require(
            artist.name.as_deref() == Some("Coltrane"),
            format!(
                "get_artist_with_extra unexpected artist name: {:?} != {:?}",
                artist.name.as_deref(),
                Some("Coltrane")
            ),
        )?;
        Ok(())
    }

    #[test]
    fn get_release_list_returns_albums() -> Result<(), QobuzApiError> {
        let body = r#"{"items":[{"id":"a1","title":"A Love Supreme"}],"total":1}"#;
        let server = MockServer::start(200, body)?;
        let service = make_service(&server.base_url())?;
        let rt = Runtime::new()?;
        let result = rt.block_on(get_release_list(&service, 42, Some(5), None))?;
        let items = result.items.ok_or_else(|| UnexpectedApiResponseError {
            message: "get_release_list_returns_albums missing items".into(),
            status: None,
        })?;
        require(
            items.len() == 1,
            format!(
                "get_release_list_returns_albums expected one release: {:?} != {:?}",
                items.len(),
                1
            ),
        )?;
        require(
            items.first().and_then(|i| i.title.as_deref()) == Some("A Love Supreme"),
            format!(
                "unexpected release title: {:?} != {:?}",
                items.first().and_then(|i| i.title.as_deref()),
                Some("A Love Supreme")
            ),
        )?;
        Ok(())
    }
}
