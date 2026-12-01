//! CHD disk images from the window and the command line: the same loop
//! over files, with the chdman the program carries (`renome_core::chdman`),
//! and the images made go into one History entry (undo takes them away).

use std::path::{Path, PathBuf};

use renome_core::History;
use renome_core::rom::chdtool::{self, Kind};
use serde::Serialize;

/// What to do with each file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Make a CHD of a `.cue`, `.gdi`, `.toc`, `.iso` or disk image.
    Create,
    /// Read a CHD whole and say whether it is sound.
    Verify,
    /// What a CHD is.
    Info,
    /// Take a CHD apart.
    Extract,
    /// Write a CHD again with other compression.
    Recompress,
}

impl Action {
    pub fn parse(s: &str) -> Option<Action> {
        Some(match s {
            "create" => Action::Create,
            "verify" => Action::Verify,
            "info" => Action::Info,
            "extract" => Action::Extract,
            "recompress" => Action::Recompress,
            _ => return None,
        })
    }

    /// Whether it writes files (so it takes the lock and is undoable).
    pub fn writes(self) -> bool {
        matches!(self, Action::Create | Action::Extract | Action::Recompress)
    }
}

pub struct Request {
    pub action: Action,
    pub inputs: Vec<PathBuf>,
    pub out_dir: Option<PathBuf>,
    pub codecs: Option<String>,
    pub kind: Option<Kind>,
    /// Once a CHD is made (or taken apart) and checked, what it came from
    /// goes to a `_replaced` folder beside it (undo puts it back): the
    /// space is saved without a second step.
    pub put_away: bool,
}

/// The disc images among `paths` to make CHDs of: the files picked as they
/// are; in a folder, each track sheet (`.cue`, `.gdi`, `.toc`, `.ccd`) and
/// each `.iso` that no sheet of the same name stands for (the track files
/// themselves are the sheet's).
pub fn disc_files(paths: &[PathBuf]) -> Vec<PathBuf> {
    const SHEETS: [&str; 4] = ["cue", "gdi", "toc", "ccd"];
    let ext = |p: &Path| {
        p.extension()
            .map(|x| x.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default()
    };
    let mut v = Vec::new();
    for p in paths {
        if !p.is_dir() {
            v.push(p.clone());
            continue;
        }
        let files: Vec<PathBuf> = walkdir::WalkDir::new(p)
            .sort_by_file_name()
            .into_iter()
            .flatten()
            .filter(|e| e.file_type().is_file())
            .map(walkdir::DirEntry::into_path)
            .filter(|f| !f.components().any(|c| c.as_os_str() == "_replaced"))
            .collect();
        let sheets: std::collections::HashSet<PathBuf> = files
            .iter()
            .filter(|f| SHEETS.contains(&ext(f).as_str()))
            .map(|f| f.with_extension(""))
            .collect();
        for f in files {
            let e = ext(&f);
            if SHEETS.contains(&e.as_str())
                || (e == "iso" && !sheets.contains(&f.with_extension("")))
            {
                v.push(f);
            }
        }
    }
    v
}

/// The files an image is made of: the sheet and the tracks it names (a
/// `.ccd`: its `.img` and `.sub`), those that are there.
pub fn image_files(input: &Path) -> Vec<PathBuf> {
    let dir = input.parent().unwrap_or(Path::new(""));
    let mut out = vec![input.to_path_buf()];
    let ext = input
        .extension()
        .map(|x| x.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let mut push = |name: &str| {
        let f = dir.join(name.trim());
        if f.is_file() && !out.contains(&f) {
            out.push(f);
        }
    };
    match ext.as_str() {
        "cue" | "toc" => {
            let text = std::fs::read(input)
                .map(|b| String::from_utf8_lossy(&b).into_owned())
                .unwrap_or_default();
            for line in text.lines() {
                let l = line.trim_start();
                if !l.to_ascii_uppercase().starts_with("FILE") {
                    continue;
                }
                let rest = l[4..].trim_start();
                let name = match rest.strip_prefix('"') {
                    Some(r) => r.split('"').next().unwrap_or(""),
                    None => rest.split_whitespace().next().unwrap_or(""),
                };
                push(name);
            }
        }
        "gdi" => {
            let text = std::fs::read(input)
                .map(|b| String::from_utf8_lossy(&b).into_owned())
                .unwrap_or_default();
            for line in text.lines().skip(1) {
                // number, sector, type, size, file name (maybe quoted), offset.
                let rest = line
                    .split_whitespace()
                    .skip(4)
                    .collect::<Vec<_>>()
                    .join(" ");
                let name = match rest.strip_prefix('"') {
                    Some(r) => r.split('"').next().unwrap_or("").to_string(),
                    None => rest.split_whitespace().next().unwrap_or("").to_string(),
                };
                if !name.is_empty() {
                    push(&name);
                }
            }
        }
        "ccd" => {
            let stem = input
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            push(&format!("{stem}.img"));
            push(&format!("{stem}.sub"));
        }
        _ => {}
    }
    out
}

/// One file's result: `ok` and what it came to (a path, "ok", a line of
/// information), or the error text key (`key: detail`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub path: PathBuf,
    pub ok: bool,
    pub text: String,
    /// For a check: the image is damaged (not an error of the run).
    pub damaged: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    pub items: Vec<Item>,
    pub made: usize,
    pub stopped: bool,
    pub history_id: Option<String>,
    /// Files put away in `_replaced` (see [`Request::put_away`]).
    pub put_away: usize,
}

/// The `.chd` files among `paths` (a folder gives the ones in it).
pub fn chd_files(paths: &[PathBuf]) -> Vec<PathBuf> {
    let mut v = Vec::new();
    for p in paths {
        if p.is_dir() {
            for e in walkdir::WalkDir::new(p)
                .sort_by_file_name()
                .into_iter()
                .flatten()
            {
                if e.file_type().is_file()
                    && e.path()
                        .extension()
                        .is_some_and(|x| x.eq_ignore_ascii_case("chd"))
                {
                    v.push(e.into_path());
                }
            }
        } else {
            v.push(p.clone());
        }
    }
    v
}

fn stem(p: &Path) -> String {
    p.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Runs the request. `progress(done, total)` counts hundredths of the
/// files' work (the file's number times 100, plus its percent); a stop
/// ends the run after cancelling the file in hand. Error key for the
/// run: `chdNeedOutDir`, `chdUnavailable`, `chdExtract`.
pub fn run(
    req: &Request,
    history: &History,
    progress: &mut dyn FnMut(u64, u64),
    stop: &dyn Fn() -> bool,
) -> Result<Outcome, String> {
    if req.action == Action::Recompress && req.out_dir.is_none() {
        return Err("chdNeedOutDir".into());
    }
    let exe = crate::chdman_exe()?;
    let inputs = if req.action == Action::Create {
        disc_files(&req.inputs)
    } else {
        chd_files(&req.inputs)
    };
    let total = inputs.len() as u64 * 100;
    let mut out = Outcome::default();
    let mut created: Vec<PathBuf> = Vec::new();
    // What the CHDs made (or taken apart) came from, to put away.
    let mut used: Vec<PathBuf> = Vec::new();
    for (n, input) in inputs.iter().enumerate() {
        let base = n as u64 * 100;
        let mut p = |pct: f32| progress(base + pct as u64, total);
        let r: Result<(String, bool), String> = match req.action {
            Action::Create => {
                let kind = req.kind.or_else(|| chdtool::kind_of(input));
                match kind {
                    None => Err("chdUnknownKind".to_string()),
                    Some(k) => {
                        let dir = req
                            .out_dir
                            .clone()
                            .or_else(|| input.parent().map(Path::to_path_buf))
                            .unwrap_or_default();
                        let target = dir.join(format!("{}.chd", stem(input)));
                        let _ = std::fs::create_dir_all(&dir);
                        chdtool::create(
                            &exe,
                            input,
                            &target,
                            k,
                            req.codecs.as_deref(),
                            &mut p,
                            stop,
                        )
                        .map(|()| {
                            created.push(target.clone());
                            used.extend(image_files(input));
                            (target.to_string_lossy().into_owned(), false)
                        })
                    }
                }
            }
            Action::Verify => chdtool::verify(&exe, input, &mut p, stop)
                .map(|ok| (if ok { "ok" } else { "damaged" }.to_string(), !ok)),
            Action::Info => chdtool::info(&exe, input).map(|i| {
                (
                    format!(
                        "v{} {} {} {} sha1 {}",
                        i.version,
                        match i.kind {
                            Some(Kind::Cd) => "CD",
                            Some(Kind::Hd) => "HD",
                            Some(Kind::Dvd) => "DVD",
                            None => "?",
                        },
                        i.logical_size,
                        i.compression,
                        i.sha1
                    ),
                    false,
                )
            }),
            Action::Extract => {
                // Beside the CHD when no folder is said.
                let dir = req
                    .out_dir
                    .clone()
                    .or_else(|| input.parent().map(Path::to_path_buf))
                    .unwrap_or_default();
                chdtool::extract(&exe, input, &dir, &mut p, stop).map(|files| {
                    created.extend(files.iter().cloned());
                    used.push(input.clone());
                    (files.len().to_string(), false)
                })
            }
            Action::Recompress => {
                let dir = req.out_dir.clone().unwrap_or_default();
                let target = dir.join(input.file_name().unwrap_or_default());
                let _ = std::fs::create_dir_all(&dir);
                chdtool::recompress(&exe, input, &target, req.codecs.as_deref(), &mut p, stop).map(
                    |()| {
                        created.push(target.clone());
                        (target.to_string_lossy().into_owned(), false)
                    },
                )
            }
        };
        match r {
            Ok((text, damaged)) => out.items.push(Item {
                path: input.clone(),
                ok: !damaged,
                text,
                damaged,
            }),
            Err(e) if e == "chdStopped" => {
                out.stopped = true;
                break;
            }
            Err(e) => out.items.push(Item {
                path: input.clone(),
                ok: false,
                text: e,
                damaged: false,
            }),
        }
        progress(base + 100, total);
    }
    out.made = created.len();
    if created.is_empty() {
        return Ok(out);
    }
    // The originals out of the way, in the same History entry as what was
    // made (undo puts them back and takes the new files away).
    let mut moved = false;
    if req.put_away && matches!(req.action, Action::Create | Action::Extract) {
        let ops: Vec<renome_core::apply::Operation> = used
            .iter()
            .filter(|f| !created.contains(f))
            .filter_map(|f| {
                let dir = f.parent()?;
                Some(renome_core::apply::Operation {
                    from: f.clone(),
                    to: dir.join("_replaced").join(f.file_name()?),
                    copy: false,
                    within: None,
                })
            })
            .filter(|o| !o.to.exists())
            .collect();
        if !ops.is_empty() {
            let r = history.apply_with(&ops, &renome_core::apply::Hooks::none());
            out.put_away = r.done.len();
            out.history_id = r.history_id;
            moved = out.history_id.is_some();
        }
    }
    if !moved {
        out.history_id = history.record_packs(Vec::new()).ok();
    }
    if let Some(id) = &out.history_id {
        let _ = history.add_created(id, &created);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_gives_each_image_once_with_its_track_files() {
        let d = tempfile::tempdir().unwrap();
        let w = |n: &str, b: &[u8]| std::fs::write(d.path().join(n), b).unwrap();
        w(
            "Game (Disc 1).cue",
            b"FILE \"Game (Disc 1) (Track 1).bin\" BINARY\r\n  TRACK 01 MODE1/2352\r\nFILE \"Game (Disc 1) (Track 2).bin\" BINARY\r\n",
        );
        w("Game (Disc 1) (Track 1).bin", b"x");
        w("Game (Disc 1) (Track 2).bin", b"y");
        w("Other.iso", b"z");
        // An .iso a sheet stands for is the sheet's.
        w("Mixed.cue", b"FILE \"Mixed.iso\" BINARY\n");
        w("Mixed.iso", b"m");
        w(
            "Dream.gdi",
            b"2\n1 0 4 2352 track01.bin 0\n2 600 0 2352 \"track 02.raw\" 0\n",
        );
        w("track01.bin", b"a");
        w("track 02.raw", b"b");
        std::fs::create_dir(d.path().join("_replaced")).unwrap();
        w("_replaced/Old.iso", b"o");
        let names: Vec<String> = disc_files(&[d.path().to_path_buf()])
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            names,
            ["Dream.gdi", "Game (Disc 1).cue", "Mixed.cue", "Other.iso"]
        );
        let parts = |n: &str| image_files(&d.path().join(n)).len();
        assert_eq!(parts("Game (Disc 1).cue"), 3);
        assert_eq!(parts("Dream.gdi"), 3);
        assert_eq!(parts("Other.iso"), 1);
    }
}
