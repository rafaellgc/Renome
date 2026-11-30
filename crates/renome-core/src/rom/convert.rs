//! Converting the archives of a collection to another format (zip, zip
//! with Zstandard, 7z) or to folders, keeping every file's name and
//! content. It is the rebuild's own machinery with the plan made from the
//! archives instead of from a DAT: each new archive is written beside its
//! place, read back and checked, and only then does the old one go to a
//! folder (never the Trash), all in one History entry.

use std::collections::HashSet;
use std::fs::File;
use std::path::{Path, PathBuf};

use super::hash;
use super::rebuild::{Action, Conflict, GamePlan, Options, Origin, Output, Plan, PlanItem, inside};
use super::scan::walk;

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
    let mut plan = Plan::default();
    let mut taken: HashSet<PathBuf> = HashSet::new();
    let total = files.len() as u64;
    for (n, path) in files.iter().enumerate() {
        if cancelled() {
            return Ok(None);
        }
        progress(n as u64, total);
        let Some(kind) = kind_of(path) else { continue };
        let already = match (o.output, kind) {
            (Output::Zip, "zip") => zip_is(path, false),
            (Output::ZipZstd, "zip") => zip_is(path, true),
            (Output::SevenZ, "7z") => true,
            _ => false,
        };
        if already {
            plan.totals.same += 1;
            continue;
        }
        let target = match o.output {
            Output::Zip | Output::ZipZstd => path.with_extension("zip"),
            Output::SevenZ => path.with_extension("7z"),
            Output::Folders => path.with_extension(""),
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
        });
    }
    progress(total, total);
    plan.totals.conflicts = plan.conflicts.len();
    Ok(Some(plan))
}
