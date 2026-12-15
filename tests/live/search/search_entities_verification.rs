//! Tests for `search` (part 1).

use qobuz_api::errors::QobuzApiError::UnexpectedApiResponseError;

use crate::{
    create_authenticated_service, get_test_keywords, init_logging,
    search::{
        log_albums, log_artists, log_tracks, validate_album_results, validate_artist_results,
        validate_track_results,
    },
};

fn exercise_live_search_albums_query_1() -> Option<()> {
    let kw = get_test_keywords();
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_search_albums_query_1 create_authenticated_service must succeed: {res_1:?}"
    );
    let Ok(service) = res_1 else {
        return None;
    };
    let res_2 = service.search_albums(&kw.album_query_1, Some(5), None);
    assert!(res_2.is_ok(), "search_albums must succeed: {res_2:?}");
    let Ok(result) = res_2 else {
        return None;
    };
    assert!(
        result.items.is_some(),
        "live_search_albums_query_1 missing search items"
    );
    let items = result.items?;
    validate_album_results(&items, &kw.album_query_1);
    log_albums(&format!("Albums for '{}'", kw.album_query_1), &items);
    Some(())
}

fn exercise_live_search_albums_query_2() -> Option<()> {
    let kw = get_test_keywords();
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_search_albums_query_2 create_authenticated_service must succeed: {res_1:?}"
    );
    let Ok(service) = res_1 else {
        return None;
    };
    let res_2 = service.search_albums(&kw.album_query_2, Some(5), None);
    assert!(res_2.is_ok(), "search_albums must succeed: {res_2:?}");
    let Ok(result) = res_2 else {
        return None;
    };
    assert!(
        result.items.is_some(),
        "live_search_albums_query_2 missing search items"
    );
    let items = result.items?;
    validate_album_results(&items, &kw.album_query_2);

    let query = &kw.album_query_2;
    let first_result = items.first().ok_or_else(|| UnexpectedApiResponseError {
        message: format!("empty album results for '{query}'"),
        status: None,
    });
    assert!(first_result.is_ok(), "first must succeed: {first_result:?}");
    let Ok(first) = first_result else {
        return None;
    };
    assert!(first.title.is_some(), "{}", "Album should have a title");
    assert!(
        first.artist.is_some(),
        "{}",
        "Album should have artist metadata"
    );
    assert!(
        first
            .artist
            .as_ref()
            .and_then(|a| a.name.as_deref())
            .is_some(),
        "{}",
        "Album artist should have a name"
    );

    log_albums(&format!("Albums for '{}'", kw.album_query_2), &items);
    Some(())
}

fn exercise_live_search_artists_query_1() -> Option<()> {
    let kw = get_test_keywords();
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_search_artists_query_1 create_authenticated_service must succeed: {res_1:?}"
    );
    let Ok(service) = res_1 else {
        return None;
    };
    let res_2 = service.search_artists(&kw.artist_query_1, Some(5), None);
    assert!(res_2.is_ok(), "search_artists must succeed: {res_2:?}");
    let Ok(result) = res_2 else {
        return None;
    };
    assert!(
        result.items.is_some(),
        "live_search_artists_query_1 missing search items"
    );
    let items = result.items?;
    validate_artist_results(&items, &kw.artist_query_1);
    log_artists(&format!("Artists for '{}'", kw.artist_query_1), &items);
    Some(())
}

fn exercise_live_search_artists_query_2() -> Option<()> {
    let kw = get_test_keywords();
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_search_artists_query_2 create_authenticated_service must succeed: {res_1:?}"
    );
    let Ok(service) = res_1 else {
        return None;
    };
    let res_2 = service.search_artists(&kw.artist_query_2, Some(5), None);
    assert!(res_2.is_ok(), "search_artists must succeed: {res_2:?}");
    let Ok(result) = res_2 else {
        return None;
    };
    assert!(
        result.items.is_some(),
        "live_search_artists_query_2 missing search items"
    );
    let items = result.items?;
    validate_artist_results(&items, &kw.artist_query_2);
    log_artists(&format!("Artists for '{}'", kw.artist_query_2), &items);
    Some(())
}

fn exercise_live_search_tracks_query_1() -> Option<()> {
    let kw = get_test_keywords();
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_search_tracks_query_1 create_authenticated_service must succeed: {res_1:?}"
    );
    let Ok(service) = res_1 else {
        return None;
    };
    let res_2 = service.search_tracks(&kw.track_query_1, Some(5), None);
    assert!(res_2.is_ok(), "search_tracks must succeed: {res_2:?}");
    let Ok(result) = res_2 else {
        return None;
    };
    assert!(
        result.items.is_some(),
        "live_search_tracks_query_1 missing search items"
    );
    let items = result.items?;
    validate_track_results(&items, &kw.track_query_1);

    let query = &kw.track_query_1;
    let first_result = items.first().ok_or_else(|| UnexpectedApiResponseError {
        message: format!("empty track results for '{query}'"),
        status: None,
    });
    assert!(first_result.is_ok(), "first must succeed: {first_result:?}");
    let Ok(first) = first_result else {
        return None;
    };
    assert!(first.title.is_some(), "{}", "Track should have a title");
    assert!(
        first.album.is_some(),
        "{}",
        "Track should have album metadata"
    );

    log_tracks(&format!("Tracks for '{}'", kw.track_query_1), &items);
    Some(())
}

#[test]
fn live_search_albums_query_1() {
    assert!(
        exercise_live_search_albums_query_1().is_some(),
        "live_search_albums_query_1 must verify"
    );
}

#[test]
fn live_search_albums_query_2() {
    assert!(
        exercise_live_search_albums_query_2().is_some(),
        "live_search_albums_query_2 must verify"
    );
}

#[test]
fn live_search_artists_query_1() {
    assert!(
        exercise_live_search_artists_query_1().is_some(),
        "live_search_artists_query_1 must verify"
    );
}

#[test]
fn live_search_artists_query_2() {
    assert!(
        exercise_live_search_artists_query_2().is_some(),
        "live_search_artists_query_2 must verify"
    );
}

#[test]
fn live_search_tracks_query_1() {
    assert!(
        exercise_live_search_tracks_query_1().is_some(),
        "live_search_tracks_query_1 must verify"
    );
}

#[test]
fn init() {
    init_logging();
}
