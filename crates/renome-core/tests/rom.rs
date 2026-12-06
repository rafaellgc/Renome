#![allow(clippy::unwrap_used)] // a test that cannot set itself up should fail

//! The ROM module on whole folders: archives of every kind, a big folder
//! renamed, undone and renamed again, and the same result each time.

use std::path::{Path, PathBuf};

use renome_core::apply::History;
use renome_core::rom::{self, HashStore, Options, Verdict, dat};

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

// ----------------------------------------------------- the rule in a list

use std::collections::HashSet;

use renome_core::rom::Fate;
use renome_core::{Rule, ScanOptions, Step, View, plan, preview, scan};

/// A ROM rule that names by the DAT in `dat_path`.
fn rule(dat_path: &Path, by_dat: bool) -> Step {
    let rule: Rule = serde_json::from_value(serde_json::json!({
        "type": "rom",
        "dats": dat_path.to_string_lossy(),
        "byDat": by_dat,
    }))
    .unwrap();
    Step {
        enabled: true,
        rule,
        only: String::new(),
    }
}

/// Three files in a folder: a ROM with a wrong name, a copy of it, and a
/// file no DAT knows. The DAT names the first and only the first.
fn folder_of_three(d: &Path) -> (PathBuf, PathBuf) {
    let root = d.join("roms");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("a-wrong-name.bin"), bytes(2, 500)).unwrap();
    std::fs::write(root.join("b-copy.bin"), bytes(2, 500)).unwrap();
    std::fs::write(root.join("c-unknown.bin"), bytes(9, 77)).unwrap();
    let a = bytes(2, 500);
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header><game name="Beta Run"><rom name="beta.rom" size="{}" crc="{:08x}"/></game></datafile>"#,
        a.len(),
        crc32fast::hash(&a)
    );
    let dat_path = d.join("made-up.dat");
    std::fs::write(&dat_path, xml).unwrap();
    (root, dat_path)
}

/// The preview of the rule over the folder, with what a scan found.
fn rule_preview(root: &Path, step: &Step, send_to: Option<plan::SendTo>) -> renome_core::Preview {
    let found = scan(
        &[root.to_path_buf()],
        &ScanOptions::default(),
        &HashSet::new(),
    );
    let paths: Vec<PathBuf> = found.files.iter().map(|f| f.path.clone()).collect();
    let report = rom::scan_files(
        &step.rule,
        &paths,
        &HashStore::memory(),
        &mut |_, _| {},
        &|| false,
    )
    .unwrap()
    .unwrap();
    let view = View {
        roms: report.files.into_iter().collect(),
        send_to,
        ..View::default()
    };
    preview(
        &found.files,
        std::slice::from_ref(step),
        &Default::default(),
        &view,
    )
}

fn row<'a>(p: &'a renome_core::Preview, name: &str) -> &'a renome_core::PreviewItem {
    p.items.iter().find(|i| i.original == name).unwrap()
}

#[test]
fn the_rule_names_what_the_dat_knows_and_leaves_the_rest() {
    let d = tempfile::tempdir().unwrap();
    let (root, dat_path) = folder_of_three(d.path());
    let p = rule_preview(&root, &rule(&dat_path, false), None);
    let a = row(&p, "a-wrong-name.bin");
    assert_eq!(a.new_name, "beta.rom");
    assert_eq!(a.rom.as_ref().unwrap().fate, Fate::Identified);
    assert_eq!(a.rom.as_ref().unwrap().dat, "Made Up");
    // The copy has the same content: it does not take the name too.
    let b = row(&p, "b-copy.bin");
    assert_eq!(b.rom.as_ref().unwrap().fate, Fate::Repeated);
    assert_eq!(b.new_name, "b-copy.bin");
    // What no DAT knows keeps its name.
    let c = row(&p, "c-unknown.bin");
    assert_eq!(c.rom.as_ref().unwrap().fate, Fate::Unknown);
    assert_eq!(c.new_name, "c-unknown.bin");
    assert!(
        !c.unidentified,
        "nothing is held back without a destination"
    );
}

#[test]
fn files_not_looked_at_are_left_alone_and_told_so() {
    let d = tempfile::tempdir().unwrap();
    let (root, dat_path) = folder_of_three(d.path());
    let step = rule(&dat_path, false);
    let found = scan(&[root], &ScanOptions::default(), &HashSet::new());
    let p = preview(&found.files, &[step], &Default::default(), &View::default());
    assert!(p.items.iter().all(|i| i.new_name == i.original));
    assert!(
        p.items
            .iter()
            .all(|i| i.rom.as_ref().unwrap().fate == Fate::Pending)
    );
}

#[test]
fn with_a_destination_the_unknown_stay_until_the_person_says() {
    let d = tempfile::tempdir().unwrap();
    let (root, dat_path) = folder_of_three(d.path());
    let to = plan::SendTo {
        dir: d.path().join("library"),
        copy: false,
    };
    let step = rule(&dat_path, true);
    let p = rule_preview(&root, &step, Some(to.clone()));
    // Identified: into its DAT's folder, with its name.
    let a = row(&p, "a-wrong-name.bin");
    assert_eq!(a.dest, Some(to.dir.join("Made Up")));
    assert_eq!(a.new_name, "beta.rom");
    // Unknown: stays where it is (told, to be sent on a word).
    let c = row(&p, "c-unknown.bin");
    assert!(c.unidentified);
    assert_eq!(c.dest, None);
    // The copy of a file already sent stays too: the folder holds one.
    let b = row(&p, "b-copy.bin");
    assert!(b.unidentified && b.dest.is_none());
    // Both are discarded once the rest is renamed (counted as such, not as
    // files no lookup identified).
    assert_eq!(p.unidentified, 0);
    let c = p.rom.unwrap();
    assert_eq!((c.lots.kept, c.lots.repeated, c.lots.unknown), (1, 1, 1));
    assert_eq!((c.discarded, c.held), (2, 0));
    // The person says to send it anyway.
    let found = scan(
        std::slice::from_ref(&root),
        &ScanOptions::default(),
        &HashSet::new(),
    );
    let paths: Vec<PathBuf> = found.files.iter().map(|f| f.path.clone()).collect();
    let report = rom::scan_files(
        &step.rule,
        &paths,
        &HashStore::memory(),
        &mut |_, _| {},
        &|| false,
    )
    .unwrap()
    .unwrap();
    let view = View {
        roms: report.files.into_iter().collect(),
        send_to: Some(to.clone()),
        move_unidentified: HashSet::from([root.join("c-unknown.bin")]),
        ..View::default()
    };
    let p = preview(&found.files, &[step], &Default::default(), &view);
    let c = row(&p, "c-unknown.bin");
    assert!(c.unidentified_ok);
    assert_eq!(c.dest, Some(to.dir));
    assert_eq!(p.rom.unwrap().discarded, 1, "the one sent is not discarded");
}

#[test]
fn a_file_already_in_its_dats_folder_stays() {
    let d = tempfile::tempdir().unwrap();
    let (root, dat_path) = folder_of_three(d.path());
    // The root is the DAT's own folder under the folder it was added with.
    let inside = root.join("Made Up");
    std::fs::create_dir_all(&inside).unwrap();
    std::fs::rename(root.join("a-wrong-name.bin"), inside.join("beta.rom")).unwrap();
    let step = rule(&dat_path, true);
    let found = scan(
        std::slice::from_ref(&root),
        &ScanOptions::default(),
        &HashSet::new(),
    );
    let paths: Vec<PathBuf> = found.files.iter().map(|f| f.path.clone()).collect();
    let report = rom::scan_files(
        &step.rule,
        &paths,
        &HashStore::memory(),
        &mut |_, _| {},
        &|| false,
    )
    .unwrap()
    .unwrap();
    let view = View {
        roms: report.files.into_iter().collect(),
        ..View::default()
    };
    let p = preview(&found.files, &[step], &Default::default(), &view);
    let a = row(&p, "beta.rom");
    assert_eq!(
        a.dest, None,
        "already named and in its folder: nothing to do"
    );
    assert_eq!(a.new_name, "beta.rom");
}

#[test]
fn the_rule_reads_its_options_as_the_scan_takes_them() {
    let step = rule(Path::new("/x/one.dat"), false);
    let (dats, opts) = rom::options_of(&step.rule).unwrap();
    assert_eq!(dats, vec![PathBuf::from("/x/one.dat")]);
    assert_eq!(opts.loose_name, "{file}");
    assert!(
        rom::options_of(&serde_json::from_str(r#"{"type":"case","mode":"lower"}"#).unwrap())
            .is_none()
    );
    // A missing DAT is told, not scanned.
    let err = rom::scan_files(
        &step.rule,
        &[],
        &HashStore::memory(),
        &mut |_, _| {},
        &|| false,
    );
    assert!(err.is_err());
}

#[test]
fn a_game_made_into_a_zip_is_found_whole_and_the_undo_gives_the_files_back() {
    let d = tempfile::tempdir().unwrap();
    let games = d.path().join("games");
    std::fs::create_dir_all(&games).unwrap();
    std::fs::write(games.join("beta.rom"), bytes(2, 500)).unwrap();
    std::fs::write(games.join("beta.dat"), bytes(3, 40)).unwrap();
    let before = rom::scan(
        &[dat::parse(&beta_dat()).unwrap()],
        std::slice::from_ref(&games),
        &Options::default(),
        &HashStore::memory(),
        &mut |_, _| {},
        &|| false,
    )
    .unwrap()
    .unwrap();
    let sources: Vec<rom::Source> = before
        .files
        .iter()
        .map(|(p, f)| rom::Source {
            path: p.clone(),
            name: f.item.clone(),
        })
        .collect();
    assert_eq!(sources.len(), 2);
    assert!(
        before
            .files
            .values()
            .all(|f| f.game_files == 2 && f.missing == 0)
    );
    let zip = games.join(format!(
        "{}.zip",
        before.files.values().next().unwrap().pack
    ));
    assert!(zip.ends_with("Beta Run.zip"));

    // Made, recorded, then the files go.
    let history = History::new(d.path().join("history"));
    let packed = rom::pack::pack(&zip, &sources, &|| false).unwrap().unwrap();
    let id = history.record_packs(vec![packed.clone()]).unwrap();
    assert_eq!(rom::pack::finish(&packed), 2);
    assert!(!games.join("beta.rom").exists());

    // The zip is the game whole, under the name of the DAT.
    let after = run(&beta_dat(), &games, &Options::default());
    assert_eq!(after.dats[0].entries[0].verdict, Verdict::Complete);
    assert!(after.operations.is_empty(), "{:?}", after.operations);
    assert_eq!(after.files.len(), 1);

    // Undo: the files are back as they were, the zip is gone.
    let r = history.undo(&id).unwrap();
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    assert_eq!(
        std::fs::read(games.join("beta.rom")).unwrap(),
        bytes(2, 500)
    );
    assert_eq!(std::fs::read(games.join("beta.dat")).unwrap(), bytes(3, 40));
    assert!(!zip.exists());
    let back = run(&beta_dat(), &games, &Options::default());
    assert_eq!(back.dats[0].entries[0].verdict, Verdict::Complete);
}

#[test]
fn an_undo_that_cannot_give_the_files_back_leaves_the_zip_in_the_entry() {
    let d = tempfile::tempdir().unwrap();
    let a = d.path().join("a.rom");
    std::fs::write(&a, b"some bytes of a game").unwrap();
    let zip = d.path().join("g.zip");
    let src = [rom::Source {
        path: a.clone(),
        name: "a.rom".into(),
    }];
    let history = History::new(d.path().join("history"));
    let packed = rom::pack::pack(&zip, &src, &|| false).unwrap().unwrap();
    let id = history.record_packs(vec![packed.clone()]).unwrap();
    rom::pack::finish(&packed);
    // Something else took the file's place.
    std::fs::write(&a, b"other").unwrap();
    let r = history.undo(&id).unwrap();
    assert_eq!(r.errors.len(), 1);
    assert_eq!(r.errors[0].detail, "romPackTaken");
    assert!(zip.exists(), "the zip is not taken away");
    assert_eq!(std::fs::read(&a).unwrap(), b"other");
    // Still there to undo once the place is free.
    std::fs::remove_file(&a).unwrap();
    assert!(history.undo(&id).unwrap().errors.is_empty());
    assert_eq!(std::fs::read(&a).unwrap(), b"some bytes of a game");
    assert!(!zip.exists());
}

#[test]
fn a_dat_made_from_a_folder_identifies_it_and_the_fixdat_asks_only_for_what_is_gone() {
    use std::io::Write;
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("coll");
    std::fs::create_dir_all(root.join("Parent One")).unwrap();
    std::fs::write(root.join("alpha.bin"), bytes(1, 300)).unwrap();
    std::fs::write(root.join("beta.bin"), bytes(2, 200)).unwrap();
    std::fs::write(root.join("Parent One").join("notes.txt"), b"x").unwrap();
    // A zip of two files, and a clone zip in a folder named for it.
    let mk_zip = |path: &Path, files: &[(&str, Vec<u8>)]| {
        let mut z = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        for (n, b) in files {
            z.start_file(*n, zip::write::SimpleFileOptions::default())
                .unwrap();
            z.write_all(b).unwrap();
        }
        z.finish().unwrap();
    };
    mk_zip(
        &root.join("Parent One.zip"),
        &[("p1.rom", bytes(3, 100)), ("p2.rom", bytes(4, 120))],
    );
    mk_zip(
        &root.join("Parent One").join("Clone One.zip"),
        &[("c1.rom", bytes(5, 90))],
    );
    let opts = rom::FolderOptions {
        name: "Made Up Set".into(),
        clones_from_folders: true,
        ..rom::FolderOptions::default()
    };
    let made = rom::from_folder(&root, &opts, &HashStore::memory(), &mut |_, _| {}, &|| {
        false
    })
    .unwrap()
    .unwrap();
    let names: Vec<&str> = made.entries.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["alpha", "beta", "Clone One", "notes", "Parent One"]);
    let clone = made.entries.iter().find(|e| e.name == "Clone One").unwrap();
    assert_eq!(clone.parent.as_deref(), Some("Parent One"));
    let parent = made
        .entries
        .iter()
        .find(|e| e.name == "Parent One")
        .unwrap();
    assert_eq!(parent.items.len(), 2);
    assert!(parent.items[0].sha1.is_some() && parent.items[0].md5.is_some());

    // The file written reads back and identifies the folder it came from.
    let path = d.path().join("made.dat");
    rom::datmake::write(&made, &path).unwrap();
    let back = dat::read(&path).unwrap();
    assert_eq!(back.entries, made.entries);
    let report = |dats: &[rom::Dat]| {
        rom::scan(
            dats,
            std::slice::from_ref(&root),
            &Options::default(),
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap()
    };
    let full = report(std::slice::from_ref(&back));
    assert_eq!(full.totals.complete, 5);
    assert!(rom::fixdats(std::slice::from_ref(&back), &full).is_empty());

    // Lose a loose file and a file of the zip: the fixdat asks for those.
    std::fs::remove_file(root.join("beta.bin")).unwrap();
    mk_zip(&root.join("Parent One.zip"), &[("p1.rom", bytes(3, 100))]);
    let after = report(std::slice::from_ref(&back));
    let fix = rom::fixdats(std::slice::from_ref(&back), &after);
    assert_eq!(fix.len(), 1);
    assert_eq!(fix[0].name, "fix_Made Up Set");
    let asked: Vec<(String, Vec<String>)> = fix[0]
        .entries
        .iter()
        .map(|e| {
            (
                e.name.clone(),
                e.items.iter().map(|i| i.name.clone()).collect(),
            )
        })
        .collect();
    assert_eq!(
        asked,
        vec![
            ("beta".to_string(), vec!["beta.bin".to_string()]),
            ("Parent One".to_string(), vec!["p2.rom".to_string()]),
        ]
    );
}

#[test]
fn sets_are_rebuilt_replaced_quarantined_and_undone() {
    use renome_core::apply::Hooks;
    use renome_core::rom::rebuild::{self, Action, Options as Rb};
    use std::io::Write;
    let d = tempfile::tempdir().unwrap();
    let (a, b, c) = (bytes(1, 300), bytes(2, 200), bytes(3, 100));
    let src = d.path().join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("a.bin"), &a).unwrap();
    let mut z = zip::ZipWriter::new(std::fs::File::create(src.join("pack.zip")).unwrap());
    for (n, bytes) in [("b.bin", &b), ("c.bin", &c)] {
        z.start_file(n, zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(bytes).unwrap();
    }
    z.finish().unwrap();
    // 7z and RAR sources too.
    for (from, to) in [("rom-beta.7z", "x.7z"), ("rom-beta.rar", "y.rar")] {
        std::fs::copy(Path::new("tests/fixtures").join(from), src.join(to)).unwrap();
    }
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header>
<game name="Parent"><rom name="p.rom" size="300" crc="{:08x}"/><rom name="shared.rom" size="200" crc="{:08x}"/></game>
<game name="Clone" cloneof="Parent"><rom name="shared.rom" size="200" crc="{:08x}" merge="shared.rom"/><rom name="c.rom" size="100" crc="{:08x}"/></game>
<game name="Beta Run"><rom name="beta.rom" size="500" crc="{:08x}"/><rom name="beta.dat" size="40" crc="{:08x}"/></game></datafile>"#,
        crc32fast::hash(&a),
        crc32fast::hash(&b),
        crc32fast::hash(&b),
        crc32fast::hash(&c),
        crc32fast::hash(&bytes(2, 500)),
        crc32fast::hash(&bytes(3, 40)),
    );
    let dats = vec![dat::parse(&xml).unwrap()];
    let out = d.path().join("out");
    let history = History::new(d.path().join("hist"));
    let go = |o: &Rb| {
        let p = rebuild::plan(
            &dats,
            std::slice::from_ref(&src),
            o,
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap();
        (
            p.clone(),
            rebuild::run(&p, o, &history, &Hooks::none(), &|| false),
        )
    };
    let o = Rb {
        dest: out.clone(),
        ..Rb::default()
    };
    let (p, r) = go(&o);
    assert_eq!(p.totals.complete, 3, "{:?}", p.totals);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    assert_eq!(r.made, 3);
    let inside = |zip: &Path| -> Vec<String> {
        let mut z = zip::ZipArchive::new(std::fs::File::open(zip).unwrap()).unwrap();
        let mut v: Vec<String> = (0..z.len())
            .map(|i| z.by_index(i).unwrap().name().unwrap().to_string())
            .collect();
        v.sort();
        v
    };
    assert_eq!(inside(&out.join("Parent.zip")), ["p.rom", "shared.rom"]);
    assert_eq!(
        inside(&out.join("Clone.zip")),
        ["c.rom"],
        "split: not the parent's file"
    );
    assert_eq!(inside(&out.join("Beta Run.zip")), ["beta.dat", "beta.rom"]);
    // Copy by default: every source is still there.
    assert!(
        src.join("a.bin").exists() && src.join("pack.zip").exists() && src.join("x.7z").exists()
    );

    // Again: nothing to do.
    let (p, r) = go(&o);
    assert!(p.games.iter().all(|g| g.action == Action::Same), "{p:?}");
    assert_eq!(r.made, 0);

    // Something wrong in the way goes to the replaced folder; the
    // sources used go to the quarantine; everything is undone.
    std::fs::write(out.join("Clone.zip"), b"not a zip").unwrap();
    let quarantine = d.path().join("quarantine");
    let o2 = Rb {
        quarantine: Some(quarantine.clone()),
        ..o.clone()
    };
    let (p, r) = go(&o2);
    assert_eq!(
        p.games
            .iter()
            .filter(|g| g.action == Action::Replace)
            .count(),
        1
    );
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    assert_eq!(inside(&out.join("Clone.zip")), ["c.rom"]);
    assert_eq!(
        std::fs::read(out.join("_replaced/Clone.zip")).unwrap(),
        b"not a zip"
    );
    assert!(!src.join("a.bin").exists() && !src.join("pack.zip").exists());
    assert!(
        quarantine.join("00000-a.bin").exists()
            || std::fs::read_dir(&quarantine).unwrap().count() >= 2
    );
    assert!(r.history_id.is_some());
    history.undo(r.history_id.as_deref().unwrap()).unwrap();
    assert!(src.join("a.bin").exists() && src.join("pack.zip").exists());
    assert_eq!(std::fs::read(out.join("Clone.zip")).unwrap(), b"not a zip");
}

#[test]
fn folders_output_and_merged_mode_and_the_destination_rule() {
    use renome_core::apply::Hooks;
    use renome_core::rom::rebuild::{self, Mode, Options as Rb, Output};
    let d = tempfile::tempdir().unwrap();
    let (a, b) = (bytes(1, 300), bytes(2, 200));
    let src = d.path().join("src");
    std::fs::create_dir_all(src.join("deep")).unwrap();
    std::fs::write(src.join("a.bin"), &a).unwrap();
    std::fs::write(src.join("deep/b.bin"), &b).unwrap();
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header>
<game name="Parent"><rom name="dir/p.rom" size="300" crc="{:08x}"/></game>
<game name="Clone" cloneof="Parent"><rom name="c.rom" size="200" crc="{:08x}"/></game></datafile>"#,
        crc32fast::hash(&a),
        crc32fast::hash(&b)
    );
    let dats = vec![dat::parse(&xml).unwrap()];
    let out = d.path().join("out");
    let history = History::new(d.path().join("hist"));
    let o = Rb {
        dest: out.clone(),
        mode: Mode::Merged,
        output: Output::Folders,
        by_dat: true,
        ..Rb::default()
    };
    let p = rebuild::plan(
        &dats,
        std::slice::from_ref(&src),
        &o,
        &HashStore::memory(),
        &mut |_, _| {},
        &|| false,
    )
    .unwrap()
    .unwrap();
    let r = rebuild::run(&p, &o, &history, &Hooks::none(), &|| false);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let set = out.join("Made Up/Parent");
    assert_eq!(std::fs::read(set.join("dir/p.rom")).unwrap(), a);
    assert_eq!(
        std::fs::read(set.join("c.rom")).unwrap(),
        b,
        "merged: the clone's file is in the parent"
    );
    assert!(!out.join("Made Up/Clone").exists());
    history.undo(r.history_id.as_deref().unwrap()).unwrap();
    assert!(
        !out.join("Made Up/Parent").exists(),
        "the set and its folders go with the undo"
    );

    // The destination may not be in the sources.
    let inside = Rb {
        dest: src.join("out2"),
        ..Rb::default()
    };
    assert_eq!(
        rebuild::plan(
            &dats,
            std::slice::from_ref(&src),
            &inside,
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false
        )
        .unwrap_err(),
        "romRebuildDestInSource"
    );
}

#[test]
fn a_file_with_a_header_the_dat_does_not_count_is_named_for_what_follows() {
    let d = tempfile::tempdir().unwrap();
    let body = bytes(7, 4096);
    let mut headered = b"NES\x1a\x02\x01\0\0\0\0\0\0\0\0\0\0".to_vec();
    headered.extend_from_slice(&body);
    // A copier header: only the leftover size says so.
    let body2 = bytes(8, 8192);
    let mut copier = vec![0u8; 512];
    copier.extend_from_slice(&body2);
    std::fs::write(d.path().join("one.nes"), &headered).unwrap();
    std::fs::write(d.path().join("two.smc"), &copier).unwrap();
    std::fs::write(d.path().join("three.bin"), bytes(9, 100)).unwrap();
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header>
<game name="Header One"><rom name="Header One.nes" size="{}" crc="{:08x}"/></game>
<game name="Header Two"><rom name="Header Two.sfc" size="{}" crc="{:08x}"/></game></datafile>"#,
        body.len(),
        crc32fast::hash(&body),
        body2.len(),
        crc32fast::hash(&body2),
    );
    let store = HashStore::memory();
    let scan = |dats: &str| {
        rom::scan(
            &[dat::parse(dats).unwrap()],
            &[d.path().to_path_buf()],
            &Options::default(),
            &store,
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap()
    };
    let r = scan(&xml);
    assert_eq!(r.totals.identified, 2, "{:?}", r.totals);
    let mut to: Vec<String> = r
        .operations
        .iter()
        .map(|o| o.to.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    to.sort();
    assert_eq!(to, ["Header One.nes", "Header Two.sfc"]);
    // The files themselves are untouched by identifying them.
    assert_eq!(std::fs::read(d.path().join("one.nes")).unwrap(), headered);
}

#[test]
fn a_header_inside_a_zip_is_cut_for_a_headerless_dat() {
    use renome_core::apply::Hooks;
    use renome_core::rom::rebuild::{self, Options as Rb};
    use std::io::Write;
    let d = tempfile::tempdir().unwrap();
    let body = bytes(7, 4096);
    let mut headered = b"NES\x1a\x02\x01\0\0\0\0\0\0\0\0\0\0".to_vec();
    headered.extend_from_slice(&body);
    let src = d.path().join("src");
    std::fs::create_dir_all(&src).unwrap();
    let mut z = zip::ZipWriter::new(std::fs::File::create(src.join("x.zip")).unwrap());
    z.start_file("g.nes", zip::write::SimpleFileOptions::default())
        .unwrap();
    z.write_all(&headered).unwrap();
    z.finish().unwrap();
    let xml = format!(
        r#"<datafile><header><name>Made Up (Headerless)</name></header>
<game name="Game"><rom name="Game.nes" size="4096" crc="{:08x}"/></game></datafile>"#,
        crc32fast::hash(&body)
    );
    let dats = vec![dat::parse(&xml).unwrap()];
    let r = rom::scan(
        &dats,
        std::slice::from_ref(&src),
        &Options::default(),
        &HashStore::memory(),
        &mut |_, _| {},
        &|| false,
    )
    .unwrap()
    .unwrap();
    assert_eq!(r.totals.identified, 1, "{:?}", r.totals);
    let out = d.path().join("out");
    let history = History::new(d.path().join("hist"));
    let o = Rb {
        dest: out.clone(),
        ..Rb::default()
    };
    let p = rebuild::plan(
        &dats,
        std::slice::from_ref(&src),
        &o,
        &HashStore::memory(),
        &mut |_, _| {},
        &|| false,
    )
    .unwrap()
    .unwrap();
    let r = rebuild::run(&p, &o, &history, &Hooks::none(), &|| false);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let mut z = zip::ZipArchive::new(std::fs::File::open(out.join("Game.zip")).unwrap()).unwrap();
    let mut got = Vec::new();
    std::io::Read::read_to_end(&mut z.by_name("Game.nes").unwrap(), &mut got).unwrap();
    assert_eq!(got, body);
}

#[test]
fn nintendo_64_images_in_other_orders_of_bytes_are_found_and_set_right() {
    use renome_core::apply::Hooks;
    use renome_core::rom::rebuild::{self, Options as Rb};
    let d = tempfile::tempdir().unwrap();
    let mut z64 = vec![0x80, 0x37, 0x12, 0x40];
    z64.extend_from_slice(&bytes(5, 2 << 20));
    let v64: Vec<u8> = z64
        .chunks(4)
        .flat_map(|w| [w[1], w[0], w[3], w[2]])
        .collect();
    let n64: Vec<u8> = z64
        .chunks(4)
        .flat_map(|w| [w[3], w[2], w[1], w[0]])
        .collect();
    let src = d.path().join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("a.v64"), &v64).unwrap();
    std::fs::write(src.join("b.n64"), &n64).unwrap();
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header>
<game name="Game One"><rom name="Game One.z64" size="{}" crc="{:08x}"/></game></datafile>"#,
        z64.len(),
        crc32fast::hash(&z64)
    );
    let dats = vec![dat::parse(&xml).unwrap()];
    let scan = |dir: &Path| {
        rom::scan(
            &dats,
            &[dir.to_path_buf()],
            &Options::default(),
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap()
    };
    // The same game twice: one is the copy of the other.
    let r = scan(&src);
    assert_eq!(r.totals.identified, 1, "{:?}", r.totals);
    assert_eq!(r.totals.repeated, 1, "{:?}", r.totals);
    assert_eq!(r.totals.lots.files, 2, "{:?}", r.totals);
    // Alone, each keeps its own extension (the DAT's `.z64` would be a lie).
    for (file, want) in [("a.v64", "Game One.v64"), ("b.n64", "Game One.n64")] {
        let one = d.path().join(format!("one-{file}"));
        std::fs::create_dir_all(&one).unwrap();
        std::fs::copy(src.join(file), one.join(file)).unwrap();
        let r = scan(&one);
        assert_eq!(r.operations.len(), 1, "{:?}", r.totals);
        assert_eq!(
            r.operations[0].to.file_name().unwrap().to_string_lossy(),
            want
        );
    }
    // A set has it in the DAT's order.
    let out = d.path().join("out");
    let history = History::new(d.path().join("hist"));
    let o = Rb {
        dest: out.clone(),
        ..Rb::default()
    };
    let p = rebuild::plan(
        &dats,
        std::slice::from_ref(&src),
        &o,
        &HashStore::memory(),
        &mut |_, _| {},
        &|| false,
    )
    .unwrap()
    .unwrap();
    let r = rebuild::run(&p, &o, &history, &Hooks::none(), &|| false);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let mut z =
        zip::ZipArchive::new(std::fs::File::open(out.join("Game One.zip")).unwrap()).unwrap();
    let mut got = Vec::new();
    std::io::Read::read_to_end(&mut z.by_name("Game One.z64").unwrap(), &mut got).unwrap();
    assert_eq!(got, z64);
}

#[test]
fn a_trimmed_rom_is_found_and_the_set_has_it_whole() {
    use renome_core::apply::Hooks;
    use renome_core::rom::rebuild::{self, Options as Rb};
    let d = tempfile::tempdir().unwrap();
    let kept = bytes(3, 70_000);
    let mut whole = kept.clone();
    whole.resize(262_144, 0xFF);
    let src = d.path().join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("t.nds"), &kept).unwrap();
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header>
<game name="Game Two"><rom name="Game Two.nds" size="262144" crc="{:08x}"/></game></datafile>"#,
        crc32fast::hash(&whole)
    );
    let dats = vec![dat::parse(&xml).unwrap()];
    let r = rom::scan(
        &dats,
        std::slice::from_ref(&src),
        &Options::default(),
        &HashStore::memory(),
        &mut |_, _| {},
        &|| false,
    )
    .unwrap()
    .unwrap();
    assert_eq!(r.totals.identified, 1, "{:?}", r.totals);
    assert_eq!(
        r.operations[0].to.file_name().unwrap().to_string_lossy(),
        "Game Two.nds"
    );
    let out = d.path().join("out");
    let history = History::new(d.path().join("hist"));
    let o = Rb {
        dest: out.clone(),
        ..Rb::default()
    };
    let p = rebuild::plan(
        &dats,
        std::slice::from_ref(&src),
        &o,
        &HashStore::memory(),
        &mut |_, _| {},
        &|| false,
    )
    .unwrap()
    .unwrap();
    let r = rebuild::run(&p, &o, &history, &Hooks::none(), &|| false);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let mut z =
        zip::ZipArchive::new(std::fs::File::open(out.join("Game Two.zip")).unwrap()).unwrap();
    let mut got = Vec::new();
    std::io::Read::read_to_end(&mut z.by_name("Game Two.nds").unwrap(), &mut got).unwrap();
    assert_eq!(got, whole);
}

#[test]
fn a_disk_image_is_identified_from_its_header_alone() {
    let d = tempfile::tempdir().unwrap();
    let sha = [0xabu8; 20];
    let mut h = vec![0u8; 124];
    h[..8].copy_from_slice(b"MComprHD");
    h[8..12].copy_from_slice(&124u32.to_be_bytes());
    h[12..16].copy_from_slice(&5u32.to_be_bytes());
    h[84..104].copy_from_slice(&sha);
    // The "gigabytes" behind the header: nothing needs to read them.
    h.extend_from_slice(&[7u8; 5000]);
    std::fs::write(d.path().join("x.chd"), &h).unwrap();
    std::fs::write(
        d.path().join("old.chd"),
        b"MComprHD\0\0\0\x50\0\0\0\x02rest",
    )
    .unwrap();
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header>
<machine name="disk game"><disk name="disk game" sha1="{}"/></machine></datafile>"#,
        dat::hex(&sha)
    );
    let r = rom::scan(
        &[dat::parse(&xml).unwrap()],
        &[d.path().to_path_buf()],
        &Options::default(),
        &HashStore::memory(),
        &mut |_, _| {},
        &|| false,
    )
    .unwrap()
    .unwrap();
    assert_eq!(r.totals.identified, 1, "{:?}", r.totals);
    assert_eq!(
        r.totals.unreadable, 1,
        "the old version is told: {:?}",
        r.totals
    );
    assert_eq!(r.dats[0].entries[0].verdict, Verdict::Complete);
    assert_eq!(
        r.operations[0].to.file_name().unwrap().to_string_lossy(),
        "disk game.chd"
    );
}

#[test]
fn sevenz_output_is_read_back_and_undone() {
    use renome_core::apply::Hooks;
    use renome_core::rom::rebuild::{self, Options as Rb, Output};
    let d = tempfile::tempdir().unwrap();
    let (a, b) = (bytes(1, 5000), bytes(2, 700));
    let src = d.path().join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("a.bin"), &a).unwrap();
    std::fs::write(src.join("b.bin"), &b).unwrap();
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header>
<game name="Game"><rom name="x/one.rom" size="5000" crc="{:08x}"/><rom name="two.rom" size="700" crc="{:08x}"/></game></datafile>"#,
        crc32fast::hash(&a),
        crc32fast::hash(&b)
    );
    let dats = vec![dat::parse(&xml).unwrap()];
    let out = d.path().join("out");
    let history = History::new(d.path().join("hist"));
    let o = Rb {
        dest: out.clone(),
        output: Output::SevenZ,
        ..Rb::default()
    };
    let go = || {
        let p = rebuild::plan(
            &dats,
            std::slice::from_ref(&src),
            &o,
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap();
        (rebuild::run(&p, &o, &history, &Hooks::none(), &|| false), p)
    };
    let (r, _) = go();
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let file = out.join("Game.7z");
    assert!(file.exists());
    let mut rd = sevenz_rust2::ArchiveReader::open(&file, sevenz_rust2::Password::empty()).unwrap();
    let mut got = std::collections::BTreeMap::new();
    rd.for_each_entries(|e, data| {
        let mut v = Vec::new();
        std::io::Read::read_to_end(data, &mut v)?;
        got.insert(e.name().to_string(), v);
        Ok(true)
    })
    .unwrap();
    assert_eq!(got["x/one.rom"], a);
    assert_eq!(got["two.rom"], b);
    // A second run finds it complete.
    let (r2, p2) = go();
    assert_eq!(r2.made, 0, "{:?}", p2.totals);
    history.undo(r.history_id.as_deref().unwrap()).unwrap();
    assert!(!file.exists());
}

#[test]
fn disk_images_are_copied_in_rebuild_beside_the_zip_or_inside_the_folder() {
    use renome_core::apply::Hooks;
    use renome_core::rom::rebuild::{self, Options as Rb, Output};
    let d = tempfile::tempdir().unwrap();
    let sha = [0xcdu8; 20];
    let mut h = vec![0u8; 124];
    h[..8].copy_from_slice(b"MComprHD");
    h[8..12].copy_from_slice(&124u32.to_be_bytes());
    h[12..16].copy_from_slice(&5u32.to_be_bytes());
    h[84..104].copy_from_slice(&sha);
    h.extend_from_slice(&[9u8; 3000]);
    let a = bytes(1, 400);
    let src = d.path().join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("found.chd"), &h).unwrap();
    std::fs::write(src.join("a.bin"), &a).unwrap();
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header>
<machine name="Mixed"><rom name="a.rom" size="400" crc="{:08x}"/><disk name="side" sha1="{}"/></machine>
<machine name="OnlyDisk"><disk name="d" sha1="{}"/></machine>
<machine name="Lost"><disk name="gone" sha1="{}"/></machine></datafile>"#,
        crc32fast::hash(&a),
        dat::hex(&sha),
        dat::hex(&sha),
        dat::hex(&[1u8; 20])
    );
    let dats = vec![dat::parse(&xml).unwrap()];
    for output in [Output::Zip, Output::Folders] {
        let out = d.path().join(format!("out-{output:?}"));
        let history = History::new(d.path().join(format!("hist-{output:?}")));
        let o = Rb {
            dest: out.clone(),
            output,
            ..Rb::default()
        };
        let plan = rebuild::plan(
            &dats,
            std::slice::from_ref(&src),
            &o,
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert_eq!(plan.totals.disks, 1, "the lost one: {:?}", plan.totals);
        let r = rebuild::run(&plan, &o, &history, &Hooks::none(), &|| false);
        assert!(r.errors.is_empty(), "{output:?}: {:?}", r.errors);
        assert_eq!(
            std::fs::read(out.join("OnlyDisk/d.chd")).unwrap(),
            h,
            "{output:?}"
        );
        assert_eq!(std::fs::read(out.join("Mixed/side.chd")).unwrap(), h);
        match output {
            Output::Zip => assert!(out.join("Mixed.zip").exists()),
            _ => assert_eq!(std::fs::read(out.join("Mixed/a.rom")).unwrap(), a),
        }
        // Again: nothing left to do.
        let again = rebuild::plan(
            &dats,
            std::slice::from_ref(&src),
            &o,
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert!(
            again
                .games
                .iter()
                .all(|g| g.action == rebuild::Action::Same),
            "{output:?}"
        );
        history.undo(r.history_id.as_deref().unwrap()).unwrap();
        assert!(!out.join("OnlyDisk").exists(), "{output:?}");
        assert!(!out.join("Mixed").exists(), "{output:?}");
    }
}

#[test]
fn rebuild_writes_a_file_without_the_header_for_a_headerless_dat() {
    use renome_core::apply::Hooks;
    use renome_core::rom::rebuild::{self, Options as Rb, Output};
    let d = tempfile::tempdir().unwrap();
    let body = bytes(5, 2048);
    let mut one = b"NES\x1a".to_vec();
    one.extend_from_slice(&[0u8; 12]);
    one.extend_from_slice(&body);
    // An Atari Lynx image: a 64-byte header.
    let other = bytes(6, 900);
    let mut two = b"LYNX".to_vec();
    two.extend_from_slice(&[0u8; 60]);
    two.extend_from_slice(&other);
    let src = d.path().join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("one.nes"), &one).unwrap();
    std::fs::write(src.join("two.bin"), &two).unwrap();
    let xml = format!(
        r#"<datafile><header><name>Made Up (Headerless)</name></header>
<game name="One"><rom name="one.rom" size="2048" crc="{:08x}"/></game>
<game name="Two"><rom name="two.rom" size="900" crc="{:08x}"/></game></datafile>"#,
        crc32fast::hash(&body),
        crc32fast::hash(&other)
    );
    let dats = vec![dat::parse(&xml).unwrap()];
    for output in [Output::Zip, Output::Folders] {
        let out = d.path().join(format!("out-{output:?}"));
        let history = History::new(d.path().join(format!("hist-{output:?}")));
        let o = Rb {
            dest: out.clone(),
            output,
            fresh: true,
            ..Rb::default()
        };
        let plan = rebuild::plan(
            &dats,
            std::slice::from_ref(&src),
            &o,
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert_eq!(plan.totals.complete, 2, "{:?}", plan.totals);
        let r = rebuild::run(&plan, &o, &history, &Hooks::none(), &|| false);
        assert!(r.errors.is_empty(), "{output:?}: {:?}", r.errors);
        if output == Output::Folders {
            assert_eq!(std::fs::read(out.join("One/one.rom")).unwrap(), body);
            assert_eq!(std::fs::read(out.join("Two/two.rom")).unwrap(), other);
        } else {
            let mut z =
                zip::ZipArchive::new(std::fs::File::open(out.join("One.zip")).unwrap()).unwrap();
            let mut got = Vec::new();
            std::io::Read::read_to_end(&mut z.by_name("one.rom").unwrap(), &mut got).unwrap();
            assert_eq!(got, body);
        }
    }
    // The originals are as they were.
    assert_eq!(std::fs::read(src.join("one.nes")).unwrap(), one);
}

#[test]
fn standalone_sets_take_the_bios_chain_and_the_devices() {
    use renome_core::rom::rebuild::{self, Mode, Options as Rb};
    let d = tempfile::tempdir().unwrap();
    let (m, dv, b1, b0) = (bytes(1, 100), bytes(2, 110), bytes(3, 120), bytes(4, 130));
    let src = d.path().join("src");
    std::fs::create_dir_all(&src).unwrap();
    for (n, b) in [("m", &m), ("dv", &dv), ("b1", &b1), ("b0", &b0)] {
        std::fs::write(src.join(n), b).unwrap();
    }
    let rom = |n: &str, b: &Vec<u8>| {
        format!(
            r#"<rom name="{n}" size="{}" crc="{:08x}"/>"#,
            b.len(),
            crc32fast::hash(b)
        )
    };
    let xml = format!(
        r#"<mame><machine name="m" romof="bios1">{}<device_ref name="dev"/></machine>
<machine name="dev" isdevice="yes">{}</machine>
<machine name="bios1" isbios="yes" romof="bios0">{}</machine>
<machine name="bios0" isbios="yes">{}</machine></mame>"#,
        rom("m.rom", &m),
        rom("dev.rom", &dv),
        rom("b1.rom", &b1),
        rom("b0.rom", &b0)
    );
    let dats = vec![dat::parse(&xml).unwrap()];
    let o = Rb {
        dest: d.path().join("out"),
        mode: Mode::Standalone,
        ..Rb::default()
    };
    let plan = rebuild::plan(
        &dats,
        std::slice::from_ref(&src),
        &o,
        &HashStore::memory(),
        &mut |_, _| {},
        &|| false,
    )
    .unwrap()
    .unwrap();
    let g = plan.games.iter().find(|g| g.name == "m").unwrap();
    let mut names: Vec<&str> = g.items.iter().map(|i| i.name.as_str()).collect();
    names.sort();
    assert_eq!(names, ["b0.rom", "b1.rom", "dev.rom", "m.rom"]);
}

#[test]
fn zstd_zip_output_is_read_back_and_found_again() {
    use renome_core::apply::Hooks;
    use renome_core::rom::rebuild::{self, Options as Rb, Output};
    let d = tempfile::tempdir().unwrap();
    let a = vec![7u8; 20_000];
    let src = d.path().join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("a.bin"), &a).unwrap();
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header>
<game name="Game"><rom name="g.rom" size="20000" crc="{:08x}"/></game></datafile>"#,
        crc32fast::hash(&a)
    );
    let dats = vec![dat::parse(&xml).unwrap()];
    let o = Rb {
        dest: d.path().join("out"),
        output: Output::ZipZstd,
        ..Rb::default()
    };
    let history = History::new(d.path().join("hist"));
    let go = |src: &std::path::Path| {
        let p = rebuild::plan(
            &dats,
            &[src.to_path_buf()],
            &o,
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap();
        (rebuild::run(&p, &o, &history, &Hooks::none(), &|| false), p)
    };
    let (r, _) = go(&src);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let zip_path = o.dest.join("Game.zip");
    let mut z = zip::ZipArchive::new(std::fs::File::open(&zip_path).unwrap()).unwrap();
    let mut e = z.by_name("g.rom").unwrap();
    assert_eq!(e.compression(), zip::CompressionMethod::Zstd);
    assert!(e.compressed_size() < 2000);
    let mut got = Vec::new();
    std::io::Read::read_to_end(&mut e, &mut got).unwrap();
    assert_eq!(got, a);
    // Again: the zip in place is found right.
    let (r2, p2) = go(&src);
    assert_eq!(r2.made, 0, "{:?}", p2.totals);
    assert_eq!(p2.totals.same, 1);
}

#[test]
fn rebuild_makes_the_track_sheet_of_the_dat_from_the_persons_own() {
    use renome_core::apply::Hooks;
    use renome_core::rom::rebuild::{self, Options as Rb, Output};
    let d = tempfile::tempdir().unwrap();
    let (t1, t2) = (bytes(1, 3000), bytes(2, 2000));
    let src = d.path().join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("t1.bin"), &t1).unwrap();
    std::fs::write(src.join("t2.bin"), &t2).unwrap();
    // The person's own sheet, with the names the tracks have here.
    std::fs::write(
        src.join("my.cue"),
        "FILE \"t1.bin\" BINARY\r\n  TRACK 01 MODE1/2352\r\n    INDEX 01 00:00:00\r\nFILE \"t2.bin\" BINARY\r\n  TRACK 02 AUDIO\r\n    INDEX 01 00:00:00\r\n",
    )
    .unwrap();
    // Another sheet that is not this disc's: it must not be used.
    std::fs::write(src.join("other.cue"), "FILE \"zzz.bin\" BINARY\r\n").unwrap();
    // What the DAT lists: the same sheet with its names.
    let wanted = "FILE \"Disc (Track 1).bin\" BINARY\r\n  TRACK 01 MODE1/2352\r\n    INDEX 01 00:00:00\r\nFILE \"Disc (Track 2).bin\" BINARY\r\n  TRACK 02 AUDIO\r\n    INDEX 01 00:00:00\r\n";
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header>
<game name="Disc"><rom name="Disc (Track 1).bin" size="3000" crc="{:08x}"/><rom name="Disc (Track 2).bin" size="2000" crc="{:08x}"/><rom name="Disc.cue" size="{}" crc="{:08x}"/></game></datafile>"#,
        crc32fast::hash(&t1),
        crc32fast::hash(&t2),
        wanted.len(),
        crc32fast::hash(wanted.as_bytes())
    );
    let dats = vec![dat::parse(&xml).unwrap()];
    let out = d.path().join("out");
    let o = Rb {
        dest: out.clone(),
        output: Output::Folders,
        ..Rb::default()
    };
    let history = History::new(d.path().join("hist"));
    let plan = rebuild::plan(
        &dats,
        std::slice::from_ref(&src),
        &o,
        &HashStore::memory(),
        &mut |_, _| {},
        &|| false,
    )
    .unwrap()
    .unwrap();
    assert_eq!(plan.totals.complete, 1, "{:?}", plan.totals);
    let r = rebuild::run(&plan, &o, &history, &Hooks::none(), &|| false);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    assert_eq!(
        std::fs::read_to_string(out.join("Disc/Disc.cue")).unwrap(),
        wanted
    );
    // The person's sheet was not touched.
    assert!(
        std::fs::read_to_string(src.join("my.cue"))
            .unwrap()
            .contains("t1.bin")
    );
}

#[test]
fn convert_changes_the_archives_in_place_and_the_undo_gives_them_back() {
    use renome_core::apply::Hooks;
    use renome_core::rom::convert;
    use renome_core::rom::rebuild::{self, Output};
    let d = tempfile::tempdir().unwrap();
    let col = d.path().join("col");
    std::fs::create_dir_all(col.join("sub")).unwrap();
    let a = vec![3u8; 5000];
    let b = bytes(9, 700);
    let make_zip = |p: &std::path::Path| {
        let mut z = zip::ZipWriter::new(std::fs::File::create(p).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        z.start_file("one.rom", o).unwrap();
        std::io::Write::write_all(&mut z, &a).unwrap();
        z.start_file("dir/two.rom", o).unwrap();
        std::io::Write::write_all(&mut z, &b).unwrap();
        z.finish().unwrap();
    };
    make_zip(&col.join("A.zip"));
    make_zip(&col.join("sub/B.zip"));
    let history = History::new(d.path().join("hist"));
    let read7 = |p: &std::path::Path| {
        let mut r = sevenz_rust2::ArchiveReader::open(p, sevenz_rust2::Password::empty()).unwrap();
        let mut got = std::collections::BTreeMap::new();
        r.for_each_entries(|e, data| {
            let mut v = Vec::new();
            std::io::Read::read_to_end(data, &mut v)?;
            got.insert(e.name().to_string(), v);
            Ok(true)
        })
        .unwrap();
        got
    };
    // To 7z: the extension changes, the zips go to the originals folder.
    let o = convert::options(&col, Output::SevenZ, None);
    let plan = convert::plan(&col, &o, &mut |_, _| {}, &|| false)
        .unwrap()
        .unwrap();
    assert_eq!(plan.games.len(), 2, "{:?}", plan.totals);
    let r = rebuild::run(&plan, &o, &history, &Hooks::none(), &|| false);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let got = read7(&col.join("sub/B.7z"));
    assert_eq!(got["one.rom"], a);
    assert_eq!(got["dir/two.rom"], b);
    assert!(!col.join("A.zip").exists());
    // Again: nothing to do.
    let again = convert::plan(&col, &o, &mut |_, _| {}, &|| false)
        .unwrap()
        .unwrap();
    assert!(again.games.is_empty());
    history.undo(r.history_id.as_deref().unwrap()).unwrap();
    assert!(col.join("A.zip").exists() && col.join("sub/B.zip").exists());
    assert!(!col.join("A.7z").exists());
    // To Zstandard zips, in the same place: the old ones are kept aside.
    let o = convert::options(&col, Output::ZipZstd, None);
    let plan = convert::plan(&col, &o, &mut |_, _| {}, &|| false)
        .unwrap()
        .unwrap();
    assert_eq!(plan.totals.replaced, 2);
    let r = rebuild::run(&plan, &o, &history, &Hooks::none(), &|| false);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let mut z = zip::ZipArchive::new(std::fs::File::open(col.join("A.zip")).unwrap()).unwrap();
    assert_eq!(
        z.by_name("one.rom").unwrap().compression(),
        zip::CompressionMethod::Zstd
    );
    assert!(col.join("_replaced/A.zip").exists());
    let again = convert::plan(&col, &o, &mut |_, _| {}, &|| false)
        .unwrap()
        .unwrap();
    assert!(
        again.games.is_empty() && again.totals.same == 2,
        "{:?}",
        again.totals
    );
    history.undo(r.history_id.as_deref().unwrap()).unwrap();
    let mut z = zip::ZipArchive::new(std::fs::File::open(col.join("A.zip")).unwrap()).unwrap();
    assert_eq!(
        z.by_name("one.rom").unwrap().compression(),
        zip::CompressionMethod::Deflated
    );
}

#[test]
fn names_inside_an_archive_are_found_and_rewritten_to_the_dats() {
    use renome_core::apply::Hooks;
    use renome_core::rom::rebuild::{self, Options as Rb};
    use renome_core::rom::{convert, scan};
    let d = tempfile::tempdir().unwrap();
    let (a, b) = (bytes(1, 800), bytes(2, 900));
    let col = d.path().join("col");
    std::fs::create_dir_all(&col).unwrap();
    {
        let mut z = zip::ZipWriter::new(std::fs::File::create(col.join("Game.zip")).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        z.start_file("wrong one.bin", o).unwrap();
        std::io::Write::write_all(&mut z, &a).unwrap();
        z.start_file("sub/Two.BIN", o).unwrap();
        std::io::Write::write_all(&mut z, &b).unwrap();
        z.finish().unwrap();
    }
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header>
<game name="Game"><rom name="one.rom" size="800" crc="{:08x}"/><rom name="sub/two.rom" size="900" crc="{:08x}"/></game></datafile>"#,
        crc32fast::hash(&a),
        crc32fast::hash(&b)
    );
    let dats = vec![dat::parse(&xml).unwrap()];
    let rep = scan(
        &dats,
        std::slice::from_ref(&col),
        &Options::default(),
        &HashStore::memory(),
        &mut |_, _| {},
        &|| false,
    )
    .unwrap()
    .unwrap();
    let r = &rep.files[&col.join("Game.zip")];
    assert_eq!(
        r.inside,
        [
            ("sub/Two.BIN".to_string(), "sub/two.rom".to_string()),
            ("wrong one.bin".to_string(), "one.rom".to_string())
        ]
    );
    let fixes = vec![(col.join("Game.zip"), r.inside.clone())];
    let o: Rb = convert::inside_options(&fixes, None);
    let plan = convert::plan_inside(&fixes, &mut |_, _| {}, &|| false)
        .unwrap()
        .unwrap();
    let history = History::new(d.path().join("hist"));
    let out = rebuild::run(&plan, &o, &history, &Hooks::none(), &|| false);
    assert!(out.errors.is_empty(), "{:?}", out.errors);
    let mut z = zip::ZipArchive::new(std::fs::File::open(col.join("Game.zip")).unwrap()).unwrap();
    let mut names: Vec<String> = (0..z.len())
        .map(|i| z.by_index(i).unwrap().name().unwrap().to_string())
        .collect();
    names.sort();
    assert_eq!(names, ["one.rom", "sub/two.rom"]);
    assert!(col.join("_replaced/Game.zip").exists());
    // Scanned again: right as it is.
    let rep = scan(
        &dats,
        std::slice::from_ref(&col),
        &Options::default(),
        &HashStore::memory(),
        &mut |_, _| {},
        &|| false,
    )
    .unwrap()
    .unwrap();
    assert!(rep.files[&col.join("Game.zip")].inside.is_empty());
    history.undo(out.history_id.as_deref().unwrap()).unwrap();
    let z = zip::ZipArchive::new(std::fs::File::open(col.join("Game.zip")).unwrap()).unwrap();
    assert!(
        z.file_names()
            .any(|n| n.is_ok_and(|n| n == "wrong one.bin"))
    );
}

#[test]
fn names_inside_a_rar_are_rewritten_with_a_rar_program_and_the_rest_left_out() {
    use renome_core::apply::Hooks;
    use renome_core::rom::rebuild::{self, Options as Rb};
    use renome_core::rom::{convert, scan};
    let Some(exe) = renome_core::rartool::program() else {
        return;
    };
    let d = tempfile::tempdir().unwrap();
    let (a, b) = (bytes(1, 800), bytes(2, 900));
    let col = d.path().join("col");
    std::fs::create_dir_all(&col).unwrap();
    let rar = col.join("Game.rar");
    renome_core::rartool::write(
        &exe,
        &rar,
        &[
            ("wrong one.bin", &a),
            ("sub/Two.BIN", &b),
            ("site.url", b"[InternetShortcut]"),
        ],
    )
    .unwrap();
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header>
<game name="Game"><rom name="one.rom" size="800" crc="{:08x}"/><rom name="sub/two.rom" size="900" crc="{:08x}"/></game></datafile>"#,
        crc32fast::hash(&a),
        crc32fast::hash(&b)
    );
    let dats = vec![dat::parse(&xml).unwrap()];
    let rep = scan(
        &dats,
        std::slice::from_ref(&col),
        &Options::default(),
        &HashStore::memory(),
        &mut |_, _| {},
        &|| false,
    )
    .unwrap()
    .unwrap();
    let r = &rep.files[&rar];
    assert!(!r.inside.is_empty(), "{:?}", r.inside);
    let fixes = vec![(rar.clone(), r.inside.clone())];
    let o: Rb = convert::inside_options(&fixes, None);
    let plan = convert::plan_inside(&fixes, &mut |_, _| {}, &|| false)
        .unwrap()
        .unwrap();
    assert!(plan.conflicts.is_empty(), "{:?}", plan.conflicts);
    let history = History::new(d.path().join("hist"));
    let out = rebuild::run(&plan, &o, &history, &Hooks::none(), &|| false);
    assert!(out.errors.is_empty(), "{:?}", out.errors);
    // Still a RAR, with the DAT's names and only the game's files.
    assert!(renome_core::rartool::is_rar(&rar));
    let mut names: Vec<String> = renome_core::rartool::entries(&rar)
        .unwrap()
        .into_iter()
        .filter(|(_, d)| d.is_some())
        .map(|(n, _)| n)
        .collect();
    names.sort();
    assert_eq!(names, ["one.rom", "sub/two.rom"]);
    assert!(col.join("_replaced/Game.rar").exists());
    let left: Vec<String> = std::fs::read_dir(&col)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.contains("renome"))
        .collect();
    assert!(left.is_empty(), "{left:?}");
    history.undo(out.history_id.as_deref().unwrap()).unwrap();
    assert!(
        renome_core::rartool::entries(&rar)
            .unwrap()
            .iter()
            .any(|(n, _)| n == "wrong one.bin")
    );
}

#[cfg(unix)]
#[test]
fn folders_can_link_to_the_originals_instead_of_copying() {
    use renome_core::apply::Hooks;
    use renome_core::rom::rebuild::{self, Link, Options as Rb, Output};
    use std::os::unix::fs::MetadataExt;
    let a = bytes(1, 300);
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header>
<game name="G"><rom name="g.rom" size="300" crc="{:08x}"/></game></datafile>"#,
        crc32fast::hash(&a)
    );
    let dats = vec![dat::parse(&xml).unwrap()];
    for link in [Link::Hard, Link::Soft] {
        let d = tempfile::tempdir().unwrap();
        let src = d.path().join("src");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("a.bin"), &a).unwrap();
        let out = d.path().join("out");
        let history = History::new(d.path().join("hist"));
        let o = Rb {
            dest: out.clone(),
            output: Output::Folders,
            link,
            ..Rb::default()
        };
        let p = rebuild::plan(
            &dats,
            std::slice::from_ref(&src),
            &o,
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap();
        let r = rebuild::run(&p, &o, &history, &Hooks::none(), &|| false);
        assert!(r.errors.is_empty(), "{:?}", r.errors);
        let made = out.join("G/g.rom");
        assert_eq!(std::fs::read(&made).unwrap(), a);
        let same_inode = std::fs::metadata(&made).unwrap().ino()
            == std::fs::metadata(src.join("a.bin")).unwrap().ino();
        let is_symlink = std::fs::symlink_metadata(&made)
            .unwrap()
            .file_type()
            .is_symlink();
        match link {
            Link::Hard => assert!(same_inode && !is_symlink, "a hard link"),
            _ => assert!(is_symlink && same_inode, "a symbolic link"),
        }
        // The undo takes the link away and leaves the original.
        history.undo(r.history_id.as_deref().unwrap()).unwrap();
        assert!(!made.exists());
        assert_eq!(std::fs::read(src.join("a.bin")).unwrap(), a);
    }
    // A link cannot go with the quarantine, nor with an archive.
    let d = tempfile::tempdir().unwrap();
    let src = d.path().join("src");
    std::fs::create_dir_all(&src).unwrap();
    let plan = |o: Rb| {
        rebuild::plan(
            &dats,
            std::slice::from_ref(&src),
            &o,
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
    };
    let base = Rb {
        dest: d.path().join("out"),
        output: Output::Folders,
        link: Link::Hard,
        ..Rb::default()
    };
    assert_eq!(
        plan(Rb {
            quarantine: Some(d.path().join("q")),
            ..base.clone()
        })
        .err()
        .as_deref(),
        Some("romLinkQuarantine")
    );
    assert_eq!(
        plan(Rb {
            output: Output::Zip,
            ..base
        })
        .err()
        .as_deref(),
        Some("romLinkFolders")
    );
}

#[test]
fn an_archive_is_read_as_what_its_first_bytes_say() {
    let d = tempfile::tempdir().unwrap();
    // A 7z named .zip, a RAR with an extension of no archive, and a plain
    // file that only starts like a zip (it is a file like the others).
    std::fs::copy(
        Path::new("tests/fixtures/rom-beta.7z"),
        d.path().join("x.zip"),
    )
    .unwrap();
    std::fs::copy(
        Path::new("tests/fixtures/rom-beta.rar"),
        d.path().join("y.bin"),
    )
    .unwrap();
    let mut fake = b"PK\x03\x04".to_vec();
    fake.extend_from_slice(&bytes(5, 100));
    std::fs::write(d.path().join("z.bin"), &fake).unwrap();
    let r = run(&beta_dat(), d.path(), &Options::default());
    assert_eq!(r.dats[0].entries[0].verdict, Verdict::Complete);
    assert_eq!(r.totals.unreadable, 0, "nothing is called damaged");
    assert_eq!(r.totals.files, 3);
}

/// A file as the tests' fixtures made it: the same generator in every
/// language that built them.
fn lcg(seed: u32, len: usize) -> Vec<u8> {
    let mut x = seed.wrapping_mul(2654435761).wrapping_add(12345);
    (0..len)
        .map(|_| {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            (x >> 24) as u8
        })
        .collect()
}

/// Patches the real `xdelta3` made (default, with no secondary compression,
/// and in several windows) of a file the generator makes: all give the
/// target, and a wrong source is refused.
#[test]
fn real_xdelta3_patches_give_the_target() {
    use renome_core::rom::patch;
    let src = lcg(9, 2_500_000);
    let mut tgt = src.clone();
    tgt[500_000..500_040].copy_from_slice(&lcg(10, 40));
    tgt.splice(1_200_000..1_200_000, lcg(11, 3000));
    tgt.drain(1_800_000..1_801_500);
    tgt.extend_from_slice(&[0u8; 4096]);
    for name in ["xdelta-lzma", "xdelta-plain", "xdelta-multi"] {
        let p = std::fs::read(Path::new("tests/fixtures").join(format!("{name}.xdelta"))).unwrap();
        assert_eq!(patch::Format::of(&p), Some(patch::Format::Xdelta));
        assert!(patch::apply(&src, &p).unwrap() == tgt, "{name}");
        let mut other = src.clone();
        other[1000] ^= 1;
        assert_eq!(
            patch::apply(&other, &p).unwrap_err(),
            "patchResult",
            "{name}"
        );
    }
}

/// Patches the real `xdelta3` made of many small changes (so they use the
/// ADD+COPY instructions of the default code table), with LZMA and with DJW
/// (`-S djw`) as secondary compression.
#[test]
fn real_xdelta3_patches_of_small_changes_with_lzma_and_djw() {
    use renome_core::rom::patch;
    let src = lcg(9, 300_000);
    let mut tgt = src.clone();
    for i in (0..200_000).step_by(37) {
        tgt[i] ^= 0x5A;
    }
    for (k, i) in (210_000..230_000).step_by(6).enumerate() {
        tgt[i..i + 1 + k % 3].fill(0);
    }
    let run: Vec<u8> = (0..20).flat_map(|_| 0..=255u8).collect();
    tgt.splice(250_000..250_000, run);
    for name in ["xdelta-edits-lzma", "xdelta-edits-djw"] {
        let p = std::fs::read(Path::new("tests/fixtures").join(format!("{name}.xdelta"))).unwrap();
        assert!(patch::apply(&src, &p).unwrap() == tgt, "{name}");
        let mut other = src.clone();
        other[1000] ^= 1;
        assert_eq!(
            patch::apply(&other, &p).unwrap_err(),
            "patchResult",
            "{name}"
        );
    }
}

#[test]
fn an_archive_with_a_whole_game_and_unknown_files_is_named_and_written_without_them() {
    use renome_core::apply::Hooks;
    use renome_core::rom::rebuild::{self, Options as Rb};
    use renome_core::rom::{Fate, convert, scan};
    let d = tempfile::tempdir().unwrap();
    let (a, junk, other) = (bytes(1, 800), bytes(9, 333), bytes(3, 700));
    let col = d.path().join("col");
    std::fs::create_dir_all(&col).unwrap();
    let zip_of = |name: &str, files: &[(&str, &Vec<u8>)]| {
        let mut z = zip::ZipWriter::new(std::fs::File::create(col.join(name)).unwrap());
        for (n, b) in files {
            z.start_file(*n, zip::write::SimpleFileOptions::default())
                .unwrap();
            std::io::Write::write_all(&mut z, b).unwrap();
        }
        z.finish().unwrap();
    };
    zip_of("wrong.zip", &[("notes.pdf", &junk), ("Game.rom", &a)]);
    // Another game's file beside it: left as it is.
    zip_of("mixed.zip", &[("Game.rom", &a), ("Other.rom", &other)]);
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header>
<game name="Game"><rom name="Game.rom" size="800" crc="{:08x}"/></game>
<game name="Other"><rom name="Other.rom" size="700" crc="{:08x}"/></game></datafile>"#,
        crc32fast::hash(&a),
        crc32fast::hash(&other)
    );
    let dats = vec![dat::parse(&xml).unwrap()];
    let run_scan = || {
        scan(
            &dats,
            std::slice::from_ref(&col),
            &Options::default(),
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap()
    };
    let rep = run_scan();
    let r = &rep.files[&col.join("wrong.zip")];
    assert_eq!(r.fate, Fate::Identified);
    assert_eq!(r.name.as_deref(), Some("Game.zip"));
    assert_eq!(r.extra, 1);
    assert_eq!(r.inside, [("notes.pdf".to_string(), String::new())]);
    assert_eq!(rep.files[&col.join("mixed.zip")].fate, Fate::Extras);
    assert_eq!(rep.files[&col.join("mixed.zip")].name, None);

    std::fs::rename(col.join("wrong.zip"), col.join("Game.zip")).unwrap();
    let fixes = vec![(col.join("Game.zip"), r.inside.clone())];
    let o: Rb = convert::inside_options(&fixes, None);
    let plan = convert::plan_inside(&fixes, &mut |_, _| {}, &|| false)
        .unwrap()
        .unwrap();
    let history = History::new(d.path().join("hist"));
    let out = rebuild::run(&plan, &o, &history, &Hooks::none(), &|| false);
    assert!(out.errors.is_empty(), "{:?}", out.errors);
    let z = zip::ZipArchive::new(std::fs::File::open(col.join("Game.zip")).unwrap()).unwrap();
    let names: Vec<String> = z.file_names().map(|n| n.unwrap().to_string()).collect();
    assert_eq!(names, ["Game.rom"]);
    // The old one is kept, with what was left out.
    assert!(col.join("_replaced/Game.zip").exists());
    let rep = run_scan();
    let r = &rep.files[&col.join("Game.zip")];
    assert_eq!(
        (r.fate, r.extra, r.name.clone()),
        (Fate::Identified, 0, None)
    );
    assert!(r.inside.is_empty());
    history.undo(out.history_id.as_deref().unwrap()).unwrap();
    let z = zip::ZipArchive::new(std::fs::File::open(col.join("Game.zip")).unwrap()).unwrap();
    assert!(z.file_names().any(|n| n.is_ok_and(|n| n == "notes.pdf")));
}

/// A DAT that does not say it is headerless counts the file without its
/// header, but the file keeps it (emulators want it): the rebuild writes
/// it whole, as loose files too, and the rename leaves it as it is; a
/// trimmed ROM renamed with `untrim` is to be written whole.
#[test]
fn headers_stay_but_for_a_headerless_dat_and_loose_output_writes_files() {
    use renome_core::apply::Hooks;
    use renome_core::rom::rebuild::{self, Options as Rb, Output};
    let d = tempfile::tempdir().unwrap();
    let body = bytes(7, 4096);
    let mut headered = b"NES\x1a\x02\x01\0\0\0\0\0\0\0\0\0\0".to_vec();
    headered.extend_from_slice(&body);
    let kept = bytes(3, 70_000);
    let mut whole = kept.clone();
    whole.resize(131_072, 0x00);
    let src = d.path().join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("g.nes"), &headered).unwrap();
    std::fs::write(src.join("t.gba"), &kept).unwrap();
    let xml = |name: &str| {
        format!(
            r#"<datafile><header><name>{name}</name></header>
<game name="Game"><rom name="Game.nes" size="4096" crc="{:08x}"/></game>
<game name="Trim"><rom name="Trim.gba" size="131072" crc="{:08x}"/></game></datafile>"#,
            crc32fast::hash(&body),
            crc32fast::hash(&whole)
        )
    };
    for (name, want) in [("Made Up", &headered), ("Made Up (Headerless)", &body)] {
        let dats = vec![dat::parse(&xml(name)).unwrap()];
        let opts = Options {
            untrim: true,
            unheader: true,
            ..Options::default()
        };
        let r = rom::scan(
            &dats,
            std::slice::from_ref(&src),
            &opts,
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap();
        let fix = |f: &str| r.files[&src.join(f)].fix;
        assert_eq!(fix("g.nes").is_some(), *want == body, "{name}");
        let t = fix("t.gba").unwrap();
        assert_eq!((t.pad, t.size), (Some((0, 131_072)), 131_072));
        let out = d.path().join(format!("out {name}"));
        let history = History::new(d.path().join(format!("hist {name}")));
        let o = Rb {
            dest: out.clone(),
            output: Output::Loose,
            ..Rb::default()
        };
        let p = rebuild::plan(
            &dats,
            std::slice::from_ref(&src),
            &o,
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap();
        let done = rebuild::run(&p, &o, &history, &Hooks::none(), &|| false);
        assert!(done.errors.is_empty(), "{:?}", done.errors);
        assert_eq!(
            &std::fs::read(out.join("Game.nes")).unwrap(),
            want,
            "{name}"
        );
        assert_eq!(std::fs::read(out.join("Trim.gba")).unwrap(), whole);
        // Made again: what is there is the same.
        let again = rebuild::plan(
            &dats,
            std::slice::from_ref(&src),
            &o,
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert_eq!(again.totals.same, 2, "{name}: {:?}", again.totals);
        history.undo(done.history_id.as_deref().unwrap()).unwrap();
        assert!(!out.join("Game.nes").exists());
    }
}

/// Loose output links the files that need nothing done to them.
#[cfg(unix)]
#[test]
fn loose_output_links_whole_files() {
    use renome_core::apply::Hooks;
    use renome_core::rom::rebuild::{self, Link, Options as Rb, Output};
    let d = tempfile::tempdir().unwrap();
    let a = bytes(11, 3000);
    let src = d.path().join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("x.bin"), &a).unwrap();
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header>
<game name="Alpha"><rom name="Alpha.bin" size="3000" crc="{:08x}"/></game></datafile>"#,
        crc32fast::hash(&a)
    );
    let dats = vec![dat::parse(&xml).unwrap()];
    for link in [Link::Hard, Link::Soft] {
        let out = d.path().join(format!("out-{link:?}"));
        let o = Rb {
            dest: out.clone(),
            output: Output::Loose,
            link,
            ..Rb::default()
        };
        let p = rebuild::plan(
            &dats,
            std::slice::from_ref(&src),
            &o,
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap();
        let history = History::new(d.path().join(format!("hist-{link:?}")));
        let done = rebuild::run(&p, &o, &history, &Hooks::none(), &|| false);
        assert!(done.errors.is_empty(), "{:?}", done.errors);
        let made = out.join("Alpha.bin");
        assert_eq!(std::fs::read(&made).unwrap(), a);
        let meta = std::fs::symlink_metadata(&made).unwrap();
        match link {
            Link::Soft => assert!(meta.file_type().is_symlink()),
            _ => {
                use std::os::unix::fs::MetadataExt;
                assert_eq!(meta.nlink(), 2);
            }
        }
    }
}

#[test]
fn an_archive_lacking_its_sheet_is_rewritten_with_the_librarys_and_is_then_whole() {
    use renome_core::apply::Hooks;
    use renome_core::rom::rebuild::{self, Options as Rb};
    use renome_core::rom::{convert, scan};
    let d = tempfile::tempdir().unwrap();
    let track = bytes(3, 700);
    let sheet = b"FILE \"Tale (Track 1).bin\" BINARY\r\n  TRACK 01 MODE1/2352\r\n";
    let col = d.path().join("col");
    std::fs::create_dir_all(&col).unwrap();
    std::fs::create_dir_all(d.path().join("sheets")).unwrap();
    std::fs::write(d.path().join("sheets/any name.cue"), sheet).unwrap();
    {
        let mut z = zip::ZipWriter::new(std::fs::File::create(col.join("Tale.zip")).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        z.start_file("old.bin", o).unwrap();
        std::io::Write::write_all(&mut z, &track).unwrap();
        z.start_file("old.cue", o).unwrap();
        std::io::Write::write_all(&mut z, b"FILE \"old.bin\" BINARY\r\n").unwrap();
        z.finish().unwrap();
    }
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header>
<game name="Tale"><rom name="Tale (Track 1).bin" size="{}" crc="{:08x}"/><rom name="Tale.cue" size="{}" crc="{:08x}"/></game></datafile>"#,
        track.len(),
        crc32fast::hash(&track),
        sheet.len(),
        crc32fast::hash(sheet)
    );
    let dats = vec![dat::parse(&xml).unwrap()];
    let opts = Options {
        sheets: vec![d.path().join("sheets")],
        ..Options::default()
    };
    let go = || {
        scan(
            &dats,
            std::slice::from_ref(&col),
            &opts,
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap()
    };
    let rep = go();
    let r = &rep.files[&col.join("Tale.zip")];
    let fixes = vec![(col.join("Tale.zip"), r.inside.clone())];
    let fills = std::collections::HashMap::from([(col.join("Tale.zip"), r.sheets.clone())]);
    let o: Rb = convert::inside_options(&fixes, None);
    let plan = convert::plan_inside_with(&fixes, &fills, &mut |_, _| {}, &|| false)
        .unwrap()
        .unwrap();
    let history = History::new(d.path().join("hist"));
    let out = rebuild::run(&plan, &o, &history, &Hooks::none(), &|| false);
    assert!(out.errors.is_empty(), "{:?}", out.errors);
    let z = zip::ZipArchive::new(std::fs::File::open(col.join("Tale.zip")).unwrap()).unwrap();
    let mut names: Vec<String> = z.file_names().map(|n| n.unwrap().to_string()).collect();
    names.sort();
    assert_eq!(names, ["Tale (Track 1).bin", "Tale.cue"]);
    assert!(col.join("_replaced/Tale.zip").exists());
    // Scanned again: the whole game, nothing left to do.
    let rep = go();
    let r = &rep.files[&col.join("Tale.zip")];
    assert_eq!(r.fate, renome_core::rom::Fate::Identified);
    assert!(r.inside.is_empty() && r.sheets.is_empty() && r.missing == 0);
}

#[test]
fn two_zips_of_one_game_in_different_folders_send_only_one_to_the_collection() {
    use std::io::Write;
    let d = tempfile::tempdir().unwrap();
    let a = bytes(2, 500);
    let root = d.path().join("roms");
    for folder in ["one", "two"] {
        std::fs::create_dir_all(root.join(folder)).unwrap();
        let mut z =
            zip::ZipWriter::new(std::fs::File::create(root.join(folder).join("g.zip")).unwrap());
        z.start_file("beta.rom", zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(&a).unwrap();
        z.finish().unwrap();
    }
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header><game name="Beta Run"><rom name="beta.rom" size="{}" crc="{:08x}"/></game></datafile>"#,
        a.len(),
        crc32fast::hash(&a)
    );
    let dat_path = d.path().join("made-up.dat");
    std::fs::write(&dat_path, xml).unwrap();
    let to = plan::SendTo {
        dir: d.path().join("library"),
        copy: false,
    };
    let p = rule_preview(&root, &rule(&dat_path, false), Some(to));
    let moving = p
        .items
        .iter()
        .filter(|i| i.status == renome_core::plan::Status::Ok)
        .count();
    assert_eq!(
        moving,
        1,
        "{:?}",
        p.items
            .iter()
            .map(|i| (&i.path, &i.status))
            .collect::<Vec<_>>()
    );
    assert_eq!(p.changed, 1);
}

#[test]
fn a_game_found_loose_and_in_a_zip_keeps_the_zip_and_leaves_the_loose_copy() {
    use std::io::Write;
    let d = tempfile::tempdir().unwrap();
    let a = bytes(2, 500);
    let root = d.path().join("roms");
    // The loose file sorts first by its path; the zip is the one kept.
    std::fs::create_dir_all(root.join("a-loose")).unwrap();
    std::fs::create_dir_all(root.join("z-zipped")).unwrap();
    std::fs::write(root.join("a-loose").join("anything.bin"), &a).unwrap();
    let mut z = zip::ZipWriter::new(
        std::fs::File::create(root.join("z-zipped").join("Beta Run.zip")).unwrap(),
    );
    z.start_file("beta.rom", zip::write::SimpleFileOptions::default())
        .unwrap();
    z.write_all(&a).unwrap();
    z.finish().unwrap();
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header><game name="Beta Run"><rom name="beta.rom" size="{}" crc="{:08x}"/></game></datafile>"#,
        a.len(),
        crc32fast::hash(&a)
    );
    let dat_path = d.path().join("made-up.dat");
    std::fs::write(&dat_path, xml).unwrap();
    let to = plan::SendTo {
        dir: d.path().join("library"),
        copy: false,
    };
    let p = rule_preview(&root, &rule(&dat_path, false), Some(to));
    let sent: Vec<String> = p
        .items
        .iter()
        .filter(|i| i.status == renome_core::plan::Status::Ok)
        .map(|i| i.original.clone())
        .collect();
    assert_eq!(sent, vec!["Beta Run.zip".to_string()]);
}

#[test]
fn an_archive_with_part_of_a_game_is_a_copy_when_another_file_has_it_whole() {
    use std::io::Write;
    let d = tempfile::tempdir().unwrap();
    let (a, b) = (bytes(1, 300), bytes(2, 200));
    let root = d.path().join("roms");
    std::fs::create_dir_all(&root).unwrap();
    let zip = |name: &str, files: &[(&str, &Vec<u8>)]| {
        let mut z = zip::ZipWriter::new(std::fs::File::create(root.join(name)).unwrap());
        for (n, data) in files {
            z.start_file(*n, zip::write::SimpleFileOptions::default())
                .unwrap();
            z.write_all(data).unwrap();
        }
        z.finish().unwrap();
    };
    zip("Two Parts.zip", &[("a.rom", &a), ("b.rom", &b)]);
    zip("part.zip", &[("a.rom", &a)]);
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header><game name="Two Parts"><rom name="a.rom" size="300" crc="{:08x}"/><rom name="b.rom" size="200" crc="{:08x}"/></game></datafile>"#,
        crc32fast::hash(&a),
        crc32fast::hash(&b)
    );
    let dat_path = d.path().join("made-up.dat");
    std::fs::write(&dat_path, xml).unwrap();
    let fate_of = |p: &renome_core::Preview, name: &str| {
        p.items
            .iter()
            .find(|i| i.original == name)
            .and_then(|i| i.rom.as_ref().map(|r| r.fate))
            .unwrap()
    };
    let p = rule_preview(&root, &rule(&dat_path, false), None);
    assert_eq!(fate_of(&p, "Two Parts.zip"), Fate::Identified);
    // The whole one is there: the part is one more copy.
    assert_eq!(fate_of(&p, "part.zip"), Fate::Repeated);
    // Without the whole one, the part stays a game to complete.
    std::fs::remove_file(root.join("Two Parts.zip")).unwrap();
    let p = rule_preview(&root, &rule(&dat_path, false), None);
    assert_eq!(fate_of(&p, "part.zip"), Fate::Partial);
}

#[test]
fn renaming_in_place_gathers_the_games_kept_in_the_folder_added() {
    let d = tempfile::tempdir().unwrap();
    let a = bytes(1, 300);
    let root = d.path().join("roms");
    let sub = root.join("deep").join("er");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::write(sub.join("a.md"), &a).unwrap();
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header><game name="Game A"><rom name="Game A.md" size="300" crc="{:08x}"/></game></datafile>"#,
        crc32fast::hash(&a)
    );
    let dat_path = d.path().join("made-up.dat");
    std::fs::write(&dat_path, xml).unwrap();
    let p = rule_preview(&root, &rule(&dat_path, false), None);
    let i = p.items.iter().find(|i| i.original == "a.md").unwrap();
    // Renamed and brought up to the folder added.
    assert_eq!(i.target(), root.join("Game A.md"));
}

/// A collection with backups of itself in subfolders, renamed in place into
/// folders by letter: the files already right at the top stay the games,
/// a copy named right wins over one named wrong, and the copies and the
/// files no DAT knows are neither renamed nor moved (they are discarded
/// after): nothing is in conflict, and the same files always give the same
/// choice.
#[test]
fn copies_in_subfolders_are_not_moved_and_the_file_already_right_stays() {
    use renome_core::plan::Status;
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("Mega");
    let (a, b) = (bytes(1, 300), bytes(2, 200));
    for dir in ["", "NOVO BKP", "bkp", "A", "Z"] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    // Game A: right at the top; a copy named right in a backup folder
    // (which sorts first by path), another one loose.
    std::fs::write(root.join("Zeta Alpha.bin"), &a).unwrap();
    std::fs::write(root.join("NOVO BKP").join("Zeta Alpha.bin"), &a).unwrap();
    std::fs::write(root.join("bkp").join("zeta-alpha-old.bin"), &a).unwrap();
    // Game B: named wrong in `A`, named right in `Z`.
    std::fs::write(root.join("A").join("wrong.bin"), &b).unwrap();
    std::fs::write(root.join("Z").join("Beta Two.bin"), &b).unwrap();
    std::fs::write(root.join("bkp").join("nobody.bin"), bytes(9, 50)).unwrap();
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header><game name="Zeta Alpha"><rom name="Zeta Alpha.bin" size="300" crc="{:08x}"/></game><game name="Beta Two"><rom name="Beta Two.bin" size="200" crc="{:08x}"/></game></datafile>"#,
        crc32fast::hash(&a),
        crc32fast::hash(&b)
    );
    let dat_path = d.path().join("made-up.dat");
    std::fs::write(&dat_path, xml).unwrap();
    let mut step = rule(&dat_path, false);
    if let Rule::Rom { folders, .. } = &mut step.rule {
        *folders = "{letter}".into();
    }
    let p = rule_preview(&root, &step, None);
    let at = |rel: &str| {
        p.items
            .iter()
            .find(|i| i.path == root.join(rel))
            .unwrap_or_else(|| panic!("{rel}"))
    };
    assert_eq!(
        p.conflicts,
        0,
        "{:?}",
        p.items
            .iter()
            .filter(|i| i.status == Status::Conflict)
            .map(|i| (&i.path, i.problem))
            .collect::<Vec<_>>()
    );
    // The games kept go to their letter's folder.
    let top = at("Zeta Alpha.bin");
    assert_eq!(top.rom.as_ref().unwrap().fate, Fate::Identified);
    assert_eq!(top.target(), root.join("Z").join("Zeta Alpha.bin"));
    let right = at("Z/Beta Two.bin");
    assert_eq!(right.rom.as_ref().unwrap().fate, Fate::Identified);
    assert_eq!(right.target(), root.join("B").join("Beta Two.bin"));
    // The copies stay as they are, and say which file stays.
    for (copy, of) in [
        ("NOVO BKP/Zeta Alpha.bin", "Zeta Alpha.bin"),
        ("bkp/zeta-alpha-old.bin", "Zeta Alpha.bin"),
        ("A/wrong.bin", "Z/Beta Two.bin"),
    ] {
        let c = at(copy);
        let r = c.rom.as_ref().unwrap();
        assert_eq!(r.fate, Fate::Repeated, "{copy}");
        assert_eq!(
            r.copy_of.as_deref(),
            Some(root.join(of).as_path()),
            "{copy}"
        );
        assert_eq!(
            (c.status, c.target()),
            (Status::Unchanged, c.path.clone()),
            "{copy}"
        );
        assert!(c.rom_discarded());
    }
    let nobody = at("bkp/nobody.bin");
    assert_eq!(nobody.status, Status::Unchanged);
    // No old folder is renamed for what stays in it.
    assert!(p.left_folders.is_empty(), "{:?}", p.left_folders);
    // Each file counted once.
    let c = p.rom.unwrap();
    assert_eq!(
        (c.lots.files, c.lots.kept, c.lots.repeated, c.lots.unknown),
        (6, 2, 3, 1)
    );
    assert_eq!((p.changed, c.discarded, c.held), (2, 4, 0));
    // The same files, given one by one in another order: the same choice.
    let again = rule_preview(&root, &step, None);
    let choice = |p: &renome_core::Preview| {
        let mut v: Vec<(PathBuf, Fate)> = p
            .items
            .iter()
            .map(|i| (i.path.clone(), i.rom.as_ref().unwrap().fate))
            .collect();
        v.sort_by(|a, b| a.0.cmp(&b.0));
        v
    };
    assert_eq!(choice(&p), choice(&again));
}

/// A game of two files kept whole in an archive: a loose file that is one
/// part of it, and an archive with only that part, are copies of it
/// (discarded), not an incomplete game left loose beside it.
#[test]
fn a_loose_part_of_a_game_an_archive_holds_whole_is_a_copy() {
    use std::io::Write;
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("Mega");
    for dir in ["ROMs", "NOVO BKP", "NOVO2"] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    let (main, lock) = (bytes(1, 300), bytes(2, 200));
    let mk_zip = |path: &Path, files: &[(&str, &[u8])]| {
        let mut z = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        for (n, b) in files {
            z.start_file(*n, zip::write::SimpleFileOptions::default())
                .unwrap();
            z.write_all(b).unwrap();
        }
        z.finish().unwrap();
    };
    mk_zip(
        &root.join("ROMs/Two Part.zip"),
        &[("Two Part.md", &main), ("Two Part (Lock).bin", &lock)],
    );
    mk_zip(&root.join("NOVO2/Two Part.zip"), &[("Two Part.md", &main)]);
    std::fs::write(root.join("NOVO BKP/Two Part.md"), &main).unwrap();
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header><game name="Two Part"><rom name="Two Part.md" size="300" crc="{:08x}"/><rom name="Two Part (Lock).bin" size="200" crc="{:08x}"/></game></datafile>"#,
        crc32fast::hash(&main),
        crc32fast::hash(&lock)
    );
    let dat_path = d.path().join("made-up.dat");
    std::fs::write(&dat_path, xml).unwrap();
    let mut step = rule(&dat_path, false);
    if let Rule::Rom { folders, .. } = &mut step.rule {
        *folders = "{letter}".into();
    }
    let p = rule_preview(&root, &step, None);
    let at = |rel: &str| p.items.iter().find(|i| i.path == root.join(rel)).unwrap();
    let whole = at("ROMs/Two Part.zip");
    assert_eq!(whole.rom.as_ref().unwrap().fate, Fate::Identified);
    assert_eq!(whole.target(), root.join("T").join("Two Part.zip"));
    for copy in ["NOVO BKP/Two Part.md", "NOVO2/Two Part.zip"] {
        let c = at(copy);
        let r = c.rom.as_ref().unwrap();
        assert_eq!(r.fate, Fate::Repeated, "{copy}");
        assert_eq!(r.copy_of.as_deref(), Some(whole.path.as_path()), "{copy}");
        assert!(c.rom_discarded(), "{copy}");
        assert_eq!(c.target(), c.path, "{copy}");
    }
}

/// The loose files of an incomplete game of several files go together into
/// a folder of their own, named for the game, inside the template's folder
/// (or the folder added, with no template); a whole one does not.
#[test]
fn an_incomplete_game_of_several_files_gets_a_folder_of_its_own() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("CD");
    std::fs::create_dir_all(root.join("sub")).unwrap();
    let (t1, t2, sheet) = (bytes(1, 300), bytes(2, 200), bytes(3, 40));
    std::fs::write(root.join("sub/a.cue"), &sheet).unwrap();
    std::fs::write(root.join("sub/a1.bin"), &t1).unwrap();
    let xml = format!(
        r#"<datafile><header><name>Made Up</name></header><game name="Disc Tale"><rom name="Disc Tale.cue" size="40" crc="{:08x}"/><rom name="Disc Tale (Track 1).bin" size="300" crc="{:08x}"/><rom name="Disc Tale (Track 2).bin" size="200" crc="{:08x}"/></game></datafile>"#,
        crc32fast::hash(&sheet),
        crc32fast::hash(&t1),
        crc32fast::hash(&t2)
    );
    let dat_path = d.path().join("made-up.dat");
    std::fs::write(&dat_path, xml).unwrap();
    for (template, dir) in [
        ("{letter}", root.join("D/Disc Tale")),
        ("", root.join("Disc Tale")),
    ] {
        let mut step = rule(&dat_path, false);
        if let Rule::Rom { folders, .. } = &mut step.rule {
            *folders = template.into();
        }
        let p = rule_preview(&root, &step, None);
        let at = |rel: &str| p.items.iter().find(|i| i.path == root.join(rel)).unwrap();
        assert_eq!(
            at("sub/a.cue").target(),
            dir.join("Disc Tale.cue"),
            "{template}"
        );
        assert_eq!(
            at("sub/a1.bin").target(),
            dir.join("Disc Tale (Track 1).bin"),
            "{template}"
        );
    }
    // Whole: no folder of its own.
    std::fs::write(root.join("sub/a2.bin"), &t2).unwrap();
    let mut step = rule(&dat_path, false);
    if let Rule::Rom { folders, .. } = &mut step.rule {
        *folders = "{letter}".into();
    }
    let p = rule_preview(&root, &step, None);
    let cue = p
        .items
        .iter()
        .find(|i| i.path == root.join("sub/a.cue"))
        .unwrap();
    assert_eq!(cue.target(), root.join("D/Disc Tale.cue"));
}
