//! Tests for `extractor`.

use serde_json::from_str;

use crate::{
    api::content::{
        record_media::Image,
        records::{Album, Track},
    },
    metadata::extractor::{best_cover_url, extract_comprehensive_metadata},
};

fn parse_track_fixture(json: &str) -> Option<Track> {
    match from_str(json) {
        Ok(track) => Some(track),
        Err(error) => {
            eprintln!("ERROR: failed to parse track fixture: {error}");
            None
        }
    }
}

fn make_track() -> Option<Track> {
    let json =
        r#"{"id":1,"title":"So What","track_number":1,"media_number":1,"isrc":"USPJ11001001"}"#;
    parse_track_fixture(json)
}

fn make_album() -> Option<Album> {
    let json = r#"{"id":"123","title":"Kind of Blue","release_date_original":"1959-08-17","copyright":"(C) 1959","genre":{"id":1,"name":"Jazz"},"label":{"id":1,"name":"Columbia"},"artist":{"id":1,"name":"Miles Davis"},"image":{"small":"s","thumbnail":"t","medium":"m","large":"l","extralarge":"xl","mega":"mega"}}"#;
    match from_str(json) {
        Ok(album) => Some(album),
        Err(error) => {
            eprintln!("ERROR: failed to parse album fixture: {error}");
            None
        }
    }
}

fn exercise_extract_all_fields() -> Option<()> {
    let res_1 = make_track();
    assert!(res_1.is_some(), "expected Some track");
    let track = res_1?;
    let res_2 = make_album();
    assert!(res_2.is_some(), "expected Some album");
    let album = res_2?;
    let meta = extract_comprehensive_metadata(&track, Some(&album), None);
    assert!(
        meta.title.as_deref() == Some("So What"),
        "{}",
        format!("unexpected title: {:?}", meta.title)
    );
    assert!(
        meta.album.as_deref() == Some("Kind of Blue"),
        "{}",
        format!("unexpected album: {:?}", meta.album)
    );
    assert!(
        meta.album_artist_name.as_deref() == Some("Miles Davis"),
        "{}",
        format!("unexpected album artist: {:?}", meta.album_artist_name)
    );
    assert!(
        meta.genre.as_deref() == Some("Jazz"),
        "{}",
        format!("unexpected genre: {:?}", meta.genre)
    );
    assert!(
        meta.album_release_date_original.as_deref() == Some("1959-08-17"),
        "{}",
        format!(
            "unexpected release date: {:?}",
            meta.album_release_date_original
        )
    );
    assert!(
        meta.copyright.is_none(),
        "{}",
        format!("expected no copyright: {:?}", meta.copyright)
    );
    assert!(
        meta.label.as_deref() == Some("Columbia"),
        "{}",
        format!("unexpected label: {:?}", meta.label)
    );
    assert!(
        meta.track_number == Some(1),
        "{}",
        format!("unexpected track number: {:?}", meta.track_number)
    );
    assert!(
        meta.disc_number == Some(1),
        "{}",
        format!("unexpected disc number: {:?}", meta.disc_number)
    );
    assert!(
        meta.isrc.as_deref() == Some("USPJ11001001"),
        "{}",
        format!("unexpected isrc: {:?}", meta.isrc)
    );
    assert!(
        meta.cover_art_url.as_deref() == Some("mega"),
        "{}",
        format!("unexpected cover art url: {:?}", meta.cover_art_url)
    );
    Some(())
}

fn exercise_extract_with_no_album() -> Option<()> {
    let res_1 = make_track();
    assert!(res_1.is_some(), "expected Some track");
    let track = res_1?;
    let meta = extract_comprehensive_metadata(&track, None, None);
    assert!(
        meta.album.is_none(),
        "{}",
        format!("expected no album: {:?}", meta.album)
    );
    assert!(
        meta.album_artist_name.is_none(),
        "{}",
        format!("expected no album artist: {:?}", meta.album_artist_name)
    );
    assert!(
        meta.genre.is_none(),
        "{}",
        format!("expected no genre: {:?}", meta.genre)
    );
    assert!(
        meta.cover_art_url.is_none(),
        "{}",
        format!("expected no cover art url: {:?}", meta.cover_art_url)
    );
    assert!(
        meta.title.as_deref() == Some("So What"),
        "{}",
        format!("unexpected title: {:?}", meta.title)
    );
    Some(())
}

fn exercise_special_characters_preserved() -> Option<()> {
    let json = r#"{"id":4,"title":"Café Résumé — Über","track_number":1}"#;
    let res_1 = parse_track_fixture(json);
    assert!(res_1.is_some(), "expected Some track");
    let track = res_1?;
    let meta = extract_comprehensive_metadata(&track, None, None);
    assert!(
        meta.title.as_deref() == Some("Café Résumé — Über"),
        "{}",
        format!("unexpected title: {:?}", meta.title)
    );
    Some(())
}

#[test]
fn extract_all_fields() {
    assert!(
        exercise_extract_all_fields().is_some(),
        "extract_all_fields must verify"
    );
}

#[test]
fn extract_with_no_album() {
    assert!(
        exercise_extract_with_no_album().is_some(),
        "extract_with_no_album must verify"
    );
}

#[test]
fn cover_art_priority() {
    let image = Image {
        small: Some("s".into()),
        ..Image::default()
    };
    let url = best_cover_url(&image);
    assert!(
        url == Some("s".to_string()),
        "{}",
        format!("unexpected cover url: {url:?}")
    );

    let image = Image {
        small: Some("s".into()),
        large: Some("l".into()),
        ..Image::default()
    };
    let url = best_cover_url(&image);
    assert!(
        url == Some("l".to_string()),
        "{}",
        format!("unexpected cover url: {url:?}")
    );

    let image = Image::default();
    let url = best_cover_url(&image);
    assert!(
        url.is_none(),
        "{}",
        format!("expected no cover url: {url:?}")
    );
}

#[test]
fn special_characters_preserved() {
    assert!(
        exercise_special_characters_preserved().is_some(),
        "special_characters_preserved must verify"
    );
}
