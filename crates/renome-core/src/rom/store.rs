//! The program's own copies of the DATs and track sheets the person adds,
//! kept by project and system so that deleting the original does not take
//! the DAT out of the library (nor out of the collections that name it):
//!
//! ```text
//! <library>/dats/<project>/<system>/<file>.dat
//! <library>/sheets/<project>/<system>/<name>.cue
//! ```
//!
//! A file already there with the same content is not copied again, and one
//! with the same name and other content (a newer version of a DAT) is kept
//! beside it under another name. Nothing outside the library is written,
//! changed or deleted.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use super::dat::{dat_files_in, describe};
use super::sheets::is_sheet;

/// A folder or file name made safe, short and not empty.
fn clean(s: &str) -> String {
    let t: String = s
        .chars()
        .map(|c| {
            if c.is_control() || "/\\:*?\"<>|".contains(c) {
                ' '
            } else {
                c
            }
        })
        .collect();
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    let t = t.trim_matches(|c: char| c == '.' || c == ' ');
    let t: String = t.chars().take(80).collect();
    if t.is_empty() { "Other".into() } else { t }
}

/// The name a file has in its place: one taken out of a zip into `scratch`
/// carries its position as a prefix (`7-name.dat`), which is not part of it.
fn final_name(file: &Path, scratch: &Path) -> String {
    let name = file
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    if file.starts_with(scratch)
        && let Some((n, rest)) = name.split_once('-')
        && n.chars().all(|c| c.is_ascii_digit())
    {
        return rest.to_string();
    }
    name
}

/// What makes two DATs versions of one: the project, the name in the header
/// (stable between versions, and different between the kinds of one system:
/// `MAME ROMs (merged)` and `(split)`) and whether they have parents and
/// clones. A DAT without a name in its header is only its own version.
///
/// MAME and its kin (and anything the person asks to keep every version
/// of) put the version in the family: each emulator version needs the set
/// of its own version, so no version replaces another.
fn family(d: &super::dat::DatFile, keep_all: bool) -> Option<String> {
    if d.name.trim().is_empty() {
        return None;
    }
    let version = if d.versioned || keep_all {
        format!("|{}", d.date.trim().to_lowercase())
    } else {
        String::new()
    };
    Some(format!(
        "{}|{}|{}{version}",
        d.project.to_lowercase(),
        d.name.trim().to_lowercase(),
        d.parent_clone
    ))
}

/// The numbers a date or a version is made of, to tell which is later
/// (`2026-06-15 11-55-46`, `1.0.0.03`): compared one by one.
fn stamp(s: &str) -> Vec<u64> {
    s.split(|c: char| !c.is_ascii_digit())
        .filter(|p| !p.is_empty())
        .filter_map(|p| p.parse().ok())
        .collect()
}

/// The same bytes (sizes first).
fn same(a: &Path, b: &Path) -> bool {
    let (Ok(ma), Ok(mb)) = (fs::metadata(a), fs::metadata(b)) else {
        return false;
    };
    ma.len() == mb.len() && fs::read(a).ok() == fs::read(b).ok()
}

/// Where a file of this name goes in `dir`: the name itself when free or
/// when what is there is the same; else `name (2).ext`, `name (3).ext`…
/// The bool says the copy is already there.
fn place(dir: &Path, name: &str, from: &Path) -> (PathBuf, bool) {
    let first = dir.join(name);
    if !first.exists() {
        return (first, false);
    }
    if same(&first, from) {
        return (first, true);
    }
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) => (s.to_string(), format!(".{e}")),
        None => (name.to_string(), String::new()),
    };
    for n in 2..1000 {
        let p = dir.join(format!("{stem} ({n}){ext}"));
        if !p.exists() {
            return (p, false);
        }
        if same(&p, from) {
            return (p, true);
        }
    }
    (first, true)
}

/// A DAT copied into the library.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stored {
    /// The file it was copied from (a name in a zip: the zip's path).
    pub from: String,
    /// The copy, in the library.
    pub path: String,
    /// It was already there.
    pub reused: bool,
}

/// What importing DATs did.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Imported {
    pub stored: Vec<Stored>,
    /// Older versions a newer one took the place of: `(old copy, new copy)`.
    /// The old file is gone; whatever named it names the new one.
    pub replaced: Vec<(String, String)>,
    /// What was not taken, and why (a text key): `(path, key)`.
    pub skipped: Vec<(String, String)>,
}

/// The `.dat` and `.xml` files a source gives: itself, those of a folder
/// (subfolders too), or those inside a zip (put in `scratch`).
fn dat_sources(src: &Path, scratch: &Path, out: &mut Imported) -> Vec<(PathBuf, String)> {
    let lower = src
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if src.is_dir() {
        let found = dat_files_in(src);
        if found.is_empty() {
            out.skipped
                .push((src.display().to_string(), "datEmptyFolder".into()));
        }
        return found
            .into_iter()
            .map(|f| {
                let from = f.display().to_string();
                (f, from)
            })
            .collect();
    }
    if lower == "zip" {
        let Ok(file) = fs::File::open(src) else {
            out.skipped
                .push((src.display().to_string(), "datNotFound".into()));
            return Vec::new();
        };
        let Ok(mut z) = zip::ZipArchive::new(std::io::BufReader::new(file)) else {
            out.skipped
                .push((src.display().to_string(), "datNotDat".into()));
            return Vec::new();
        };
        let mut got = Vec::new();
        for i in 0..z.len() {
            let Ok(mut e) = z.by_index(i) else { continue };
            let name = e.name().map(|n| n.into_owned()).unwrap_or_default();
            let base = name.rsplit(['/', '\\']).next().unwrap_or("").to_string();
            let ext = base.rsplit('.').next().unwrap_or("").to_lowercase();
            if e.is_dir() || !matches!(ext.as_str(), "dat" | "xml") || e.size() > 512 << 20 {
                continue;
            }
            let tmp = scratch.join(format!("{i}-{}", clean(&base)));
            if fs::create_dir_all(scratch).is_err() {
                continue;
            }
            let ok =
                fs::File::create(&tmp).is_ok_and(|mut f| std::io::copy(&mut e, &mut f).is_ok());
            if ok {
                got.push((tmp, src.display().to_string()));
            }
        }
        if got.is_empty() {
            out.skipped
                .push((src.display().to_string(), "datNotDat".into()));
        }
        return got;
    }
    vec![(src.to_path_buf(), src.display().to_string())]
}

/// Copies the DATs of `sources` (DAT files, folders of them, zips that
/// hold them) into `<library>/dats/<project>/<system>/`. A file that is
/// not a DAT is skipped, with the reason.
pub fn import_dats(sources: &[PathBuf], library: &Path, keep_all: bool) -> Imported {
    let mut out = Imported::default();
    let root = library.join("dats");
    let scratch = library.join(".incoming");
    for src in sources {
        if !src.exists() {
            out.skipped
                .push((src.display().to_string(), "datNotFound".into()));
            continue;
        }
        for (file, from) in dat_sources(src, &scratch, &mut out) {
            let d = describe(&file);
            if let Some(e) = d.error {
                out.skipped.push((file.display().to_string(), e));
                continue;
            }
            let dir = root
                .join(clean(if d.project.is_empty() {
                    "Other"
                } else {
                    &d.project
                }))
                .join(clean(if d.system.is_empty() {
                    "Other"
                } else {
                    &d.system
                }));
            // A family that keeps its versions has a folder for each.
            let dir = if (d.versioned || keep_all) && !d.date.trim().is_empty() {
                dir.join(clean(&d.date))
            } else {
                dir
            };
            let name = clean(&final_name(&file, &scratch));
            // The versions of this DAT already there: a newer one takes the
            // place of the older ones; an older one is not taken.
            let mut older: Vec<PathBuf> = Vec::new();
            let mut newer_there = false;
            if let Some(fam) = family(&d, keep_all)
                && let Ok(rd) = fs::read_dir(&dir)
            {
                for e in rd.flatten() {
                    let p = e.path();
                    let is_dat = p.extension().is_some_and(|x| {
                        x.eq_ignore_ascii_case("dat") || x.eq_ignore_ascii_case("xml")
                    });
                    if !is_dat || same(&p, &file) {
                        continue;
                    }
                    let there = describe(&p);
                    if there.error.is_some()
                        || family(&there, keep_all).as_deref() != Some(fam.as_str())
                    {
                        continue;
                    }
                    match stamp(&d.date).cmp(&stamp(&there.date)) {
                        std::cmp::Ordering::Greater => older.push(p),
                        std::cmp::Ordering::Less => newer_there = true,
                        std::cmp::Ordering::Equal => {}
                    }
                }
            }
            if newer_there {
                out.skipped
                    .push((file.display().to_string(), "romStoreOlder".into()));
                continue;
            }
            let (to, reused) = place(&dir, &name, &file);
            if !reused && (fs::create_dir_all(&dir).is_err() || fs::copy(&file, &to).is_err()) {
                out.skipped
                    .push((file.display().to_string(), "romStoreCopy".into()));
                continue;
            }
            for old in older {
                if old != to && fs::remove_file(&old).is_ok() {
                    out.replaced
                        .push((old.display().to_string(), to.display().to_string()));
                }
            }
            out.stored.push(Stored {
                from,
                path: to.display().to_string(),
                reused,
            });
        }
    }
    let _ = fs::remove_dir_all(&scratch);
    out
}

/// What importing sheets did.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetsImported {
    pub copied: usize,
    pub reused: usize,
    /// The folders of the library the sheets went to (`project/system`).
    pub sets: Vec<String>,
    pub skipped: Vec<(String, String)>,
}

/// A sheet is small: a bigger file is not one.
const MAX_SHEET: u64 = 1 << 20;

/// The project and system a zip of sheets is for, from its name
/// (`Sony - PlayStation - Cuesheets (1234) (2026-01-01).zip`); a folder is
/// kept under its own name.
fn sheet_set(src: &Path) -> (String, String) {
    let stem = src
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let lower = stem.to_lowercase();
    for tag in [" - cuesheets", " - cues", " - gdi", " - gdis"] {
        if let Some(at) = lower.find(tag) {
            return ("Redump".into(), clean(&stem[..at]));
        }
    }
    let name = if src.is_dir() {
        src.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    } else {
        stem
    };
    ("Other".into(), clean(&name))
}

/// Copies the track sheets (`.cue`, `.gdi`) of `sources` (folders, files,
/// zips) into `<library>/sheets/<project>/<system>/`.
pub fn import_sheets(sources: &[PathBuf], library: &Path) -> SheetsImported {
    let mut out = SheetsImported::default();
    let mut copied: Vec<PathBuf> = Vec::new();
    let root = library.join("sheets");
    let scratch = library.join(".incoming");
    for src in sources {
        if !src.exists() {
            out.skipped
                .push((src.display().to_string(), "datNotFound".into()));
            continue;
        }
        let (project, system) = sheet_set(src);
        let dir = root.join(&project).join(&system);
        let mut files: Vec<PathBuf> = Vec::new();
        let is_zip = src
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("zip"));
        if is_zip {
            let Ok(file) = fs::File::open(src) else {
                continue;
            };
            let Ok(mut z) = zip::ZipArchive::new(std::io::BufReader::new(file)) else {
                out.skipped
                    .push((src.display().to_string(), "datNotDat".into()));
                continue;
            };
            let _ = fs::create_dir_all(&scratch);
            for i in 0..z.len() {
                let Ok(mut e) = z.by_index(i) else { continue };
                let full = e.name().map(|n| n.into_owned()).unwrap_or_default();
                let base = full.rsplit(['/', '\\']).next().unwrap_or("").to_string();
                if e.is_dir() || !is_sheet(&base) || e.size() > MAX_SHEET {
                    continue;
                }
                let tmp = scratch.join(format!("{i}-{}", clean(&base)));
                if fs::File::create(&tmp).is_ok_and(|mut f| std::io::copy(&mut e, &mut f).is_ok()) {
                    files.push(tmp);
                }
            }
        } else {
            files = super::scan::walk(std::slice::from_ref(src))
                .into_iter()
                .map(|(p, _)| p)
                .filter(|p| {
                    p.file_name()
                        .is_some_and(|n| is_sheet(&n.to_string_lossy()))
                        && fs::metadata(p).is_ok_and(|m| m.len() <= MAX_SHEET)
                })
                .collect();
        }
        if files.is_empty() {
            out.skipped
                .push((src.display().to_string(), "romSheetsNone".into()));
            continue;
        }
        let _ = fs::create_dir_all(&dir);
        for f in &files {
            let name = final_name(f, &scratch);
            let (to, reused) = place(&dir, &clean(&name), f);
            if reused {
                out.reused += 1;
            } else if fs::copy(f, &to).is_ok() {
                out.copied += 1;
                copied.push(to);
            } else {
                out.skipped
                    .push((f.display().to_string(), "romStoreCopy".into()));
            }
        }
        out.sets.push(format!("{project}/{system}"));
    }
    // What each copy holds goes in the index now, while it is at hand.
    super::sheets::index_files(&copied);
    let _ = fs::remove_dir_all(&scratch);
    out
}

/// A folder of sheets in the library.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetSet {
    pub project: String,
    pub system: String,
    pub path: String,
    pub cue: usize,
    pub gdi: usize,
}

/// The `project/system` folders of the library's sheets, with their counts.
pub fn sheet_sets(library: &Path) -> Vec<SheetSet> {
    let root = library.join("sheets");
    let mut out = Vec::new();
    let dirs = |p: &Path| -> Vec<PathBuf> {
        let mut v: Vec<PathBuf> = fs::read_dir(p)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        v.sort();
        v
    };
    for project in dirs(&root) {
        for system in dirs(&project) {
            let (mut cue, mut gdi) = (0, 0);
            for e in walkdir::WalkDir::new(&system).into_iter().flatten() {
                match e
                    .path()
                    .extension()
                    .map(|x| x.to_string_lossy().to_lowercase())
                {
                    Some(x) if x == "cue" => cue += 1,
                    Some(x) if x == "gdi" => gdi += 1,
                    _ => {}
                }
            }
            out.push(SheetSet {
                project: project
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                system: system
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                path: system.display().to_string(),
                cue,
                gdi,
            });
        }
    }
    out
}

/// Whether `path` is inside the library (its `dats` or `sheets`): only
/// what is there may be deleted by the program.
pub fn inside(library: &Path, path: &Path) -> bool {
    let (Ok(lib), Ok(p)) = (library.canonicalize(), path.canonicalize()) else {
        return false;
    };
    p.starts_with(&lib) && p != lib
}

/// Deletes a copy (a DAT file, or a folder of sheets) from the library;
/// nothing outside it. Empty folders it leaves behind go too.
pub fn forget(library: &Path, path: &Path) -> Result<(), String> {
    if !inside(library, path) {
        return Err("romStoreOutside".into());
    }
    if path.is_dir() {
        fs::remove_dir_all(path).map_err(|e| e.to_string())?;
    } else {
        fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    // The project and system folders that became empty.
    let mut up = path.parent();
    while let Some(d) = up {
        if !inside(library, d) || fs::remove_dir(d).is_err() {
            break;
        }
        up = d.parent();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn dat_text(name: &str, game: &str) -> String {
        format!(
            r#"<?xml version="1.0"?><datafile><header><name>{name}</name><homepage>Some Project</homepage></header><game name="{game}"><rom name="{game}.bin" size="4" crc="deadbeef"/></game></datafile>"#
        )
    }

    fn put(dir: &Path, name: &str, text: &str) -> PathBuf {
        let p = dir.join(name);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, text).unwrap();
        p
    }

    #[test]
    fn a_dat_is_copied_by_project_and_system_and_survives_the_original() {
        let d = tempfile::tempdir().unwrap();
        let lib = d.path().join("lib");
        let src = put(
            &d.path().join("downloads"),
            "Sony - Console (2026-01-01).dat",
            &dat_text("Sony - Console", "A"),
        );
        let r = import_dats(std::slice::from_ref(&src), &lib, false);
        assert_eq!(r.stored.len(), 1, "{:?}", r.skipped);
        let copy = PathBuf::from(&r.stored[0].path);
        assert!(copy.starts_with(lib.join("dats")), "{copy:?}");
        assert!(copy.to_string_lossy().contains("Some Project"));
        assert!(copy.to_string_lossy().contains("Sony - Console"));
        // The same file again: the same copy, not another.
        let again = import_dats(std::slice::from_ref(&src), &lib, false);
        assert!(again.stored[0].reused);
        assert_eq!(again.stored[0].path, r.stored[0].path);
        // The original goes away: the copy stays and reads.
        fs::remove_file(&src).unwrap();
        assert!(copy.is_file());
        assert!(describe(&copy).error.is_none());
    }

    #[test]
    fn a_new_version_with_the_same_name_is_kept_beside_the_old_one() {
        let d = tempfile::tempdir().unwrap();
        let lib = d.path().join("lib");
        let a = put(&d.path().join("a"), "Sys.dat", &dat_text("Sys", "A"));
        let b = put(&d.path().join("b"), "Sys.dat", &dat_text("Sys", "B"));
        let one = import_dats(&[a], &lib, false);
        let two = import_dats(&[b], &lib, false);
        assert_ne!(one.stored[0].path, two.stored[0].path);
        assert!(
            Path::new(&one.stored[0].path).is_file() && Path::new(&two.stored[0].path).is_file()
        );
        assert!(!two.stored[0].reused);
    }

    #[test]
    fn folders_and_zips_give_their_dats_and_what_is_not_a_dat_is_skipped() {
        let d = tempfile::tempdir().unwrap();
        let lib = d.path().join("lib");
        let folder = d.path().join("pack");
        put(&folder, "x/One.dat", &dat_text("One", "A"));
        put(&folder, "Two.xml", &dat_text("Two", "B"));
        put(&folder, "index.txt", "not a dat");
        let z = d.path().join("Three - Datfile (1).zip");
        let mut w = zip::ZipWriter::new(fs::File::create(&z).unwrap());
        w.start_file(
            "Three - Datfile.dat",
            zip::write::SimpleFileOptions::default(),
        )
        .unwrap();
        w.write_all(dat_text("Three", "C").as_bytes()).unwrap();
        w.finish().unwrap();
        let r = import_dats(&[folder, z], &lib, false);
        assert_eq!(r.stored.len(), 3, "{:?}", r.skipped);
        assert!(
            r.stored
                .iter()
                .any(|s| s.path.ends_with("Three - Datfile.dat"))
        );
        // Nothing of the scratch folder is left.
        assert!(!lib.join(".incoming").exists());
    }

    #[test]
    fn sheets_from_a_zip_go_to_their_system_and_repeats_are_not_copied() {
        let d = tempfile::tempdir().unwrap();
        let lib = d.path().join("lib");
        let z = d
            .path()
            .join("Sony - PlayStation - Cuesheets (2) (2026-01-01).zip");
        let mut w = zip::ZipWriter::new(fs::File::create(&z).unwrap());
        for n in [
            "Game A/Game A.cue",
            "Game B/Game B.cue",
            "Game B/readme.txt",
        ] {
            w.start_file(n, zip::write::SimpleFileOptions::default())
                .unwrap();
            w.write_all(n.as_bytes()).unwrap();
        }
        w.finish().unwrap();
        let r = import_sheets(std::slice::from_ref(&z), &lib);
        assert_eq!((r.copied, r.reused), (2, 0), "{:?}", r.skipped);
        let sets = sheet_sets(&lib);
        assert_eq!(
            (
                sets[0].project.as_str(),
                sets[0].system.as_str(),
                sets[0].cue
            ),
            ("Redump", "Sony - PlayStation", 2)
        );
        let again = import_sheets(&[z], &lib);
        assert_eq!((again.copied, again.reused), (0, 2));
    }

    fn dated(name: &str, game: &str, date: &str) -> String {
        format!(
            r#"<?xml version="1.0"?><datafile><header><name>{name}</name><date>{date}</date><homepage>Some Project</homepage></header><game name="{game}"><rom name="{game}.bin" size="4" crc="deadbeef"/></game></datafile>"#
        )
    }

    #[test]
    fn a_newer_dat_replaces_the_older_one_and_an_older_one_is_not_taken() {
        let d = tempfile::tempdir().unwrap();
        let lib = d.path().join("lib");
        let old = put(
            &d.path().join("a"),
            "Sys (2025-01-01).dat",
            &dated("Sys", "A", "2025-01-01"),
        );
        let new = put(
            &d.path().join("b"),
            "Sys (2026-06-15).dat",
            &dated("Sys", "B", "2026-06-15"),
        );
        let first = import_dats(std::slice::from_ref(&old), &lib, false);
        let old_copy = PathBuf::from(&first.stored[0].path);
        // The newer one takes its place.
        let second = import_dats(std::slice::from_ref(&new), &lib, false);
        let new_copy = PathBuf::from(&second.stored[0].path);
        assert_eq!(
            second.replaced,
            vec![(
                old_copy.display().to_string(),
                new_copy.display().to_string()
            )]
        );
        assert!(!old_copy.exists() && new_copy.is_file());
        // The older one again: not taken, and the newer stays.
        let third = import_dats(&[old], &lib, false);
        assert!(third.stored.is_empty());
        assert_eq!(third.skipped[0].1, "romStoreOlder");
        assert!(new_copy.is_file());
        assert!(!old_copy.exists());
    }

    #[test]
    fn other_kinds_of_one_system_and_dats_without_a_name_are_kept_together() {
        let d = tempfile::tempdir().unwrap();
        let lib = d.path().join("lib");
        // Same system, other names (kinds): both stay, whatever the date.
        let merged = put(
            &d.path().join("m"),
            "Mame (merged).dat",
            &dated("Mame ROMs (merged)", "A", "2026-01-01"),
        );
        let split = put(
            &d.path().join("s"),
            "Mame (split).dat",
            &dated("Mame ROMs (split)", "A", "2025-01-01"),
        );
        let r = import_dats(&[merged, split], &lib, false);
        assert_eq!(r.stored.len(), 2);
        assert!(r.replaced.is_empty());
        assert!(r.stored.iter().all(|s| Path::new(&s.path).is_file()));
    }

    #[test]
    fn mame_and_its_kin_keep_every_version_side_by_side() {
        let d = tempfile::tempdir().unwrap();
        let lib = d.path().join("lib");
        let old = put(
            &d.path().join("a"),
            "MAME 0.139.dat",
            &dated("MAME ROMs (merged)", "A", "0.139"),
        );
        let new = put(
            &d.path().join("b"),
            "MAME 0.289.dat",
            &dated("MAME ROMs (merged)", "B", "0.289"),
        );
        let fbn = put(
            &d.path().join("c"),
            "fbneo.dat",
            &dated("FinalBurn Neo - Arcade Games", "C", "1.0.0.02"),
        );
        let fbn2 = put(
            &d.path().join("d"),
            "fbneo3.dat",
            &dated("FinalBurn Neo - Arcade Games", "D", "1.0.0.03"),
        );
        let r = import_dats(&[old, new, fbn, fbn2], &lib, false);
        assert_eq!(r.stored.len(), 4, "{:?}", r.skipped);
        assert!(r.replaced.is_empty() && r.skipped.is_empty());
        assert!(r.stored.iter().all(|s| Path::new(&s.path).is_file()));
        // Each version has its own folder.
        assert!(r.stored.iter().any(|s| s.path.contains("0.139")));
        assert!(r.stored.iter().any(|s| s.path.contains("0.289")));
        // An older one added later is taken too (it is not an update).
        let older = put(
            &d.path().join("e"),
            "MAME 0.174.dat",
            &dated("MAME ROMs (merged)", "E", "0.174"),
        );
        assert_eq!(import_dats(&[older], &lib, false).stored.len(), 1);
    }

    #[test]
    fn a_dat_can_be_asked_to_keep_every_version() {
        let d = tempfile::tempdir().unwrap();
        let lib = d.path().join("lib");
        let a = put(
            &d.path().join("a"),
            "Sys (2025).dat",
            &dated("Sys", "A", "2025-01-01"),
        );
        let b = put(
            &d.path().join("b"),
            "Sys (2026).dat",
            &dated("Sys", "B", "2026-01-01"),
        );
        let one = import_dats(&[a], &lib, true);
        let two = import_dats(&[b], &lib, true);
        assert!(two.replaced.is_empty());
        assert!(
            Path::new(&one.stored[0].path).is_file() && Path::new(&two.stored[0].path).is_file()
        );
    }

    #[test]
    fn versions_and_dates_are_compared_number_by_number() {
        assert!(stamp("2026-07-21") > stamp("2026-06-15 11-55-46"));
        assert!(stamp("1.0.0.10") > stamp("1.0.0.9"));
        assert!(stamp("1.0.0.03") > stamp("1.0.0.02"));
        assert_eq!(stamp("1.0.0.03"), stamp("1.0.0.3"));
    }

    #[test]
    fn only_what_is_in_the_library_can_be_forgotten() {
        let d = tempfile::tempdir().unwrap();
        let lib = d.path().join("lib");
        let outside = put(d.path(), "mine.dat", "x");
        fs::create_dir_all(&lib).unwrap();
        assert_eq!(forget(&lib, &outside), Err("romStoreOutside".into()));
        assert!(outside.exists());
        let src = put(&d.path().join("s"), "Sys.dat", &dat_text("Sys", "A"));
        let r = import_dats(&[src], &lib, false);
        let copy = PathBuf::from(&r.stored[0].path);
        forget(&lib, &copy).unwrap();
        assert!(!copy.exists());
        // The empty folders of its project and system went too.
        assert!(!lib.join("dats").join("Some Project").exists());
    }
}
