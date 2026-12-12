//! Favorites tests.

use tokio::runtime::Runtime;

use crate::{
    api::{
        dev_server::{MockServer, make_service, make_service_without_auth},
        favorites::{
            add_user_favorites, delete_user_favorites, get_user_favorite_ids, get_user_favorites,
        },
    },
    errors::{
        QobuzApiError::{self, UnexpectedApiResponseError},
        diagnostics::require,
    },
};

macro_rules! assert_favorites_success {
    ($fn:expr, $ids:expr, $item_type:expr) => {{
        let server = MockServer::start(200, r#"{"status":"success"}"#)?;
        let service = make_service(&server.base_url())?;
        let rt = Runtime::new()?;
        rt.block_on($fn(&service, $ids, $item_type))?;
    }};
}

#[test]
fn add_user_favorites_success() -> Result<(), QobuzApiError> {
    assert_favorites_success!(add_user_favorites, &[123, 456], "track");
    Ok(())
}

#[test]
fn add_user_favorites_not_authenticated() -> Result<(), QobuzApiError> {
    let server = MockServer::start(200, "{}")?;
    let service = make_service_without_auth(&server.base_url())?;
    let rt = Runtime::new()?;
    let result = rt.block_on(add_user_favorites(&service, &[1], "track"));
    require(
        result.is_err(),
        format!("expected not-authenticated error: {result:?}"),
    )?;
    let error = result.err().ok_or_else(|| UnexpectedApiResponseError {
        message: "add_user_favorites_not_authenticated expected error missing".into(),
        status: None,
    })?;
    require(
        format!("{error}").contains("Not authenticated"),
        "expected not-authenticated error".into(),
    )?;
    Ok(())
}

#[test]
fn delete_user_favorites_success() -> Result<(), QobuzApiError> {
    assert_favorites_success!(delete_user_favorites, &[123], "album");
    Ok(())
}

#[test]
fn delete_user_favorites_not_authenticated() -> Result<(), QobuzApiError> {
    let server = MockServer::start(200, "{}")?;
    let service = make_service_without_auth(&server.base_url())?;
    let rt = Runtime::new()?;
    let result = rt.block_on(delete_user_favorites(&service, &[1], "track"));
    require(
        result.is_err(),
        format!("expected not-authenticated error: {result:?}"),
    )?;
    Ok(())
}

#[test]
fn get_user_favorites_success() -> Result<(), QobuzApiError> {
    let body = r#"{"albums":{"items":[{"id":"123","title":"Fav Album"}],"total":1},"artists":null,"tracks":null}"#;
    let server = MockServer::start(200, body)?;
    let service = make_service(&server.base_url())?;
    let rt = Runtime::new()?;
    let result = rt.block_on(get_user_favorites(&service, "album", Some(10), None))?;
    let albums = result.albums.ok_or_else(|| UnexpectedApiResponseError {
        message: "get_user_favorites_success missing albums".into(),
        status: None,
    })?;
    let items = albums.items.ok_or_else(|| UnexpectedApiResponseError {
        message: "get_user_favorites_success missing items".into(),
        status: None,
    })?;
    require(
        items.len() == 1,
        format!("expected one favorite album: {:?} != {:?}", items.len(), 1),
    )?;
    require(
        items.first().and_then(|i| i.title.as_deref()) == Some("Fav Album"),
        format!(
            "unexpected favorite album title: {:?} != {:?}",
            items.first().and_then(|i| i.title.as_deref()),
            Some("Fav Album")
        ),
    )?;
    Ok(())
}

#[test]
fn get_user_favorites_empty() -> Result<(), QobuzApiError> {
    let body = r#"{"albums":{"items":[],"total":0},"artists":null,"tracks":null}"#;
    let server = MockServer::start(200, body)?;
    let service = make_service(&server.base_url())?;
    let rt = Runtime::new()?;
    let result = rt.block_on(get_user_favorites(&service, "album", None, None))?;
    let albums = result.albums.ok_or_else(|| UnexpectedApiResponseError {
        message: "get_user_favorites_empty missing albums".into(),
        status: None,
    })?;
    let items = albums.items.ok_or_else(|| UnexpectedApiResponseError {
        message: "get_user_favorites_empty missing items".into(),
        status: None,
    })?;
    require(items.is_empty(), "expected empty favorites".into())?;
    Ok(())
}

#[test]
fn get_user_favorites_not_authenticated() -> Result<(), QobuzApiError> {
    let server = MockServer::start(200, "{}")?;
    let service = make_service_without_auth(&server.base_url())?;
    let rt = Runtime::new()?;
    let result = rt.block_on(get_user_favorites(&service, "track", None, None));
    require(
        result.is_err(),
        format!("expected not-authenticated error: {result:?}"),
    )?;
    Ok(())
}

#[test]
fn get_user_favorite_ids_success() -> Result<(), QobuzApiError> {
    let body = r#"{"album_ids":[1,2,3],"artist_ids":[4,5],"track_ids":[6,7,8,9],"albums":null,"artists":null,"tracks":null}"#;
    let server = MockServer::start(200, body)?;
    let service = make_service(&server.base_url())?;
    let rt = Runtime::new()?;
    let result = rt.block_on(get_user_favorite_ids(&service))?;
    let album_ids = result.album_ids.ok_or_else(|| UnexpectedApiResponseError {
        message: "get_user_favorite_ids_success missing album_ids".into(),
        status: None,
    })?;
    require(
        album_ids == vec![1, 2, 3],
        format!("unexpected album ids: {album_ids:?} != {:?}", vec![1, 2, 3]),
    )?;
    let track_ids = result.track_ids.ok_or_else(|| UnexpectedApiResponseError {
        message: "get_user_favorite_ids_success missing track_ids".into(),
        status: None,
    })?;
    require(
        track_ids == vec![6, 7, 8, 9],
        format!(
            "unexpected track ids: {track_ids:?} != {:?}",
            vec![6, 7, 8, 9]
        ),
    )?;
    Ok(())
}

#[test]
fn get_user_favorite_ids_not_authenticated() -> Result<(), QobuzApiError> {
    let server = MockServer::start(200, "{}")?;
    let service = make_service_without_auth(&server.base_url())?;
    let rt = Runtime::new()?;
    let result = rt.block_on(get_user_favorite_ids(&service));
    require(
        result.is_err(),
        format!("expected not-authenticated error: {result:?}"),
    )?;
    Ok(())
}

#[test]
fn add_favorites_api_error() -> Result<(), QobuzApiError> {
    let body = r#"{"status":"error","code":400,"message":"Invalid item type"}"#;
    let server = MockServer::start(400, body)?;
    let service = make_service(&server.base_url())?;
    let rt = Runtime::new()?;
    let result = rt.block_on(add_user_favorites(&service, &[1], "invalid_type"));
    require(
        result.is_err(),
        format!("expected invalid item type error: {result:?}"),
    )?;
    let error = result.err().ok_or_else(|| UnexpectedApiResponseError {
        message: "add_favorites_api_error expected error missing".into(),
        status: None,
    })?;
    require(
        format!("{error}").contains("Invalid item type"),
        "expected invalid item type error".into(),
    )?;
    Ok(())
}

#[test]
fn get_favorites_with_pagination() -> Result<(), QobuzApiError> {
    let body = r#"{"tracks":{"items":[{"id":1,"title":"Song"}],"total":100,"limit":1,"offset":0},"albums":null,"artists":null}"#;
    let server = MockServer::start(200, body)?;
    let service = make_service(&server.base_url())?;
    let rt = Runtime::new()?;
    let result = rt.block_on(get_user_favorites(&service, "track", Some(1), Some(0)))?;
    let tracks = result.tracks.ok_or_else(|| UnexpectedApiResponseError {
        message: "get_favorites_with_pagination missing tracks".into(),
        status: None,
    })?;
    require(
        tracks.total == Some(100),
        format!("unexpected total: {:?} != {:?}", tracks.total, Some(100)),
    )?;
    require(
        tracks.limit == Some(1),
        format!("unexpected limit: {:?} != {:?}", tracks.limit, Some(1)),
    )?;
    require(
        tracks.offset == Some(0),
        format!("unexpected offset: {:?} != {:?}", tracks.offset, Some(0)),
    )?;
    Ok(())
}
