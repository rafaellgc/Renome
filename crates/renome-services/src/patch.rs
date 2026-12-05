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
    /// What was done about a SNES copier header, patch by patch
    /// (`patchForHeadered: name` or `patchForHeaderless: name`).
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    pub items: Vec<Item>,
    pub made: usize,
    pub history_id: Option<String>,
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

/// Where the patched copy of `rom` goes: its name and the patches', in
/// order, in `out_dir` or beside the ROM.
fn target(rom: &Path, patches: &[PathBuf], out_dir: Option<&Path>) -> PathBuf {
    let stem = |p: &Path| {
        p.file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let ext = rom
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    let tags: String = patches.iter().map(|p| format!(" ({})", stem(p))).collect();
    let name = format!("{}{tags}{ext}", stem(rom));
    out_dir
        .map(Path::to_path_buf)
        .or_else(|| rom.parent().map(Path::to_path_buf))
        .unwrap_or_default()
        .join(name)
}

fn failed(path: &Path, text: impl Into<String>) -> Item {
    Item {
        path: path.to_path_buf(),
        ok: false,
        text: text.into(),
        fixed: Vec::new(),
        notes: Vec::new(),
    }
}

/// Makes one patched copy of `rom` with `patches` applied in their order,
/// each to what the one before made (a translation, then a fix made for the
/// translated game). A UPS or BPS patch says what it is for: one that is
/// not for what it is applied to stops it there, and nothing is written.
/// The header sums are put right at the end. Nothing is overwritten and
/// the ROM is never touched.
pub fn run(
    rom: &Path,
    patches: &[PathBuf],
    out_dir: Option<&Path>,
    fix_sums: bool,
    history: &History,
) -> Outcome {
    let mut out = Outcome::default();
    if !rom.is_file() {
        out.items.push(failed(rom, "patchOneRom"));
        return out;
    }
    // A patch goes on the ROM itself, never on the bytes of its archive.
    if renome_core::rom::hash::is_archive(rom) {
        out.items.push(failed(rom, "patchArchive"));
        return out;
    }
    let original = match read(rom) {
        Ok(b) => b,
        Err(e) => {
            out.items.push(failed(rom, e));
            return out;
        }
    };
    let mut data = original.clone();
    let snes = renome_core::rom::fixsum::snes_header(&original).is_some();
    let mut notes = Vec::new();
    for pf in patches {
        let patch_bytes = match read(pf) {
            Ok(b) => b,
            Err(e) => {
                out.items.push(failed(pf, e));
                return out;
            }
        };
        if patch::Format::of(&patch_bytes).is_none() {
            out.items.push(failed(pf, "patchUnknown"));
            return out;
        }
        // A patch that can tell is only used on what it is for.
        let body_fits = snes
            && data.len() % 1024 == 512
            && patch::fits(&data[512..], &patch_bytes) == Some(true);
        if patch::fits(&data, &patch_bytes) == Some(false) && !body_fits {
            out.items.push(failed(pf, "patchNotFor"));
            return out;
        }
        match patch::apply_snes(&data, &patch_bytes, snes) {
            Ok((d, copier)) => {
                data = d;
                let name = pf.file_name().unwrap_or_default().to_string_lossy();
                match copier {
                    Some(patch::Copier::ForHeadered) => {
                        notes.push(format!("patchForHeadered: {name}"))
                    }
                    Some(patch::Copier::ForHeaderless) => {
                        notes.push(format!("patchForHeaderless: {name}"))
                    }
                    None => {}
                }
            }
            Err(e) => {
                out.items.push(failed(pf, e));
                return out;
            }
        }
    }
    let to = target(rom, patches, out_dir);
    let fixed: Vec<String> = if fix_sums {
        renome_core::rom::fixsum::fix(&original, &mut data)
            .into_iter()
            .map(|f| format!("{}: {}", f.system, f.field))
            .collect()
    } else {
        Vec::new()
    };
    let made = (|| {
        if to.exists() {
            return Err("patchExists".to_string());
        }
        if let Some(dir) = to.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("patchWrite: {e}"))?;
        }
        let mut tmp = to.clone().into_os_string();
        tmp.push(".renome-new");
        let tmp = PathBuf::from(tmp);
        std::fs::write(&tmp, &data).map_err(|e| format!("patchWrite: {e}"))?;
        std::fs::rename(&tmp, &to).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            format!("patchWrite: {e}")
        })
    })();
    match made {
        Ok(()) => {
            out.items.push(Item {
                path: to.clone(),
                ok: true,
                text: String::new(),
                fixed,
                notes,
            });
            out.made = 1;
            out.history_id = history.record_packs(Vec::new()).ok();
            if let Some(id) = &out.history_id {
                let _ = history.add_created(id, std::slice::from_ref(&to));
            }
        }
        Err(e) => out.items.push(failed(&to, e)),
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
        let r = run(&rom, std::slice::from_ref(&ips), None, true, &h);
        assert_eq!(r.made, 1, "{:?}", r.items);
        let made = d.path().join("game (fix).bin");
        assert_eq!(&std::fs::read(&made).unwrap()[..5], &[0, 0, 7, 7, 0]);
        assert_eq!(
            std::fs::read(&rom).unwrap(),
            [0u8; 16],
            "the original stays"
        );
        let again = run(&rom, std::slice::from_ref(&ips), None, true, &h);
        assert_eq!(again.made, 0);
        assert_eq!(again.items[0].text, "patchExists");
        h.undo(r.history_id.as_deref().unwrap()).unwrap();
        assert!(!made.exists());
    }

    #[test]
    fn patches_are_applied_one_after_the_other_into_one_file() {
        let d = tempfile::tempdir().unwrap();
        let rom = d.path().join("game.bin");
        std::fs::write(&rom, [0u8; 16]).unwrap();
        let ips = |name: &str, at: u8, v: u8| {
            let p = d.path().join(name);
            let mut b = b"PATCH".to_vec();
            b.extend_from_slice(&[0, 0, at, 0, 1, v]);
            b.extend_from_slice(b"EOF");
            std::fs::write(&p, b).unwrap();
            p
        };
        let first = ips("tr.ips", 1, 5);
        let second = ips("fix.ips", 3, 9);
        let h = History::new(d.path().join("hist"));
        let r = run(&rom, &[first.clone(), second], None, false, &h);
        assert_eq!(r.made, 1, "{:?}", r.items);
        let made = d.path().join("game (tr) (fix).bin");
        assert_eq!(&std::fs::read(&made).unwrap()[..4], &[0, 5, 0, 9]);
        // The bytes of an archive are not the ROM's.
        let zip = d.path().join("game.zip");
        let mut z = b"PK\x03\x04".to_vec();
        z.extend_from_slice(&[0u8; 60]);
        std::fs::write(&zip, z).unwrap();
        let r = run(&zip, &[first], None, false, &h);
        assert_eq!((r.made, r.items[0].text.as_str()), (0, "patchArchive"));
        // A folder is not one ROM.
        assert_eq!(
            run(d.path(), &[], None, false, &h).items[0].text,
            "patchOneRom"
        );
    }
}
