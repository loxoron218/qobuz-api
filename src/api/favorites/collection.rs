//! Favorites tests.

use tokio::runtime::Runtime;

use crate::{
    api::{
        dev_server::{
            MockServer, make_service, make_service_without_auth, setup_mock_runtime_service,
        },
        favorites::{
            add_user_favorites, delete_user_favorites, get_user_favorite_ids, get_user_favorites,
        },
        service_state::QobuzApiService,
    },
    errors::QobuzApiError::{self, UnexpectedApiResponseError},
};

macro_rules! assert_favorites_success {
    ($fn:expr, $ids:expr, $item_type:expr) => {{
        let server_result = MockServer::start(200, r#"{"status":"success"}"#);
        assert!(
            server_result.is_ok(),
            "MockServer::start must succeed: {server_result:?}"
        );
        let Ok(server) = server_result else {
            return None;
        };
        let service_result = make_service(&server.base_url());
        assert!(
            service_result.is_ok(),
            "make_service must succeed: {service_result:?}"
        );
        let Ok(service) = service_result else {
            return None;
        };
        let rt_result = Runtime::new();
        assert!(
            rt_result.is_ok(),
            "Runtime::new must succeed: {rt_result:?}"
        );
        let Ok(rt) = rt_result else {
            return None;
        };
        let call_result = rt.block_on($fn(&service, $ids, $item_type));
        assert!(
            call_result.is_ok(),
            "favorites call must succeed: {call_result:?}"
        );
    }};
}

fn not_authenticated_setup() -> Result<(QobuzApiService, Runtime), QobuzApiError> {
    let server = MockServer::start(200, "{}")?;
    let service = make_service_without_auth(&server.base_url())?;
    let rt = Runtime::new()?;
    Ok((service, rt))
}

fn setup_not_authenticated() -> Option<(QobuzApiService, Runtime)> {
    let res_1 = not_authenticated_setup();
    assert!(
        res_1.is_ok(),
        "not_authenticated_setup must succeed: {res_1:?}"
    );
    let Ok(setup) = res_1 else {
        return None;
    };
    Some(setup)
}

fn exercise_add_user_favorites_success() -> Option<()> {
    assert_favorites_success!(add_user_favorites, &[123, 456], "track");
    Some(())
}

fn exercise_add_user_favorites_not_authenticated() -> Option<()> {
    let (service, rt) = setup_not_authenticated()?;
    let result = rt.block_on(add_user_favorites(&service, &[1], "track"));
    assert!(
        result.is_err(),
        "{}",
        format!("expected not-authenticated error: {result:?}")
    );
    let res_1 = result.err();
    assert!(
        res_1.is_some(),
        "add_user_favorites_not_authenticated expected error missing"
    );
    let error = res_1?;
    assert!(
        format!("{error}").contains("Not authenticated"),
        "{}",
        "expected not-authenticated error"
    );
    Some(())
}

fn exercise_delete_user_favorites_success() -> Option<()> {
    assert_favorites_success!(delete_user_favorites, &[123], "album");
    Some(())
}

fn exercise_delete_user_favorites_not_authenticated() -> Option<()> {
    let (service, rt) = setup_not_authenticated()?;
    let result = rt.block_on(delete_user_favorites(&service, &[1], "track"));
    assert!(
        result.is_err(),
        "{}",
        format!("expected not-authenticated error: {result:?}")
    );
    Some(())
}

fn exercise_get_user_favorites_success() -> Option<()> {
    let body = r#"{"albums":{"items":[{"id":"123","title":"Fav Album"}],"total":1},"artists":null,"tracks":null}"#;
    let (_, service, rt) = setup_mock_runtime_service(200, body)?;
    let res_4 = rt.block_on(get_user_favorites(&service, "album", Some(10), None));
    assert!(res_4.is_ok(), "block_on must succeed: {res_4:?}");
    let Ok(result) = res_4 else {
        return None;
    };
    let res_5 = result.albums.ok_or_else(|| UnexpectedApiResponseError {
        message: "get_user_favorites_success missing albums".into(),
        status: None,
    });
    assert!(res_5.is_ok(), "ok_or_else must succeed: {res_5:?}");
    let Ok(albums) = res_5 else {
        return None;
    };
    assert!(
        albums.items.is_some(),
        "get_user_favorites_success missing items"
    );
    let items = albums.items?;
    assert!(
        items.len() == 1,
        "{}",
        format!("expected one favorite album: {:?} != {:?}", items.len(), 1)
    );
    assert!(
        items.first().and_then(|i| i.title.as_deref()) == Some("Fav Album"),
        "{}",
        format!(
            "unexpected favorite album title: {:?} != {:?}",
            items.first().and_then(|i| i.title.as_deref()),
            Some("Fav Album")
        )
    );
    Some(())
}

fn exercise_get_user_favorites_empty() -> Option<()> {
    let body = r#"{"albums":{"items":[],"total":0},"artists":null,"tracks":null}"#;
    let (_, service, rt) = setup_mock_runtime_service(200, body)?;
    let res_4 = rt.block_on(get_user_favorites(&service, "album", None, None));
    assert!(res_4.is_ok(), "block_on must succeed: {res_4:?}");
    let Ok(result) = res_4 else {
        return None;
    };
    let res_5 = result.albums.ok_or_else(|| UnexpectedApiResponseError {
        message: "get_user_favorites_empty missing albums".into(),
        status: None,
    });
    assert!(res_5.is_ok(), "ok_or_else must succeed: {res_5:?}");
    let Ok(albums) = res_5 else {
        return None;
    };
    assert!(
        albums.items.is_some(),
        "get_user_favorites_empty missing items"
    );
    let items = albums.items?;
    assert!(items.is_empty(), "{}", "expected empty favorites");
    Some(())
}

fn exercise_get_user_favorites_not_authenticated() -> Option<()> {
    let (service, rt) = setup_not_authenticated()?;
    let result = rt.block_on(get_user_favorites(&service, "track", None, None));
    assert!(
        result.is_err(),
        "{}",
        format!("expected not-authenticated error: {result:?}")
    );
    Some(())
}

fn exercise_get_user_favorite_ids_success() -> Option<()> {
    let body = r#"{"album_ids":[1,2,3],"artist_ids":[4,5],"track_ids":[6,7,8,9],"albums":null,"artists":null,"tracks":null}"#;
    let (_, service, rt) = setup_mock_runtime_service(200, body)?;
    let res_4 = rt.block_on(get_user_favorite_ids(&service));
    assert!(res_4.is_ok(), "block_on must succeed: {res_4:?}");
    let Ok(result) = res_4 else {
        return None;
    };
    let res_5 = result.album_ids.ok_or_else(|| UnexpectedApiResponseError {
        message: "get_user_favorite_ids_success missing album_ids".into(),
        status: None,
    });
    assert!(res_5.is_ok(), "ok_or_else must succeed: {res_5:?}");
    let Ok(album_ids) = res_5 else {
        return None;
    };
    assert!(
        album_ids == vec![1, 2, 3],
        "{}",
        format!("unexpected album ids: {album_ids:?} != {:?}", vec![1, 2, 3])
    );
    let res_6 = result.track_ids.ok_or_else(|| UnexpectedApiResponseError {
        message: "get_user_favorite_ids_success missing track_ids".into(),
        status: None,
    });
    assert!(res_6.is_ok(), "ok_or_else must succeed: {res_6:?}");
    let Ok(track_ids) = res_6 else {
        return None;
    };
    assert!(
        track_ids == vec![6, 7, 8, 9],
        "{}",
        format!(
            "unexpected track ids: {track_ids:?} != {:?}",
            vec![6, 7, 8, 9]
        )
    );
    Some(())
}

fn exercise_get_user_favorite_ids_not_authenticated() -> Option<()> {
    let (service, rt) = setup_not_authenticated()?;
    let result = rt.block_on(get_user_favorite_ids(&service));
    assert!(
        result.is_err(),
        "{}",
        format!("expected not-authenticated error: {result:?}")
    );
    Some(())
}

fn exercise_add_favorites_api_error() -> Option<()> {
    let body = r#"{"status":"error","code":400,"message":"Invalid item type"}"#;
    let (_, service, rt) = setup_mock_runtime_service(400, body)?;
    let result = rt.block_on(add_user_favorites(&service, &[1], "invalid_type"));
    assert!(
        result.is_err(),
        "{}",
        format!("expected invalid item type error: {result:?}")
    );
    let res_1 = result.err();
    assert!(
        res_1.is_some(),
        "add_favorites_api_error expected error missing"
    );
    let error = res_1?;
    assert!(
        format!("{error}").contains("Invalid item type"),
        "{}",
        "expected invalid item type error"
    );
    Some(())
}

fn exercise_get_favorites_with_pagination() -> Option<()> {
    let body = r#"{"tracks":{"items":[{"id":1,"title":"Song"}],"total":100,"limit":1,"offset":0},"albums":null,"artists":null}"#;
    let (_, service, rt) = setup_mock_runtime_service(200, body)?;
    let res_4 = rt.block_on(get_user_favorites(&service, "track", Some(1), Some(0)));
    assert!(res_4.is_ok(), "block_on must succeed: {res_4:?}");
    let Ok(result) = res_4 else {
        return None;
    };
    let res_5 = result.tracks.ok_or_else(|| UnexpectedApiResponseError {
        message: "get_favorites_with_pagination missing tracks".into(),
        status: None,
    });
    assert!(res_5.is_ok(), "ok_or_else must succeed: {res_5:?}");
    let Ok(tracks) = res_5 else {
        return None;
    };
    assert!(
        tracks.total == Some(100),
        "{}",
        format!("unexpected total: {:?} != {:?}", tracks.total, Some(100))
    );
    assert!(
        tracks.limit == Some(1),
        "{}",
        format!("unexpected limit: {:?} != {:?}", tracks.limit, Some(1))
    );
    assert!(
        tracks.offset == Some(0),
        "{}",
        format!("unexpected offset: {:?} != {:?}", tracks.offset, Some(0))
    );
    Some(())
}

#[test]
fn add_user_favorites_success() {
    assert!(
        exercise_add_user_favorites_success().is_some(),
        "add_user_favorites_success must verify"
    );
}

#[test]
fn add_user_favorites_not_authenticated() {
    assert!(
        exercise_add_user_favorites_not_authenticated().is_some(),
        "add_user_favorites_not_authenticated must verify"
    );
}

#[test]
fn delete_user_favorites_success() {
    assert!(
        exercise_delete_user_favorites_success().is_some(),
        "delete_user_favorites_success must verify"
    );
}

#[test]
fn delete_user_favorites_not_authenticated() {
    assert!(
        exercise_delete_user_favorites_not_authenticated().is_some(),
        "delete_user_favorites_not_authenticated must verify"
    );
}

#[test]
fn get_user_favorites_success() {
    assert!(
        exercise_get_user_favorites_success().is_some(),
        "get_user_favorites_success must verify"
    );
}

#[test]
fn get_user_favorites_empty() {
    assert!(
        exercise_get_user_favorites_empty().is_some(),
        "get_user_favorites_empty must verify"
    );
}

#[test]
fn get_user_favorites_not_authenticated() {
    assert!(
        exercise_get_user_favorites_not_authenticated().is_some(),
        "get_user_favorites_not_authenticated must verify"
    );
}

#[test]
fn get_user_favorite_ids_success() {
    assert!(
        exercise_get_user_favorite_ids_success().is_some(),
        "get_user_favorite_ids_success must verify"
    );
}

#[test]
fn get_user_favorite_ids_not_authenticated() {
    assert!(
        exercise_get_user_favorite_ids_not_authenticated().is_some(),
        "get_user_favorite_ids_not_authenticated must verify"
    );
}

#[test]
fn add_favorites_api_error() {
    assert!(
        exercise_add_favorites_api_error().is_some(),
        "add_favorites_api_error must verify"
    );
}

#[test]
fn get_favorites_with_pagination() {
    assert!(
        exercise_get_favorites_with_pagination().is_some(),
        "get_favorites_with_pagination must verify"
    );
}
