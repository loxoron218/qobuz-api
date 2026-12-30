//! Service delegates for content search operations.

use crate::{
    api::{
        block_on,
        content::{
            albums::search_albums,
            artists::search_artists,
            catalog::search_catalog,
            playlists::search_playlists,
            records::{Album, Artist, ItemSearchResult, Playlist, SearchResult, Track},
            tracks::search_tracks,
        },
        service_state::QobuzApiService,
    },
    errors::QobuzApiError,
};

impl QobuzApiService {
    /// Searches all content types (albums, artists, tracks, playlists).
    ///
    /// Returns grouped results for each content type.
    ///
    /// # Arguments
    ///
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
    /// Returns a `QobuzApiError` if the API request fails.
    pub fn search_catalog(
        &self,
        query: &str,
        limit: Option<i32>,
        offset: Option<i32>,
    ) -> Result<SearchResult, QobuzApiError> {
        block_on(search_catalog(self, query, limit, offset))
    }

    /// Searches for albums matching the query.
    ///
    /// # Arguments
    ///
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
    /// Returns a `QobuzApiError` if the API request fails.
    pub fn search_albums(
        &self,
        query: &str,
        limit: Option<i32>,
        offset: Option<i32>,
    ) -> Result<ItemSearchResult<Box<Album>>, QobuzApiError> {
        block_on(search_albums(self, query, limit, offset))
    }

    /// Searches for artists matching the query.
    ///
    /// # Arguments
    ///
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
    /// Returns a `QobuzApiError` if the API request fails.
    pub fn search_artists(
        &self,
        query: &str,
        limit: Option<i32>,
        offset: Option<i32>,
    ) -> Result<ItemSearchResult<Box<Artist>>, QobuzApiError> {
        block_on(search_artists(self, query, limit, offset))
    }

    /// Searches for tracks matching the query.
    ///
    /// # Arguments
    ///
    /// * `query` - Search query string
    /// * `limit` - Maximum number of results to return
    /// * `offset` - Pagination offset
    ///
    /// # Returns
    ///
    /// A paginated `ItemSearchResult` containing matching tracks.
    ///
    /// # Errors
    ///
    /// Returns a `QobuzApiError` if the API request fails.
    pub fn search_tracks(
        &self,
        query: &str,
        limit: Option<i32>,
        offset: Option<i32>,
    ) -> Result<ItemSearchResult<Box<Track>>, QobuzApiError> {
        block_on(search_tracks(self, query, limit, offset))
    }

    /// Searches for playlists matching the query.
    ///
    /// # Arguments
    ///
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
    /// Returns a `QobuzApiError` if the API request fails.
    pub fn search_playlists(
        &self,
        query: &str,
        limit: Option<i32>,
        offset: Option<i32>,
    ) -> Result<ItemSearchResult<Box<Playlist>>, QobuzApiError> {
        block_on(search_playlists(self, query, limit, offset))
    }
}
#[cfg(test)]
mod tests {
    use crate::{
        api::dev_server::{setup_mock_service, setup_mock_service_with_requests},
        errors::QobuzApiError::UnexpectedApiResponseError,
    };

    fn exercise_search_catalog_delegate_returns_all_groups() -> Option<()> {
        let body = r#"{"albums":{"items":[{"id":"s1","title":"Blue"}],"total":1},"artists":{"items":[],"total":0},"tracks":{"items":[],"total":0},"playlists":{"items":[],"total":0}}"#;
        let (_, service) = setup_mock_service_with_requests(200, body, true, 16)?;
        let res_3 = service.search_catalog("blue", Some(3), None);
        assert!(res_3.is_ok(), "search_catalog must succeed: {res_3:?}");
        let Ok(result) = res_3 else {
            return None;
        };
        let res_4 = result.albums.ok_or_else(|| UnexpectedApiResponseError {
            message: "search_catalog_delegate_returns_all_groups missing albums".into(),
            status: None,
        });
        assert!(res_4.is_ok(), "ok_or_else must succeed: {res_4:?}");
        let Ok(albums) = res_4 else {
            return None;
        };
        assert!(
            albums.total == Some(1),
            "{}",
            format!("expected total 1: {:?} != {:?}", albums.total, Some(1))
        );
        assert!(
            albums.items.is_some(),
            "search_catalog_delegate_returns_all_groups missing items"
        );
        let items = albums.items?;
        assert!(
            items.first().and_then(|a| a.title.as_deref()) == Some("Blue"),
            "{}",
            format!("search_catalog_delegate unexpected album title: {items:?}")
        );
        assert!(
            result.artists.is_some() && result.tracks.is_some() && result.playlists.is_some(),
            "{}",
            "expected all result groups"
        );
        Some(())
    }

    fn exercise_search_albums_delegate_finds_matches() -> Option<()> {
        let (_, service) = setup_mock_service(
            200,
            r#"{"albums":{"items":[{"id":"x1","title":"Blue Train"}],"total":1}}"#,
            true,
        )?;
        let res_3 = service.search_albums("blue train", Some(5), None);
        assert!(res_3.is_ok(), "search_albums must succeed: {res_3:?}");
        let Ok(result) = res_3 else {
            return None;
        };
        assert!(
            result.total == Some(1),
            "{}",
            format!(
                "search_albums_delegate expected total 1: {:?} != {:?}",
                result.total,
                Some(1)
            )
        );
        assert!(
            result.items.is_some(),
            "search_albums_delegate_finds_matches missing items"
        );
        let items = result.items?;
        assert!(
            items.len() == 1,
            "{}",
            format!(
                "search_albums_delegate expected one match: {:?} != {:?}",
                items.len(),
                1
            )
        );
        assert!(
            items.first().and_then(|a| a.title.as_deref()) == Some("Blue Train"),
            "{}",
            format!("search_albums_delegate unexpected album title: {items:?}")
        );
        Some(())
    }

    fn exercise_search_artists_delegate_finds_matches() -> Option<()> {
        let (_, service) = setup_mock_service(
            200,
            r#"{"artists":{"items":[{"id":7,"name":"Miles Davis"}],"total":1}}"#,
            true,
        )?;
        let res_3 = service.search_artists("miles", Some(10), None);
        assert!(res_3.is_ok(), "search_artists must succeed: {res_3:?}");
        let Ok(result) = res_3 else {
            return None;
        };
        assert!(
            result.items.is_some(),
            "search_artists_delegate_finds_matches missing items"
        );
        let items = result.items?;
        assert!(
            items.len() == 1,
            "{}",
            format!(
                "search_artists_delegate expected one match: {:?} != {:?}",
                items.len(),
                1
            )
        );
        assert!(
            items.first().and_then(|a| a.name.as_deref()) == Some("Miles Davis"),
            "{}",
            format!("unexpected artist name: {items:?}")
        );
        Some(())
    }

    fn exercise_search_tracks_delegate_finds_matches() -> Option<()> {
        let (_, service) = setup_mock_service(
            200,
            r#"{"tracks":{"items":[{"id":9,"title":"So What"}],"total":1}}"#,
            true,
        )?;
        let res_3 = service.search_tracks("so what", None, None);
        assert!(res_3.is_ok(), "search_tracks must succeed: {res_3:?}");
        let Ok(result) = res_3 else {
            return None;
        };
        assert!(
            result.total == Some(1),
            "{}",
            format!(
                "search_tracks_delegate expected total 1: {:?} != {:?}",
                result.total,
                Some(1)
            )
        );
        assert!(
            result.items.is_some(),
            "search_tracks_delegate_finds_matches missing items"
        );
        let items = result.items?;
        assert!(
            items.first().and_then(|t| t.title.as_deref()) == Some("So What"),
            "{}",
            format!("unexpected track title: {items:?}")
        );
        Some(())
    }

    fn exercise_search_playlists_delegate_finds_matches() -> Option<()> {
        let (_, service) = setup_mock_service(
            200,
            r#"{"playlists":{"items":[{"id":"p9","name":"Late Night"}],"total":1}}"#,
            true,
        )?;
        let res_3 = service.search_playlists("late night", Some(5), Some(0));
        assert!(res_3.is_ok(), "search_playlists must succeed: {res_3:?}");
        let Ok(result) = res_3 else {
            return None;
        };
        assert!(
            result.items.is_some(),
            "search_playlists_delegate_finds_matches missing items"
        );
        let items = result.items?;
        assert!(!items.is_empty(), "{}", "expected matches");
        assert!(
            items.first().and_then(|p| p.name.as_deref()) == Some("Late Night"),
            "{}",
            format!("unexpected playlist name: {items:?}")
        );
        Some(())
    }

    #[test]
    fn search_catalog_delegate_returns_all_groups() {
        assert!(
            exercise_search_catalog_delegate_returns_all_groups().is_some(),
            "search_catalog_delegate_returns_all_groups must verify"
        );
    }

    #[test]
    fn search_albums_delegate_finds_matches() {
        assert!(
            exercise_search_albums_delegate_finds_matches().is_some(),
            "search_albums_delegate_finds_matches must verify"
        );
    }

    #[test]
    fn search_artists_delegate_finds_matches() {
        assert!(
            exercise_search_artists_delegate_finds_matches().is_some(),
            "search_artists_delegate_finds_matches must verify"
        );
    }

    #[test]
    fn search_tracks_delegate_finds_matches() {
        assert!(
            exercise_search_tracks_delegate_finds_matches().is_some(),
            "search_tracks_delegate_finds_matches must verify"
        );
    }

    #[test]
    fn search_playlists_delegate_finds_matches() {
        assert!(
            exercise_search_playlists_delegate_finds_matches().is_some(),
            "search_playlists_delegate_finds_matches must verify"
        );
    }
}
