//! The MusicBrainz client and the Cover Art Archive against a fake
//! server: search, release (short and full), the front cover with its
//! fallback to the release group, and the errors named for the window.
#![allow(clippy::unwrap_used)]
mod common;

use common::{bytes, json, serve, status};
use renome_core::musicbrainz::AlbumQuery;
use renome_services::musicbrainz::Client;
use serde_json::json;
use std::sync::OnceLock;

const JPEG: &[u8] = &[0xff, 0xd8, 0xff, 0xe0, 9, 9, 0xff, 0xd9];

fn release(id: &str, group: &str) -> serde_json::Value {
    json!({"id": id, "title": "Mar de Dentro", "score": 100, "date": "2012-04-01",
        "country": "BR", "status": "Official", "track-count": 2,
        "artist-credit": [{"name": "Banda Maré", "joinphrase": "",
            "artist": {"id": "a1", "name": "Banda Maré", "sort-name": "Maré, Banda"}}],
        "release-group": {"id": group, "primary-type": "Album"},
        "media": [{"position": 1, "format": "CD", "track-count": 2, "tracks": [
            {"position": 1, "number": "1", "title": "Onda", "length": 180000},
            {"position": 2, "number": "2", "title": "Ressaca", "length": 200000}]}]})
}

fn setup() {
    static ONCE: OnceLock<()> = OnceLock::new();
    ONCE.get_or_init(|| {
        common::isolate();
        let api = serve(vec![
            json(
                "/release/",
                json!({"releases": [release("r-1", "g-1"), release("r-2", "g-2")]}),
            ),
            json("/release/r-1", release("r-1", "g-1")),
            json("/release/r-nocover", release("r-nocover", "g-1")),
            json("/release/r-lonely", release("r-lonely", "")),
            status("/release/r-gone", 404),
            status("/release/r-bad", 400),
        ]);
        let covers = serve(vec![
            bytes("/release/r-1/front-500", JPEG),
            bytes("/release-group/g-1/front-1200", JPEG),
            status("/release/r-bad/front-250", 403),
        ]);
        // SAFETY: set once, before any request of this file.
        unsafe {
            std::env::set_var("RENOME_MB_API", api);
            std::env::set_var("RENOME_MB_COVERS", covers);
        }
    });
}

#[tokio::test]
async fn search_ranks_the_releases() {
    setup();
    let q = AlbumQuery {
        artist: "Banda Maré".into(),
        album: "Mar de Dentro".into(),
        year: Some(2012),
        tracks: 2,
    };
    let list = Client::default().search(&q).await.unwrap();
    assert!(!list.is_empty());
    assert_eq!(list[0].title, "Mar de Dentro");
    assert_eq!(list[0].artist, "Banda Maré");
    assert_eq!(list[0].tracks, 2);
}

#[tokio::test]
async fn a_release_with_its_tracks_short_and_full() {
    setup();
    let c = Client::default();
    let r = c.release("r-1").await.unwrap();
    assert_eq!(r.tracks(), 2);
    assert_eq!(r.media[0].tracks[1].title, "Ressaca");
    let full = c.release_full("r-1").await.unwrap();
    assert_eq!(full.id, "r-1");
}

#[tokio::test]
async fn errors_are_named() {
    setup();
    let c = Client::default();
    assert_eq!(
        c.release("r-gone").await.err().as_deref(),
        Some("mbNotFound")
    );
    assert_eq!(
        c.release("r-bad").await.err().as_deref(),
        Some("mbNetwork: HTTP 400")
    );
}

#[tokio::test]
async fn the_front_cover_of_the_release() {
    setup();
    let c = Client::default();
    assert_eq!(c.front_cover("r-1", 500).await.unwrap().unwrap(), JPEG);
}

#[tokio::test]
async fn without_the_releases_cover_the_groups_comes_at_1200() {
    setup();
    let c = Client::default();
    // 700 is no size the archive has: 1200 is asked.
    assert_eq!(
        c.front_cover("r-nocover", 700).await.unwrap().unwrap(),
        JPEG
    );
    // No group to fall back on, or no cover at all.
    assert!(c.front_cover("r-lonely", 500).await.unwrap().is_none());
    assert!(c.front_cover("r-gone", 250).await.unwrap().is_none());
}

#[tokio::test]
async fn a_cover_archive_failure_is_an_error() {
    setup();
    let c = Client::default();
    assert_eq!(
        c.front_cover("r-bad", 250).await.err().as_deref(),
        Some("coverNetwork: HTTP 403")
    );
}
