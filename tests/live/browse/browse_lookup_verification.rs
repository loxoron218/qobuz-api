//! Tests for `browse` (lookups).

use qobuz_api::errors::QobuzApiError::UnexpectedApiResponseError;

use crate::{
    acquisition::query::{get_album_by_query, get_artist_by_query},
    browse::get_browse_ids,
    create_authenticated_service, init_logging,
};

fn exercise_live_get_album_returns_real_data() -> Option<()> {
    let ids = get_browse_ids();
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_get_album_returns_real_data create_authenticated_service must succeed: {res_1:?}"
    );
    let Ok(service) = res_1 else {
        return None;
    };
    let res_2 = get_album_by_query(&service, &ids.album, None);
    assert!(res_2.is_ok(), "get_album_by_query must succeed: {res_2:?}");
    let Ok(album) = res_2 else {
        return None;
    };
    let res_3 = album
        .id
        .as_deref()
        .ok_or_else(|| UnexpectedApiResponseError {
            message: "live_get_album_returns_real_data missing album_id".into(),
            status: None,
        });
    assert!(res_3.is_ok(), "ok_or_else must succeed: {res_3:?}");
    let Ok(album_id) = res_3 else {
        return None;
    };
    let res_4 = service.get_album(album_id, None);
    assert!(res_4.is_ok(), "get_album must succeed: {res_4:?}");
    let Ok(album) = res_4 else {
        return None;
    };
    assert!(
        album.title.is_some(),
        "{}",
        format!("get_album should return a title, got: {album:?}")
    );
    assert!(album.id.is_some(), "{}", "get_album should return an ID");
    Some(())
}

fn exercise_live_get_album_with_extra_track_ids() -> Option<()> {
    let ids = get_browse_ids();
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_get_album_with_extra_track_ids create_authenticated_service must succeed: {res_1:?}"
    );
    let Ok(service) = res_1 else {
        return None;
    };
    let res_2 = get_album_by_query(&service, &ids.album, Some("track_ids"));
    assert!(res_2.is_ok(), "get_album_by_query must succeed: {res_2:?}");
    let Ok(album) = res_2 else {
        return None;
    };
    let res_3 = album
        .track_ids
        .as_ref()
        .ok_or_else(|| UnexpectedApiResponseError {
            message: format!(
                "get_album with extra=track_ids should return track_ids, got: {album:?}"
            ),
            status: None,
        });
    assert!(res_3.is_ok(), "ok_or_else must succeed: {res_3:?}");
    let Ok(track_ids) = res_3 else {
        return None;
    };
    assert!(
        !track_ids.is_empty(),
        "{}",
        "album should have at least one track ID"
    );
    Some(())
}

fn exercise_live_get_artist_returns_real_data() -> Option<()> {
    let ids = get_browse_ids();
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_get_artist_returns_real_data create_authenticated_service must succeed: {res_1:?}"
    );
    let Ok(service) = res_1 else {
        return None;
    };
    let res_2 = get_artist_by_query(&service, &ids.artist, None);
    assert!(res_2.is_ok(), "get_artist_by_query must succeed: {res_2:?}");
    let Ok(artist) = res_2 else {
        return None;
    };
    let res_3 = artist.id.ok_or_else(|| UnexpectedApiResponseError {
        message: "live_get_artist_returns_real_data missing artist_id".into(),
        status: None,
    });
    assert!(res_3.is_ok(), "ok_or_else must succeed: {res_3:?}");
    let Ok(artist_id) = res_3 else {
        return None;
    };
    let res_4 = service.get_artist(artist_id, None);
    assert!(res_4.is_ok(), "get_artist must succeed: {res_4:?}");
    let Ok(artist) = res_4 else {
        return None;
    };
    assert!(
        artist.name.is_some(),
        "{}",
        format!("get_artist should return a name, got: {artist:?}")
    );
    Some(())
}

fn exercise_live_get_track_returns_real_data() -> Option<()> {
    let ids = get_browse_ids();
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_get_track_returns_real_data create_authenticated_service must succeed: {res_1:?}"
    );
    let Ok(service) = res_1 else {
        return None;
    };
    let res_2 = service.search_tracks(&ids.track, Some(1), None);
    assert!(res_2.is_ok(), "search_tracks must succeed: {res_2:?}");
    let Ok(search) = res_2 else {
        return None;
    };
    assert!(
        search.items.is_some(),
        "live_get_track_returns_real_data missing search items"
    );
    let items = search.items?;
    let first_result = items.first().ok_or_else(|| UnexpectedApiResponseError {
        message: "live_get_track_returns_real_data missing first".into(),
        status: None,
    });
    assert!(first_result.is_ok(), "first must succeed: {first_result:?}");
    let Ok(first) = first_result else {
        return None;
    };
    let res_1 = first.id;
    assert!(
        res_1.is_some(),
        "live_get_track_returns_real_data missing track_id"
    );
    let track_id = res_1?;
    let res_5 = service.get_track(track_id);
    assert!(res_5.is_ok(), "get_track must succeed: {res_5:?}");
    let Ok(track) = res_5 else {
        return None;
    };
    assert!(
        track.title.is_some(),
        "{}",
        format!("get_track should return a title, got: {track:?}")
    );
    assert!(
        track.duration.is_some(),
        "{}",
        "get_track should return duration"
    );
    Some(())
}

fn exercise_live_get_track_has_album_and_artist_metadata() -> Option<()> {
    let ids = get_browse_ids();
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_get_track_has_album_and_artist_metadata create_authenticated_service must succeed: \
         {res_1:?}"
    );
    let Ok(service) = res_1 else {
        return None;
    };
    let res_2 = service.search_tracks(&ids.track, Some(5), None);
    assert!(res_2.is_ok(), "search_tracks must succeed: {res_2:?}");
    let Ok(search) = res_2 else {
        return None;
    };
    assert!(
        search.items.is_some(),
        "live_get_track_has_album_and_artist_metadata missing search items"
    );
    let items = search.items?;
    let track_with_album_result = items
        .iter()
        .find(|t| t.album.is_some() && t.performer.is_some())
        .ok_or_else(|| UnexpectedApiResponseError {
            message: "live_get_track_has_album_and_artist_metadata missing track_with_album".into(),
            status: None,
        });
    assert!(
        track_with_album_result.is_ok(),
        "track_with_album must succeed: {track_with_album_result:?}"
    );
    let Ok(track_with_album) = track_with_album_result else {
        return None;
    };
    let res_1 = track_with_album.id;
    assert!(
        res_1.is_some(),
        "live_get_track_has_album_and_artist_metadata missing track_id"
    );
    let track_id = res_1?;
    let res_5 = service.get_track(track_id);
    assert!(res_5.is_ok(), "get_track must succeed: {res_5:?}");
    let Ok(track) = res_5 else {
        return None;
    };
    assert!(
        track.album.is_some(),
        "{}",
        "track should have album metadata"
    );
    assert!(
        track.performer.is_some(),
        "{}",
        "track should have performer metadata"
    );
    Some(())
}

#[test]
fn init() {
    init_logging();
}

#[test]
fn live_get_album_returns_real_data() {
    assert!(
        exercise_live_get_album_returns_real_data().is_some(),
        "live_get_album_returns_real_data must verify"
    );
}

#[test]
fn live_get_album_with_extra_track_ids() {
    assert!(
        exercise_live_get_album_with_extra_track_ids().is_some(),
        "live_get_album_with_extra_track_ids must verify"
    );
}

#[test]
fn live_get_artist_returns_real_data() {
    assert!(
        exercise_live_get_artist_returns_real_data().is_some(),
        "live_get_artist_returns_real_data must verify"
    );
}

#[test]
fn live_get_track_returns_real_data() {
    assert!(
        exercise_live_get_track_returns_real_data().is_some(),
        "live_get_track_returns_real_data must verify"
    );
}

#[test]
fn live_get_track_has_album_and_artist_metadata() {
    assert!(
        exercise_live_get_track_has_album_and_artist_metadata().is_some(),
        "live_get_track_has_album_and_artist_metadata must verify"
    );
}
