//! MangaDex and AniList against fake servers: searches, a series by id,
//! volume covers, anime, and the errors named for the window.
#![allow(clippy::unwrap_used)]
mod common;

use common::serve_fn;
use renome_services::{anilist, mangadex};
use serde_json::{Value, json};
use std::sync::OnceLock;

fn manga(id: &str, title: &str, year: u32, tags: &[&str]) -> Value {
    json!({"id": id, "type": "manga",
        "attributes": {"title": {"en": title}, "altTitles": [{"pt-br": format!("{title} PT")}],
            "year": year, "lastVolume": "12", "originalLanguage": "ja",
            "publicationDemographic": "shounen",
            "tags": tags.iter().map(|t| json!({"attributes": {"name": {"en": t}}})).collect::<Vec<_>>()},
        "relationships": [
            {"type": "cover_art", "attributes": {"fileName": "c.jpg"}},
            {"type": "author", "attributes": {"name": "Ana Lima"}},
            {"type": "author", "attributes": {"name": "Rui Sá"}}]})
}

fn setup() {
    static ONCE: OnceLock<()> = OnceLock::new();
    ONCE.get_or_init(|| {
        common::isolate();
        let md = serve_fn(|req| {
            let target = req.split_whitespace().nth(1).unwrap_or("/");
            let path = target.split('?').next().unwrap_or("/");
            match path {
                "/manga" if target.contains("Fan") => Some((429, "{}".into())),
                "/manga" => Some((
                    200,
                    json!({"data": [
                        manga("m-1", "Estrela Distante", 2020, &["Action"]),
                        manga("m-2", "Estrela Distante Fan", 2021, &["Doujinshi"])]})
                    .to_string(),
                )),
                "/manga/m-1" => Some((
                    200,
                    json!({"data": manga("m-1", "Estrela Distante", 2020, &[])}).to_string(),
                )),
                "/manga/m-400" => Some((400, "{}".into())),
                "/manga/m-500" => Some((500, "{}".into())),
                "/cover" => Some((
                    200,
                    json!({"data": [
                        {"attributes": {"fileName": "v1.jpg", "volume": "1"}},
                        {"attributes": {"fileName": "v1b.jpg", "volume": "1"}},
                        {"attributes": {"fileName": "v2.jpg", "volume": "2"}},
                        {"attributes": {"volume": "3"}}]})
                    .to_string(),
                )),
                _ => None,
            }
        });
        let al = serve_fn(|req| {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            let v: Value = serde_json::from_str(body).unwrap_or_default();
            let vars = &v["variables"];
            let query = v["query"].as_str().unwrap_or("");
            let media = |id: u64, name: &str| {
                json!({"id": id, "title": {"romaji": name, "english": name},
                    "synonyms": [], "format": "TV", "episodes": 2, "status": "FINISHED",
                    "startDate": {"year": 2023, "month": 1, "day": 1},
                    "countryOfOrigin": "JP", "coverImage": {"medium": "https://x/c.jpg"},
                    "volumes": 3,
                    "streamingEpisodes": [{"title": "Episode 1 - A Partida"},
                        {"title": "Episode 2 - O Rio"}],
                    "relations": {"edges": []}})
            };
            if vars["search"] == "Erro" {
                return Some((200, json!({"errors": [{"message": "boom"}]}).to_string()));
            }
            if vars["search"] == "Ocupado" {
                return Some((429, "{}".into()));
            }
            if vars["id"] == 404 {
                return Some((200, json!({"data": {"Media": null}}).to_string()));
            }
            if let Some(id) = vars["id"].as_u64() {
                return Some((
                    200,
                    json!({"data": {"Media": media(id, "Jornada Estelar")}}).to_string(),
                ));
            }
            let _ = query;
            Some((
                200,
                json!({"data": {"Page": {"media": [media(10, "Jornada Estelar")]}}}).to_string(),
            ))
        });
        // SAFETY: set once, before any request of this file.
        unsafe {
            std::env::set_var("RENOME_MANGADEX_API", md);
            std::env::set_var("RENOME_ANILIST_API", al);
        }
    });
}

#[tokio::test]
async fn mangadex_search_leaves_fan_works_out() {
    setup();
    let c = mangadex::Client::default();
    let list = c
        .search("Estrela Distante", Some(2020), "pt-BR")
        .await
        .unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].id, "m-1");
    // The title in the reader's language, the authors joined.
    assert_eq!(list[0].name, "Estrela Distante PT");
    assert_eq!(list[0].writer, "Ana Lima, Rui Sá");
    assert_eq!(list[0].start_year, Some(2020));
    assert_eq!(list[0].count, 12);
    assert!(list[0].cover.ends_with("/m-1/c.jpg.256.jpg"));
    // Asked again: from memory.
    assert_eq!(
        c.search("Estrela Distante", Some(2020), "pt-BR")
            .await
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        c.search("Fan", None, "en").await.err().as_deref(),
        Some("mdBusy")
    );
}

#[tokio::test]
async fn mangadex_series_by_id_and_its_errors() {
    setup();
    let c = mangadex::Client::default();
    assert_eq!(
        c.series("m-1", "en").await.unwrap().name,
        "Estrela Distante"
    );
    assert_eq!(
        c.series("m-400", "en").await.err().as_deref(),
        Some("linkNotFound")
    );
    assert_eq!(
        c.series("m-500", "en").await.err().as_deref(),
        Some("mdNetwork: HTTP 500")
    );
}

#[tokio::test]
async fn mangadex_volume_covers_by_number() {
    setup();
    let c = mangadex::Client::default();
    let one = c.volume_covers("m-1", 1).await.unwrap();
    assert_eq!(one.len(), 2);
    assert!(one[0].ends_with("v1.jpg.256.jpg"));
    assert_eq!(c.volume_covers("m-1", 2).await.unwrap().len(), 1);
    assert!(c.volume_covers("m-1", 9).await.unwrap().is_empty());
    assert_eq!(
        mangadex::bigger("https://x/a.256.jpg"),
        "https://x/a.512.jpg"
    );
    assert_eq!(mangadex::bigger("https://x/a.png"), "https://x/a.png");
}

#[tokio::test]
async fn anilist_manga_search_and_by_id() {
    setup();
    let c = anilist::Client::default();
    let list = c.search("Jornada Estelar", None).await.unwrap();
    assert_eq!(list[0].id, "10");
    let with_year = c.search("Jornada Estelar", Some(2023)).await.unwrap();
    assert_eq!(with_year[0].start_year, Some(2023));
    assert_eq!(c.manga(55).await.unwrap().id, "55");
    assert_eq!(c.manga(404).await.err().as_deref(), Some("linkNotFound"));
}

#[tokio::test]
async fn anilist_errors_are_named() {
    setup();
    let c = anilist::Client::default();
    assert_eq!(
        c.search("Erro", None).await.err().as_deref(),
        Some("alNetwork: boom")
    );
    assert_eq!(
        c.search("Ocupado", None).await.err().as_deref(),
        Some("alBusy")
    );
}

#[tokio::test]
async fn anilist_anime_search_and_lookup() {
    setup();
    let c = anilist::Client::default();
    let found = c.anime_search("Jornada Estelar", &[]).await.unwrap();
    assert_eq!(found.candidates[0].id, 10);
    assert_eq!(found.query, "Jornada Estelar");
    let by_id = c.anime_search("10", &[]).await.unwrap();
    assert!(by_id.auto);
    assert_eq!(by_id.query, "10");
    assert_eq!(
        c.anime_search("  ", &[]).await.err().as_deref(),
        Some("tvNoShow")
    );
    let lookup = c.anime_lookup(10, &[], "Jornada Estelar").await.unwrap();
    assert_eq!(lookup.show.name, "Jornada Estelar");
    assert_eq!(lookup.show.episodes.len(), 2);
    assert_eq!(
        c.anime_lookup(404, &[], "").await.err().as_deref(),
        Some("tvNoShow")
    );
}
