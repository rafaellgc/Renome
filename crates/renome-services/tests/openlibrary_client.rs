//! The Open Library client (search, work, cover, the book lookup and its
//! cover and `metadata.opf` files) against a fake server.
#![allow(clippy::unwrap_used)]
mod common;

use common::{bytes, json, serve, status};
use renome_core::books::{BookMatch, Guess};
use renome_core::links::Link;
use renome_services::Quiet;
use renome_services::openlibrary::{Client, LookupItem, SidecarItem, lookup, sidecars};
use serde_json::json;
use std::sync::OnceLock;

const JPEG: &[u8] = &[0xff, 0xd8, 0xff, 0xe0, 1, 2, 3, 0xff, 0xd9];

fn setup() {
    static ONCE: OnceLock<()> = OnceLock::new();
    ONCE.get_or_init(|| {
        common::isolate();
        let docs = json!({"docs": [
            {"key": "/works/OL77W", "title": "Os Faróis Antigos",
             "author_name": ["Joana Marques"], "first_publish_year": 2005,
             "cover_i": 5, "edition_count": 4},
            {"key": "/works/OL78W", "title": "Mapas do Vento",
             "author_name": ["Outra Pessoa"], "first_publish_year": 1990,
             "edition_count": 1}]});
        let api = serve(vec![
            common::json("/search.json", docs),
            json(
                "/search/authors.json",
                json!({"docs": [{"key": "/authors/OL1A", "name": "Joana Marques",
                    "work_count": 9}]}),
            ),
            json(
                "/works/OL77W.json",
                json!({"description": {"value": "Um livro sobre luz."},
                    "subjects": ["Faróis", "Mar"]}),
            ),
            status("/works/OL404W.json", 404),
            status("/works/OL500W.json", 418),
        ]);
        let covers = serve(vec![
            bytes("/b/id/5-L.jpg", JPEG),
            status("/b/id/6-L.jpg", 404),
        ]);
        let brasil = serve(vec![json(
            "/9788500000000",
            json!({"title": "Livro do Brasil", "authors": ["Maria Souza"],
                "publisher": "Editora Rio", "year": 2010}),
        )]);
        // SAFETY: set once, before any request of this file.
        unsafe {
            std::env::set_var("RENOME_OL_API", api);
            std::env::set_var("RENOME_OL_COVERS", covers);
            std::env::set_var("RENOME_BRASILAPI", brasil);
        }
    });
}

#[tokio::test]
async fn finds_a_book_by_title_and_author() {
    setup();
    let g = Guess {
        title: "Os Faróis Antigos".into(),
        author: "Joana Marques".into(),
        year: Some(2005),
        ..Default::default()
    };
    let (list, _) = Client::default().find(&g, "pt-BR").await.unwrap();
    assert_eq!(list[0].title, "Os Faróis Antigos");
    assert_eq!(list[0].work, "OL77W");
}

#[tokio::test]
async fn finds_a_book_by_isbn_and_by_link() {
    setup();
    let c = Client::default();
    let g = Guess {
        isbns: vec!["9780306406157".into()],
        from_file: true,
        ..Default::default()
    };
    let (list, _) = c.find(&g, "pt").await.unwrap();
    assert!(!list.is_empty());
    let by_isbn = c
        .by_link(&Link::Isbn("9780306406157".into()), "pt")
        .await
        .unwrap();
    assert!(!by_isbn.is_empty());
    let by_work = c
        .by_link(&Link::OpenLibrary("OL77W".into()), "pt")
        .await
        .unwrap();
    assert_eq!(by_work[0].work, "OL77W");
    let by_edition = c
        .by_link(&Link::OpenLibrary("OL1M".into()), "en")
        .await
        .unwrap();
    assert!(!by_edition.is_empty());
    let other = c.by_link(&Link::Imdb("tt1".into()), "pt").await;
    assert_eq!(other.err().as_deref(), Some("linkOther"));
}

#[tokio::test]
async fn work_and_cover_with_their_errors() {
    setup();
    let c = Client::default();
    let w = c.work("OL77W").await.unwrap();
    assert_eq!(w.description.unwrap().as_str(), "Um livro sobre luz.");
    assert_eq!(w.subjects.len(), 2);
    assert_eq!(c.work("OL404W").await.err().as_deref(), Some("olNotFound"));
    assert_eq!(
        c.work("OL500W").await.err().as_deref(),
        Some("olNetwork: HTTP 418")
    );
    assert_eq!(c.cover(5).await.unwrap(), JPEG);
    assert_eq!(c.cover(6).await.err().as_deref(), Some("olNotFound"));
}

#[tokio::test]
async fn the_lookup_reads_names_and_shares_one_search() {
    setup();
    let dir = tempfile::tempdir().unwrap();
    let mk = |n: &str| LookupItem {
        path: dir.path().join(format!("{n}.epub")),
        name: n.to_string(),
    };
    let items = vec![
        mk("Joana Marques - Os Faróis Antigos (2005)"),
        mk("Joana Marques - Os Faróis Antigos (2005)"),
        mk("123"),
    ];
    let out = lookup(&Quiet, &Client::default(), "pt-BR", items).await;
    assert_eq!(out.len(), 3);
    assert!(out[0].candidates.iter().any(|c| c.work == "OL77W"));
    assert_eq!(out[0].candidates.len(), out[1].candidates.len());
    assert!(out[2].error.is_none());
}

fn matched() -> BookMatch {
    BookMatch {
        work: "OL77W".into(),
        title: "Os Faróis Antigos".into(),
        authors: vec!["Joana Marques".into()],
        year: Some(2005),
        isbn: "9780306406157".into(),
        ..Default::default()
    }
}

#[tokio::test]
async fn cover_and_opf_are_saved_once_beside_the_book() {
    setup();
    let dir = tempfile::tempdir().unwrap();
    let book = dir.path().join("livro.epub");
    let item = |cover| SidecarItem {
        path: book.clone(),
        book: matched(),
        cover,
        cover_url: String::new(),
        description: String::new(),
        language: "pt".into(),
    };
    let r = sidecars(
        &Quiet,
        &Client::default(),
        vec![item(Some(5))],
        true,
        true,
        false,
    )
    .await;
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    assert_eq!(r.created.len(), 2);
    assert_eq!(std::fs::read(dir.path().join("livro.jpg")).unwrap(), JPEG);
    let opf = std::fs::read_to_string(dir.path().join("livro.opf")).unwrap();
    assert!(opf.contains("Os Faróis Antigos"));
    assert!(opf.contains("Um livro sobre luz."));
    // Again: what is there stays, nothing is created.
    let again = sidecars(
        &Quiet,
        &Client::default(),
        vec![item(Some(5))],
        true,
        true,
        false,
    )
    .await;
    assert!(again.created.is_empty());
}

#[tokio::test]
async fn a_missing_cover_is_an_error_but_the_opf_still_comes() {
    setup();
    let dir = tempfile::tempdir().unwrap();
    let item = SidecarItem {
        path: dir.path().join("b.epub"),
        book: BookMatch {
            work: String::new(),
            title: "Sem Capa".into(),
            ..matched()
        },
        cover: Some(6),
        cover_url: String::new(),
        description: "Texto de fora.".into(),
        language: String::new(),
    };
    let r = sidecars(&Quiet, &Client::default(), vec![item], true, true, true).await;
    assert_eq!(r.errors.len(), 1);
    assert_eq!(r.created, vec![dir.path().join("metadata.opf")]);
    let opf = std::fs::read_to_string(dir.path().join("metadata.opf")).unwrap();
    assert!(opf.contains("Texto de fora."));
}

#[test]
fn thumbs_prefer_open_library_covers() {
    setup();
    let mut list = [
        renome_core::books::Candidate {
            cover: Some(5),
            ..Default::default()
        },
        renome_core::books::Candidate {
            cover_url: "http://x/y.jpg".into(),
            ..Default::default()
        },
    ];
    renome_services::openlibrary::thumbs(list.iter_mut());
    assert!(list[0].thumb.ends_with("/b/id/5-M.jpg"));
    assert_eq!(list[1].thumb, "http://x/y.jpg");
}
