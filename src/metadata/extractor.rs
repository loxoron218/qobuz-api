//! Metadata extraction from API models.

use crate::api::content::{
    record_media::Image,
    records::{Album, Artist, Track},
};

/// Simplified album artist info for metadata passing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlbumArtistBrief {
    /// Artist name.
    pub name: Option<String>,
    /// Artist roles (e.g., "main-artist", "composer").
    pub roles: Option<Vec<String>>,
}

/// Comprehensive metadata extracted from API models.
///
/// Carries raw data needed by the embedder for format-specific processing.
/// The embedder performs complex extraction logic (artists from performers,
/// composers, format-specific handling) based on this data.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComprehensiveMetadata {
    /// Track title.
    pub title: Option<String>,
    /// Track version (e.g., "Remastered 2015").
    pub track_version: Option<String>,
    /// Album title.
    pub album: Option<String>,
    /// Album version (e.g., "Deluxe Edition").
    pub album_version: Option<String>,
    /// Raw performers string from API (e.g., "Name, `MainArtist` - Other, Composer").
    pub performers: Option<String>,
    /// Track performer artist name.
    pub performer_name: Option<String>,
    /// Album primary artist name.
    pub album_artist_name: Option<String>,
    /// Album artists with roles for format-specific album artist handling.
    pub album_artists: Vec<AlbumArtistBrief>,
    /// Album composer name.
    pub album_composer_name: Option<String>,
    /// Track composer name.
    pub track_composer_name: Option<String>,
    /// Genre name.
    pub genre: Option<String>,
    /// Album download release date (highest priority).
    pub album_release_date_download: Option<String>,
    /// Album original release date.
    pub album_release_date_original: Option<String>,
    /// Track original release date.
    pub track_release_date_original: Option<String>,
    /// Album release timestamp (unix).
    pub released_at: Option<i64>,
    /// Copyright notice (from track).
    pub copyright: Option<String>,
    /// ISRC code.
    pub isrc: Option<String>,
    /// Universal Product Code.
    pub upc: Option<String>,
    /// Product URL for commercial information.
    pub product_url: Option<String>,
    /// Record label name.
    pub label: Option<String>,
    /// Release type (album, single, compilation, etc.).
    pub release_type: Option<String>,
    /// Product type (fallback for media type).
    pub product_type: Option<String>,
    /// Track number.
    pub track_number: Option<i32>,
    /// Total tracks in album.
    pub track_total: Option<i32>,
    /// Disc number.
    pub disc_number: Option<i32>,
    /// Total discs in album.
    pub disc_total: Option<i32>,
    /// Explicit content flag.
    pub parental_warning: Option<bool>,
    /// Whether track has a `work` field (classical music indicator).
    pub is_classical: bool,
    /// Best available cover art URL.
    pub cover_art_url: Option<String>,
    /// Downloaded cover art binary data.
    pub cover_art_data: Option<Vec<u8>>,
}

/// Selects the best available cover art URL from an [`Image`].
///
/// Resolution priority (highest to lowest): mega > extralarge > large > medium > thumbnail > small.
#[must_use]
pub fn best_cover_url(image: &Image) -> Option<String> {
    image
        .mega
        .clone()
        .or_else(|| image.extra_large.clone())
        .or_else(|| image.large.clone())
        .or_else(|| image.medium.clone())
        .or_else(|| image.thumbnail.clone())
        .or_else(|| image.small.clone())
}

/// Extracts comprehensive metadata from a track, its album, and artist.
///
/// Collects raw data from API models for the embedder to process with
/// format-specific logic.
///
/// # Arguments
///
/// * `track` - The track to extract metadata from
/// * `album` - Optional album containing the track
/// * `artist` - Optional artist for the track
///
/// # Returns
///
/// A `ComprehensiveMetadata` struct with all extracted fields.
pub fn extract_comprehensive_metadata(
    track: &Track,
    album: Option<&Album>,
    artist: Option<&Artist>,
) -> ComprehensiveMetadata {
    let performer_name = track
        .performer
        .as_ref()
        .and_then(|a| a.name.clone())
        .or_else(|| {
            let a = artist?;
            a.name.clone()
        });

    let album_artists: Vec<AlbumArtistBrief> = album
        .and_then(|a| a.artists.as_ref())
        .map_or_default(|artists| {
            artists
                .iter()
                .map(|a| AlbumArtistBrief {
                    name: a.name.clone(),
                    roles: a.roles.clone(),
                })
                .collect()
        });

    ComprehensiveMetadata {
        title: track.title.clone(),
        track_version: track.version.clone(),
        album: album.and_then(|a| a.title.clone()),
        album_version: album.and_then(|a| a.version.clone()),

        performers: track.performers.clone(),
        performer_name,
        album_artist_name: album
            .and_then(|a| a.artist.as_ref())
            .and_then(|a| a.name.clone()),
        album_artists,
        album_composer_name: album
            .and_then(|a| a.composer.as_ref())
            .and_then(|a| a.name.clone()),
        track_composer_name: track.composer.as_ref().and_then(|a| a.name.clone()),

        genre: album
            .and_then(|a| a.genre.as_ref())
            .and_then(|g| g.name.clone()),
        album_release_date_download: album.and_then(|a| a.release_date_download.clone()),
        album_release_date_original: album.and_then(|a| a.release_date_original.clone()),
        track_release_date_original: track.release_date_original.clone(),
        released_at: album.and_then(|a| a.released_at),
        copyright: track.copyright.clone(),
        isrc: track.isrc.clone(),
        upc: album.and_then(|a| a.upc.clone()),
        product_url: album.and_then(|a| a.product_url.clone()),
        label: album
            .and_then(|a| a.label.as_ref())
            .and_then(|l| l.name.clone()),
        release_type: album.and_then(|a| a.release_type.clone()),
        product_type: album.and_then(|a| a.product_type.clone()),
        track_number: track.track_number,
        track_total: album.and_then(|a| a.tracks_count),
        disc_number: track.media_number,
        disc_total: album.and_then(|a| a.media_count),
        parental_warning: track.parental_warning,
        is_classical: track.work.is_some(),

        cover_art_url: album
            .and_then(|a| a.image.as_ref())
            .and_then(best_cover_url),
        cover_art_data: None,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::from_str;

    use crate::{
        api::content::{
            record_media::Image,
            records::{Album, Track},
        },
        errors::{
            QobuzApiError::{self, UnexpectedApiResponseError},
            diagnostics::require,
        },
        metadata::extractor::{best_cover_url, extract_comprehensive_metadata},
    };

    fn make_track() -> Option<Track> {
        let json =
            r#"{"id":1,"title":"So What","track_number":1,"media_number":1,"isrc":"USPJ11001001"}"#;
        match from_str(json) {
            Ok(track) => Some(track),
            Err(error) => {
                eprintln!("ERROR: failed to parse track fixture: {error}");
                None
            }
        }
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

    #[test]
    fn extract_all_fields() -> Result<(), QobuzApiError> {
        let Some(track) = make_track() else {
            return Err(UnexpectedApiResponseError {
                message: "expected Some track".into(),
                status: None,
            });
        };
        let Some(album) = make_album() else {
            return Err(UnexpectedApiResponseError {
                message: "expected Some album".into(),
                status: None,
            });
        };
        let meta = extract_comprehensive_metadata(&track, Some(&album), None);
        require(
            meta.title.as_deref() == Some("So What"),
            format!("unexpected title: {:?}", meta.title),
        )?;
        require(
            meta.album.as_deref() == Some("Kind of Blue"),
            format!("unexpected album: {:?}", meta.album),
        )?;
        require(
            meta.album_artist_name.as_deref() == Some("Miles Davis"),
            format!("unexpected album artist: {:?}", meta.album_artist_name),
        )?;
        require(
            meta.genre.as_deref() == Some("Jazz"),
            format!("unexpected genre: {:?}", meta.genre),
        )?;
        require(
            meta.album_release_date_original.as_deref() == Some("1959-08-17"),
            format!(
                "unexpected release date: {:?}",
                meta.album_release_date_original
            ),
        )?;
        require(
            meta.copyright.is_none(),
            format!("expected no copyright: {:?}", meta.copyright),
        )?;
        require(
            meta.label.as_deref() == Some("Columbia"),
            format!("unexpected label: {:?}", meta.label),
        )?;
        require(
            meta.track_number == Some(1),
            format!("unexpected track number: {:?}", meta.track_number),
        )?;
        require(
            meta.disc_number == Some(1),
            format!("unexpected disc number: {:?}", meta.disc_number),
        )?;
        require(
            meta.isrc.as_deref() == Some("USPJ11001001"),
            format!("unexpected isrc: {:?}", meta.isrc),
        )?;
        require(
            meta.cover_art_url.as_deref() == Some("mega"),
            format!("unexpected cover art url: {:?}", meta.cover_art_url),
        )?;
        Ok(())
    }

    #[test]
    fn extract_with_no_album() -> Result<(), QobuzApiError> {
        let Some(track) = make_track() else {
            return Err(UnexpectedApiResponseError {
                message: "expected Some track".into(),
                status: None,
            });
        };
        let meta = extract_comprehensive_metadata(&track, None, None);
        require(
            meta.album.is_none(),
            format!("expected no album: {:?}", meta.album),
        )?;
        require(
            meta.album_artist_name.is_none(),
            format!("expected no album artist: {:?}", meta.album_artist_name),
        )?;
        require(
            meta.genre.is_none(),
            format!("expected no genre: {:?}", meta.genre),
        )?;
        require(
            meta.cover_art_url.is_none(),
            format!("expected no cover art url: {:?}", meta.cover_art_url),
        )?;
        require(
            meta.title.as_deref() == Some("So What"),
            format!("unexpected title: {:?}", meta.title),
        )?;
        Ok(())
    }

    #[test]
    fn cover_art_priority() -> Result<(), QobuzApiError> {
        let image = Image {
            small: Some("s".into()),
            ..Image::default()
        };
        let url = best_cover_url(&image);
        require(
            url == Some("s".to_string()),
            format!("unexpected cover url: {url:?}"),
        )?;

        let image = Image {
            small: Some("s".into()),
            large: Some("l".into()),
            ..Image::default()
        };
        let url = best_cover_url(&image);
        require(
            url == Some("l".to_string()),
            format!("unexpected cover url: {url:?}"),
        )?;

        let image = Image::default();
        let url = best_cover_url(&image);
        require(url.is_none(), format!("expected no cover url: {url:?}"))?;
        Ok(())
    }

    #[test]
    fn special_characters_preserved() -> Result<(), QobuzApiError> {
        let json = r#"{"id":4,"title":"Café Résumé — Über","track_number":1}"#;
        let track: Option<Track> = match from_str(json) {
            Ok(track) => Some(track),
            Err(error) => {
                eprintln!("ERROR: failed to parse track fixture: {error}");
                None
            }
        };
        let Some(track) = track else {
            return Err(UnexpectedApiResponseError {
                message: "expected Some track".into(),
                status: None,
            });
        };
        let meta = extract_comprehensive_metadata(&track, None, None);
        require(
            meta.title.as_deref() == Some("Café Résumé — Über"),
            format!("unexpected title: {:?}", meta.title),
        )?;
        Ok(())
    }
}
