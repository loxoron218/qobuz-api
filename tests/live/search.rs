//! Integration tests for search against the live Qobuz API.
//!
//! These tests authenticate against the real API and perform actual searches
//! using well-known artist/album/track names, verifying that results contain
//! meaningful data matching the query.
//!
//! **Tests FAIL if credentials are missing or wrong.** There is no silent skip.
//!
//! Setup: copy `.env.example` to `.env` and fill in your credentials, then:
//!
//! Run with `cargo nextest run --profile heavy --test live --features live-tests`.
//!
//! In CI without credentials, run `cargo nextest run` to run only unit tests and the mock
//! integration.

#[cfg(test)]
mod tests {
    use qobuz_api::errors::QobuzApiError::{self, UnexpectedApiResponseError};

    use crate::{
        create_authenticated_service, get_test_keywords, init_logging, require,
        test_support_imports,
    };

    test_support_imports!();

    fn log_albums(label: &str, items: &[Box<Album>]) {
        println!("{label}: {} result(s)", items.len());
        for (i, a) in items.iter().take(5).enumerate() {
            let artist = a
                .artist
                .as_ref()
                .and_then(|a| a.name.as_deref())
                .unwrap_or("?");
            println!(
                "  {}. {} - {artist}",
                i.saturating_add(1),
                a.title.as_deref().unwrap_or("?")
            );
        }
    }

    fn log_artists(label: &str, items: &[Box<Artist>]) {
        println!("{label}: {} result(s)", items.len());
        for (i, a) in items.iter().take(5).enumerate() {
            let albums = a
                .albums_count
                .map_or_else(|| "?".to_string(), |c| c.to_string());
            println!(
                "  {}. {} ({albums} albums)",
                i.saturating_add(1),
                a.name.as_deref().unwrap_or("?")
            );
        }
    }

    fn log_tracks(label: &str, items: &[Box<Track>]) {
        println!("{label}: {} result(s)", items.len());
        for (i, t) in items.iter().take(5).enumerate() {
            let album = t
                .album
                .as_ref()
                .and_then(|a| a.title.as_deref())
                .unwrap_or("?");
            let artist = t
                .performer
                .as_ref()
                .and_then(|p| p.name.as_deref())
                .unwrap_or("?");
            println!(
                "  {}. {} - {artist} ({album})",
                i.saturating_add(1),
                t.title.as_deref().unwrap_or("?")
            );
        }
    }

    fn log_playlists(label: &str, items: &[Box<Playlist>]) {
        println!("{label}: {} result(s)", items.len());
        for (i, p) in items.iter().take(5).enumerate() {
            let count = p
                .tracks_count
                .map_or_else(|| "?".to_string(), |c| c.to_string());
            println!(
                "  {}. {} ({count} tracks)",
                i.saturating_add(1),
                p.name.as_deref().unwrap_or("?")
            );
        }
    }

    fn validate_album_results(items: &[Box<Album>], query: &str) {
        assert!(
            !items.is_empty(),
            "search_albums should return at least one album for '{query}'"
        );

        assert!(
            items.iter().any(|a| a.title.is_some()),
            "At least one album should have a title"
        );
    }

    fn validate_artist_results(items: &[Box<Artist>], query: &str) {
        assert!(
            !items.is_empty(),
            "search_artists should return artists for '{query}'"
        );

        assert!(
            items.iter().any(|a| a.name.is_some()),
            "At least one artist should have a name"
        );
    }

    fn validate_track_results(items: &[Box<Track>], query: &str) {
        assert!(
            !items.is_empty(),
            "search_tracks should return tracks for '{query}'"
        );

        assert!(
            items.iter().any(|t| t.title.is_some()),
            "At least one track should have a title"
        );
    }

    #[test]
    fn init() {
        init_logging();
    }

    #[test]
    fn live_search_albums_query_1() -> Result<(), QobuzApiError> {
        let kw = get_test_keywords();
        let service = create_authenticated_service()?;
        let result = service.search_albums(&kw.album_query_1, Some(5), None)?;
        let items = result.items.ok_or_else(|| UnexpectedApiResponseError {
            message: format!("search_albums returned no items for '{}'", kw.album_query_1),
            status: None,
        })?;
        validate_album_results(&items, &kw.album_query_1);
        log_albums(&format!("Albums for '{}'", kw.album_query_1), &items);
        Ok(())
    }

    #[test]
    fn live_search_albums_query_2() -> Result<(), QobuzApiError> {
        let kw = get_test_keywords();
        let service = create_authenticated_service()?;
        let result = service.search_albums(&kw.album_query_2, Some(5), None)?;
        let items = result.items.ok_or_else(|| UnexpectedApiResponseError {
            message: format!("search_albums returned no items for '{}'", kw.album_query_2),
            status: None,
        })?;
        validate_album_results(&items, &kw.album_query_2);

        let query = &kw.album_query_2;
        let first = items.first().ok_or_else(|| UnexpectedApiResponseError {
            message: format!("empty album results for '{query}'"),
            status: None,
        })?;
        require(first.title.is_some(), "Album should have a title".into())?;
        require(
            first.artist.is_some(),
            "Album should have artist metadata".into(),
        )?;
        require(
            first
                .artist
                .as_ref()
                .and_then(|a| a.name.as_deref())
                .is_some(),
            "Album artist should have a name".into(),
        )?;

        log_albums(&format!("Albums for '{}'", kw.album_query_2), &items);
        Ok(())
    }

    #[test]
    fn live_search_artists_query_1() -> Result<(), QobuzApiError> {
        let kw = get_test_keywords();
        let service = create_authenticated_service()?;
        let result = service.search_artists(&kw.artist_query_1, Some(5), None)?;
        let items = result.items.ok_or_else(|| UnexpectedApiResponseError {
            message: format!(
                "search_artists returned no items for '{}'",
                kw.artist_query_1
            ),
            status: None,
        })?;
        validate_artist_results(&items, &kw.artist_query_1);
        log_artists(&format!("Artists for '{}'", kw.artist_query_1), &items);
        Ok(())
    }

    #[test]
    fn live_search_artists_query_2() -> Result<(), QobuzApiError> {
        let kw = get_test_keywords();
        let service = create_authenticated_service()?;
        let result = service.search_artists(&kw.artist_query_2, Some(5), None)?;
        let items = result.items.ok_or_else(|| UnexpectedApiResponseError {
            message: format!(
                "search_artists returned no items for '{}'",
                kw.artist_query_2
            ),
            status: None,
        })?;
        validate_artist_results(&items, &kw.artist_query_2);
        log_artists(&format!("Artists for '{}'", kw.artist_query_2), &items);
        Ok(())
    }

    #[test]
    fn live_search_tracks_query_1() -> Result<(), QobuzApiError> {
        let kw = get_test_keywords();
        let service = create_authenticated_service()?;
        let result = service.search_tracks(&kw.track_query_1, Some(5), None)?;
        let items = result.items.ok_or_else(|| UnexpectedApiResponseError {
            message: format!("search_tracks returned no items for '{}'", kw.track_query_1),
            status: None,
        })?;
        validate_track_results(&items, &kw.track_query_1);

        let query = &kw.track_query_1;
        let first = items.first().ok_or_else(|| UnexpectedApiResponseError {
            message: format!("empty track results for '{query}'"),
            status: None,
        })?;
        require(first.title.is_some(), "Track should have a title".into())?;
        require(
            first.album.is_some(),
            "Track should have album metadata".into(),
        )?;

        log_tracks(&format!("Tracks for '{}'", kw.track_query_1), &items);
        Ok(())
    }

    #[test]
    fn live_search_tracks_query_2() -> Result<(), QobuzApiError> {
        let kw = get_test_keywords();
        let service = create_authenticated_service()?;
        let result = service.search_tracks(&kw.track_query_2, Some(5), None)?;
        let items = result.items.ok_or_else(|| UnexpectedApiResponseError {
            message: format!("search_tracks returned no items for '{}'", kw.track_query_2),
            status: None,
        })?;
        validate_track_results(&items, &kw.track_query_2);
        log_tracks(&format!("Tracks for '{}'", kw.track_query_2), &items);
        Ok(())
    }

    #[test]
    fn live_search_playlists_query_1() -> Result<(), QobuzApiError> {
        let kw = get_test_keywords();
        let service = create_authenticated_service()?;
        let result = service.search_playlists(&kw.playlist_query_1, Some(5), None)?;
        let items = result
            .items
            .as_ref()
            .ok_or_else(|| UnexpectedApiResponseError {
                message: format!(
                    "search_playlists returned no items for '{}'",
                    kw.playlist_query_1
                ),
                status: None,
            })?;
        require(
            !items.is_empty(),
            format!(
                "search_playlists should return playlists for '{}'",
                kw.playlist_query_1
            ),
        )?;
        require(
            items.iter().any(|p| p.name.is_some()),
            "At least one playlist should have a name".into(),
        )?;

        log_playlists(&format!("Playlists for '{}'", kw.playlist_query_1), items);
        Ok(())
    }

    #[test]
    fn live_search_catalog() -> Result<(), QobuzApiError> {
        let kw = get_test_keywords();
        let service = create_authenticated_service()?;
        let result = service.search_catalog(&kw.catalog_query, Some(3), None)?;

        let albums = result.albums.and_then(|a| a.items).unwrap_or_default();
        let artists = result.artists.and_then(|a| a.items).unwrap_or_default();
        let tracks = result.tracks.and_then(|t| t.items).unwrap_or_default();

        require(
            !albums.is_empty(),
            format!(
                "catalog search for '{}' should return albums",
                kw.catalog_query
            ),
        )?;
        require(
            !artists.is_empty(),
            format!(
                "catalog search for '{}' should return artists",
                kw.catalog_query
            ),
        )?;
        require(
            !tracks.is_empty(),
            format!(
                "catalog search for '{}' should return tracks",
                kw.catalog_query
            ),
        )?;
        require(
            artists.iter().any(|a| a.name.is_some()),
            "At least one artist should have a name".into(),
        )?;

        log_albums("Albums", &albums);
        log_artists("Artists", &artists);
        log_tracks("Tracks", &tracks);
        Ok(())
    }

    #[test]
    fn live_search_albums_pagination() -> Result<(), QobuzApiError> {
        let kw = get_test_keywords();
        let service = create_authenticated_service()?;
        let result = service.search_albums(&kw.pagination_query, Some(2), None)?;
        let items = result
            .items
            .as_ref()
            .ok_or_else(|| UnexpectedApiResponseError {
                message: format!(
                    "search_albums returned no items for '{}'",
                    kw.pagination_query
                ),
                status: None,
            })?;
        require(
            items.len() <= 2,
            format!(
                "search_albums with limit=2 should return at most 2 items, got {}",
                items.len()
            ),
        )?;

        log_albums(
            &format!("Albums for '{}' (limit=2)", kw.pagination_query),
            items,
        );
        Ok(())
    }
}
