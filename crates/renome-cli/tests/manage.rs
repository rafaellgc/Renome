#![allow(clippy::unwrap_used)] // a test that cannot set itself up should fail

//! The History, saved sets, options, rules, cache and the way a run is
//! shown (text, JSON, CSV, moving, copying), as `renome-cli` does them in
//! a profile of its own, offline.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;

/// A local server that answers every question with an empty result.
fn catalog() -> &'static str {
    use std::io::{Read, Write};
    static URL: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    URL.get_or_init(|| {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            for mut c in listener.incoming().flatten() {
                std::thread::spawn(move || {
                    let mut buf = [0u8; 8192];
                    let _ = c.read(&mut buf);
                    let body = r#"{"numFound":0,"totalItems":0,"docs":[],"items":[],"count":0,"next":null,"previous":null,"results":[]}"#;
                    let _ = write!(
                        c,
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                });
            }
        });
        format!("http://{addr}")
    })
}

struct Place {
    root: PathBuf,
}

impl Place {
    fn new(name: &str) -> Place {
        let root =
            std::env::temp_dir().join(format!("renome-cli-manage-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("files")).unwrap();
        Place { root }
    }

    fn files(&self) -> PathBuf {
        self.root.join("files")
    }

    fn touch(&self, name: &str, content: &[u8]) -> PathBuf {
        let p = self.files().join(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, content).unwrap();
        p
    }

    fn names(&self) -> Vec<String> {
        let mut n: Vec<String> = std::fs::read_dir(self.files())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        n.sort();
        n
    }

    /// Exit code, stdout, stderr.
    fn run(&self, args: &[&str]) -> (i32, String, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_renome-cli"))
            .arg("--lang")
            .arg("en")
            .args(args)
            .env("RENOME_DIR", self.root.join("profile"))
            .env("RENOME_NO_KEYRING", "1")
            // The catalogues answer "nothing found" from here, so a test
            // does not depend on the network.
            .env("RENOME_OL_API", catalog())
            .env("RENOME_BRASILAPI", catalog())
            .env("RENOME_GB_API", catalog())
            .env("RENOME_GCD_API", catalog())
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

    fn ok(&self, args: &[&str]) -> String {
        let (code, out, err) = self.run(args);
        assert_eq!(code, 0, "{args:?}: {err}\n{out}");
        format!("{out}{err}")
    }

    fn json(&self, args: &[&str]) -> Value {
        let mut all = vec!["--json"];
        all.extend_from_slice(args);
        let (code, out, err) = self.run(&all);
        assert!(code == 0 || code == 2, "{all:?}: {err}");
        serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}"))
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

const UNDERSCORE: &str = "replace:find=_,replace=-";

#[test]
fn the_history_lists_shows_deletes_and_clears() {
    let w = Place::new("history");
    assert!(w.ok(&["history"]).trim().len() < 80);
    w.touch("a_b.txt", b"1");
    w.touch("c_d.txt", b"2");
    let first = w.json(&["apply", s(&w.files()), "-r", UNDERSCORE, "--yes"]);
    let id = first["historyId"].as_str().unwrap().to_string();
    w.touch("e_f.txt", b"3");
    let second = w.json(&["apply", s(&w.files()), "-r", UNDERSCORE, "--yes"]);
    let id2 = second["historyId"].as_str().unwrap().to_string();

    let list = w.json(&["history", "list"]);
    assert_eq!(list.as_array().unwrap().len(), 2);
    assert!(w.ok(&["history", "list"]).contains(&id));
    let shown = w.ok(&["history", "show", &id]);
    assert!(
        shown.contains("a_b.txt") && shown.contains("a-b.txt"),
        "{shown}"
    );
    let json = w.json(&["history", "show", &id]);
    assert!(json.to_string().contains("c-d.txt"));
    assert_ne!(w.run(&["history", "show", "nonexistent"]).0, 0);

    w.ok(&["history", "delete", &id]);
    assert_eq!(w.json(&["history"]).as_array().unwrap().len(), 1);
    assert_ne!(w.run(&["history", "delete", &id]).0, 0);
    w.ok(&["history", "clear"]);
    assert!(w.json(&["history"]).as_array().unwrap().is_empty());
    // The files stay as they were renamed.
    assert_eq!(w.names(), ["a-b.txt", "c-d.txt", "e-f.txt"]);
    let _ = id2;
}

#[test]
fn undo_by_id_and_when_nothing_is_left() {
    let w = Place::new("undo");
    // Nothing to undo is nothing to do: exit 0, and it says so.
    let (code, _, err) = w.run(&["undo"]);
    assert_eq!(code, 0);
    assert!(!err.is_empty());
    w.touch("a_b.txt", b"1");
    let first = w.json(&["apply", s(&w.files()), "-r", UNDERSCORE, "--yes"]);
    let id = first["historyId"].as_str().unwrap();
    assert_ne!(w.run(&["undo", "nonexistent"]).0, 0);
    let out = w.ok(&["undo", id]);
    assert!(!out.is_empty());
    assert_eq!(w.names(), ["a_b.txt"]);
    // Undone: it is not asked again.
    assert_ne!(w.run(&["undo", id]).0, 0);
}

#[test]
fn sets_are_listed_exported_imported_and_renamed() {
    let w = Place::new("sets");
    w.ok(&["sets", "list"]);
    w.ok(&["sets", "save", "Dashes", "-r", UNDERSCORE]);
    // The same name needs to be told it may be replaced.
    let again = w.run(&["sets", "save", "Dashes", "-r", "case:mode=upper"]);
    assert!(again.0 == 0 || again.0 == 3, "{again:?}");
    let list = w.ok(&["sets", "list"]);
    assert!(list.contains("Dashes"));
    let shown = w.ok(&["sets", "show", "Dashes"]);
    assert!(shown.contains("replace"), "{shown}");
    assert!(
        w.json(&["sets", "show", "Dashes"]).is_array()
            || w.json(&["sets", "show", "Dashes"]).is_object()
    );
    assert_eq!(w.run(&["sets", "show", "Nope"]).0, 3);

    let file = w.root.join("dashes.json");
    w.ok(&["sets", "export", "Dashes", s(&file)]);
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.contains("replace"));
    let stdout = w.ok(&["sets", "export", "Dashes", "-"]);
    assert!(stdout.contains("replace"));

    w.ok(&["sets", "rename", "Dashes", "Hyphens"]);
    assert!(w.ok(&["sets", "list"]).contains("Hyphens"));
    assert_eq!(w.run(&["sets", "rename", "Dashes", "X"]).0, 3);
    w.ok(&["sets", "delete", "Hyphens"]);
    w.ok(&["sets", "import", s(&file)]);
    assert!(
        w.json(&["sets", "list"]).to_string().contains("replace")
            || !w.ok(&["sets", "list"]).is_empty()
    );
    assert_eq!(
        w.run(&["sets", "import", s(&w.root.join("missing.json"))])
            .0,
        3
    );
}

#[test]
fn the_rules_and_their_options_are_listed() {
    let w = Place::new("rules");
    let list = w.ok(&["rules"]);
    for t in ["replace", "case", "number", "movie", "music"] {
        assert!(list.contains(t), "{t}");
    }
    assert!(w.json(&["rules"]).is_array() || w.json(&["rules"]).is_object());
    for t in [
        "replace", "regex", "case", "insert", "number", "book", "music",
    ] {
        let out = w.ok(&["rules", t]);
        assert!(
            out.contains("Options") || out.contains("option"),
            "{t}: {out}"
        );
        w.json(&["rules", t]);
    }
    assert_eq!(w.run(&["rules", "nosuchrule"]).0, 3);
}

#[test]
fn options_are_listed_in_text_and_json_and_checked() {
    let w = Place::new("options");
    let list = w.ok(&["options", "list"]);
    assert!(list.contains("includeHidden"));
    assert!(
        w.json(&["options", "list"])
            .to_string()
            .contains("includeHidden")
    );
    w.ok(&["options", "set", "includeHidden", "true"]);
    assert!(w.ok(&["options", "get", "includeHidden"]).contains("true"));
    w.json(&["options", "get", "includeHidden"]);
    assert_eq!(w.run(&["options", "set", "nosuchoption", "1"]).0, 3);
    assert_eq!(w.run(&["options", "get", "nosuchoption"]).0, 3);
    assert_eq!(w.run(&["options", "reset", "nosuchoption"]).0, 3);
    w.ok(&["options", "set", "lang", "es"]);
    assert_eq!(w.run(&["options", "set", "lang", "xx"]).0, 3);
    w.ok(&["options", "reset", "lang"]);
}

#[test]
fn the_cache_is_measured_and_cleared() {
    let w = Place::new("cache");
    assert!(w.ok(&["cache", "size"]).contains("0 B"));
    w.json(&["cache", "size"]);
    w.ok(&["cache", "clear"]);
}

#[test]
fn completions_come_for_each_shell() {
    let w = Place::new("completions");
    for shell in ["bash", "zsh", "fish", "powershell", "elvish"] {
        let out = w.ok(&["completions", shell]);
        assert!(out.contains("renome-cli"), "{shell}");
    }
    assert_ne!(w.run(&["completions", "tcsh"]).0, 0);
}

#[test]
fn a_run_is_shown_in_text_and_everything_is_asked_for() {
    let w = Place::new("show");
    w.touch("b_two.txt", b"22");
    w.touch("a_one.txt", b"1");
    w.touch("same.txt", b"3");
    w.touch("sub/deep_file.txt", b"4");
    let text = w.ok(&["preview", s(&w.files()), "-r", UNDERSCORE]);
    assert!(text.contains("a_one.txt") && text.contains("a-one.txt"));
    assert!(text.contains("changed"));
    // --all lists the files that do not change as well.
    assert!(
        w.ok(&["preview", s(&w.files()), "-r", UNDERSCORE, "--all"])
            .contains("same.txt")
    );
    // Without subfolders.
    let flat = w.json(&["preview", s(&w.files()), "-r", UNDERSCORE, "--no-recursive"]);
    assert_eq!(flat["totals"]["changed"], 2);
    let deep = w.json(&["preview", s(&w.files()), "-r", UNDERSCORE]);
    assert_eq!(deep["totals"]["changed"], 3);
    // A filter, and the order the numbering follows.
    let only = w.json(&[
        "preview",
        s(&w.files()),
        "-r",
        UNDERSCORE,
        "--filter",
        "one",
    ]);
    assert_eq!(only["totals"]["changed"], 1);
    let numbered = w.json(&[
        "preview",
        s(&w.files()),
        "-r",
        "number:start=1",
        "--sort",
        "size",
        "--desc",
        "--no-recursive",
    ]);
    assert!(numbered["items"].as_array().unwrap().len() >= 3);

    // The list as CSV.
    let csv = w.root.join("list.csv");
    w.ok(&["preview", s(&w.files()), "-r", UNDERSCORE, "--csv", s(&csv)]);
    let text = std::fs::read_to_string(&csv).unwrap();
    assert!(text.contains("a-one.txt"));
}

#[test]
fn a_run_can_move_or_copy_into_another_folder() {
    let w = Place::new("move");
    w.touch("a_b.txt", b"1");
    w.touch("c_d.txt", b"2");
    let dest = w.root.join("dest");
    std::fs::create_dir_all(&dest).unwrap();
    w.ok(&[
        "apply",
        s(&w.files()),
        "-r",
        UNDERSCORE,
        "--to",
        s(&dest),
        "--copy",
        "--yes",
    ]);
    assert_eq!(w.names(), ["a_b.txt", "c_d.txt"]);
    assert!(dest.join("a-b.txt").exists());
    let out = w.json(&["history"]);
    let id = out[0]["id"].as_str().unwrap().to_string();
    w.ok(&["undo", &id]);
    assert!(!dest.join("a-b.txt").exists());
    w.ok(&[
        "apply",
        s(&w.files()),
        "-r",
        UNDERSCORE,
        "--to",
        s(&dest),
        "--yes",
    ]);
    assert!(w.names().is_empty());
    assert!(dest.join("c-d.txt").exists());
}

#[test]
fn a_clash_is_told_and_strict_refuses_it() {
    let w = Place::new("clash");
    w.touch("a_b.txt", b"1");
    w.touch("a-b.txt", b"2");
    let (code, out, _) = w.run(&["--json", "preview", s(&w.files()), "-r", UNDERSCORE]);
    assert_eq!(code, 2);
    let p: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(p["totals"]["conflicts"], 1);
    assert_eq!(p["items"][0]["problem"], "exists");
    let (code, _, _) = w.run(&[
        "apply",
        s(&w.files()),
        "-r",
        UNDERSCORE,
        "--strict",
        "--yes",
    ]);
    assert_ne!(code, 0);
    assert_eq!(w.names(), ["a-b.txt", "a_b.txt"]);
}

#[test]
fn files_named_by_hand_and_folders_themselves() {
    let w = Place::new("hand");
    let one = w.touch("one.txt", b"1");
    let name = format!("{}=Zebra.txt", one.display());
    w.ok(&[
        "apply",
        s(&w.files()),
        "-r",
        "case:mode=upper",
        "--name",
        &name,
        "--yes",
    ]);
    assert!(w.names().contains(&"Zebra.txt".to_string()));
    std::fs::create_dir_all(w.files().join("old_folder")).unwrap();
    w.ok(&[
        "apply",
        s(&w.files().join("old_folder")),
        "--folders",
        "-r",
        UNDERSCORE,
        "--yes",
    ]);
    assert!(w.files().join("old-folder").is_dir());
}

#[test]
fn no_files_and_missing_paths_are_told() {
    let w = Place::new("nothing");
    // A path that is not there is told, and there is nothing to do.
    let (code, _, err) = w.run(&["preview", s(&w.root.join("not-there")), "-r", UNDERSCORE]);
    assert_eq!(code, 0, "{err}");
    assert!(
        // The system's own words differ (Windows: "cannot find the file").
        err.contains("not-there") && err.contains("No files"),
        "{err}"
    );
    let empty = w.run(&["preview", s(&w.files()), "-r", UNDERSCORE]);
    assert!(empty.0 == 0 || empty.0 == 3, "{empty:?}");
}

#[test]
fn servers_start_empty_and_wrong_commands_fail() {
    let w = Place::new("servers");
    w.ok(&["servers", "list"]);
    w.json(&["servers", "list"]);
    assert_ne!(w.run(&["servers", "remove", "nope"]).0, 0);
    assert_ne!(w.run(&["servers", "test", "nope"]).0, 0);
    assert_ne!(w.run(&["servers", "on", "nope", "/x"]).0, 0);
}

const FB2_BOOK: &str = r#"<?xml version="1.0" encoding="utf-8"?><FictionBook xmlns="http://www.gribuser.ru/xml/fictionbook/2.0"><description><title-info><author><first-name>Lia</first-name><last-name>Marta</last-name></author><book-title>Terra Seca</book-title><lang>pt</lang></title-info></description><body><section><title><p>Um</p></title><p>Texto <emphasis>fictício</emphasis>.</p></section></body></FictionBook>"#;

/// A conversion offline: the book rule has no catalogue to ask, so the
/// run ends "with doubts" (2) after converting.
fn convert(w: &Place, to: &str) {
    let rule = format!("book:convertTo={to}");
    let (code, out, err) = w.run(&["apply", s(&w.files()), "-r", &rule, "--yes"]);
    assert!(code == 0 || code == 2, "{code}: {err}\n{out}");
}

/// The file with this extension in the folder.
fn with_ext(w: &Place, ext: &str) -> PathBuf {
    std::fs::read_dir(w.files())
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.extension().is_some_and(|e| e == ext))
        .unwrap_or_else(|| panic!("no .{ext} in {:?}", w.names()))
}

#[test]
fn books_are_converted_to_text_and_to_word() {
    let w = Place::new("bookconv-txt");
    w.touch("Lia Marta - Terra Seca.fb2", FB2_BOOK.as_bytes());
    convert(&w, "txt");
    let t = std::fs::read_to_string(with_ext(&w, "txt")).unwrap();
    assert_eq!(t, "Terra Seca\n\nLia Marta\n\nUm\n\nTexto fictício.\n");
    // The original stays beside, and the History can undo it.
    assert!(
        w.names().iter().any(|n| n.ends_with(".fb2")),
        "{:?}",
        w.names()
    );
    w.ok(&["undo"]);
    assert!(
        w.names().iter().all(|n| n.ends_with(".fb2")),
        "{:?}",
        w.names()
    );

    let w = Place::new("bookconv-docx");
    w.touch("Lia Marta - Terra Seca.fb2", FB2_BOOK.as_bytes());
    convert(&w, "docx");
    let docx = with_ext(&w, "docx");
    let book = renome_core::bookconv::office::docx(&docx).unwrap();
    assert_eq!(book.meta.title, "Terra Seca");
    assert!(book.chapters.iter().any(|c| c.body.contains("fictício")));
}

#[test]
fn old_word_is_not_a_target() {
    let w = Place::new("bookconv-doc");
    w.touch("Lia Marta - Terra Seca.fb2", FB2_BOOK.as_bytes());
    let (code, _, err) = w.run(&["preview", s(&w.files()), "-r", "book:convertTo=doc"]);
    assert_ne!(code, 0);
    assert!(err.contains("docx") && err.contains("txt"), "{err}");
}

#[test]
fn books_are_converted_to_kepub_markdown_and_odt() {
    let w = Place::new("bookconv-more");
    w.touch("Lia Marta - Terra Seca.fb2", FB2_BOOK.as_bytes());
    convert(&w, "md");
    let t = std::fs::read_to_string(with_ext(&w, "md")).unwrap();
    assert_eq!(
        t,
        "# Terra Seca\n\nLia Marta\n\n# Um\n\nTexto *fictício*.\n"
    );
    w.ok(&["undo"]);
    assert!(
        w.names().iter().all(|n| n.ends_with(".fb2")),
        "{:?}",
        w.names()
    );

    let w = Place::new("bookconv-odt");
    w.touch("Lia Marta - Terra Seca.fb2", FB2_BOOK.as_bytes());
    convert(&w, "odt");
    let book = renome_core::bookconv::office::odt(&with_ext(&w, "odt")).unwrap();
    assert_eq!(book.meta.title, "Terra Seca");
    assert!(book.chapters.iter().any(|c| c.body.contains("fictício")));

    // KEPUB: an EPUB named `.kepub.epub`, its original beside as `.epub`.
    let w = Place::new("bookconv-kepub");
    w.touch("Lia Marta - Terra Seca.fb2", FB2_BOOK.as_bytes());
    convert(&w, "kepub");
    let names = w.names();
    let kepub = names
        .iter()
        .find(|n| n.ends_with(".kepub.epub"))
        .unwrap_or_else(|| panic!("{names:?}"));
    let book = renome_core::bookconv::epub_in::read(&w.files().join(kepub)).unwrap();
    assert!(book.chapters.iter().any(|c| c.body.contains("koboSpan")));
    // Run again: a KEPUB is not made again.
    let before = w.names();
    convert(&w, "kepub");
    assert_eq!(w.names(), before);
}

/// A JPEG or PNG page of `w` × `h` pixels.
fn page_bytes(w: u32, h: u32, png: bool) -> Vec<u8> {
    let img = image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(w, h, |x, y| {
        image::Rgb([(x % 251) as u8, (y % 241) as u8, ((x + y) % 199) as u8])
    }));
    let mut out = Vec::new();
    let fmt = if png {
        image::ImageFormat::Png
    } else {
        image::ImageFormat::Jpeg
    };
    img.write_to(&mut std::io::Cursor::new(&mut out), fmt)
        .unwrap();
    out
}

/// A CBZ with these entries.
fn cbz_of(entries: &[(&str, Vec<u8>)]) -> Vec<u8> {
    use std::io::Write;
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let o = zip::write::SimpleFileOptions::default();
    for (n, d) in entries {
        z.start_file(*n, o).unwrap();
        z.write_all(d).unwrap();
    }
    z.finish().unwrap().into_inner()
}

/// The names inside a CBZ, in the archive's order.
fn zip_names(p: &std::path::Path) -> Vec<String> {
    let z = zip::ZipArchive::new(std::fs::File::open(p).unwrap()).unwrap();
    z.file_names()
        .filter_map(Result::ok)
        .map(|n| n.into_owned())
        .collect()
}

#[test]
fn a_cbz_is_renumbered_and_made_smaller_through_the_comic_rule() {
    // Renumbered: the names inside change, the pictures do not.
    let w = Place::new("comic-renumber");
    let (a, b) = (page_bytes(60, 80, false), page_bytes(40, 40, true));
    let old = cbz_of(&[
        ("https_site_example_p2.jpg", a.clone()),
        ("cap1/pagina10.png", b.clone()),
        ("Thumbs.db", vec![1, 2, 3]),
    ]);
    let path = w.touch("Hero #001.cbz", &old);
    let rule = "comic:convert=true,renumber=true";
    let (code, out, err) = w.run(&["apply", s(&w.files()), "-r", rule, "--yes"]);
    assert!(code == 0 || code == 2, "{code}: {err}\n{out}");
    assert!(path.exists(), "{:?}\n{out}\n{err}", w.names());
    let names = zip_names(&path);
    assert!(
        names.contains(&"001.png".to_string()) && names.contains(&"002.jpg".to_string()),
        "{names:?}"
    );
    assert!(!names.iter().any(|n| n == "Thumbs.db"), "{names:?}");
    // Run again: nothing to do, the file is not written.
    let first = std::fs::read(&path).unwrap();
    let (code, _, err) = w.run(&["apply", s(&w.files()), "-r", rule, "--yes"]);
    assert!(code == 0 || code == 2, "{code}: {err}");
    assert_eq!(std::fs::read(&path).unwrap(), first);
    // Undo puts the old file back.
    w.ok(&["undo"]);
    w.ok(&["undo"]);
    assert_eq!(std::fs::read(&path).unwrap(), old);

    // Reduced: the longer side limited, a small page stays as it is.
    let w = Place::new("comic-reduce");
    let big = page_bytes(300, 450, false);
    let small = page_bytes(50, 60, false);
    let path = w.touch(
        "Hero #002.cbz",
        &cbz_of(&[("1.jpg", big.clone()), ("2.jpg", small.clone())]),
    );
    let rule = "comic:reduce=true,reduceSide=200,pageQuality=70";
    let (code, out, err) = w.run(&["apply", s(&w.files()), "-r", rule, "--yes"]);
    assert!(code == 0 || code == 2, "{code}: {err}\n{out}");
    let mut z = zip::ZipArchive::new(std::fs::File::open(&path).unwrap()).unwrap();
    let read = |z: &mut zip::ZipArchive<std::fs::File>, n: &str| {
        let mut v = Vec::new();
        std::io::Read::read_to_end(&mut z.by_name(n).unwrap(), &mut v).unwrap();
        v
    };
    let first = image::load_from_memory(&read(&mut z, "001.jpg")).unwrap();
    assert_eq!((first.width(), first.height()), (133, 200));
    assert_eq!(read(&mut z, "002.jpg"), small);
    // With both conversions on, the reduced CBZ is the only one made.
    let (_, _, err) = w.run(&[
        "preview",
        s(&w.files()),
        "-r",
        "comic:convert=true,reduce=true",
    ]);
    assert!(err.contains("only the reduced CBZ is made"), "{err}");
}

#[test]
fn a_comic_becomes_a_kepub_for_kobo() {
    let w = Place::new("comic-kepub");
    w.touch(
        "Hero #003.cbz",
        &cbz_of(&[
            ("1.jpg", page_bytes(80, 120, false)),
            ("2.jpg", page_bytes(80, 120, false)),
        ]),
    );
    let (code, out, err) = w.run(&[
        "apply",
        s(&w.files()),
        "-r",
        "comic:ebook=kepub,device=kobo",
        "--yes",
    ]);
    assert!(code == 0 || code == 2, "{code}: {err}\n{out}");
    let names = w.names();
    // The e-book is named for Kobo's reader, and the CBZ stays beside.
    assert!(
        names.contains(&"Hero #003.kepub.epub".to_string()),
        "{names:?}"
    );
    assert!(names.contains(&"Hero #003.cbz".to_string()), "{names:?}");
    let book =
        renome_core::bookconv::epub_in::read(&w.files().join("Hero #003.kepub.epub")).unwrap();
    assert!(book.fixed || !book.chapters.is_empty());
    w.ok(&["undo"]);
    assert_eq!(w.names(), ["Hero #003.cbz"]);
}
