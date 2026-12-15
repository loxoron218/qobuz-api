//! Tests for `search` (part 2).

use qobuz_api::errors::QobuzApiError::UnexpectedApiResponseError;

use crate::{
    create_authenticated_service, get_test_keywords,
    search::{log_albums, log_artists, log_playlists, log_tracks, validate_track_results},
};

fn exercise_live_search_tracks_query_2() -> Option<()> {
    let kw = get_test_keywords();
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_search_tracks_query_2 create_authenticated_service must succeed: {res_1:?}"
    );
    let Ok(service) = res_1 else {
        return None;
    };
    let res_2 = service.search_tracks(&kw.track_query_2, Some(5), None);
    assert!(res_2.is_ok(), "search_tracks must succeed: {res_2:?}");
    let Ok(result) = res_2 else {
        return None;
    };
    assert!(
        result.items.is_some(),
        "live_search_tracks_query_2 missing search items"
    );
    let items = result.items?;
    validate_track_results(&items, &kw.track_query_2);
    log_tracks(&format!("Tracks for '{}'", kw.track_query_2), &items);
    Some(())
}

fn exercise_live_search_playlists_query_1() -> Option<()> {
    let kw = get_test_keywords();
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_search_playlists_query_1 create_authenticated_service must succeed: {res_1:?}"
    );
    let Ok(service) = res_1 else {
        return None;
    };
    let res_2 = service.search_playlists(&kw.playlist_query_1, Some(5), None);
    assert!(res_2.is_ok(), "search_playlists must succeed: {res_2:?}");
    let Ok(result) = res_2 else {
        return None;
    };
    let res_3 = result
        .items
        .as_ref()
        .ok_or_else(|| UnexpectedApiResponseError {
            message: format!(
                "search_playlists returned no items for '{}'",
                kw.playlist_query_1
            ),
            status: None,
        });
    assert!(res_3.is_ok(), "ok_or_else must succeed: {res_3:?}");
    let Ok(items) = res_3 else {
        return None;
    };
    assert!(
        !items.is_empty(),
        "{}",
        format!(
            "search_playlists should return playlists for '{}'",
            kw.playlist_query_1
        )
    );
    assert!(
        items.iter().any(|p| p.name.is_some()),
        "{}",
        "At least one playlist should have a name"
    );

    log_playlists(&format!("Playlists for '{}'", kw.playlist_query_1), items);
    Some(())
}

fn exercise_live_search_catalog() -> Option<()> {
    let kw = get_test_keywords();
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_search_catalog create_authenticated_service must succeed: {res_1:?}"
    );
    let Ok(service) = res_1 else {
        return None;
    };
    let res_2 = service.search_catalog(&kw.catalog_query, Some(3), None);
    assert!(res_2.is_ok(), "search_catalog must succeed: {res_2:?}");
    let Ok(result) = res_2 else {
        return None;
    };

    let albums = result.albums.and_then(|a| a.items).unwrap_or_default();
    let artists = result.artists.and_then(|a| a.items).unwrap_or_default();
    let tracks = result.tracks.and_then(|t| t.items).unwrap_or_default();

    assert!(
        !albums.is_empty(),
        "{}",
        format!(
            "catalog search for '{}' should return albums",
            kw.catalog_query
        )
    );
    assert!(
        !artists.is_empty(),
        "{}",
        format!(
            "catalog search for '{}' should return artists",
            kw.catalog_query
        )
    );
    assert!(
        !tracks.is_empty(),
        "{}",
        format!(
            "catalog search for '{}' should return tracks",
            kw.catalog_query
        )
    );
    assert!(
        artists.iter().any(|a| a.name.is_some()),
        "{}",
        "At least one artist should have a name"
    );

    log_albums("Albums", &albums);
    log_artists("Artists", &artists);
    log_tracks("Tracks", &tracks);
    Some(())
}

fn exercise_live_search_albums_pagination() -> Option<()> {
    let kw = get_test_keywords();
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_search_albums_pagination create_authenticated_service must succeed: {res_1:?}"
    );
    let Ok(service) = res_1 else {
        return None;
    };
    let res_2 = service.search_albums(&kw.pagination_query, Some(2), None);
    assert!(res_2.is_ok(), "search_albums must succeed: {res_2:?}");
    let Ok(result) = res_2 else {
        return None;
    };
    let res_3 = result
        .items
        .as_ref()
        .ok_or_else(|| UnexpectedApiResponseError {
            message: format!(
                "search_albums returned no items for '{}'",
                kw.pagination_query
            ),
            status: None,
        });
    assert!(res_3.is_ok(), "ok_or_else must succeed: {res_3:?}");
    let Ok(items) = res_3 else {
        return None;
    };
    assert!(
        items.len() <= 2,
        "{}",
        format!(
            "search_albums with limit=2 should return at most 2 items, got {}",
            items.len()
        )
    );

    log_albums(
        &format!("Albums for '{}' (limit=2)", kw.pagination_query),
        items,
    );
    Some(())
}

#[test]
fn live_search_tracks_query_2() {
    assert!(
        exercise_live_search_tracks_query_2().is_some(),
        "live_search_tracks_query_2 must verify"
    );
}

#[test]
fn live_search_playlists_query_1() {
    assert!(
        exercise_live_search_playlists_query_1().is_some(),
        "live_search_playlists_query_1 must verify"
    );
}

#[test]
fn live_search_catalog() {
    assert!(
        exercise_live_search_catalog().is_some(),
        "live_search_catalog must verify"
    );
}

#[test]
fn live_search_albums_pagination() {
    assert!(
        exercise_live_search_albums_pagination().is_some(),
        "live_search_albums_pagination must verify"
    );
}
