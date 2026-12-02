//! ROM files changed one by one from the window and the command line (the
//! logic is `renome_core::rom::adjust`): a trimmed ROM restored or a ROM
//! trimmed, a Nintendo 64 image put in another order of bytes, a header
//! taken off or put in. Each new file is written beside its place, checked
//! and only then put there; everything goes into one History entry (undo
//! takes the new files away and brings the originals back). The originals
//! are never changed: they stay, or with `replace` go to `_replaced` in
//! their folder.

use std::path::{Path, PathBuf};

use renome_core::History;
use renome_core::apply::Operation;
use renome_core::rom::adjust::{self, Action};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    /// The file it was made from.
    pub from: PathBuf,
    /// The file made (empty when none was).
    pub path: PathBuf,
    pub ok: bool,
    /// For a file not made: the text key (`key` or `key: detail`).
    pub text: String,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    pub items: Vec<Item>,
    pub made: usize,
    /// Originals sent to `_replaced`.
    pub replaced: usize,
    pub history_id: Option<String>,
    pub stopped: bool,
}

/// The files of `inputs`: a file given is taken as it is; in a folder,
/// those with the extensions `action` is for (not in `_replaced`).
fn files_of(inputs: &[PathBuf], action: &Action) -> Vec<PathBuf> {
    let exts = action.extensions();
    let mut out: Vec<PathBuf> = Vec::new();
    for input in inputs {
        if input.is_file() {
            out.push(input.clone());
            continue;
        }
        let mut found: Vec<PathBuf> = renome_core::rom::scan::walk(std::slice::from_ref(input))
            .into_iter()
            .map(|(p, _)| p)
            .filter(|p| {
                !p.strip_prefix(input)
                    .is_ok_and(|r| r.components().any(|c| c.as_os_str() == "_replaced"))
            })
            .filter(|p| {
                p.extension()
                    .map(|e| e.to_string_lossy().to_lowercase())
                    .is_some_and(|e| exts.contains(&e.as_str()))
            })
            .collect();
        found.sort();
        out.extend(found);
    }
    let mut seen = std::collections::HashSet::new();
    out.retain(|p| seen.insert(p.clone()));
    out
}

/// A path with `.renome-new` added: where a file is written first.
fn temp_of(p: &Path) -> PathBuf {
    let mut s = p.as_os_str().to_os_string();
    s.push(".renome-new");
    PathBuf::from(s)
}

/// A free name for `p` in its folder: itself, else with `.1`, `.2`…
fn free(p: &Path) -> PathBuf {
    let mut to = p.to_path_buf();
    let mut k = 1;
    while to.exists() {
        let mut name = p.file_name().unwrap_or_default().to_os_string();
        name.push(format!(".{k}"));
        to = p.with_file_name(name);
        k += 1;
    }
    to
}

/// Where the new file of `from` goes, for `step`: beside it (or in
/// `out_dir`), with the step's extension; when that is the original (and
/// it is not replaced) or taken, its name gets the action's word.
fn target_of(
    from: &Path,
    ext: Option<&str>,
    tag: &str,
    out_dir: Option<&Path>,
    replace: bool,
) -> PathBuf {
    let stem = from
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let ext = ext
        .map(str::to_string)
        .or_else(|| from.extension().map(|e| e.to_string_lossy().into_owned()));
    let dir = out_dir
        .filter(|_| !replace)
        .map(Path::to_path_buf)
        .or_else(|| from.parent().map(Path::to_path_buf))
        .unwrap_or_default();
    let named = |s: &str| match &ext {
        Some(e) => dir.join(format!("{s}.{e}")),
        None => dir.join(s),
    };
    let plain = named(&stem);
    if replace || (plain != from && !plain.exists()) {
        plain
    } else {
        named(&format!("{stem} ({tag})"))
    }
}

/// Does `action` to each file of `inputs` (folders: the files it is for).
/// `progress(done, total)` by file; `stop` ends it after the file being
/// written (that one is left out).
pub fn run(
    inputs: &[PathBuf],
    action: &Action,
    out_dir: Option<&Path>,
    replace: bool,
    history: &History,
    progress: &dyn Fn(u64, u64),
    stop: &dyn Fn() -> bool,
) -> Outcome {
    let mut out = Outcome::default();
    let files = files_of(inputs, action);
    let total = files.len() as u64;
    let failed = |from: &Path, text: String| Item {
        from: from.to_path_buf(),
        path: PathBuf::new(),
        ok: false,
        text,
    };
    // A path that is not there is told, not passed over.
    for gone in inputs.iter().filter(|p| !p.exists()) {
        out.items.push(failed(gone, "romAdjustGone".into()));
    }
    let mut id: Option<String> = None;
    for (n, from) in files.iter().enumerate() {
        progress(n as u64, total);
        if stop() {
            out.stopped = true;
            break;
        }
        let step = match adjust::prepare(from, action) {
            Ok(s) => s,
            Err(e) => {
                out.items.push(failed(from, e));
                continue;
            }
        };
        let to = target_of(from, step.ext, action.tag(), out_dir, replace);
        if to.exists() && !(replace && to == *from) {
            out.items.push(failed(from, "romAdjustExists".into()));
            continue;
        }
        if let Some(dir) = to.parent()
            && let Err(e) = std::fs::create_dir_all(dir)
        {
            out.items.push(failed(from, format!("patchWrite: {e}")));
            continue;
        }
        let temp = temp_of(&to);
        let _ = std::fs::remove_file(&temp);
        match adjust::write(from, &step, &temp, stop) {
            Ok(true) => {}
            Ok(false) => {
                out.stopped = true;
                break;
            }
            Err(e) => {
                out.items.push(failed(from, e));
                continue;
            }
        }
        // One entry for the whole run, made with its first file.
        if id.is_none() {
            id = history.record_packs(Vec::new()).ok();
        }
        let Some(entry) = id.clone() else {
            let _ = std::fs::remove_file(&temp);
            out.items.push(failed(from, "patchWrite".into()));
            break;
        };
        if replace {
            let parked = free(
                &from
                    .parent()
                    .unwrap_or(Path::new(""))
                    .join("_replaced")
                    .join(from.file_name().unwrap_or_default()),
            );
            let moved = parked
                .parent()
                .map_or(Ok(()), std::fs::create_dir_all)
                .and_then(|()| std::fs::rename(from, &parked));
            if let Err(e) = moved {
                let _ = std::fs::remove_file(&temp);
                out.items.push(failed(from, format!("patchWrite: {e}")));
                continue;
            }
            let _ = history.add_moved(
                &entry,
                &[Operation {
                    from: from.clone(),
                    to: parked.clone(),
                    copy: false,
                    within: None,
                }],
            );
            out.replaced += 1;
        }
        if let Err(e) = std::fs::rename(&temp, &to) {
            let _ = std::fs::remove_file(&temp);
            out.items.push(failed(from, format!("patchWrite: {e}")));
            continue;
        }
        let _ = history.add_created(&entry, std::slice::from_ref(&to));
        out.made += 1;
        out.items.push(Item {
            from: from.clone(),
            path: to,
            ok: true,
            text: String::new(),
        });
    }
    progress(total, total);
    out.history_id = id;
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use renome_core::rom::adjust::Order;

    #[test]
    fn copies_beside_and_replaced_originals_both_undo() {
        let d = tempfile::tempdir().unwrap();
        let h = History::new(d.path().join("hist"));
        let games = d.path().join("games");
        std::fs::create_dir(&games).unwrap();
        let z = games.join("a.z64");
        std::fs::write(&z, [0x80, 0x37, 0x12, 0x40, 1, 2, 3, 4]).unwrap();
        std::fs::write(games.join("notes.txt"), "x").unwrap();
        let to_v64 = Action::N64 { to: Order::V64 };
        let r = run(
            std::slice::from_ref(&games),
            &to_v64,
            None,
            false,
            &h,
            &|_, _| {},
            &|| false,
        );
        assert_eq!(r.made, 1, "{:?}", r.items);
        let v = games.join("a.v64");
        assert_eq!(
            std::fs::read(&v).unwrap(),
            [0x37, 0x80, 0x40, 0x12, 2, 1, 4, 3]
        );
        assert!(z.exists(), "the original stays");
        h.undo(r.history_id.as_deref().unwrap()).unwrap();
        assert!(!v.exists());

        // Replaced: the original goes to _replaced, the new file takes its
        // place; undo brings it back.
        let r = run(
            std::slice::from_ref(&z),
            &to_v64,
            None,
            true,
            &h,
            &|_, _| {},
            &|| false,
        );
        assert_eq!((r.made, r.replaced), (1, 1));
        assert!(!z.exists() && v.exists());
        assert!(games.join("_replaced/a.z64").exists());
        h.undo(r.history_id.as_deref().unwrap()).unwrap();
        assert!(z.exists() && !v.exists());
    }

    #[test]
    fn a_new_name_that_is_the_original_gets_the_actions_word() {
        let d = tempfile::tempdir().unwrap();
        let h = History::new(d.path().join("hist"));
        let mut rom = vec![0u8; 1 << 16];
        for (i, b) in rom.iter_mut().enumerate().take(40_000) {
            *b = (i % 200) as u8 + 1;
        }
        rom[3] = 0xEA;
        rom[0xB2] = 0x96;
        let p = d.path().join("g.gba");
        std::fs::write(&p, &rom).unwrap();
        let r = run(
            std::slice::from_ref(&p),
            &Action::Trim,
            None,
            false,
            &h,
            &|_, _| {},
            &|| false,
        );
        assert_eq!(r.made, 1, "{:?}", r.items);
        assert_eq!(r.items[0].path, d.path().join("g (trimmed).gba"));
        // Replacing: same name, the original in _replaced.
        let r = run(
            std::slice::from_ref(&p),
            &Action::Trim,
            None,
            true,
            &h,
            &|_, _| {},
            &|| false,
        );
        assert_eq!(r.made, 1, "{:?}", r.items);
        assert_eq!(std::fs::metadata(&p).unwrap().len(), 40_000);
        assert_eq!(
            std::fs::read(d.path().join("_replaced/g.gba")).unwrap(),
            rom
        );
    }
}
