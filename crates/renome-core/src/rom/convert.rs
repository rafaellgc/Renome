//! Converting the archives of a collection to another format (zip, zip
//! with Zstandard, 7z) or to folders, keeping every file's name and
//! content. It is the rebuild's own machinery with the plan made from the
//! archives instead of from a DAT: each new archive is written beside its
//! place, read back and checked, and only then does the old one go to a
//! folder (never the Trash), all in one History entry.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::path::{Path, PathBuf};

use super::hash;
use super::rebuild::{Action, Conflict, GamePlan, Options, Origin, Output, Plan, PlanItem, inside};
use super::scan::{SheetFill, walk};

/// What kind of archive a file is, by its extension.
fn kind_of(p: &Path) -> Option<&'static str> {
    match p.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "zip" => Some("zip"),
        "7z" => Some("7z"),
        "rar" => Some("rar"),
        _ => None,
    }
}

/// Whether every file of the zip is compressed with Zstandard (`zstd`) or
/// with Deflate (not `zstd`).
fn zip_is(path: &Path, zstd: bool) -> bool {
    let Some(mut z) = File::open(path)
        .ok()
        .and_then(|f| zip::ZipArchive::new(f).ok())
    else {
        return false;
    };
    let want = if zstd {
        zip::CompressionMethod::Zstd
    } else {
        zip::CompressionMethod::Deflated
    };
    (0..z.len()).all(|i| {
        z.by_index_raw(i)
            .is_ok_and(|e| e.is_dir() || e.compression() == want)
    })
}

/// Whether an archive is not in `output` yet (a zip's compression is read
/// from it); not an archive: no.
pub fn needs(path: &Path, output: Output) -> bool {
    let Some(kind) = kind_of(path) else {
        return false;
    };
    !match (output, kind) {
        (Output::Zip, "zip") => zip_is(path, false),
        (Output::ZipZstd, "zip") => zip_is(path, true),
        (Output::SevenZ, "7z") => true,
        (Output::Rar, "rar") => true,
        _ => false,
    }
}

/// The options a conversion of the folder `dir` runs with: the new
/// archives beside the old ones, which go to `originals` (default
/// `_replaced` in `dir`).
pub fn options(dir: &Path, output: Output, originals: Option<PathBuf>) -> Options {
    let originals = originals.unwrap_or_else(|| dir.join("_replaced"));
    Options {
        dest: dir.to_path_buf(),
        output,
        quarantine: Some(originals.clone()),
        replaced: Some(originals),
        ..Options::default()
    }
}

/// Works out the conversion of every archive under `dir` that is not in
/// the format asked yet. `Ok(None)` when `cancelled` said to stop. Error
/// key: `romConvertNone` (not a folder). An archive that cannot be read
/// whole, or names a file outside itself, is left alone and listed as a
/// conflict.
pub fn plan(
    dir: &Path,
    o: &Options,
    progress: &mut dyn FnMut(u64, u64),
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<Option<Plan>, String> {
    if !dir.is_dir() {
        return Err("romConvertNone".into());
    }
    let skip: Vec<&Path> = o.replaced.iter().map(PathBuf::as_path).collect();
    let files: Vec<PathBuf> = walk(&[dir.to_path_buf()])
        .into_iter()
        .map(|(p, _)| p)
        .filter(|p| !skip.iter().any(|s| p.starts_with(s)))
        .filter(|p| kind_of(p).is_some())
        .collect();
    plan_files(&files, o, progress, cancelled)
}

/// Works out the conversion of these archives (the files that are not an
/// archive are passed over) to the format of `o`, each where it is: the
/// Game rule does this after renaming, for the format of its collection.
pub fn plan_files(
    files: &[PathBuf],
    o: &Options,
    progress: &mut dyn FnMut(u64, u64),
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<Option<Plan>, String> {
    let mut plan = Plan::default();
    let mut taken: HashSet<PathBuf> = HashSet::new();
    let total = files.len() as u64;
    for (n, path) in files.iter().enumerate() {
        if cancelled() {
            return Ok(None);
        }
        progress(n as u64, total);
        if kind_of(path).is_none() {
            continue;
        }
        if !needs(path, o.output) {
            plan.totals.same += 1;
            continue;
        }
        let target = match o.output {
            Output::Zip | Output::ZipZstd => path.with_extension("zip"),
            Output::SevenZ => path.with_extension("7z"),
            Output::Rar => path.with_extension("rar"),
            Output::Folders | Output::Loose => path.with_extension(""),
        };
        let name = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let conflict = |why: &str, item: String| Conflict {
            dat: String::new(),
            game: path.to_string_lossy().into_owned(),
            item,
            why: why.into(),
        };
        let same_place = &target == path;
        if !same_place && target.exists() {
            plan.conflicts.push(conflict("name", String::new()));
            continue;
        }
        if !taken.insert(PathBuf::from(target.to_string_lossy().to_lowercase())) {
            plan.conflicts.push(conflict("name", String::new()));
            continue;
        }
        let Some(c) = hash::examine(path, &|_| true, false, &|_| !cancelled()) else {
            return Ok(None);
        };
        if c.broken || c.inners.is_empty() || c.inners.iter().any(|i| i.hashes.is_none()) {
            plan.conflicts.push(conflict("unreadable", String::new()));
            continue;
        }
        let mut items = Vec::new();
        let mut bad = None;
        for i in &c.inners {
            let (Some(h), Some(rel)) = (i.hashes, inside(&i.name)) else {
                bad = Some(i.name.clone());
                break;
            };
            items.push(PlanItem {
                name: rel,
                size: h.size,
                crc32: h.crc32,
                from: Origin {
                    path: path.clone(),
                    inner: Some(i.name.clone()),
                    skip: 0,
                    text: None,
                    swap: None,
                    pad: None,
                },
                disk: false,
                sha1: None,
            });
        }
        if let Some(b) = bad {
            plan.conflicts.push(conflict("path", b));
            continue;
        }
        plan.totals.complete += 1;
        plan.totals.files += items.len();
        plan.totals.bytes += items.iter().map(|i| i.size).sum::<u64>();
        let action = if same_place {
            plan.totals.replaced += 1;
            Action::Replace
        } else {
            plan.movable.push(path.clone());
            Action::Create
        };
        plan.games.push(GamePlan {
            dat: String::new(),
            name,
            target,
            action,
            complete: true,
            items,
            missing: Vec::new(),
            disk: false,
            output: None,
        });
    }
    progress(total, total);
    plan.totals.conflicts = plan.conflicts.len();
    Ok(Some(plan))
}

/// The options a rewriting of the archives of `fixes` runs with: the
/// folder they all are in is the base (the old files go to `originals`,
/// default `_replaced` in it).
pub fn inside_options(
    fixes: &[(PathBuf, Vec<(String, String)>)],
    originals: Option<PathBuf>,
) -> Options {
    let files: Vec<PathBuf> = fixes.iter().map(|(p, _)| p.clone()).collect();
    files_options(&files, Output::Zip, originals)
}

/// The options a conversion of these files runs with: the folder they
/// all are in is the base (the old files go to `originals`, default
/// `_replaced` in it).
pub fn files_options(files: &[PathBuf], output: Output, originals: Option<PathBuf>) -> Options {
    let mut base: Option<PathBuf> = None;
    for p in files {
        let dir = p.parent().map(Path::to_path_buf).unwrap_or_default();
        base = Some(match base {
            None => dir,
            Some(b) => b
                .ancestors()
                .find(|a| dir.starts_with(a))
                .map(Path::to_path_buf)
                .unwrap_or_default(),
        });
    }
    options(&base.unwrap_or_default(), output, originals)
}

/// Works out the rewriting of archives whose files have other names than
/// the DAT's: for each `(archive, [(name now, name in the DAT)])` the
/// archive is made again, in its own format, with the new names, in the
/// same place (an empty new name leaves that file out). The old one goes to the folder `o` names. A RAR cannot be
/// written: it is listed (`rar`) and left as it is.
pub fn plan_inside(
    fixes: &[(PathBuf, Vec<(String, String)>)],
    progress: &mut dyn FnMut(u64, u64),
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<Option<Plan>, String> {
    plan_inside_with(fixes, &HashMap::new(), progress, cancelled)
}

/// [`plan_inside`], and the track sheets `fills` give for an archive
/// (its path) written into it too, from the files of the library. An
/// archive with sheets to write is made again even with no name to change.
pub fn plan_inside_with(
    fixes: &[(PathBuf, Vec<(String, String)>)],
    fills: &HashMap<PathBuf, Vec<SheetFill>>,
    progress: &mut dyn FnMut(u64, u64),
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<Option<Plan>, String> {
    let mut plan = Plan::default();
    let total = fixes.len() as u64;
    for (n, (path, renames)) in fixes.iter().enumerate() {
        if cancelled() {
            return Ok(None);
        }
        progress(n as u64, total);
        let conflict = |why: &str, item: String| Conflict {
            dat: String::new(),
            game: path.to_string_lossy().into_owned(),
            item,
            why: why.into(),
        };
        let sheets: &[SheetFill] = fills.get(path).map(Vec::as_slice).unwrap_or(&[]);
        if renames.is_empty() && sheets.is_empty() {
            continue;
        }
        let output = match kind_of(path) {
            Some("zip") => {
                if zip_is(path, true) {
                    Output::ZipZstd
                } else {
                    Output::Zip
                }
            }
            Some("7z") => Output::SevenZ,
            // A RAR is written again only with the user's RAR program.
            Some("rar") if crate::rartool::program().is_some() => Output::Rar,
            _ => {
                plan.conflicts.push(conflict("rar", String::new()));
                continue;
            }
        };
        let Some(c) = hash::examine(path, &|_| true, false, &|_| !cancelled()) else {
            return Ok(None);
        };
        if c.broken || c.inners.iter().any(|i| i.hashes.is_none()) {
            plan.conflicts.push(conflict("unreadable", String::new()));
            continue;
        }
        let map: std::collections::HashMap<&str, &str> = renames
            .iter()
            .map(|(a, b)| (a.as_str(), b.as_str()))
            .collect();
        let mut items = Vec::new();
        let mut names: HashSet<String> = HashSet::new();
        let mut bad = false;
        for i in &c.inners {
            let name = map.get(i.name.as_str()).copied().unwrap_or(&i.name);
            // A file no DAT knows: left out.
            if name.is_empty() {
                continue;
            }
            let (Some(h), Some(rel)) = (i.hashes, inside(name)) else {
                bad = true;
                break;
            };
            if !names.insert(rel.to_lowercase()) {
                bad = true;
                break;
            }
            items.push(PlanItem {
                name: rel,
                size: h.size,
                crc32: h.crc32,
                from: Origin {
                    path: path.clone(),
                    inner: Some(i.name.clone()),
                    skip: 0,
                    text: None,
                    swap: None,
                    pad: None,
                },
                disk: false,
                sha1: None,
            });
        }
        // The sheets of the library: read to know what they are, and
        // written as the DAT names them.
        for f in sheets {
            let hashed = File::open(&f.from)
                .ok()
                .and_then(|mut r| hash::hash_stream(&mut r, false, &|_| true).ok().flatten());
            let rel = inside(&f.name);
            match (hashed, rel) {
                (Some(h), Some(rel)) if names.insert(rel.to_lowercase()) => {
                    items.push(PlanItem {
                        name: rel,
                        size: h.size,
                        crc32: h.crc32,
                        from: Origin {
                            path: f.from.clone(),
                            inner: None,
                            skip: 0,
                            text: None,
                            swap: None,
                            pad: None,
                        },
                        disk: false,
                        sha1: None,
                    });
                }
                _ => bad = true,
            }
        }
        if bad || items.is_empty() {
            plan.conflicts.push(conflict("path", String::new()));
            continue;
        }
        plan.totals.complete += 1;
        plan.totals.replaced += 1;
        plan.totals.files += items.len();
        plan.totals.bytes += items.iter().map(|i| i.size).sum::<u64>();
        plan.games.push(GamePlan {
            dat: String::new(),
            name: path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default(),
            target: path.clone(),
            action: Action::Replace,
            complete: true,
            items,
            missing: Vec::new(),
            disk: false,
            output: Some(output),
        });
    }
    progress(total, total);
    plan.totals.conflicts = plan.conflicts.len();
    Ok(Some(plan))
}
