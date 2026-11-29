#![allow(clippy::unwrap_used)] // a test that cannot set itself up should fail

//! The movie and TV rules run from the command line against a fake
//! TMDB served from this test: automatic choices, doubts, `--pick`,
//! `--missing`, and the exit codes that tell them apart.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

fn answer(path: &str, query: &str) -> Option<Value> {
    Some(match path {
        "/search/movie" if query.contains("Gemeos") => json!({"results": [
            {"id": 1, "title": "Os Gemeos", "original_title": "The Twins",
             "release_date": "2001-01-01", "popularity": 10.0},
            {"id": 2, "title": "Os Gemeos", "original_title": "The Twins",
             "release_date": "2001-06-01", "popularity": 10.0}]}),
        "/configuration" => json!({"images": {}}),
        "/search/movie" if query.contains("Zzyzx") => json!({"results": []}),
        "/search/movie" => json!({"results": [
            {"id": 4242, "title": "A Casa do Farol", "original_title": "The Lighthouse House",
             "release_date": "2019-05-01", "popularity": 30.0}]}),
        "/movie/4242" => json!({"id": 4242, "title": "A Casa do Farol",
            "original_title": "The Lighthouse House", "release_date": "2019-05-01",
            "overview": "Uma casa.", "runtime": 101}),
        "/search/tv" if query.contains("Zzyzx") => json!({"results": []}),
        "/search/tv" => json!({"results": [
            {"id": 777, "name": "Mares Vivas", "original_name": "Live Tides",
             "first_air_date": "2015-03-02", "popularity": 20.0}]}),
        "/tv/777" => json!({"id": 777, "name": "Mares Vivas", "original_name": "Live Tides",
            "original_language": "pt", "first_air_date": "2015-03-02", "overview": "Mar.",
            "seasons": [{"season_number": 1}],
            "season/1": {"episodes": [
                {"season_number": 1, "episode_number": 1, "name": "Maré alta",
                 "air_date": "2015-03-02"},
                {"season_number": 1, "episode_number": 2, "name": "Maré baixa",
                 "air_date": "2015-03-09"},
                {"season_number": 1, "episode_number": 3, "name": "Ressaca",
                 "air_date": "2015-03-16"}]}}),
        _ => return None,
    })
}

fn serve() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for mut s in listener.incoming().flatten() {
            let mut buf = [0u8; 8192];
            let n = s.read(&mut buf).unwrap_or(0);
            let head = String::from_utf8_lossy(&buf[..n]).to_string();
            let target = head.split_whitespace().nth(1).unwrap_or("/");
            let (path, query) = target.split_once('?').unwrap_or((target, ""));
            let query = query.replace("%20", " ");
            // Like the real service: no key, no answer.
            let keyed = query.contains("api_key=")
                && !query.contains("api_key=&")
                && !query.ends_with("api_key=");
            let (code, body) = match answer(path, &query).filter(|_| keyed) {
                None if !keyed => (401, "{}".to_string()),
                Some(v) => (200, v.to_string()),
                None => (404, "{}".to_string()),
            };
            let _ = write!(
                s,
                "HTTP/1.1 {code} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    format!("http://{addr}")
}

struct Place {
    root: PathBuf,
    api: String,
}

impl Place {
    fn new(name: &str) -> Place {
        let root =
            std::env::temp_dir().join(format!("renome-cli-lookup-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("files")).unwrap();
        // The key is in the options file: the store is "missing" here.
        let config = root.join("profile").join("config");
        std::fs::create_dir_all(&config).unwrap();
        std::fs::write(config.join("settings.json"), r#"{"tmdbKey": "abc123"}"#).unwrap();
        Place { root, api: serve() }
    }

    fn files(&self) -> PathBuf {
        self.root.join("files")
    }

    fn touch(&self, name: &str) -> PathBuf {
        let p = self.files().join(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, b"x").unwrap();
        p
    }

    fn names(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut stack = vec![self.files()];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(d).unwrap().flatten() {
                if e.path().is_dir() {
                    stack.push(e.path());
                } else {
                    out.push(
                        e.path()
                            .strip_prefix(self.files())
                            .unwrap()
                            .to_string_lossy()
                            .replace('\\', "/"),
                    );
                }
            }
        }
        out.sort();
        out
    }

    /// Exit code, stdout, stderr.
    fn run(&self, args: &[&str]) -> (i32, String, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_renome-cli"))
            .arg("--lang")
            .arg("en")
            .args(args)
            .env("RENOME_DIR", self.root.join("profile"))
            .env("RENOME_NO_KEYRING", "1")
            .env("RENOME_TMDB_API", &self.api)
            .env("RENOME_TMDB_IMAGES", &self.api)
            .env("NO_COLOR", "1")
            .stdin(Stdio::null())
            .output()
            .unwrap();
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

#[test]
fn a_movie_is_named_by_what_the_catalogue_says() {
    let w = Place::new("movie");
    w.touch("a.casa.do.farol.2019.1080p.mkv");
    let (code, out, err) = w.run(&[
        "--json",
        "preview",
        s(&w.files()),
        "-r",
        "movie:",
        "--choose",
        "auto",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let p: Value = serde_json::from_str(&out).unwrap();
    let new = p["items"][0]["newPath"].as_str().unwrap();
    assert!(new.contains("A Casa do Farol (2019)"), "{new}");
    // Nothing was renamed by a preview.
    assert_eq!(w.names(), ["a.casa.do.farol.2019.1080p.mkv"]);
    let (code, _, err) = w.run(&[
        "apply",
        s(&w.files()),
        "-r",
        "movie:",
        "--choose",
        "auto",
        "--yes",
    ]);
    assert_eq!(code, 0, "{err}");
    assert!(
        w.names()[0].contains("A Casa do Farol (2019)"),
        "{:?}",
        w.names()
    );
}

#[test]
fn a_certain_match_is_renamed_even_when_doubts_are_skipped() {
    let w = Place::new("skip");
    w.touch("a.casa.do.farol.2019.mkv");
    let (code, _, err) = w.run(&[
        "apply",
        s(&w.files()),
        "-r",
        "movie:",
        "--choose",
        "skip",
        "--yes",
    ]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(w.names(), ["A Casa do Farol (2019) [tmdbid-4242].mkv"]);
}

#[test]
fn a_doubtful_match_is_left_alone_and_exits_with_two() {
    let w = Place::new("doubt");
    w.touch("Os.Gemeos.mkv");
    for choose in ["auto", "skip"] {
        let (code, _, err) = w.run(&[
            "apply",
            s(&w.files()),
            "-r",
            "movie:",
            "--choose",
            choose,
            "--yes",
        ]);
        assert_eq!(code, 2, "{choose}: {err}");
        assert_eq!(w.names(), ["Os.Gemeos.mkv"]);
    }
}

#[test]
fn a_match_can_be_forced_by_id() {
    let w = Place::new("pick");
    let file = w.touch("something unrelated.mkv");
    let pick = format!("{}=tmdb:4242", file.display());
    let (code, out, err) = w.run(&[
        "--json",
        "preview",
        s(&w.files()),
        "-r",
        "movie:",
        "--pick",
        &pick,
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let p: Value = serde_json::from_str(&out).unwrap();
    assert!(
        p["items"][0]["newPath"]
            .as_str()
            .unwrap()
            .contains("A Casa do Farol (2019)")
    );
}

#[test]
fn episodes_are_named_and_the_missing_ones_listed() {
    let w = Place::new("tv");
    w.touch("Mares.Vivas.S01E01.mkv");
    w.touch("Mares.Vivas.S01E03.mkv");
    let (code, out, err) = w.run(&[
        "--json",
        "preview",
        s(&w.files()),
        "-r",
        "series:",
        "--choose",
        "auto",
        "--missing",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let p: Value = serde_json::from_str(&out).unwrap();
    let news: Vec<&str> = p["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|i| i["newPath"].as_str())
        .collect();
    assert!(news.iter().any(|n| n.contains("Maré alta")), "{news:?}");
    assert!(news.iter().any(|n| n.contains("Ressaca")), "{news:?}");
    // Episode 2 is not in the folder.
    let missing = p["missing"].to_string();
    assert!(missing.contains("Maré baixa"), "{missing}");

    let csv = w.root.join("missing.csv");
    let (code, _, err) = w.run(&[
        "preview",
        s(&w.files()),
        "-r",
        "series:",
        "--choose",
        "auto",
        "--missing-csv",
        s(&csv),
    ]);
    assert_eq!(code, 0, "{err}");
    assert!(
        std::fs::read_to_string(&csv)
            .unwrap()
            .contains("Maré baixa")
    );
}

#[test]
fn without_a_key_the_lookup_says_so() {
    let w = Place::new("nokey");
    std::fs::write(w.root.join("profile/config/settings.json"), "{}").unwrap();
    w.touch("a.casa.do.farol.2019.mkv");
    let (code, _, err) = w.run(&["preview", s(&w.files()), "-r", "movie:", "--choose", "auto"]);
    assert_ne!(code, 0, "{err}");
}

#[test]
fn a_video_the_catalogue_did_not_identify_is_not_sent_unless_told() {
    let w = Place::new("unidentified");
    w.touch("a.casa.do.farol.2019.mkv");
    w.touch("Zzyzx.Cena.Solta.mp4");
    let library = w.root.join("library");
    let files = w.files();
    let run = |extra: &[&str]| {
        let mut args = vec![
            "apply",
            s(&files),
            "-r",
            "movie:",
            "--choose",
            "auto",
            "--to",
            s(&library),
            "--yes",
        ];
        args.extend_from_slice(extra);
        w.run(&args)
    };
    // The movie goes; the video nothing matched stays where it is, and the
    // output says so.
    let (code, out, err) = run(&[]);
    assert!(code == 0 || code == 2, "{code} {err}\n{out}");
    assert!(
        library
            .join("A Casa do Farol (2019) [tmdbid-4242].mkv")
            .is_file(),
        "{out}\n{err}"
    );
    assert!(
        w.files().join("Zzyzx.Cena.Solta.mp4").is_file(),
        "{:?}",
        w.names()
    );
    assert!(!library.join("Zzyzx.Cena.Solta.mp4").exists());
    assert!(
        format!("{out}{err}").contains("did not identify"),
        "{out}\n{err}"
    );
    // With the flag, it goes too, under its own name.
    let (code, out, err) = run(&["--move-unidentified"]);
    assert!(code == 0 || code == 2, "{code} {err}\n{out}");
    assert!(
        library.join("Zzyzx.Cena.Solta.mp4").is_file(),
        "{out}\n{err}"
    );
}

#[test]
fn an_episode_the_catalogue_did_not_identify_is_not_sent_unless_told() {
    let w = Place::new("unidentified-tv");
    w.touch("Mares.Vivas.S01E01.mkv");
    w.touch("Zzyzx.Cena.Solta.mp4");
    let library = w.root.join("library");
    let files = w.files();
    let run = |extra: &[&str]| {
        let mut args = vec![
            "apply",
            s(&files),
            "-r",
            "series:",
            "--choose",
            "auto",
            "--to",
            s(&library),
            "--yes",
        ];
        args.extend_from_slice(extra);
        w.run(&args)
    };
    // The episode goes; the video nothing matched stays where it is, and
    // the output says so.
    let (code, out, err) = run(&[]);
    assert!(code == 0 || code == 2, "{code} {err}\n{out}");
    assert!(
        std::fs::read_dir(&library).unwrap().any(|e| e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .contains("Mares Vivas")),
        "{out}\n{err}"
    );
    assert!(
        w.files().join("Zzyzx.Cena.Solta.mp4").is_file(),
        "{:?}",
        w.names()
    );
    assert!(!library.join("Zzyzx.Cena.Solta.mp4").exists());
    assert!(
        format!("{out}{err}").contains("did not identify"),
        "{out}\n{err}"
    );
    // The flag sends it too, under its own name.
    let (code, out, err) = run(&["--move-unidentified"]);
    assert!(code == 0 || code == 2, "{code} {err}\n{out}");
    assert!(
        library.join("Zzyzx.Cena.Solta.mp4").is_file(),
        "{out}\n{err}"
    );
}
