//! SubDL, the subtitle service, against a fake server: the search for a
//! movie and an episode, the download of the zip, errors and the check
//! of the key.
#![allow(clippy::unwrap_used)]
mod common;

use common::{Route, bytes, serve, status};
use renome_core::subtitles::{Candidate, Source};
use renome_services::Quiet;
use renome_services::subtitles::{Auth, Item, Write, check_subdl, search, write};
use serde_json::json;
use std::io::Write as _;
use std::sync::OnceLock;

fn zipped(name: &str, text: &str) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    z.start_file(name, zip::write::SimpleFileOptions::default())
        .unwrap();
    z.write_all(text.as_bytes()).unwrap();
    z.finish().unwrap().into_inner()
}

const SRT: &str = "1\n00:00:01,000 --> 00:00:02,000\nOlá, mundo.\n\n";

fn setup() {
    static ONCE: OnceLock<()> = OnceLock::new();
    ONCE.get_or_init(|| {
        common::isolate();
        let api = serve(vec![Route {
            path: "/subtitles",
            status: 200,
            content_type: "application/json",
            body: json!({"status": true, "subtitles": [
                {"language": "BR_PT", "url": "/subtitle/1-2.zip",
                 "releases": ["Filme.2019.1080p.WEB-DL;Filme.2019.720p"],
                 "hi": false, "subtitlePage": "/s/1"},
                {"language": "EN", "url": "/subtitle/3-4.zip",
                 "release_name": "Filme.2019.BluRay", "hi": true},
                {"language": "JA", "url": "/subtitle/5-6.zip"},
                {"language": "BR_PT", "url": "no-slash.zip"}]})
            .to_string()
            .into_bytes(),
        }]);
        let dl = serve(vec![
            bytes("/subtitle/1-2.zip", &zipped("a.srt", SRT)),
            status("/subtitle/3-4.zip", 429),
        ]);
        // SAFETY: set once, before any request of this file.
        unsafe {
            std::env::set_var("RENOME_SUBDL_API", api);
            std::env::set_var("RENOME_SUBDL_DL", dl);
        }
    });
}

fn auth() -> Auth {
    Auth {
        subdl_key: "k".into(),
        ..Auth::default()
    }
}

#[test]
fn the_auth_says_which_services_can_be_asked() {
    assert!(!Auth::default().ready());
    assert!(auth().ready());
    let os = Auth {
        os_key: " x ".into(),
        ..Auth::default()
    };
    assert!(os.ready());
    // SubSource needs TMDB's key too.
    let ss = Auth {
        subsource_key: "s".into(),
        ..Auth::default()
    };
    assert!(!ss.ready());
    let ss = Auth {
        tmdb_key: "t".into(),
        ..ss
    };
    assert!(ss.ready());
}

#[tokio::test]
async fn searches_a_movie_and_keeps_the_languages_asked() {
    setup();
    let dir = tempfile::tempdir().unwrap();
    let video = dir.path().join("Filme.2019.1080p.WEB-DL.mkv");
    std::fs::write(&video, b"not a video").unwrap();
    let item = Item {
        path: video,
        tmdb: 4242,
        season: None,
        episode: None,
    };
    let out = search(&Quiet, auth(), "pt-BR,en", vec![item], || false).await;
    assert_eq!(out.langs, vec!["pt-BR", "en"]);
    assert!(out.errors.is_empty(), "{:?}", out.errors);
    let found = &out.found[0];
    let langs: Vec<&str> = found.candidates.iter().map(|c| c.lang.as_str()).collect();
    assert!(langs.contains(&"pt-BR") && langs.contains(&"en"));
    // Japanese was not asked for, and a path without a slash is no download.
    assert_eq!(found.candidates.len(), 2);
    let pt = found.candidates.iter().find(|c| c.lang == "pt-BR").unwrap();
    assert_eq!(pt.release, "Filme.2019.1080p.WEB-DL");
    assert_eq!(pt.url, "https://subdl.com/s/1");
    assert!(
        found
            .candidates
            .iter()
            .any(|c| c.lang == "en" && c.hearing_impaired)
    );
}

#[tokio::test]
async fn what_is_beside_the_video_is_not_asked_again() {
    setup();
    let dir = tempfile::tempdir().unwrap();
    let video = dir.path().join("Filme.2019.mkv");
    std::fs::write(&video, b"x").unwrap();
    std::fs::write(dir.path().join("Filme.2019.pt-BR.srt"), SRT).unwrap();
    let item = Item {
        path: video,
        tmdb: 4242,
        season: Some(1),
        episode: Some(2),
    };
    let out = search(&Quiet, auth(), "pt-BR,en", vec![item], || false).await;
    assert_eq!(out.found[0].have, vec!["pt-BR"]);
    assert!(out.found[0].candidates.iter().all(|c| c.lang == "en"));
}

#[tokio::test]
async fn stop_ends_the_search_between_videos() {
    setup();
    let item = || Item {
        path: "/nowhere/a.mkv".into(),
        tmdb: 1,
        season: None,
        episode: None,
    };
    let out = search(&Quiet, auth(), "en", vec![item(), item()], || true).await;
    assert!(out.found.is_empty());
}

fn candidate(id: &str, lang: &str) -> Candidate {
    Candidate {
        source: Source::Subdl,
        id: id.into(),
        lang: lang.into(),
        release: String::new(),
        downloads: 0,
        exact: false,
        hearing_impaired: false,
        trusted: false,
        url: String::new(),
    }
}

#[tokio::test]
async fn downloads_the_zip_and_writes_it_beside_the_video() {
    setup();
    let dir = tempfile::tempdir().unwrap();
    let video = dir.path().join("Filme.2019.mkv");
    std::fs::write(&video, b"x").unwrap();
    let item = Write {
        path: video,
        season: None,
        episode: None,
        // The second language fails (busy) and is reported by name.
        langs: vec![
            vec![candidate("/subtitle/1-2.zip", "pt-BR")],
            vec![candidate("/subtitle/3-4.zip", "en")],
        ],
    };
    let out = write(&Quiet, auth(), vec![item], || false).await;
    assert_eq!(out.created.len(), 1, "{out:?}");
    let text = std::fs::read_to_string(&out.created[0]).unwrap();
    assert!(text.contains("Olá, mundo."));
    assert!(
        out.created[0]
            .to_string_lossy()
            .ends_with("Filme.2019.pt-BR.srt")
    );
    assert_eq!(out.errors.len(), 1);
    assert!(out.errors[0].0.contains("(en)"));
    assert_eq!(out.errors[0].1, "subdlBusy");
}

#[tokio::test]
async fn a_service_without_a_key_is_skipped_and_stop_ends_the_work() {
    setup();
    let dir = tempfile::tempdir().unwrap();
    let video = dir.path().join("a.mkv");
    std::fs::write(&video, b"x").unwrap();
    let mk = |stop: bool| {
        (
            Write {
                path: video.clone(),
                season: None,
                episode: None,
                langs: vec![vec![candidate("/subtitle/1-2.zip", "pt-BR")]],
            },
            stop,
        )
    };
    let (w, _) = mk(false);
    let out = write(&Quiet, Auth::default(), vec![w], || false).await;
    assert!(out.created.is_empty());
    assert!(out.errors.is_empty());
    let (w, _) = mk(true);
    let out = write(&Quiet, auth(), vec![w], || true).await;
    assert!(out.created.is_empty());
}

#[tokio::test]
async fn the_key_is_checked_with_a_search() {
    setup();
    assert!(check_subdl("k".into()).await.is_ok());
}
