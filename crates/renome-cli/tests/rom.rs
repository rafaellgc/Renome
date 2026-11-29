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
        let out = Command::new(env!("CARGO_BIN_EXE_renome-cli"))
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
    // Only verifying: nothing planned, nothing changed.
    assert_eq!(v["operations"].as_array().unwrap().len(), 0);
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
    assert_eq!(
        p.names(&files),
        vec!["Alpha Tale.bin", "junk.txt", "sub/Beta Run.bin"]
    );
    // Again: nothing to do.
    let (code, out, _) = p.run(&["--json", "rom", "rename", dir, "--dat", &p.dat(), "--yes"]);
    assert_eq!(code, 0);
    assert_eq!(json(&out)["renamed"].as_u64(), Some(0));

    let (code, _, err) = p.run(&["undo", "last"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(p.names(&files), before);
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
