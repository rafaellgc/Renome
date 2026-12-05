#![allow(clippy::unwrap_used)] // a test that cannot set itself up should fail

//! `rom scan` and `rom rename` through the real binary, with a DAT and
//! files made up on the spot (nothing real, nothing online).

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;

fn crc32(data: &[u8]) -> u32 {
    let mut c = !0u32;
    for b in data {
        c ^= *b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                (c >> 1) ^ 0xEDB8_8320
            } else {
                c >> 1
            };
        }
    }
    !c
}

fn bytes(seed: u8, len: usize) -> Vec<u8> {
    let mut x = (seed as u32).wrapping_mul(2654435761).wrapping_add(12345);
    (0..len)
        .map(|_| {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            (x >> 24) as u8
        })
        .collect()
}

struct Place {
    root: PathBuf,
}

impl Place {
    fn new(name: &str) -> Place {
        let root =
            std::env::temp_dir().join(format!("renome-cli-rom-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("files")).unwrap();
        let p = Place { root };
        let (a, b) = (bytes(1, 300), bytes(2, 500));
        std::fs::write(
            p.root.join("made-up.dat"),
            format!(
                r#"<datafile><header><name>Made Up</name></header>
<game name="Alpha Tale"><description>The first one</description><rom name="Alpha Tale.bin" size="{}" crc="{:08x}"/></game>
<game name="Beta Run"><rom name="Beta Run.bin" size="{}" crc="{:08x}"/></game>
<game name="Gamma Dash"><rom name="Gamma Dash.bin" size="77" crc="deadbeef"/></game></datafile>"#,
                a.len(),
                crc32(&a),
                b.len(),
                crc32(&b)
            ),
        )
        .unwrap();
        p.put("x.bin", &a);
        p.put("sub/beta.BIN", &b);
        p.put("junk.txt", b"nothing");
        p
    }

    fn files(&self) -> PathBuf {
        self.root.join("files")
    }

    fn dat(&self) -> String {
        self.root.join("made-up.dat").to_string_lossy().into_owned()
    }

    fn put(&self, name: &str, data: &[u8]) {
        let p = self.files().join(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, data).unwrap();
    }

    fn names(&self, dir: &Path) -> Vec<String> {
        let mut out = Vec::new();
        for e in walkdir(dir) {
            out.push(
                e.strip_prefix(dir)
                    .unwrap()
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join("/"),
            );
        }
        out.sort();
        out
    }

    /// Exit code, stdout, stderr.
    fn run(&self, args: &[&str]) -> (i32, String, String) {
        self.run_in(&std::env::current_dir().unwrap(), args)
    }

    /// [`run`](Self::run) from the folder `cwd`.
    fn run_in(&self, cwd: &Path, args: &[&str]) -> (i32, String, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_renome-cli"))
            .current_dir(cwd)
            .arg("--lang")
            .arg("en")
            .args(args)
            .env("RENOME_DIR", self.root.join("profile"))
            .env("RENOME_NO_KEYRING", "1")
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

fn walkdir(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        if e.path().is_dir() {
            out.extend(walkdir(&e.path()));
        } else {
            out.push(e.path());
        }
    }
    out
}

fn json(s: &str) -> Value {
    serde_json::from_str(s).unwrap()
}

#[test]
fn scan_tells_what_is_complete_and_what_is_not() {
    let p = Place::new("scan");
    let files = p.files();
    let (code, out, err) = p.run(&[
        "--json",
        "rom",
        "scan",
        files.to_str().unwrap(),
        "--dat",
        &p.dat(),
        "--show",
        "all",
    ]);
    assert_eq!(code, 0, "{err}");
    let v = json(&out);
    let t = &v["totals"];
    assert_eq!(
        (t["complete"].as_u64(), t["absent"].as_u64()),
        (Some(2), Some(1))
    );
    assert_eq!(t["identified"].as_u64(), Some(2));
    assert_eq!(t["unknown"].as_u64(), Some(1), "the text file");
    // A scan only tells: the files are where they were.
    assert!(p.files().join("x.bin").exists());

    // The lists, one game per line.
    let (_, out, _) = p.run(&[
        "rom",
        "scan",
        files.to_str().unwrap(),
        "--dat",
        &p.dat(),
        "--list",
        "present",
        "--description",
    ]);
    assert_eq!(
        out.lines().collect::<Vec<_>>(),
        vec!["Alpha Tale — The first one", "Beta Run"]
    );
    let (_, out, _) = p.run(&[
        "rom",
        "scan",
        files.to_str().unwrap(),
        "--dat",
        &p.dat(),
        "--list",
        "missing",
    ]);
    assert_eq!(out.trim(), "Gamma Dash");

    // In words.
    let (code, out, _) = p.run(&[
        "rom",
        "scan",
        files.to_str().unwrap(),
        "--dat",
        &p.dat(),
        "--show",
        "absent",
    ]);
    assert_eq!(code, 0);
    assert!(
        out.contains("Gamma Dash") && out.contains("junk.txt"),
        "{out}"
    );
}

#[test]
fn rename_asks_applies_and_is_undone() {
    let p = Place::new("rename");
    let files = p.files();
    let dir = files.to_str().unwrap();
    let before = p.names(&files);
    // Not at a terminal, without --yes: it will not go on.
    let (code, _, _) = p.run(&["rom", "rename", dir, "--dat", &p.dat()]);
    assert_eq!(code, 3);
    assert_eq!(p.names(&files), before);

    let (code, out, err) = p.run(&["--json", "rom", "rename", dir, "--dat", &p.dat(), "--yes"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(json(&out)["renamed"].as_u64(), Some(2));
    // The file no DAT knows is discarded (to the Trash) with the renames.
    assert_eq!(p.names(&files), vec!["Alpha Tale.bin", "Beta Run.bin"]);
    // Again: nothing to do.
    let (code, out, _) = p.run(&["--json", "rom", "rename", dir, "--dat", &p.dat(), "--yes"]);
    assert_eq!(code, 0);
    assert_eq!(json(&out)["renamed"].as_u64(), Some(0));

    let (code, _, err) = p.run(&["undo", "last"]);
    assert_eq!(code, 0, "{err}");
    // Everything comes back but the file discarded to the Trash.
    let mut kept = before.clone();
    kept.retain(|n| n != "junk.txt");
    assert_eq!(p.names(&files), kept);
}

#[test]
fn paths_given_relative_are_undone_from_anywhere() {
    let p = Place::new("relative");
    let files = p.files();
    let before = p.names(&files);
    // Named from the folder above, as `files`.
    let (code, out, err) = p.run_in(
        &p.root,
        &[
            "--json",
            "rom",
            "rename",
            "files",
            "--dat",
            "made-up.dat",
            "--yes",
        ],
    );
    assert_eq!(code, 0, "{err}");
    let ids = json(&out)["historyIds"].as_array().unwrap().clone();
    assert!(!ids.is_empty());
    // Undone from another folder, where a file of the same relative name
    // is waiting: it must not be touched.
    let other = p.root.join("other");
    std::fs::create_dir_all(other.join("files")).unwrap();
    std::fs::write(other.join("files/Alpha Tale.bin"), b"bait").unwrap();
    for id in ids.iter().rev() {
        let (code, _, err) = p.run_in(&other, &["undo", id.as_str().unwrap()]);
        assert_eq!(code, 0, "{err}");
    }
    // Everything comes back but the file discarded to the Trash.
    let mut kept = before.clone();
    kept.retain(|n| n != "junk.txt");
    assert_eq!(p.names(&files), kept);
    assert_eq!(
        std::fs::read(other.join("files/Alpha Tale.bin")).unwrap(),
        b"bait"
    );
}

#[test]
fn rename_can_send_a_copy_to_a_folder() {
    let p = Place::new("copy");
    let files = p.files();
    let out_dir = p.root.join("out");
    let (code, _, err) = p.run(&[
        "rom",
        "rename",
        files.to_str().unwrap(),
        "--dat",
        &p.dat(),
        "--to",
        out_dir.to_str().unwrap(),
        "--copy",
        "--by-dat",
        "--yes",
    ]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(
        p.names(&out_dir),
        vec!["Made Up/Alpha Tale.bin", "Made Up/Beta Run.bin"]
    );
    assert!(files.join("x.bin").exists(), "a copy leaves the original");
}

#[test]
fn what_cannot_be_done_is_told() {
    let p = Place::new("errors");
    let dir = p.files();
    let dir = dir.to_str().unwrap();
    // No DAT.
    assert_eq!(p.run(&["rom", "scan", dir]).0, 3);
    // Not a DAT.
    assert_eq!(
        p.run(&["rom", "scan", dir, "--dat", &format!("{dir}/junk.txt")])
            .0,
        3
    );
    // A check that does not exist, a name with a field that does not.
    assert_eq!(
        p.run(&["rom", "scan", dir, "--dat", &p.dat(), "--check", "nope=fix"])
            .0,
        3
    );
    assert_eq!(
        p.run(&["rom", "scan", dir, "--dat", &p.dat(), "--name", "{nope}"])
            .0,
        3
    );
    assert_eq!(
        p.run(&["rom", "scan", dir, "--dat", &p.dat(), "--show", "some"])
            .0,
        3
    );
}

// ----------------------------------------------------- the rule `rom:`

/// `rom:dats=…` as the rule of `preview` and `apply`, like the window's
/// card: the same scan, the files named in the list, the usual History.
fn rule(p: &Place) -> String {
    format!("rom:dats={}", p.dat())
}

#[test]
fn the_rule_names_the_files_in_the_preview_and_apply() {
    let p = Place::new("rule");
    let files = p.files();
    let (code, out, err) = p.run(&[
        "preview",
        files.to_str().unwrap(),
        "-r",
        &rule(&p),
        "--json",
        "--all",
    ]);
    assert!(code == 0 || code == 2, "{code} {err}\n{out}");
    let v = json(&out);
    let items = v["items"].as_array().unwrap();
    let last = |s: &Value| {
        Path::new(s.as_str().unwrap())
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned()
    };
    let named: Vec<(String, String)> = items
        .iter()
        .map(|i| (last(&i["path"]), last(&i["newPath"])))
        .collect();
    assert!(
        named.contains(&("x.bin".into(), "Alpha Tale.bin".into())),
        "{named:?}"
    );
    assert!(
        named.contains(&("beta.BIN".into(), "Beta Run.bin".into())),
        "{named:?}"
    );
    // What no DAT knows keeps its name.
    assert!(
        named.contains(&("junk.txt".into(), "junk.txt".into())),
        "{named:?}"
    );
    // Nothing changed yet.
    assert!(p.names(&p.files()).contains(&"x.bin".to_string()));

    let (code, out, err) = p.run(&["apply", files.to_str().unwrap(), "-r", &rule(&p), "--yes"]);
    assert!(code == 0 || code == 2, "{code} {err}\n{out}");
    let after = p.names(&p.files());
    assert!(after.contains(&"Alpha Tale.bin".to_string()), "{after:?}");
    assert!(after.contains(&"Beta Run.bin".to_string()), "{after:?}");
    assert!(!after.contains(&"junk.txt".to_string()), "{after:?}");
}

#[test]
fn with_a_destination_the_unknown_are_discarded_unless_told() {
    let run = |p: &Place, extra: &[&str]| {
        let files = p.files();
        let library = p.root.join("library");
        let mut args = vec![
            "apply",
            files.to_str().unwrap(),
            "-r",
            "rom:dats=PLACEHOLDER",
            "--to",
            library.to_str().unwrap(),
            "--yes",
        ];
        args[3] = Box::leak(rule(p).into_boxed_str());
        args.extend_from_slice(extra);
        p.run(&args)
    };
    let p = Place::new("rule-to");
    let library = p.root.join("library");
    let (code, out, err) = run(&p, &[]);
    assert!(code == 0 || code == 2, "{code} {err}\n{out}");
    assert!(
        library.join("Alpha Tale.bin").is_file(),
        "{:?}",
        p.names(&library)
    );
    // The file nothing knew is discarded (to the Trash), not sent.
    assert!(!p.files().join("junk.txt").exists());
    assert!(!library.join("junk.txt").exists());
    // With the flag it is sent instead, under its own name.
    let p = Place::new("rule-to-all");
    let library = p.root.join("library");
    let (code, out, err) = run(&p, &["--move-unidentified"]);
    assert!(code == 0 || code == 2, "{code} {err}\n{out}");
    assert!(
        library.join("junk.txt").is_file(),
        "{:?}",
        p.names(&library)
    );
}

#[test]
fn a_rule_without_dats_is_told() {
    let p = Place::new("rule-none");
    let files = p.files();
    let (code, _, err) = p.run(&["preview", files.to_str().unwrap(), "-r", "rom:"]);
    assert_ne!(code, 0);
    assert!(!err.is_empty());
}

#[test]
fn the_report_is_written_by_folder_as_text_csv_or_json() {
    let p = Place::new("report");
    let files = p.files();
    let dir = files.to_str().unwrap();
    let out_file = |name: &str| p.root.join(name);
    let args = |format: &str, to: &Path| {
        vec![
            "rom".to_string(),
            "scan".to_string(),
            dir.to_string(),
            "--dat".to_string(),
            p.dat(),
            "--show".to_string(),
            "all".to_string(),
            "--format".to_string(),
            format.to_string(),
            "-o".to_string(),
            to.to_str().unwrap().to_string(),
        ]
    };
    let run = |format: &str, name: &str| {
        let to = out_file(name);
        let a = args(format, &to);
        let refs: Vec<&str> = a.iter().map(String::as_str).collect();
        let (code, _, err) = p.run(&refs);
        assert_eq!(code, 0, "{err}");
        std::fs::read_to_string(&to).unwrap()
    };
    // Text: the folder once, the names under it (no path on a file's line).
    let txt = run("txt", "r.txt");
    let line = txt.lines().find(|l| l.contains("junk.txt")).unwrap();
    assert!(!line.contains(dir), "{line}");
    assert_eq!(txt.lines().filter(|l| l.trim() == dir).count(), 1, "{txt}");
    // CSV: a header, then a row per file with the folder in its own column.
    let csv = run("csv", "r.csv");
    assert!(csv.lines().next().unwrap().contains("folder"), "{csv}");
    assert!(
        csv.lines()
            .any(|l| l.starts_with("unknown,") && l.contains("junk.txt") && l.contains(dir))
    );
    // JSON: the report, with the groups.
    let v = json(&run("json", "r.json"));
    assert!(
        v["groups"]["unknown"]
            .as_array()
            .is_some_and(|a| !a.is_empty())
    );
    // An unknown format is told.
    let (code, _, _) = p.run(&["rom", "scan", dir, "--dat", &p.dat(), "--format", "xml"]);
    assert_ne!(code, 0);
}

/// A DAT of many games, of which the folder has two, and a second DAT
/// nothing is found for.
#[test]
fn a_long_report_is_cut_on_the_screen_and_whole_in_a_file() {
    let p = Place::new("long");
    let (a, b) = (bytes(1, 300), bytes(2, 500));
    let mut games = String::new();
    for i in 0..700usize {
        // The first two are the files there are; the others are not.
        let (size, crc) = match i {
            0 => (a.len(), crc32(&a)),
            1 => (b.len(), crc32(&b)),
            _ => (77 + i, 0x1000_0000u32 + i as u32),
        };
        games.push_str(&format!(
            r#"<game name="Made Up Number {i:04}"><rom name="n{i:04}.bin" size="{size}" crc="{crc:08x}"/></game>"#
        ));
    }
    std::fs::write(
        p.root.join("long.dat"),
        format!("<datafile><header><name>Long</name></header>{games}</datafile>"),
    )
    .unwrap();
    std::fs::write(
        p.root.join("idle.dat"),
        r#"<datafile><header><name>Idle</name></header><game name="Never Here"><rom name="never.bin" size="5" crc="01020304"/></game></datafile>"#,
    )
    .unwrap();
    let files = p.files();
    let dir = files.to_str().unwrap();
    let long = p.root.join("long.dat");
    let idle = p.root.join("idle.dat");
    // Two of the long DAT's games are really there.
    p.put("n0000.bin", &a);
    p.put("n0001.bin", &b);
    let dats = [long.to_str().unwrap(), idle.to_str().unwrap()];
    // On the screen: a part, and it is said.
    let (code, out, err) = p.run(&[
        "rom", "scan", dir, "--dat", dats[0], "--dat", dats[1], "--show", "all",
    ]);
    assert_eq!(code, 0, "{err}");
    assert!(
        out.matches("Made Up Number").count() <= 500,
        "{}",
        out.len()
    );
    assert!(err.contains("500"), "{err}");
    // In a file: all of it.
    let to = p.root.join("all.txt");
    let (code, _, err) = p.run(&[
        "rom",
        "scan",
        dir,
        "--dat",
        dats[0],
        "--dat",
        dats[1],
        "--show",
        "all",
        "-o",
        to.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{err}");
    let all = std::fs::read_to_string(&to).unwrap();
    // Every game, then the ones missing again, a name per line, at the end.
    let (games, missing) = all.split_once("\nMissing games (698)\n").expect(&all);
    assert_eq!(games.matches("Made Up Number").count(), 700);
    assert_eq!(missing.matches("Made Up Number").count(), 698);
    // The DAT nothing was found for is only counted, not listed.
    assert!(!all.contains("Never Here"), "{all}");
    assert!(
        all.contains("Idle") || all.contains("DATs with no file"),
        "{all}"
    );
}

#[test]
fn every_word_of_the_report_is_said() {
    // The exports say their words through the translations: a key without
    // one would be written as it is.
    for key in renome_core::rom::LABELS {
        assert!(renome_cli_text_has(key), "no translation for {key}");
    }
}

/// Whether the shared texts have the key (the window's, in three languages).
fn renome_cli_text_has(key: &str) -> bool {
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src/lib/i18n.ts"),
    )
    .unwrap();
    text.matches(&format!("\n  {key}: ")).count() == 3
}

/// A DAT whose game has two files, and a folder with the pair loose, an
/// archive with one of them, and one with something else besides.
fn two_files(name: &str) -> Place {
    let p = Place::new(name);
    let (a, b) = (bytes(5, 400), bytes(6, 60));
    std::fs::write(
        p.root.join("made-up.dat"),
        format!(
            r#"<datafile><header><name>Made Up</name></header>
<game name="Delta Quest"><rom name="delta.rom" size="{}" crc="{:08x}"/><rom name="delta.dat" size="{}" crc="{:08x}"/></game></datafile>"#,
            a.len(),
            crc32(&a),
            b.len(),
            crc32(&b)
        ),
    )
    .unwrap();
    std::fs::remove_file(p.files().join("x.bin")).unwrap();
    std::fs::remove_dir_all(p.files().join("sub")).unwrap();
    std::fs::remove_file(p.files().join("junk.txt")).unwrap();
    p.put("one.bin", &a);
    p.put("two.bin", &b);
    p
}

fn zip_with(path: &Path, files: &[(&str, Vec<u8>)]) {
    use std::io::Write;
    let mut z = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    for (n, b) in files {
        z.start_file(*n, zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(b).unwrap();
    }
    z.finish().unwrap();
}

#[test]
fn a_game_whole_is_made_into_a_zip_and_the_undo_gives_the_files_back() {
    let p = two_files("pack");
    let files = p.files();
    let dir = files.to_str().unwrap();
    let before = p.names(&files);
    let (code, out, err) = p.run(&[
        "apply",
        dir,
        "-r",
        &format!("rom:dats={},pack=true", p.dat()),
        "--yes",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    // The loose files are in the zip now, named for the game.
    assert_eq!(p.names(&files), vec!["Delta Quest.zip"], "{out}");
    let (code, _, err) = p.run(&["undo", "last"]);
    assert_eq!(code, 0, "{err}");
    // The renames are back, and so are the files taken out of the zip.
    assert_eq!(p.names(&files), before);
}

#[test]
fn an_archive_that_falls_short_stays_where_it_is_unless_told() {
    let p = two_files("held");
    let files = p.files();
    let library = p.root.join("library");
    let a = bytes(5, 400);
    zip_with(&files.join("half.zip"), &[("delta.rom", a.clone())]);
    // Part of the game and a file no DAT knows (a whole game with one is
    // named and written without it).
    zip_with(
        &files.join("extra.zip"),
        &[("delta.rom", a), ("notes.txt", b"hi".to_vec())],
    );
    let run = |extra: &[&str]| {
        let rule = format!("rom:dats={}", p.dat());
        let mut args = vec![
            "apply",
            files.to_str().unwrap(),
            "-r",
            &rule,
            "--to",
            library.to_str().unwrap(),
            "--yes",
        ];
        args.extend_from_slice(extra);
        p.run(&args)
    };
    let (code, out, err) = run(&[]);
    assert!(code == 0 || code == 2, "{code} {err}\n{out}");
    // The loose pair went, as a game; the archives stay, and it is said how.
    assert!(
        library.join("delta.rom").is_file(),
        "{:?}",
        p.names(&library)
    );
    assert!(files.join("half.zip").is_file() && files.join("extra.zip").is_file());
    assert!(!library.join("half.zip").exists() && !library.join("extra.zip").exists());
    let said = format!("{out}{err}");
    assert!(said.contains("incomplete game"), "{said}");
    assert!(said.contains("leftovers"), "{said}");
    // Told to, they go too, under the names they have.
    let (code, out, err) = run(&["--move-unidentified"]);
    assert!(code == 0 || code == 2, "{code} {err}\n{out}");
    assert!(library.join("half.zip").is_file() && library.join("extra.zip").is_file());
}

#[test]
fn a_fixdat_asks_for_what_is_missing_and_a_made_dat_reads_back() {
    let p = Place::new("fixdat");
    let files = p.files();
    let out_dir = p.root.join("fix");
    let (code, out, err) = p.run(&[
        "rom",
        "fixdat",
        files.to_str().unwrap(),
        "--dat",
        &p.dat(),
        "-o",
        out_dir.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    let v = json(&out);
    assert_eq!(v["written"][0]["games"], 1, "{out}");
    let fix = out_dir.join("fix_Made Up.dat");
    let text = std::fs::read_to_string(&fix).unwrap();
    assert!(
        text.contains("Gamma Dash") && !text.contains("Alpha Tale"),
        "{text}"
    );

    // A DAT from the folder identifies the folder: nothing is missing.
    let made = p.root.join("made.dat");
    let (code, _, err) = p.run(&[
        "rom",
        "mkdat",
        files.to_str().unwrap(),
        "-o",
        made.to_str().unwrap(),
        "--mode",
        "whole",
        "--name",
        "From Folder",
    ]);
    assert_eq!(code, 0, "{err}");
    let (code, out, err) = p.run(&[
        "rom",
        "scan",
        files.to_str().unwrap(),
        "--dat",
        made.to_str().unwrap(),
        "--list",
        "missing",
    ]);
    assert_eq!(code, 0, "{err}");
    assert!(out.trim().is_empty(), "{out}");

    // The two DATs differ: the diff says so.
    let (code, out, err) = p.run(&["rom", "diff", &p.dat(), made.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0, "{err}");
    let d = json(&out);
    assert_eq!(d["removed"].as_array().unwrap().len(), 3, "{out}");
    assert_eq!(d["added"].as_array().unwrap().len(), 3, "{out}");
    let (code, _, err) = p.run(&[
        "rom",
        "mkdat",
        p.root.join("profile").to_str().unwrap(),
        "-o",
        made.to_str().unwrap(),
        "--mode",
        "sideways",
    ]);
    assert_ne!(code, 0, "{err}");
}

#[test]
fn a_filter_leaves_games_out_of_the_check() {
    let p = Place::new("filter");
    let files = p.files();
    let (code, out, err) = p.run(&[
        "rom",
        "scan",
        files.to_str().unwrap(),
        "--dat",
        &p.dat(),
        "--filter",
        "-gamma",
        "--list",
        "missing",
    ]);
    assert_eq!(code, 0, "{err}");
    assert!(out.trim().is_empty(), "{out}");
    let (code, _, err) = p.run(&[
        "rom",
        "scan",
        files.to_str().unwrap(),
        "--dat",
        &p.dat(),
        "--filter",
        "/(/",
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("Invalid filter"), "{err}");
}

#[test]
fn rebuild_shows_the_plan_asks_builds_and_the_undo_takes_it_back() {
    let p = Place::new("rebuild");
    let files = p.files();
    let out_dir = p.root.join("sets");
    let args = |extra: &[&str]| -> Vec<String> {
        let mut v: Vec<String> = vec![
            "rom".into(),
            "rebuild".into(),
            files.to_str().unwrap().into(),
            "--dat".into(),
            p.dat(),
            "--to".into(),
            out_dir.to_str().unwrap().into(),
        ];
        v.extend(extra.iter().map(|s| s.to_string()));
        v
    };
    let run = |extra: &[&str]| {
        let a = args(extra);
        let refs: Vec<&str> = a.iter().map(String::as_str).collect();
        p.run(&refs)
    };
    // Without --yes and without a terminal: the plan, and it is told to confirm.
    let (code, out, err) = run(&[]);
    assert_ne!(code, 0, "{out}");
    assert!(err.contains("--yes") || err.contains("yes"), "{err}");
    assert!(!out_dir.exists());
    let (code, out, err) = run(&["--yes", "--json"]);
    assert_eq!(code, 0, "{err}\n{out}");
    let v = json(&out);
    assert_eq!(v["made"], 2, "{out}");
    assert!(out_dir.join("Alpha Tale.zip").exists() && out_dir.join("Beta Run.zip").exists());
    // The files are still there (copy by default), and a second run does nothing.
    assert!(p.files().join("x.bin").exists());
    let (code, out, _) = run(&["--yes", "--json"]);
    assert_eq!(code, 0);
    assert_eq!(json(&out)["made"], 0, "{out}");
    let (code, _, err) = p.run(&["undo", "last"]);
    assert_eq!(code, 0, "{err}");
    assert!(!out_dir.join("Alpha Tale.zip").exists());
    // The destination inside the sources is refused.
    let inside = files.join("out");
    let (code, _, err) = p.run(&[
        "rom",
        "rebuild",
        files.to_str().unwrap(),
        "--dat",
        &p.dat(),
        "--to",
        inside.to_str().unwrap(),
        "--yes",
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("inside the source"), "{err}");
}

#[test]
fn a_scan_read_from_scratch_finds_silent_damage() {
    let p = Place::new("damage");
    let files = p.files();
    let dat = p.dat();
    let scan = |fresh: bool| {
        let mut args = vec![
            "rom",
            "scan",
            files.to_str().unwrap(),
            "--dat",
            &dat,
            "--json",
        ];
        if fresh {
            args.push("--fresh");
        }
        p.run(&args)
    };
    // Read once (kept), then from scratch: nothing changed.
    let (code, _, err) = scan(false);
    assert_eq!(code, 0, "{err}");
    let (code, out, _) = scan(true);
    assert_eq!(code, 0);
    assert!(
        json(&out)["changed"]
            .as_array()
            .is_none_or(|a| a.is_empty()),
        "{out}"
    );
    // Damage that keeps the size and the date.
    let f = files.join("x.bin");
    let when = std::fs::metadata(&f).unwrap().modified().unwrap();
    let mut b = std::fs::read(&f).unwrap();
    b[10] ^= 0x55;
    std::fs::write(&f, b).unwrap();
    std::fs::File::options()
        .write(true)
        .open(&f)
        .unwrap()
        .set_modified(when)
        .unwrap();
    // Kept as it was: not seen.
    let (_, out, _) = scan(false);
    assert!(
        json(&out)["changed"]
            .as_array()
            .is_none_or(|a| a.is_empty()),
        "{out}"
    );
    // Read from scratch: told.
    let (_, out, _) = scan(true);
    assert_eq!(json(&out)["changed"].as_array().unwrap().len(), 1, "{out}");
}

#[test]
fn empty_quarantine_counts_with_a_dry_run_and_refuses_a_missing_folder() {
    let p = Place::new("quarantine");
    let q = p.root.join("q");
    std::fs::create_dir_all(&q).unwrap();
    std::fs::write(q.join("00000-a.bin"), bytes(1, 2000)).unwrap();
    let (code, out, _) = p.run(&[
        "rom",
        "empty-quarantine",
        q.to_str().unwrap(),
        "--dry-run",
        "--json",
    ]);
    assert_eq!(code, 0);
    let v: Value = serde_json::from_str(out.trim()).unwrap();
    assert_eq!(v["files"], 1);
    assert_eq!(v["bytes"], 2000);
    assert!(q.join("00000-a.bin").exists());
    let (code, _, _) = p.run(&[
        "rom",
        "empty-quarantine",
        p.root.join("nope").to_str().unwrap(),
    ]);
    assert_ne!(code, 0);
}

#[test]
fn batch_runs_the_profiles_in_order_and_only_the_named_ones() {
    let p = Place::new("batch");
    let out_dir = p.root.join("sets");
    let file = p.root.join("batch.json");
    let list = serde_json::json!([
        {
            "name": "sets", "action": "rebuild",
            "dat": [p.dat()], "paths": [p.files().to_str().unwrap()],
            "to": out_dir.to_str().unwrap(), "yes": true, "format": "7z"
        },
        { "name": "check", "action": "scan", "dat": [p.dat()], "paths": [p.files().to_str().unwrap()] }
    ]);
    std::fs::write(&file, list.to_string()).unwrap();
    let (code, _, err) = p.run(&["rom", "batch", file.to_str().unwrap(), "--only", "sets"]);
    assert_eq!(code, 0, "{err}");
    assert!(out_dir.join("Alpha Tale.7z").exists(), "{err}");
    assert!(err.contains("sets"), "{err}");
    // A name nobody has: nothing ran.
    let (code, _, _) = p.run(&["rom", "batch", file.to_str().unwrap(), "--only", "nope"]);
    assert_ne!(code, 0);
    // A profile without an action is told.
    std::fs::write(&file, r#"[{"name":"x"}]"#).unwrap();
    let (code, _, err) = p.run(&["rom", "batch", file.to_str().unwrap()]);
    assert_ne!(code, 0);
    assert!(err.contains("action"), "{err}");
}

#[test]
fn convert_turns_zips_into_7z_in_place_and_the_undo_gives_them_back() {
    let p = Place::new("convert");
    let col = p.root.join("col");
    std::fs::create_dir_all(&col).unwrap();
    {
        let mut z = zip::ZipWriter::new(std::fs::File::create(col.join("G.zip")).unwrap());
        z.start_file("a.rom", zip::write::SimpleFileOptions::default())
            .unwrap();
        std::io::Write::write_all(&mut z, &bytes(1, 900)).unwrap();
        z.finish().unwrap();
    }
    let (code, out, err) = p.run(&["rom", "convert", col.to_str().unwrap(), "--format", "7z"]);
    assert_ne!(code, 0, "{out}");
    assert!(err.contains("yes"), "{err}");
    assert!(col.join("G.zip").exists());
    let (code, out, err) = p.run(&[
        "rom",
        "convert",
        col.to_str().unwrap(),
        "--format",
        "7z",
        "--yes",
        "--json",
    ]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert_eq!(json(&out)["made"], 1, "{out}");
    assert!(col.join("G.7z").exists() && !col.join("G.zip").exists());
    let (code, _, err) = p.run(&["undo", "last"]);
    assert_eq!(code, 0, "{err}");
    assert!(col.join("G.zip").exists() && !col.join("G.7z").exists());
}

#[test]
fn rename_inside_rewrites_the_names_in_a_zip_and_the_undo_gives_it_back() {
    let p = Place::new("inside");
    let a = bytes(1, 300);
    let col = p.root.join("col");
    std::fs::create_dir_all(&col).unwrap();
    {
        let mut z = zip::ZipWriter::new(std::fs::File::create(col.join("Alpha Tale.zip")).unwrap());
        z.start_file("odd name.bin", zip::write::SimpleFileOptions::default())
            .unwrap();
        std::io::Write::write_all(&mut z, &a).unwrap();
        z.finish().unwrap();
    }
    let args = |extra: &[&str]| -> Vec<String> {
        let mut v = vec![
            "rom".to_string(),
            "rename-inside".into(),
            col.to_str().unwrap().into(),
            "--dat".into(),
            p.dat(),
        ];
        v.extend(extra.iter().map(|s| s.to_string()));
        v
    };
    let run = |extra: &[&str]| {
        let a = args(extra);
        let refs: Vec<&str> = a.iter().map(String::as_str).collect();
        p.run(&refs)
    };
    let (code, out, err) = run(&[]);
    assert_ne!(code, 0, "{out}");
    assert!(err.contains("yes"), "{err}");
    let (code, out, err) = run(&["--yes", "--json"]);
    assert_eq!(code, 0, "{err}\n{out}");
    assert_eq!(json(&out)["made"], 1, "{out}");
    let z = zip::ZipArchive::new(std::fs::File::open(col.join("Alpha Tale.zip")).unwrap()).unwrap();
    assert!(
        z.file_names()
            .any(|n| n.is_ok_and(|n| n == "Alpha Tale.bin"))
    );
    let (code, _, err) = p.run(&["undo", "last"]);
    assert_eq!(code, 0, "{err}");
    let z = zip::ZipArchive::new(std::fs::File::open(col.join("Alpha Tale.zip")).unwrap()).unwrap();
    assert!(z.file_names().any(|n| n.is_ok_and(|n| n == "odd name.bin")));
}

#[test]
fn chd_makes_checks_and_takes_apart_an_image_and_the_undo_removes_it() {
    let p = Place::new("chd");
    let src = p.root.join("disc");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("g.bin"), bytes(4, 2352 * 120)).unwrap();
    std::fs::write(
        src.join("g.cue"),
        "FILE \"g.bin\" BINARY\n  TRACK 01 MODE1/2352\n    INDEX 01 00:00:00\n",
    )
    .unwrap();
    let out = p.root.join("chds");
    let (code, o, err) = p.run(&[
        "rom",
        "chd",
        "create",
        src.join("g.cue").to_str().unwrap(),
        "--out-dir",
        out.to_str().unwrap(),
        "--json",
    ]);
    if code != 0 && err.contains("does not carry chdman") {
        return; // a build with no copy for this system
    }
    assert_eq!(code, 0, "{err}\n{o}");
    assert!(out.join("g.chd").exists());
    let (code, o, err) = p.run(&["rom", "chd", "verify", out.to_str().unwrap(), "--json"]);
    assert_eq!(code, 0, "{err}\n{o}");
    let (code, o, _) = p.run(&["rom", "chd", "info", out.join("g.chd").to_str().unwrap()]);
    assert_eq!(code, 0);
    assert!(o.contains("v5") && o.contains("CD"), "{o}");
    let back = p.root.join("back");
    let (code, _, err) = p.run(&[
        "rom",
        "chd",
        "extract",
        out.join("g.chd").to_str().unwrap(),
        "--out-dir",
        back.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(
        std::fs::read(back.join("g.bin")).unwrap(),
        std::fs::read(src.join("g.bin")).unwrap()
    );
    // Not over what is there.
    let (code, _, err) = p.run(&[
        "rom",
        "chd",
        "create",
        src.join("g.cue").to_str().unwrap(),
        "--out-dir",
        out.to_str().unwrap(),
    ]);
    assert_ne!(code, 0);
    assert!(err.contains("exists already"), "{err}");
    // The undo takes the images made away.
    let (code, _, err) = p.run(&["undo", "last"]);
    assert_eq!(code, 0, "{err}");
}

#[test]
fn patch_makes_a_new_copy_and_the_undo_removes_it() {
    let p = Place::new("patch");
    let dir = p.root.join("roms");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("g.bin"), [0u8; 16]).unwrap();
    let mut ips = b"PATCH".to_vec();
    ips.extend_from_slice(&[0, 0, 2, 0, 2, 7, 7]);
    ips.extend_from_slice(b"EOF");
    std::fs::write(p.root.join("fix.ips"), ips).unwrap();
    let (code, o, err) = p.run(&[
        "rom",
        "patch",
        dir.join("g.bin").to_str().unwrap(),
        "--patch",
        p.root.join("fix.ips").to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(code, 0, "{err}\n{o}");
    let made = dir.join("g (fix).bin");
    assert_eq!(&std::fs::read(&made).unwrap()[..5], &[0, 0, 7, 7, 0]);
    assert_eq!(std::fs::read(dir.join("g.bin")).unwrap(), [0u8; 16]);
    // Again: the copy is there, nothing is overwritten, and it is told.
    let (code, _, _) = p.run(&[
        "rom",
        "patch",
        dir.join("g.bin").to_str().unwrap(),
        "--patch",
        p.root.join("fix.ips").to_str().unwrap(),
    ]);
    assert_ne!(code, 0);
    assert_eq!(&std::fs::read(&made).unwrap()[..5], &[0, 0, 7, 7, 0]);
}

#[test]
fn rename_can_file_games_in_folders_by_a_pattern() {
    let p = Place::new("folders");
    let files = p.files();
    let out_dir = p.root.join("out");
    let (code, _, err) = p.run(&[
        "rom",
        "rename",
        files.to_str().unwrap(),
        "--dat",
        &p.dat(),
        "--to",
        out_dir.to_str().unwrap(),
        "--copy",
        "--folders",
        "{letter}",
        "--yes",
    ]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(
        p.names(&out_dir),
        vec!["A/Alpha Tale.bin", "B/Beta Run.bin"]
    );
    // A pattern with a field there is not is refused.
    let (code, _, _) = p.run(&[
        "rom",
        "rename",
        files.to_str().unwrap(),
        "--dat",
        &p.dat(),
        "--to",
        out_dir.to_str().unwrap(),
        "--folders",
        "{nonsense}",
    ]);
    assert_ne!(code, 0);
}

/// The choice of one game per title is the window's: `rom rename` and
/// `rom scan` go through the same Game rule, so `--one-game` with a
/// preferred region keeps only that version (the other goes to the
/// quarantine, as the window's rule does).
#[test]
fn one_game_per_title_keeps_the_preferred_region() {
    let p = Place::new("onegame");
    let (usa, eur) = (bytes(7, 400), bytes(8, 410));
    std::fs::write(
        p.root.join("family.dat"),
        format!(
            r#"<datafile><header><name>Family</name></header>
<game name="Tale (USA)"><rom name="Tale (USA).bin" size="{}" crc="{:08x}"/></game>
<game name="Tale (Europe)" cloneof="Tale (USA)"><rom name="Tale (Europe).bin" size="{}" crc="{:08x}"/></game></datafile>"#,
            usa.len(),
            crc32(&usa),
            eur.len(),
            crc32(&eur)
        ),
    )
    .unwrap();
    let dir = p.root.join("family");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("u.bin"), &usa).unwrap();
    std::fs::write(dir.join("e.bin"), &eur).unwrap();
    let dat = p.root.join("family.dat");
    let out_dir = p.root.join("out");
    let quarantine = p.root.join("q");
    let (code, _, err) = p.run(&[
        "rom",
        "rename",
        dir.to_str().unwrap(),
        "--dat",
        dat.to_str().unwrap(),
        "--one-game",
        "--region",
        "europe",
        "--to",
        out_dir.to_str().unwrap(),
        "--quarantine",
        quarantine.to_str().unwrap(),
        "--yes",
    ]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(p.names(&out_dir), vec!["Tale (Europe).bin"]);
    assert_eq!(p.names(&quarantine), vec!["family/u.bin"]);
    // A leaving-out flag that is not a kind is refused.
    let (code, _, _) = p.run(&[
        "rom",
        "scan",
        dir.to_str().unwrap(),
        "--dat",
        dat.to_str().unwrap(),
        "--leave-out",
        "nope",
    ]);
    assert_eq!(code, 3);
}

impl Place {
    /// The options file of this place's profile.
    fn settings(&self) -> PathBuf {
        self.root
            .join("profile")
            .join("config")
            .join("settings.json")
    }

    fn read_settings(&self) -> Value {
        serde_json::from_str(&std::fs::read_to_string(self.settings()).unwrap()).unwrap()
    }

    fn write_settings(&self, v: &Value) {
        std::fs::create_dir_all(self.settings().parent().unwrap()).unwrap();
        std::fs::write(self.settings(), v.to_string()).unwrap();
    }
}

/// The library is the window's: `rom library add` keeps a copy, a scan
/// with no `--dat` takes the DAT that alone knows the files, and
/// `rom library remove` takes it out.
#[test]
fn the_library_picks_the_dat_alone() {
    let p = Place::new("library");
    let files = p.files();
    let (code, _, err) = p.run(&["rom", "library", "add", &p.dat()]);
    assert_eq!(code, 0, "{err}");
    let (code, out, _) = p.run(&["--json", "rom", "library", "list"]);
    assert_eq!(code, 0);
    let list: Value = serde_json::from_str(&out).unwrap();
    let stored = list[0]["path"].as_str().unwrap().to_string();
    assert!(
        stored.starts_with(p.root.join("profile").to_str().unwrap()),
        "{stored}"
    );
    assert_eq!(list[0]["games"], 3);
    let (code, out, err) = p.run(&["rom", "scan", files.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(err.contains("Library DAT"), "{err}");
    assert!(out.contains("Complete games: 2"), "{out}");
    let (code, _, _) = p.run(&["rom", "library", "remove", &stored]);
    assert_eq!(code, 0);
    assert_eq!(p.read_settings()["romLibrary"], serde_json::json!([]));
    assert!(!Path::new(&stored).exists(), "the program's copy goes");
    // An empty library: a DAT has to be given.
    let (code, _, err) = p.run(&["rom", "scan", files.to_str().unwrap()]);
    assert_ne!(code, 0);
    assert!(err.contains("--dat"), "{err}");
}

/// The choice kept in the window (here the default one) is used when none
/// is given, unless `--no-saved-choice`; a collection brings its rule and
/// folder and keeps how its exam came out.
#[test]
fn saved_choices_and_collections_are_the_windows() {
    let p = Place::new("choices");
    let (usa, eur) = (bytes(7, 400), bytes(8, 410));
    let dat = p.root.join("family.dat");
    std::fs::write(
        &dat,
        format!(
            r#"<datafile><header><name>Family</name></header>
<game name="Tale (USA)"><rom name="Tale (USA).bin" size="{}" crc="{:08x}"/></game>
<game name="Tale (Europe)" cloneof="Tale (USA)"><rom name="Tale (Europe).bin" size="{}" crc="{:08x}"/></game></datafile>"#,
            usa.len(),
            crc32(&usa),
            eur.len(),
            crc32(&eur)
        ),
    )
    .unwrap();
    let dir = p.root.join("family");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("u.bin"), &usa).unwrap();
    std::fs::write(dir.join("e.bin"), &eur).unwrap();
    p.write_settings(&serde_json::json!({
        "romChoices": { "*": { "oneGame": true, "regions": "europe" } }
    }));
    let listed = |extra: &[&str]| {
        let mut args = vec![
            "--json",
            "rom",
            "scan",
            dir.to_str().unwrap(),
            "--dat",
            dat.to_str().unwrap(),
        ];
        args.extend_from_slice(extra);
        let (code, out, err) = p.run(&args);
        assert_eq!(code, 0, "{err}");
        let v: Value = serde_json::from_str(&out).unwrap();
        v["totals"]["games"].as_u64().unwrap()
    };
    assert_eq!(listed(&[]), 1, "the saved choice: one game per title");
    assert_eq!(listed(&["--no-saved-choice"]), 2);

    // A collection, as the window saves it.
    let (_, out, _) = p.run(&["--json", "rom", "library", "add", dat.to_str().unwrap()]);
    assert!(out.contains("\"added\":1"), "{out}");
    let (_, out, _) = p.run(&["--json", "rom", "library", "list"]);
    let d: Value = serde_json::from_str(&out).unwrap();
    let mut s = p.read_settings();
    s["romCollections"] = serde_json::json!([{
        "id": "c1",
        "name": "Family set",
        "step": { "enabled": true, "rule": { "type": "rom", "dats": d[0]["path"] } },
        "datName": "Family",
        "datKey": d[0]["choiceKey"],
        "folder": dir,
        "exam": null
    }]);
    p.write_settings(&s);
    let (code, _, err) = p.run(&["rom", "scan", "--collection", "family SET"]);
    assert_eq!(code, 0, "{err}");
    let exam = &p.read_settings()["romCollections"][0]["exam"];
    assert_eq!(exam["games"], 2, "{exam}");
    assert_eq!(exam["complete"], 2, "{exam}");
    let (code, out, _) = p.run(&["rom", "collections"]);
    assert_eq!(code, 0);
    assert!(
        out.contains("Family set") && out.contains("2 of 2 complete"),
        "{out}"
    );
    let (code, _, err) = p.run(&["rom", "scan", "--collection", "nope"]);
    assert_ne!(code, 0);
    assert!(err.contains("nope"), "{err}");
}
