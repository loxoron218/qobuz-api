//! Tests for `acquisition` (part 2).

use std::fs::remove_dir_all;

use qobuz_api::{api::content::quality::MP3_320, errors::QobuzApiError::ResourceNotFoundError};

use crate::{
    acquisition::{
        assert_all_track_files_valid, first_track_artist_dirs, get_download_config, make_temp_dir,
        query::find_album_id,
        setup::{download_album, setup_album_download},
    },
    create_authenticated_service,
};

fn exercise_live_download_album_downloads_all_tracks() -> Option<()> {
    let config = get_download_config();
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_download_album_downloads_all_tracks create_authenticated_service must succeed: \
         {res_1:?}"
    );
    let Ok(mut service) = res_1 else {
        return None;
    };
    let res_2 = find_album_id(&service, &config.album_query);
    assert!(res_2.is_ok(), "find_album_id must succeed: {res_2:?}");
    let Ok(album_id) = res_2 else {
        return None;
    };
    let res_3 = make_temp_dir("download-album-all-tracks");
    assert!(res_3.is_ok(), "make_temp_dir must succeed: {res_3:?}");
    let Ok(temp_dir) = res_3 else {
        return None;
    };

    let res_4 = service.download_album(&album_id, config.format_id, &temp_dir, None, Some(2));
    assert!(res_4.is_ok(), "download_album must succeed: {res_4:?}");
    let Ok(paths) = res_4 else {
        return None;
    };
    assert!(
        !paths.is_empty(),
        "{}",
        "download_album should return at least one file"
    );

    assert_all_track_files_valid(&paths, &temp_dir);

    drop(remove_dir_all(&temp_dir));
    Some(())
}

fn exercise_live_download_album_creates_artist_album_directory() -> Option<()> {
    let res_1 = setup_album_download();
    assert!(
        res_1.is_ok(),
        "setup_album_download must succeed: {res_1:?}"
    );
    let Ok(mut setup) = res_1 else {
        return None;
    };
    let res_2 = download_album(&mut setup, Some(2));
    assert!(res_2.is_ok(), "download_album must succeed: {res_2:?}");
    let Ok(paths) = res_2 else {
        return None;
    };
    assert!(!paths.is_empty(), "{}", "should have downloaded tracks");

    let res_3 = first_track_artist_dirs(&paths, &setup.temp_dir);
    assert!(
        res_3.is_ok(),
        "first_track_artist_dirs must succeed: {res_3:?}"
    );
    let Ok((parent, artist_dir)) = res_3 else {
        return None;
    };

    assert!(
        parent != setup.temp_dir,
        "{}",
        "tracks should be in an artist/album subdirectory, not directly in temp dir"
    );

    assert!(
        artist_dir.starts_with(&setup.temp_dir),
        "{}",
        "directory structure should be <temp_dir>/<artist>/<album>/"
    );

    drop(remove_dir_all(&setup.temp_dir));
    Some(())
}

fn exercise_live_get_track_file_url_for_nonexistent_track_returns_error() -> Option<()> {
    let res_1 = create_authenticated_service();
    assert!(
        res_1.is_ok(),
        "live_get_track_file_url_for_nonexistent_track_returns_error create_authenticated_service \
         must succeed: {res_1:?}"
    );
    let Ok(mut service) = res_1 else {
        return None;
    };
    let result = service.get_track_file_url(999_999_999, MP3_320);
    assert!(
        result.is_err(),
        "{}",
        format!("get_track_file_url for nonexistent track should return error, got: {result:?}")
    );
    let res_1 = result.err();
    assert!(
        res_1.is_some(),
        "live_get_track_file_url_for_nonexistent_track_returns_error expected error missing"
    );
    let error = res_1?;
    assert!(
        matches!(error, ResourceNotFoundError { .. }),
        "live_get_track_file_url_for_nonexistent_track_returns_error unexpected error variant: \
         {error:?}"
    );
    Some(())
}

#[test]
fn live_download_album_downloads_all_tracks() {
    assert!(
        exercise_live_download_album_downloads_all_tracks().is_some(),
        "live_download_album_downloads_all_tracks must verify"
    );
}

#[test]
fn live_download_album_creates_artist_album_directory() {
    assert!(
        exercise_live_download_album_creates_artist_album_directory().is_some(),
        "live_download_album_creates_artist_album_directory must verify"
    );
}

#[test]
fn live_get_track_file_url_for_nonexistent_track_returns_error() {
    assert!(
        exercise_live_get_track_file_url_for_nonexistent_track_returns_error().is_some(),
        "live_get_track_file_url_for_nonexistent_track_returns_error must verify"
    );
}
