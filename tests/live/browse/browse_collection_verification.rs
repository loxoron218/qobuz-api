//! Tests for `browse` (collections).

use qobuz_api::errors::QobuzApiError::{ResourceNotFoundError, UnexpectedApiResponseError};

use crate::{browse::get_browse_ids, create_authenticated_service};

fn exercise_live_get_playlist_returns_real_data() -> Option<()> {
    let ids = get_browse_ids();
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_get_playlist_returns_real_data create_authenticated_service must succeed: {res_1:?}"
    );
    let Ok(service) = res_1 else {
        return None;
    };
    let res_2 = service.search_playlists(&ids.playlist, Some(1), None);
    assert!(res_2.is_ok(), "search_playlists must succeed: {res_2:?}");
    let Ok(search) = res_2 else {
        return None;
    };
    let res_3 = search
        .items
        .as_ref()
        .ok_or_else(|| UnexpectedApiResponseError {
            message: "live_get_playlist_returns_real_data missing items".into(),
            status: None,
        });
    assert!(res_3.is_ok(), "ok_or_else must succeed: {res_3:?}");
    let Ok(items) = res_3 else {
        return None;
    };
    let res_1 = items.first();
    assert!(
        res_1.is_some(),
        "live_get_playlist_returns_real_data missing first"
    );
    let first = res_1?;
    let res_1 = first.id.as_deref();
    assert!(
        res_1.is_some(),
        "live_get_playlist_returns_real_data missing playlist_id"
    );
    let playlist_id = res_1?;
    let res_5 = service.get_playlist(playlist_id, None);
    assert!(res_5.is_ok(), "get_playlist must succeed: {res_5:?}");
    let Ok(playlist) = res_5 else {
        return None;
    };
    assert!(
        playlist.name.is_some(),
        "{}",
        format!("get_playlist should return a name, got: {playlist:?}")
    );
    Some(())
}

fn exercise_live_get_release_list_returns_albums() -> Option<()> {
    let ids = get_browse_ids();
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_get_release_list_returns_albums create_authenticated_service must succeed: {res_1:?}"
    );
    let Ok(service) = res_1 else {
        return None;
    };
    let res_2 = service.search_artists(&ids.release_list_artist, Some(1), None);
    assert!(res_2.is_ok(), "search_artists must succeed: {res_2:?}");
    let Ok(search) = res_2 else {
        return None;
    };
    assert!(
        search.items.is_some(),
        "live_get_release_list_returns_albums missing search items"
    );
    let items = search.items?;
    let first_option = items.first();
    assert!(
        first_option.is_some(),
        "live_get_release_list_returns_albums missing first"
    );
    let first = first_option?;
    let res_1 = first.id;
    assert!(
        res_1.is_some(),
        "live_get_release_list_returns_albums missing artist_id"
    );
    let artist_id = res_1?;
    let res_5 = service.get_release_list(artist_id, Some(5), None);
    assert!(res_5.is_ok(), "get_release_list must succeed: {res_5:?}");
    let Ok(releases) = res_5 else {
        return None;
    };
    assert!(
        releases.items.is_some(),
        "live_get_release_list_returns_albums missing search items"
    );
    let release_items = releases.items?;
    assert!(
        !release_items.is_empty(),
        "{}",
        "get_release_list should return at least one album"
    );
    assert!(
        release_items.iter().any(|a| a.title.is_some()),
        "{}",
        "At least one release should have a title"
    );
    Some(())
}

fn exercise_live_browse_nonexistent_album_returns_error() -> Option<()> {
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_browse_nonexistent_album_returns_error create_authenticated_service must succeed: \
         {res_1:?}"
    );
    let Ok(service) = res_1 else {
        return None;
    };
    let result = service.get_album("999999999999", None);
    assert!(
        result.is_err(),
        "{}",
        format!("get_album with nonexistent ID should return error, got: {result:?}")
    );
    let res_1 = result.err();
    assert!(
        res_1.is_some(),
        "live_browse_nonexistent_album_returns_error expected error missing"
    );
    let error = res_1?;
    assert!(
        matches!(error, ResourceNotFoundError { .. }),
        "live_browse_nonexistent_album_returns_error unexpected error variant: {error:?}"
    );
    Some(())
}

fn exercise_live_browse_nonexistent_track_returns_error() -> Option<()> {
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_browse_nonexistent_track_returns_error create_authenticated_service must succeed: \
         {res_1:?}"
    );
    let Ok(service) = res_1 else {
        return None;
    };
    let result = service.get_track(999_999_999);
    assert!(
        result.is_err(),
        "{}",
        format!("get_track with nonexistent ID should return error, got: {result:?}")
    );
    let res_1 = result.err();
    assert!(
        res_1.is_some(),
        "live_browse_nonexistent_track_returns_error expected error missing"
    );
    let error = res_1?;
    assert!(
        matches!(error, ResourceNotFoundError { .. }),
        "live_browse_nonexistent_track_returns_error unexpected error variant: {error:?}"
    );
    Some(())
}

#[test]
fn live_get_playlist_returns_real_data() {
    assert!(
        exercise_live_get_playlist_returns_real_data().is_some(),
        "live_get_playlist_returns_real_data must verify"
    );
}

#[test]
fn live_get_release_list_returns_albums() {
    assert!(
        exercise_live_get_release_list_returns_albums().is_some(),
        "live_get_release_list_returns_albums must verify"
    );
}

#[test]
fn live_browse_nonexistent_album_returns_error() {
    assert!(
        exercise_live_browse_nonexistent_album_returns_error().is_some(),
        "live_browse_nonexistent_album_returns_error must verify"
    );
}

#[test]
fn live_browse_nonexistent_track_returns_error() {
    assert!(
        exercise_live_browse_nonexistent_track_returns_error().is_some(),
        "live_browse_nonexistent_track_returns_error must verify"
    );
}
