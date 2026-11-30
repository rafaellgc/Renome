//! Patched copies of ROMs from the window and the command line: the same
//! loop over the files (the logic is `renome_core::rom::patch`), the new
//! files are one History entry (undo takes them away) and the originals
//! are never touched.

use std::path::{Path, PathBuf};

use renome_core::History;
use renome_core::rom::patch;
use serde::Serialize;

/// The largest file read whole (a patch is applied in memory).
const MAX: u64 = 1 << 30;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    /// The file made, or the ROM or patch that failed.
    pub path: PathBuf,
    pub ok: bool,
    /// For a failure: the text key (`key` or `key: detail`).
    pub text: String,
    /// The header sums put right after the patch (`system: field`).
    pub fixed: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    pub items: Vec<Item>,
    pub made: usize,
    pub history_id: Option<String>,
}

/// The patches among `inputs` (files, or the files with a patch's
/// extension inside folders).
pub fn patches_in(inputs: &[PathBuf]) -> Vec<PathBuf> {
    renome_core::rom::playlist::collect(inputs)
        .into_iter()
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| patch::EXTENSIONS.iter().any(|x| x.eq_ignore_ascii_case(e)))
        })
        .collect()
}

fn read(p: &Path) -> Result<Vec<u8>, String> {
    let len = std::fs::metadata(p)
        .map_err(|e| format!("patchRead: {e}"))?
        .len();
    if len > MAX {
        return Err("patchTooBig".into());
    }
    std::fs::read(p).map_err(|e| format!("patchRead: {e}"))
}

/// Where the patched copy of `rom` goes: its name and the patch's, in
/// `out_dir` or beside the ROM.
fn target(rom: &Path, patch: &Path, out_dir: Option<&Path>) -> PathBuf {
    let stem = |p: &Path| {
        p.file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let ext = rom
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    let name = format!("{} ({}){ext}", stem(rom), stem(patch));
    out_dir
        .map(Path::to_path_buf)
        .or_else(|| rom.parent().map(Path::to_path_buf))
        .unwrap_or_default()
        .join(name)
}

/// Makes a patched copy of each ROM for each patch that is for it: a UPS
/// or BPS patch only for the ROMs it says it is for, an IPS patch for
/// all. Nothing is overwritten.
pub fn run(
    roms: &[PathBuf],
    patches: &[PathBuf],
    out_dir: Option<&Path>,
    fix_sums: bool,
    history: &History,
) -> Outcome {
    let mut out = Outcome::default();
    let mut created = Vec::new();
    let roms = renome_core::rom::playlist::collect(roms);
    for pf in patches {
        let patch_bytes = match read(pf) {
            Ok(b) => b,
            Err(e) => {
                out.items.push(Item {
                    path: pf.clone(),
                    ok: false,
                    text: e,
                    fixed: Vec::new(),
                });
                continue;
            }
        };
        if patch::Format::of(&patch_bytes).is_none() {
            out.items.push(Item {
                path: pf.clone(),
                ok: false,
                text: "patchUnknown".into(),
                fixed: Vec::new(),
            });
            continue;
        }
        let mut used = false;
        for rom in &roms {
            let bytes = match read(rom) {
                Ok(b) => b,
                Err(e) => {
                    out.items.push(Item {
                        path: rom.clone(),
                        ok: false,
                        text: e,
                        fixed: Vec::new(),
                    });
                    continue;
                }
            };
            // A patch that can tell is only used on the ROMs it is for.
            if patch::fits(&bytes, &patch_bytes) == Some(false) {
                continue;
            }
            used = true;
            let to = target(rom, pf, out_dir);
            let mut fixed = Vec::new();
            let made = patch::apply(&bytes, &patch_bytes).and_then(|mut data| {
                if fix_sums {
                    fixed = renome_core::rom::fixsum::fix(&bytes, &mut data)
                        .into_iter()
                        .map(|f| format!("{}: {}", f.system, f.field))
                        .collect();
                }
                if to.exists() {
                    return Err("patchExists".to_string());
                }
                if let Some(dir) = to.parent() {
                    std::fs::create_dir_all(dir).map_err(|e| format!("patchWrite: {e}"))?;
                }
                let mut tmp = to.clone().into_os_string();
                tmp.push(".renome-new");
                let tmp = PathBuf::from(tmp);
                std::fs::write(&tmp, data).map_err(|e| format!("patchWrite: {e}"))?;
                std::fs::rename(&tmp, &to).map_err(|e| {
                    let _ = std::fs::remove_file(&tmp);
                    format!("patchWrite: {e}")
                })
            });
            match made {
                Ok(()) => {
                    created.push(to.clone());
                    out.items.push(Item {
                        path: to,
                        ok: true,
                        text: String::new(),
                        fixed,
                    });
                }
                Err(e) => out.items.push(Item {
                    path: to,
                    ok: false,
                    text: e,
                    fixed: Vec::new(),
                }),
            }
        }
        if !used {
            out.items.push(Item {
                path: pf.clone(),
                ok: false,
                text: "patchNoRom".into(),
                fixed: Vec::new(),
            });
        }
    }
    out.made = created.len();
    if !created.is_empty() {
        out.history_id = history.record_packs(Vec::new()).ok();
        if let Some(id) = &out.history_id {
            let _ = history.add_created(id, &created);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ips_patch_makes_a_new_file_beside_the_rom_and_never_overwrites() {
        let d = tempfile::tempdir().unwrap();
        let rom = d.path().join("game.bin");
        std::fs::write(&rom, [0u8; 16]).unwrap();
        let ips = d.path().join("fix.ips");
        let mut p = b"PATCH".to_vec();
        p.extend_from_slice(&[0, 0, 2, 0, 2, 7, 7]);
        p.extend_from_slice(b"EOF");
        std::fs::write(&ips, p).unwrap();
        let h = History::new(d.path().join("hist"));
        let r = run(
            std::slice::from_ref(&rom),
            std::slice::from_ref(&ips),
            None,
            true,
            &h,
        );
        assert_eq!(r.made, 1, "{:?}", r.items);
        let made = d.path().join("game (fix).bin");
        assert_eq!(&std::fs::read(&made).unwrap()[..5], &[0, 0, 7, 7, 0]);
        assert_eq!(
            std::fs::read(&rom).unwrap(),
            [0u8; 16],
            "the original stays"
        );
        let again = run(
            std::slice::from_ref(&rom),
            std::slice::from_ref(&ips),
            None,
            true,
            &h,
        );
        assert_eq!(again.made, 0);
        assert_eq!(again.items[0].text, "patchExists");
        h.undo(r.history_id.as_deref().unwrap()).unwrap();
        assert!(!made.exists());
    }
}
