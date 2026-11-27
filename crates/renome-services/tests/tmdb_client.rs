//! The TMDB client against a fake server started inside the test.
#![allow(clippy::unwrap_used)]
mod common;

use common::{Route, json, serve, status};
use renome_core::tmdb::Guess;
use renome_core::tv::ShowQuery;
use renome_services::tmdb::Client;
use serde_json::json;
use std::sync::OnceLock;

fn base() -> &'static str {
    static BASE: OnceLock<String> = OnceLock::new();
    BASE.get_or_init(|| {
        common::isolate();
        let routes: Vec<Route> = vec![
            json("/configuration", json!({"images": {}})),
            json(
                "/search/movie",
                json!({"results": [
                    {"id": 4242, "title": "A Casa do Farol", "original_title": "The Lighthouse House",
                     "release_date": "2019-05-01", "overview": "x", "popularity": 12.0},
                    {"id": 4243, "title": "Outro Filme", "original_title": "Other",
                     "release_date": "2001-01-01", "popularity": 1.0}]}),
            ),
            json(
                "/movie/4242",
                json!({"id": 4242, "title": "A Casa do Farol", "original_title": "The Lighthouse House",
                    "release_date": "2019-05-01", "overview": "Uma casa.", "runtime": 101,
                    "genres": [{"id": 1, "name": "Drama"}]}),
            ),
            json("/movie/4242/external_ids", json!({"imdb_id": "tt1234567"})),
            json("/movie/4243/external_ids", json!({"imdb_id": "nm999"})),
            json(
                "/find/tt1234567",
                json!({"movie_results": [{"id": 4242}], "tv_results": [{"id": 777}]}),
            ),
            json(
                "/search/tv",
                json!({"results": [{"id": 777, "name": "Mares Vivas", "original_name": "Live Tides",
                    "first_air_date": "2015-03-02", "popularity": 20.0}]}),
            ),
            json(
                "/tv/777",
                json!({"id": 777, "name": "Mares Vivas", "original_name": "Live Tides",
                    "original_language": "pt", "first_air_date": "2015-03-02",
                    "overview": "Mar.", "seasons": [{"season_number": 1}],
                    "season/1": {"episodes": [
                        {"season_number": 1, "episode_number": 1, "name": "Maré alta"},
                        {"season_number": 1, "episode_number": 2, "name": "Maré baixa",
                         "air_date": "2015-03-09", "runtime": 44}]}}),
            ),
            json(
                "/tv/777/season/1",
                json!({"season_number": 1, "name": "Temporada 1", "episodes": []}),
            ),
            status("/tv/401", 401),
            status("/tv/429", 429),
            status("/tv/500", 500),
        ];
        let url = serve(routes);
        // SAFETY: set once, before any request of this file.
        unsafe { std::env::set_var("RENOME_TMDB_API", &url) };
        url
    })
}

fn client() -> Client {
    base();
    Client::new("  abc123  ", "pt-BR")
}

#[tokio::test]
async fn check_and_readiness() {
    assert!(client().ready());
    assert!(!Client::new("   ", "pt-BR").ready());
    assert!(client().check().await.is_ok());
}

#[tokio::test]
async fn a_token_goes_as_bearer_and_errors_are_named() {
    base();
    let c = Client::new("eyJhbGciOi.token", "pt-BR");
    assert!(c.check().await.is_ok());
    assert_eq!(
        client().show(401).await.err().as_deref(),
        Some("tmdbInvalidKey")
    );
    assert_eq!(client().show(429).await.err().as_deref(), Some("tmdbBusy"));
    assert_eq!(
        client().show(500).await.err().as_deref(),
        Some("tmdbNetwork: HTTP 500")
    );
    assert_eq!(
        client().show(31337).await.err().as_deref(),
        Some("tmdbNotFound")
    );
}

#[tokio::test]
async fn movie_search_by_title_year_and_id() {
    let g = Guess {
        title: "A Casa do Farol".into(),
        year: Some(2019),
        id: None,
    };
    let (list, _) = client().search(&g).await.unwrap();
    assert_eq!(list[0].id, 4242);
    assert_eq!(list[0].year, Some(2019));

    let by_id = Guess {
        title: String::new(),
        year: None,
        id: Some(4242),
    };
    let (list, safe) = client().search(&by_id).await.unwrap();
    assert!(safe);
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].title, "A Casa do Farol");
    assert_eq!(list[0].year, Some(2019));
    assert_eq!(client().details(4242).await.unwrap().runtime, Some(101));
}

#[tokio::test]
async fn imdb_ids_both_ways() {
    let c = client();
    assert_eq!(c.find_imdb("tt1234567", false).await, Some(4242));
    assert_eq!(c.find_imdb("tt1234567", true).await, Some(777));
    assert_eq!(c.find_imdb("tt0000000", true).await, None);
    assert_eq!(c.imdb_of(4242, false).await.as_deref(), Some("tt1234567"));
    // Only an IMDb title id counts.
    assert_eq!(c.imdb_of(4243, false).await, None);
    assert_eq!(c.imdb_of(1, false).await, None);
}

#[tokio::test]
async fn show_search_and_episodes() {
    let c = client();
    let by_name = ShowQuery::Name(Guess {
        title: "Mares Vivas".into(),
        year: Some(2015),
        id: None,
    });
    let (list, _) = c.search_tv(&by_name).await.unwrap();
    assert_eq!(list[0].id, 777);
    let (list, safe) = c.search_tv(&ShowQuery::Id(777)).await.unwrap();
    assert!(safe);
    assert_eq!(list[0].title, "Mares Vivas");

    let show = c.show(777).await.unwrap();
    assert_eq!(show.name, "Mares Vivas");
    assert_eq!(show.episodes.len(), 2);
    assert_eq!(show.episodes[1].name, "Maré baixa");
    assert_eq!(c.season(777, 1).await.unwrap().name, "Temporada 1");
}

#[tokio::test]
async fn a_show_from_a_nfo_in_the_folder() {
    let c = client();
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("tvshow.nfo"),
        "<tvshow><uniqueid type=\"imdb\">tt1234567</uniqueid></tvshow>",
    )
    .unwrap();
    let id = c
        .show_from_nfo(&[dir.path().to_path_buf(), dir.path().to_path_buf()])
        .await;
    assert_eq!(id, Some(777));
    let empty = tempfile::tempdir().unwrap();
    assert_eq!(c.show_from_nfo(&[empty.path().to_path_buf()]).await, None);
}
