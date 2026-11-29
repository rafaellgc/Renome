#![allow(clippy::unwrap_used)] // a test that cannot set itself up should fail

//! The ROM module on whole folders: archives of every kind, a big folder
//! renamed, undone and renamed again, and the same result each time.

use std::path::{Path, PathBuf};

use renome_core::apply::History;
use renome_core::rom::{self, Checks, HashStore, Options, Verdict, dat};

/// The same bytes as the unit tests make (and the fixtures hold).
fn bytes(seed: u8, len: usize) -> Vec<u8> {
    let mut x = (seed as u32).wrapping_mul(2654435761).wrapping_add(12345);
    (0..len)
        .map(|_| {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            (x >> 24) as u8
        })
        .collect()
}

fn run(dat_xml: &str, root: &Path, opts: &Options) -> rom::Report {
    let dats = vec![dat::parse(dat_xml).unwrap()];
    rom::scan(
        &dats,
        &[root.to_path_buf()],
        opts,
        &HashStore::memory(),
        &mut |_, _| {},
        &|| false,
    )
    .unwrap()
    .unwrap()
}

fn beta_dat() -> String {
    let (a, b) = (bytes(2, 500), bytes(3, 40));
    format!(
        r#"<datafile><header><name>Made Up</name></header><game name="Beta Run"><rom name="beta.rom" size="{}" crc="{:08x}"/><rom name="beta.dat" size="{}" crc="{:08x}"/></game></datafile>"#,
        a.len(),
        crc32fast::hash(&a),
        b.len(),
        crc32fast::hash(&b)
    )
}

#[test]
fn zip_7z_and_rar_archives_are_read_and_named_for_the_game() {
    let d = tempfile::tempdir().unwrap();
    for (from, to) in [("rom-beta.7z", "x.7z"), ("rom-beta.rar", "y.rar")] {
        std::fs::copy(Path::new("tests/fixtures").join(from), d.path().join(to)).unwrap();
    }
    let opts = Options {
        checks: Checks::fixing(),
        ..Options::default()
    };
    let r = run(&beta_dat(), d.path(), &opts);
    assert_eq!(r.dats[0].entries[0].verdict, Verdict::Complete);
    let mut to: Vec<String> = r
        .operations
        .iter()
        .map(|o| o.to.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    to.sort();
    // Two copies of the same game: the first is named, the other is left.
    assert_eq!(to.len() + r.left.len(), 2, "{to:?} {:?}", r.left);
    assert!(to[0].starts_with("Beta Run."), "{to:?}");
    assert_eq!(r.totals.unreadable, 0);
}

/// Ten thousand small files: named, undone and named again, the same each
/// time.
#[test]
fn a_big_folder_is_renamed_undone_and_renamed_again() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("roms");
    std::fs::create_dir_all(&root).unwrap();
    let mut games = String::new();
    let n = 10_000usize;
    for i in 0..n {
        // Each file's content is its number, so no two are alike.
        let data = format!("content of file number {i}").into_bytes();
        std::fs::write(root.join(format!("junk-{i:05}.bin")), &data).unwrap();
        games.push_str(&format!(
            r#"<game name="Game {i:05}"><rom name="Game {i:05}.bin" size="{}" crc="{:08x}"/></game>"#,
            data.len(),
            crc32fast::hash(&data)
        ));
    }
    let xml = format!("<datafile><header><name>Big</name></header>{games}</datafile>");
    let opts = Options {
        checks: Checks::fixing(),
        threads: 4,
        ..Options::default()
    };
    let names = |dir: &Path| -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    };
    let before = names(&root);
    let history = History::new(d.path().join("history"));

    let r = run(&xml, &root, &opts);
    assert_eq!((r.totals.complete, r.totals.absent), (n, 0));
    assert_eq!(r.operations.len(), n);
    let first = history.apply(&r.operations);
    assert!(first.errors.is_empty(), "{:?}", first.errors.first());
    let renamed = names(&root);
    assert!(renamed.iter().all(|f| f.starts_with("Game ")));

    // Looking again: nothing left to do.
    let again = run(&xml, &root, &opts);
    assert!(again.operations.is_empty());
    assert_eq!(again.totals.complete, n);

    // Undone: the folder is as it was.
    let id = first.history_id.unwrap();
    let undone = history.undo(&id).unwrap();
    assert!(undone.errors.is_empty());
    assert_eq!(names(&root), before);

    // Again: the same plan and the same names.
    let r2 = run(&xml, &root, &opts);
    type Pairs = Vec<(PathBuf, PathBuf)>;
    let (mut a, mut b): (Pairs, Pairs) = (
        r.operations
            .iter()
            .map(|o| (o.from.clone(), o.to.clone()))
            .collect(),
        r2.operations
            .iter()
            .map(|o| (o.from.clone(), o.to.clone()))
            .collect(),
    );
    a.sort();
    b.sort();
    assert_eq!(a, b);
    assert!(history.apply(&r2.operations).errors.is_empty());
    assert_eq!(names(&root), renamed);
}
