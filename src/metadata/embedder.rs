//! Metadata embedding into audio files using `lofty`.

pub mod credits;
pub mod dates;
pub mod fields;
pub mod performers;

use std::path::{Path, PathBuf};

use {
    lofty::{
        config::WriteOptions,
        file::{FileType::Flac, TaggedFileExt},
        ogg::tag::VorbisComments,
        probe::Probe,
        tag::{ItemKey, ItemValue::Text, Tag, TagExt, TagItem},
    },
    rayon::iter::{IntoParallelRefIterator, ParallelIterator},
};

use crate::{
    errors::QobuzApiError::{self, MetadataError},
    metadata::{
        config::MetadataConfig,
        embedder::{
            credits::{apply_album_artist, apply_artist, apply_composer, apply_producer},
            fields::{
                apply_album, apply_copyright, apply_cover_art, apply_dates, apply_disc_numbers,
                apply_flac_custom_keys, apply_genre, apply_isrc, apply_label, apply_media_type,
                apply_title, apply_track_numbers, apply_url,
            },
        },
        extractor::ComprehensiveMetadata,
    },
};

/// Pushes a text tag item, warning on failure.
///
/// # Arguments
///
/// * `tag` - Target tag to write into.
/// * `key` - Tag key to push.
/// * `value` - Text value to store.
pub fn push_text(tag: &mut Tag, key: ItemKey, value: String) {
    if !tag.push(TagItem::new(key, Text(value))) {
        eprintln!("ERROR: Failed to push tag item: key={key:?}");
    }
}

/// Embeds metadata into an audio file.
///
/// Writes tags using `lofty` with format-specific handling:
/// - FLAC: Vorbis Comments
/// - MP3: `ID3v2`
///
/// Respects `MetadataConfig` field toggles.
///
/// # Arguments
///
/// * `path` - Path to the audio file
/// * `metadata` - Metadata to embed
/// * `config` - Configuration controlling which fields to embed
///
/// # Returns
///
/// `Ok(())` on success.
///
/// # Errors
///
/// Returns a `QobuzApiError` if metadata writing fails.
pub fn embed_metadata_in_file(
    path: &Path,
    metadata: &ComprehensiveMetadata,
    config: &MetadataConfig,
) -> Result<(), QobuzApiError> {
    println!("Embedding metadata: path={}", path.display());

    let mut tagged_file = Probe::open(path)
        .map_err(|e| MetadataError {
            message: format!("Probe open: {e}"),
            path: path.to_path_buf(),
        })?
        .read()
        .map_err(|e| MetadataError {
            message: format!("Probe read: {e}"),
            path: path.to_path_buf(),
        })?;

    let is_flac = tagged_file.file_type() == Flac;

    let tag = if let Some(t) = tagged_file.primary_tag_mut() {
        t
    } else {
        let tag_type = tagged_file.primary_tag_type();
        let previous = tagged_file.insert_tag(Tag::new(tag_type));
        if previous.is_some() {
            let message = format!(
                "Newly probed file already had a primary tag: path={}",
                path.display()
            );
            eprintln!("WARN: {message}");
        }
        tagged_file.primary_tag_mut().ok_or_else(|| MetadataError {
            message: "No tag created".into(),
            path: path.to_path_buf(),
        })?
    };

    tag.clear();

    apply_title(tag, metadata, config);
    apply_album(tag, metadata, config);
    apply_album_artist(tag, metadata, config, is_flac);
    apply_artist(tag, metadata, config, is_flac);
    apply_composer(tag, metadata, config, is_flac);
    apply_producer(tag, metadata, config, is_flac);
    apply_label(tag, metadata, config);
    apply_genre(tag, metadata, config);
    apply_track_numbers(tag, metadata, config);
    apply_disc_numbers(tag, metadata, config);
    apply_copyright(tag, metadata, config);
    apply_isrc(tag, metadata, config);
    apply_dates(tag, metadata, config, is_flac);
    apply_url(tag, metadata, config);
    apply_media_type(tag, metadata, config);
    apply_cover_art(tag, metadata, config);

    if is_flac {
        let mut vc: VorbisComments = tag.clone().into();
        apply_flac_custom_keys(&mut vc, metadata, config);
        vc.save_to_path(path, WriteOptions::default())
            .map_err(|e| MetadataError {
                message: format!("Save failed: {e}"),
                path: path.to_path_buf(),
            })?;
    } else {
        tag.save_to_path(path, WriteOptions::default())
            .map_err(|e| MetadataError {
                message: format!("Save failed: {e}"),
                path: path.to_path_buf(),
            })?;
    }

    println!("Metadata embedded: path={}", path.display());
    Ok(())
}

/// Embeds metadata into multiple files in parallel using `rayon`.
///
/// # Arguments
///
/// * `files` - Slice of `(path, metadata)` pairs to process
/// * `config` - Configuration controlling which fields to embed
///
/// # Returns
///
/// A vector of results, one per file, in the same order as input.
#[must_use]
pub fn embed_metadata_batch(
    files: &[(PathBuf, ComprehensiveMetadata)],
    config: &MetadataConfig,
) -> Vec<Result<(), QobuzApiError>> {
    files
        .par_iter()
        .map(|(path, metadata)| embed_metadata_in_file(path, metadata, config))
        .collect()
}

#[cfg(test)]
mod tests {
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
        errors::{
            QobuzApiError::{self, UnexpectedApiResponseError},
            diagnostics::require,
        },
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
            0x10u8, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0A, 0xC4, 0x40, 0xF0,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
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

    fn require_tag(path: &Path, what: &str) -> Result<Tag, QobuzApiError> {
        get_tag(path).ok_or_else(|| UnexpectedApiResponseError {
            message: format!("{what} missing tag: {}", path.display()),
            status: None,
        })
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

    #[test]
    fn embed_flac_all_fields() -> Result<(), QobuzApiError> {
        let (dir, path) = setup_flac("all-fields")?;
        embed_metadata_in_file(&path, &sample_metadata(), &MetadataConfig::all())?;
        let tag = require_tag(&path, "all-fields")?;
        require(
            tag.title().as_deref() == Some("Test Song")
                && tag.artist().as_deref() == Some("Test Artist"),
            format!("title/artist: {:?}/{:?}", tag.title(), tag.artist()),
        )?;
        require(
            tag.album().as_deref() == Some("Test Album") && tag.genre().as_deref() == Some("Rock"),
            format!("album/genre: {:?}/{:?}", tag.album(), tag.genre()),
        )?;
        let track = tag.track();
        let disk = tag.disk();
        require(track == Some(1), format!("unexpected track: {track:?}"))?;
        require(disk == Some(1), format!("unexpected disk: {disk:?}"))?;
        cleanup_test_dir(&dir);
        Ok(())
    }

    #[test]
    fn embed_flac_selective_fields() -> Result<(), QobuzApiError> {
        let (dir, path) = setup_flac("selective-fields")?;
        let mut config = MetadataConfig::default();
        config.set(Title, false);
        config.set(Artist, false);
        embed_metadata_in_file(&path, &sample_metadata(), &config)?;
        let tag = require_tag(&path, "selective-fields")?;
        let title = tag.title();
        let artist = tag.artist();
        require(title.is_none(), format!("expected no title: {title:?}"))?;
        require(artist.is_none(), format!("expected no artist: {artist:?}"))?;
        require(
            tag.album().as_deref() == Some("Test Album"),
            format!("unexpected album: {:?}", tag.album()),
        )?;
        cleanup_test_dir(&dir);
        Ok(())
    }

    #[test]
    fn embed_cover_art() -> Result<(), QobuzApiError> {
        let (dir, path) = setup_flac("cover-art")?;
        embed_metadata_in_file(&path, &cover_art_metadata(), &MetadataConfig::all())?;
        let tag = require_tag(&path, "cover-art")?;
        require(
            !tag.pictures().is_empty(),
            "expected embedded pictures".into(),
        )?;
        let pic_type = tag.pictures().first().map(Picture::pic_type);
        require(
            pic_type == Some(CoverFront),
            format!("pic type: {pic_type:?}"),
        )?;
        cleanup_test_dir(&dir);
        Ok(())
    }

    #[test]
    fn embed_cover_art_skipped_when_disabled() -> Result<(), QobuzApiError> {
        let (dir, path) = setup_flac("cover-art-disabled")?;
        let mut config = MetadataConfig::all();
        config.set(CoverArt, false);
        embed_metadata_in_file(&path, &cover_art_metadata(), &config)?;
        let tag = require_tag(&path, "cover-art-disabled")?;
        require(tag.pictures().is_empty(), "expected no pictures".into())?;
        cleanup_test_dir(&dir);
        Ok(())
    }

    #[test]
    fn embed_title_with_version() -> Result<(), QobuzApiError> {
        let (dir, path) = setup_flac("title-version")?;
        let meta = ComprehensiveMetadata {
            track_version: Some("Remastered 2015".into()),
            ..sample_metadata()
        };
        embed_metadata_in_file(&path, &meta, &MetadataConfig::all())?;
        let tag = require_tag(&path, "title-version")?;
        require(
            tag.title().as_deref() == Some("Test Song (Remastered 2015)"),
            format!("unexpected title: {:?}", tag.title()),
        )?;
        cleanup_test_dir(&dir);
        Ok(())
    }

    #[test]
    fn embed_batch_empty_returns_empty() -> Result<(), QobuzApiError> {
        require(
            embed_metadata_batch(&[], &MetadataConfig::all()).is_empty(),
            "empty input should yield empty output".into(),
        )?;
        Ok(())
    }

    #[test]
    fn embed_batch_processes_files() -> Result<(), QobuzApiError> {
        let dir = unique_test_dir("batch")?;
        let path = dir.join("batch.flac");
        create_minimal_flac(&path)?;
        let results = embed_metadata_batch(&[(path, sample_metadata())], &MetadataConfig::all());
        let len = results.len();
        require(len == 1, format!("expected one batch result: {len:?}"))?;
        for result in results {
            result?;
        }
        cleanup_test_dir(&dir);
        Ok(())
    }
}
