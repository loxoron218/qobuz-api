//! Metadata embedding into audio files using `lofty`.

pub mod credits;
pub mod dates;
pub mod fields;
pub mod performers;

#[cfg(test)]
mod embedder_verification;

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

/// Pushes a text tag item (`tag`, `key`, `value`), warning on failure.
pub fn push_text(tag: &mut Tag, key: ItemKey, value: String) {
    if !tag.push(TagItem::new(key, Text(value))) {
        eprintln!("ERROR: Failed to push tag item: key={key:?}");
    }
}

/// Embeds metadata into an audio file (FLAC Vorbis Comments, MP3 `ID3v2`).
///
/// Respects `MetadataConfig` field toggles.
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

/// Embeds metadata into multiple files in parallel using `rayon`, one result per file.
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
