//! Tests for `embedder`.

use std::{
    env::temp_dir,
    fs::{create_dir_all, remove_dir_all, write},
    io::Result as IoResult,
    path::{Path, PathBuf},
    process::id,
    sync::atomic::{AtomicU64, Ordering::Relaxed},
};

use lofty::{
    file::TaggedFileExt,
    picture::{Picture, PictureType::CoverFront},
    probe::Probe,
    tag::{Accessor, Tag},
};

use crate::{
    errors::QobuzApiError,
    metadata::{
        config::{
            MetadataConfig,
            MetadataField::{Artist, CoverArt, Title},
        },
        embedder::{embed_metadata_batch, embed_metadata_in_file},
        extractor::ComprehensiveMetadata,
    },
};

static TEST_DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

fn create_minimal_flac(path: &Path) -> IoResult<()> {
    let mut data = b"fLaC\x80\x00\x00\x22".to_vec();
    let streaminfo = [
        0x10u8, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0A, 0xC4, 0x40, 0xF0, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00,
    ];
    data.extend_from_slice(&streaminfo);
    write(path, data)
}

fn unique_test_dir(name: &str) -> Result<PathBuf, QobuzApiError> {
    let counter = TEST_DIR_COUNTER.fetch_add(1, Relaxed);
    let dir = temp_dir().join(format!("qobuz-api-embedder-{name}-{}-{counter}", id()));
    create_dir_all(&dir)?;
    Ok(dir)
}

fn cleanup_test_dir(dir: &Path) {
    drop(remove_dir_all(dir));
}

fn setup_flac(name: &str) -> Result<(PathBuf, PathBuf), QobuzApiError> {
    let dir = unique_test_dir(name)?;
    let path = dir.join("test.flac");
    create_minimal_flac(&path)?;
    Ok((dir, path))
}

fn get_tag(path: &Path) -> Option<Tag> {
    let probe = match Probe::open(path) {
        Ok(probe) => probe,
        Err(error) => {
            eprintln!("ERROR: failed to probe audio file: {error}");
            return None;
        }
    };
    let tagged_file = match probe.read() {
        Ok(tagged_file) => tagged_file,
        Err(error) => {
            eprintln!("ERROR: failed to read audio tags: {error}");
            return None;
        }
    };
    tagged_file.primary_tag().cloned()
}

fn sample_metadata() -> ComprehensiveMetadata {
    ComprehensiveMetadata {
        title: Some("Test Song".into()),
        album: Some("Test Album".into()),
        performer_name: Some("Test Artist".into()),
        genre: Some("Rock".into()),
        album_release_date_original: Some("2024-01-15".into()),
        track_composer_name: Some("Composer Name".into()),
        track_number: Some(1),
        disc_number: Some(1),
        track_total: Some(10),
        disc_total: Some(1),
        isrc: Some("USXXX2400001".into()),
        copyright: Some("(C) 2024 Label".into()),
        label: Some("Test Label".into()),
        ..ComprehensiveMetadata::default()
    }
}

fn cover_art_metadata() -> ComprehensiveMetadata {
    ComprehensiveMetadata {
        cover_art_data: Some(vec![0xFFu8, 0xD8, 0xFF, 0xE0, 0x00, 0x10, 0x00, 0x00]),
        ..sample_metadata()
    }
}

fn exercise_embed_flac_all_fields() -> Option<()> {
    let res_1 = setup_flac("all-fields");
    assert!(res_1.is_ok(), "setup_flac must succeed: {res_1:?}");
    let Ok((dir, path)) = res_1 else {
        return None;
    };
    let res_2 = embed_metadata_in_file(&path, &sample_metadata(), &MetadataConfig::all());
    assert!(
        res_2.is_ok(),
        "embed_metadata_in_file must succeed: {res_2:?}"
    );
    let res_3 = get_tag(&path);
    assert!(
        res_3.is_some(),
        "all-fields missing tag: {}",
        path.display()
    );
    let tag = res_3?;
    assert!(
        tag.title().as_deref() == Some("Test Song")
            && tag.artist().as_deref() == Some("Test Artist"),
        "{}",
        format!("title/artist: {:?}/{:?}", tag.title(), tag.artist())
    );
    assert!(
        tag.album().as_deref() == Some("Test Album") && tag.genre().as_deref() == Some("Rock"),
        "{}",
        format!("album/genre: {:?}/{:?}", tag.album(), tag.genre())
    );
    let track = tag.track();
    let disk = tag.disk();
    assert!(
        track == Some(1),
        "{}",
        format!("unexpected track: {track:?}")
    );
    assert!(disk == Some(1), "{}", format!("unexpected disk: {disk:?}"));
    cleanup_test_dir(&dir);
    Some(())
}

fn exercise_embed_flac_selective_fields() -> Option<()> {
    let res_1 = setup_flac("selective-fields");
    assert!(res_1.is_ok(), "setup_flac must succeed: {res_1:?}");
    let Ok((dir, path)) = res_1 else {
        return None;
    };
    let mut config = MetadataConfig::default();
    config.set(Title, false);
    config.set(Artist, false);
    let res_2 = embed_metadata_in_file(&path, &sample_metadata(), &config);
    assert!(
        res_2.is_ok(),
        "embed_metadata_in_file must succeed: {res_2:?}"
    );
    let res_3 = get_tag(&path);
    assert!(
        res_3.is_some(),
        "selective-fields missing tag: {}",
        path.display()
    );
    let tag = res_3?;
    let title = tag.title();
    let artist = tag.artist();
    assert!(
        title.is_none(),
        "{}",
        format!("expected no title: {title:?}")
    );
    assert!(
        artist.is_none(),
        "{}",
        format!("expected no artist: {artist:?}")
    );
    assert!(
        tag.album().as_deref() == Some("Test Album"),
        "{}",
        format!("unexpected album: {:?}", tag.album())
    );
    cleanup_test_dir(&dir);
    Some(())
}

fn exercise_embed_cover_art() -> Option<()> {
    let res_1 = setup_flac("cover-art");
    assert!(res_1.is_ok(), "setup_flac must succeed: {res_1:?}");
    let Ok((dir, path)) = res_1 else {
        return None;
    };
    let res_2 = embed_metadata_in_file(&path, &cover_art_metadata(), &MetadataConfig::all());
    assert!(
        res_2.is_ok(),
        "embed_metadata_in_file must succeed: {res_2:?}"
    );
    let res_3 = get_tag(&path);
    assert!(res_3.is_some(), "cover-art missing tag: {}", path.display());
    let tag = res_3?;
    assert!(
        !tag.pictures().is_empty(),
        "{}",
        "expected embedded pictures"
    );
    let pic_type = tag.pictures().first().map(Picture::pic_type);
    assert!(
        pic_type == Some(CoverFront),
        "{}",
        format!("pic type: {pic_type:?}")
    );
    cleanup_test_dir(&dir);
    Some(())
}

fn exercise_embed_cover_art_skipped_when_disabled() -> Option<()> {
    let res_1 = setup_flac("cover-art-disabled");
    assert!(res_1.is_ok(), "setup_flac must succeed: {res_1:?}");
    let Ok((dir, path)) = res_1 else {
        return None;
    };
    let mut config = MetadataConfig::all();
    config.set(CoverArt, false);
    let res_2 = embed_metadata_in_file(&path, &cover_art_metadata(), &config);
    assert!(
        res_2.is_ok(),
        "embed_metadata_in_file must succeed: {res_2:?}"
    );
    let res_3 = get_tag(&path);
    assert!(
        res_3.is_some(),
        "cover-art-disabled missing tag: {}",
        path.display()
    );
    let tag = res_3?;
    assert!(tag.pictures().is_empty(), "{}", "expected no pictures");
    cleanup_test_dir(&dir);
    Some(())
}

fn exercise_embed_title_with_version() -> Option<()> {
    let res_1 = setup_flac("title-version");
    assert!(res_1.is_ok(), "setup_flac must succeed: {res_1:?}");
    let Ok((dir, path)) = res_1 else {
        return None;
    };
    let meta = ComprehensiveMetadata {
        track_version: Some("Remastered 2015".into()),
        ..sample_metadata()
    };
    let res_2 = embed_metadata_in_file(&path, &meta, &MetadataConfig::all());
    assert!(
        res_2.is_ok(),
        "embed_metadata_in_file must succeed: {res_2:?}"
    );
    let res_3 = get_tag(&path);
    assert!(
        res_3.is_some(),
        "title-version missing tag: {}",
        path.display()
    );
    let tag = res_3?;
    assert!(
        tag.title().as_deref() == Some("Test Song (Remastered 2015)"),
        "{}",
        format!("unexpected title: {:?}", tag.title())
    );
    cleanup_test_dir(&dir);
    Some(())
}

fn exercise_embed_batch_processes_files() -> Option<()> {
    let res_1 = unique_test_dir("batch");
    assert!(res_1.is_ok(), "unique_test_dir must succeed: {res_1:?}");
    let Ok(dir) = res_1 else {
        return None;
    };
    let path = dir.join("batch.flac");
    let res_2 = create_minimal_flac(&path);
    assert!(res_2.is_ok(), "create_minimal_flac must succeed: {res_2:?}");
    let results = embed_metadata_batch(&[(path, sample_metadata())], &MetadataConfig::all());
    let len = results.len();
    assert!(
        len == 1,
        "{}",
        format!("expected one batch result: {len:?}")
    );
    let res_3 = results
        .into_iter()
        .collect::<Result<Vec<_>, QobuzApiError>>();
    assert!(
        res_3.is_ok(),
        "collect batch results must succeed: {res_3:?}"
    );
    let Ok(collected) = res_3 else {
        return None;
    };
    drop(collected);
    cleanup_test_dir(&dir);
    Some(())
}

#[test]
fn embed_flac_all_fields() {
    assert!(
        exercise_embed_flac_all_fields().is_some(),
        "embed_flac_all_fields must verify"
    );
}

#[test]
fn embed_flac_selective_fields() {
    assert!(
        exercise_embed_flac_selective_fields().is_some(),
        "embed_flac_selective_fields must verify"
    );
}

#[test]
fn embed_cover_art() {
    assert!(
        exercise_embed_cover_art().is_some(),
        "embed_cover_art must verify"
    );
}

#[test]
fn embed_cover_art_skipped_when_disabled() {
    assert!(
        exercise_embed_cover_art_skipped_when_disabled().is_some(),
        "embed_cover_art_skipped_when_disabled must verify"
    );
}

#[test]
fn embed_title_with_version() {
    assert!(
        exercise_embed_title_with_version().is_some(),
        "embed_title_with_version must verify"
    );
}

#[test]
fn embed_batch_empty_returns_empty() {
    assert!(
        embed_metadata_batch(&[], &MetadataConfig::all()).is_empty(),
        "{}",
        "empty input should yield empty output"
    );
}

#[test]
fn embed_batch_processes_files() {
    assert!(
        exercise_embed_batch_processes_files().is_some(),
        "embed_batch_processes_files must verify"
    );
}
