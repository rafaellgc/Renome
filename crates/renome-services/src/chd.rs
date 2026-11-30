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
    if matches!(req.action, Action::Extract | Action::Recompress) && req.out_dir.is_none() {
        return Err("chdNeedOutDir".into());
    }
    let exe = crate::chdman_exe()?;
    let inputs = if req.action == Action::Create {
        req.inputs.clone()
    } else {
        chd_files(&req.inputs)
    };
    let total = inputs.len() as u64 * 100;
    let mut out = Outcome::default();
    let mut created: Vec<PathBuf> = Vec::new();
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
                let dir = req.out_dir.clone().unwrap_or_default();
                chdtool::extract(&exe, input, &dir, &mut p, stop).map(|files| {
                    created.extend(files.iter().cloned());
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
    if !created.is_empty() {
        out.history_id = history.record_packs(Vec::new()).ok();
        if let Some(id) = &out.history_id {
            let _ = history.add_created(id, &created);
        }
    }
    Ok(out)
}
