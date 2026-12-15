//! Integration tests for search against the live Qobuz API.
//!
//! These tests authenticate against the real API and perform actual searches
//! using well-known artist/album/track names, verifying that results contain
//! meaningful data matching the query.
//!
//! **Tests FAIL if credentials are missing or wrong.** There is no silent skip.
//!
//! Setup: copy `.env.example` to `.env` and fill in your credentials, then:
//!
//! Run with `cargo nextest run --profile heavy --test live --features live-tests`.
//!
//! In CI without credentials, run `cargo nextest run` to run only unit tests and the mock
//! integration.

#[cfg(test)]
mod search_collections_verification;
#[cfg(test)]
mod search_entities_verification;
use qobuz_api::api::content::records::{Album, Artist, Playlist, Track};

fn log_albums(label: &str, items: &[Box<Album>]) {
    println!("{label}: {} result(s)", items.len());
    for (i, a) in items.iter().take(5).enumerate() {
        let artist = a
            .artist
            .as_ref()
            .and_then(|a| a.name.as_deref())
            .unwrap_or("?");
        println!(
            "  {}. {} - {artist}",
            i.saturating_add(1),
            a.title.as_deref().unwrap_or("?")
        );
    }
}

fn log_artists(label: &str, items: &[Box<Artist>]) {
    println!("{label}: {} result(s)", items.len());
    for (i, a) in items.iter().take(5).enumerate() {
        let albums = a
            .albums_count
            .map_or_else(|| "?".to_string(), |c| c.to_string());
        println!(
            "  {}. {} ({albums} albums)",
            i.saturating_add(1),
            a.name.as_deref().unwrap_or("?")
        );
    }
}

fn log_tracks(label: &str, items: &[Box<Track>]) {
    println!("{label}: {} result(s)", items.len());
    for (i, t) in items.iter().take(5).enumerate() {
        let album = t
            .album
            .as_ref()
            .and_then(|a| a.title.as_deref())
            .unwrap_or("?");
        let artist = t
            .performer
            .as_ref()
            .and_then(|p| p.name.as_deref())
            .unwrap_or("?");
        println!(
            "  {}. {} - {artist} ({album})",
            i.saturating_add(1),
            t.title.as_deref().unwrap_or("?")
        );
    }
}

fn log_playlists(label: &str, items: &[Box<Playlist>]) {
    println!("{label}: {} result(s)", items.len());
    for (i, p) in items.iter().take(5).enumerate() {
        let count = p
            .tracks_count
            .map_or_else(|| "?".to_string(), |c| c.to_string());
        println!(
            "  {}. {} ({count} tracks)",
            i.saturating_add(1),
            p.name.as_deref().unwrap_or("?")
        );
    }
}

fn validate_album_results(items: &[Box<Album>], query: &str) {
    assert!(
        !items.is_empty(),
        "search_albums should return at least one album for '{query}'"
    );

    assert!(
        items.iter().any(|a| a.title.is_some()),
        "At least one album should have a title"
    );
}

fn validate_artist_results(items: &[Box<Artist>], query: &str) {
    assert!(
        !items.is_empty(),
        "search_artists should return artists for '{query}'"
    );

    assert!(
        items.iter().any(|a| a.name.is_some()),
        "At least one artist should have a name"
    );
}

fn validate_track_results(items: &[Box<Track>], query: &str) {
    assert!(
        !items.is_empty(),
        "search_tracks should return tracks for '{query}'"
    );

    assert!(
        items.iter().any(|t| t.title.is_some()),
        "At least one track should have a title"
    );
}
