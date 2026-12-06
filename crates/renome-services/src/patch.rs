//! Patched copies of ROMs from the window and the command line: the same
//! loop over the files (the logic is `renome_core::rom::patch`), the new
//! files are one History entry (undo takes them away) and the originals
//! are never touched.

use std::path::{Path, PathBuf};

use renome_core::History;
use renome_core::rom::{inarchive, patch};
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

/// The patches' names, as they go in the copy's name: ` (a) (b)`.
fn tags(patches: &[PathBuf]) -> String {
    patches
        .iter()
        .map(|p| {
            format!(
                " ({})",
                p.file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default()
            )
        })
        .collect()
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
    let name = format!("{}{}{ext}", stem(rom), tags(patches));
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

/// What the patches made of one ROM.
struct Patched {
    data: Vec<u8>,
    fixed: Vec<String>,
    notes: Vec<String>,
}

/// Applies `patches` in their order to `original`, then puts the header
/// sums right; a failure is the item to show.
fn patch_all(original: &[u8], patches: &[PathBuf], fix_sums: bool) -> Result<Patched, Item> {
    let mut data = original.to_vec();
    let snes = renome_core::rom::fixsum::snes_header(original).is_some();
    let mut notes = Vec::new();
    for pf in patches {
        let patch_bytes = read(pf).map_err(|e| failed(pf, e))?;
        if patch::Format::of(&patch_bytes).is_none() {
            return Err(failed(pf, "patchUnknown"));
        }
        // A patch that can tell is only used on what it is for.
        let body_fits = snes
            && data.len() % 1024 == 512
            && patch::fits(&data[512..], &patch_bytes) == Some(true);
        if patch::fits(&data, &patch_bytes) == Some(false) && !body_fits {
            return Err(failed(pf, "patchNotFor"));
        }
        let (d, copier) =
            patch::apply_snes(&data, &patch_bytes, snes).map_err(|e| failed(pf, e))?;
        data = d;
        let name = pf.file_name().unwrap_or_default().to_string_lossy();
        match copier {
            Some(patch::Copier::ForHeadered) => notes.push(format!("patchForHeadered: {name}")),
            Some(patch::Copier::ForHeaderless) => notes.push(format!("patchForHeaderless: {name}")),
            None => {}
        }
    }
    let fixed = if fix_sums {
        renome_core::rom::fixsum::fix(original, &mut data)
            .into_iter()
            .map(|f| format!("{}: {}", f.system, f.field))
            .collect()
    } else {
        Vec::new()
    };
    Ok(Patched { data, fixed, notes })
}

/// The ROMs a patch may be for inside the archive `rom` (by their names in
/// it), for the window to offer a choice when there are several.
pub fn archive_roms(rom: &Path) -> Result<Vec<String>, String> {
    let (_, members) = inarchive::read_all(rom, MAX)?;
    Ok(inarchive::rom_candidates(&members)
        .into_iter()
        .map(|i| members[i].name.clone())
        .collect())
}

/// Which file in the archive the patches go on: the one named, the only
/// ROM in it, or the only one the first patch says it is for.
fn pick(
    members: &[inarchive::Member],
    inside: Option<&str>,
    first: Option<&PathBuf>,
) -> Result<usize, String> {
    if let Some(n) = inside {
        return members
            .iter()
            .position(|m| m.name == n)
            .ok_or_else(|| format!("patchArchiveNoSuch: {n}"));
    }
    let c = inarchive::rom_candidates(members);
    match c.len() {
        0 => return Err("patchArchiveEmpty".into()),
        1 => return Ok(c[0]),
        _ => {}
    }
    if let Some(p) = first.and_then(|p| std::fs::read(p).ok()) {
        let fits: Vec<usize> = c
            .iter()
            .copied()
            .filter(|&i| {
                let d = &members[i].data;
                patch::fits(d, &p) == Some(true)
                    || (d.len() % 1024 == 512 && patch::fits(&d[512..], &p) == Some(true))
            })
            .collect();
        if fits.len() == 1 {
            return Ok(fits[0]);
        }
    }
    let names: Vec<&str> = c.iter().map(|&i| members[i].name.as_str()).collect();
    Err(format!("patchArchiveMany: {}", names.join("; ")))
}

/// Makes one patched copy of `rom` with `patches` applied in their order,
/// each to what the one before made (a translation, then a fix made for the
/// translated game). A UPS or BPS patch says what it is for: one that is
/// not for what it is applied to stops it there, and nothing is written.
/// The header sums are put right at the end. Nothing is overwritten and
/// the ROM is never touched.
///
/// A ROM inside a zip, 7z or RAR is patched there: `inside` names it when
/// the archive holds several (else the only ROM, or the only one the first
/// patch says it is for), and the copy is an archive of the same kind with
/// the same files and the ROM changed (renamed with the patches' names). A
/// RAR one is written with the user's RAR program, else as a zip.
pub fn run(
    rom: &Path,
    patches: &[PathBuf],
    out_dir: Option<&Path>,
    fix_sums: bool,
    inside: Option<&str>,
    history: &History,
) -> Outcome {
    let rar = rar_program().map(|(p, _)| p);
    run_with(
        rom,
        patches,
        out_dir,
        fix_sums,
        inside,
        rar.as_deref(),
        history,
    )
}

/// The RAR program the options point to, or the one found where it is
/// usually installed (`renome_core::rom::rartool`), and its version.
pub fn rar_program() -> Option<(PathBuf, String)> {
    let option = crate::read_settings_file()
        .and_then(|s| {
            s.get("rarProgram")
                .and_then(|v| v.as_str())
                .map(str::to_string)
        })
        .unwrap_or_default();
    renome_core::rom::rartool::find(&option)
}

/// [`run`], with the RAR program to write a RAR archive with (`None`: a
/// ROM in a RAR is written into a zip).
pub fn run_with(
    rom: &Path,
    patches: &[PathBuf],
    out_dir: Option<&Path>,
    fix_sums: bool,
    inside: Option<&str>,
    rar: Option<&Path>,
    history: &History,
) -> Outcome {
    let mut out = Outcome::default();
    if !rom.is_file() {
        out.items.push(failed(rom, "patchOneRom"));
        return out;
    }
    let mut to = target(rom, patches, out_dir);
    let mut notes = Vec::new();
    // The bytes to write, or the archive to make.
    type Made = (
        Vec<u8>,
        Vec<String>,
        Option<(inarchive::Kind, Vec<inarchive::Member>)>,
    );
    let made: Result<Made, Item> = if inarchive::kind(rom).is_some() {
        (|| {
            let (kind, mut members) = inarchive::read_all(rom, MAX).map_err(|e| failed(rom, e))?;
            let i = pick(&members, inside, patches.first()).map_err(|e| failed(rom, e))?;
            let p = patch_all(&members[i].data, patches, fix_sums)?;
            members[i] = inarchive::Member {
                name: inarchive::tagged(&members[i].name, &tags(patches)),
                data: p.data,
            };
            let kind = if kind == inarchive::Kind::Rar && rar.is_none() {
                to.set_extension("zip");
                notes.push("patchRarAsZip".to_string());
                inarchive::Kind::Zip
            } else {
                kind
            };
            notes.extend(p.notes);
            Ok((Vec::new(), p.fixed, Some((kind, members))))
        })()
    } else {
        read(rom).map_err(|e| failed(rom, e)).and_then(|original| {
            let p = patch_all(&original, patches, fix_sums)?;
            notes.extend(p.notes);
            Ok((p.data, p.fixed, None))
        })
    };
    let (data, fixed, archive) = match made {
        Ok(m) => m,
        Err(item) => {
            out.items.push(item);
            return out;
        }
    };
    let written = (|| {
        if to.exists() {
            return Err("patchExists".to_string());
        }
        if let Some(dir) = to.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("patchWrite: {e}"))?;
        }
        let mut tmp = to.clone().into_os_string();
        tmp.push(".renome-new");
        let tmp = PathBuf::from(tmp);
        match &archive {
            Some((kind, members)) => inarchive::write(&tmp, *kind, members, rar)?,
            None => std::fs::write(&tmp, &data).map_err(|e| format!("patchWrite: {e}"))?,
        }
        if to.exists() {
            let _ = std::fs::remove_file(&tmp);
            return Err("patchExists".to_string());
        }
        std::fs::rename(&tmp, &to).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            format!("patchWrite: {e}")
        })
    })();
    match written {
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
        let r = run(&rom, std::slice::from_ref(&ips), None, true, None, &h);
        assert_eq!(r.made, 1, "{:?}", r.items);
        let made = d.path().join("game (fix).bin");
        assert_eq!(&std::fs::read(&made).unwrap()[..5], &[0, 0, 7, 7, 0]);
        assert_eq!(
            std::fs::read(&rom).unwrap(),
            [0u8; 16],
            "the original stays"
        );
        let again = run(&rom, std::slice::from_ref(&ips), None, true, None, &h);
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
        let r = run(&rom, &[first.clone(), second], None, false, None, &h);
        assert_eq!(r.made, 1, "{:?}", r.items);
        let made = d.path().join("game (tr) (fix).bin");
        assert_eq!(&std::fs::read(&made).unwrap()[..4], &[0, 5, 0, 9]);
        // A damaged archive is told.
        let zip = d.path().join("game.zip");
        let mut z = b"PK\x03\x04".to_vec();
        z.extend_from_slice(&[0u8; 60]);
        std::fs::write(&zip, z).unwrap();
        let r = run(&zip, &[first], None, false, None, &h);
        assert_eq!(r.made, 0);
        assert!(
            r.items[0].text.starts_with("patchArchiveRead"),
            "{:?}",
            r.items
        );
        // A folder is not one ROM.
        assert_eq!(
            run(d.path(), &[], None, false, None, &h).items[0].text,
            "patchOneRom"
        );
    }

    #[test]
    fn a_rom_in_a_zip_or_7z_is_patched_into_a_new_archive_of_the_same_kind() {
        use renome_core::rom::inarchive::{self, Kind, Member};
        let d = tempfile::tempdir().unwrap();
        let ips = d.path().join("fix.ips");
        let mut p = b"PATCH".to_vec();
        p.extend_from_slice(&[0, 0, 2, 0, 2, 7, 7]);
        p.extend_from_slice(b"EOF");
        std::fs::write(&ips, p).unwrap();
        let h = History::new(d.path().join("hist"));
        let rom = Member {
            name: "game.bin".into(),
            data: vec![0u8; 16],
        };
        let txt = Member {
            name: "read me.txt".into(),
            data: b"hi".to_vec(),
        };
        for (kind, ext) in [(Kind::Zip, "zip"), (Kind::SevenZ, "7z")] {
            let a = d.path().join(format!("game.{ext}"));
            inarchive::write(&a, kind, &[rom.clone(), txt.clone()], None).unwrap();
            let before = std::fs::read(&a).unwrap();
            let r = run(&a, std::slice::from_ref(&ips), None, false, None, &h);
            assert_eq!(r.made, 1, "{:?}", r.items);
            let made = d.path().join(format!("game (fix).{ext}"));
            let (k, m) = inarchive::read_all(&made, 1 << 20).unwrap();
            assert_eq!(k, kind);
            assert_eq!(m[0].name, "game (fix).bin");
            assert_eq!(&m[0].data[..5], &[0, 0, 7, 7, 0]);
            assert_eq!(m[1], txt, "the other files go along");
            assert_eq!(std::fs::read(&a).unwrap(), before, "the original stays");
            h.undo(r.history_id.as_deref().unwrap()).unwrap();
            assert!(!made.exists());
        }
        // Two ROMs: one must be named.
        let two = d.path().join("two.zip");
        let other = Member {
            name: "other.bin".into(),
            data: vec![1u8; 16],
        };
        inarchive::write(&two, Kind::Zip, &[rom.clone(), other], None).unwrap();
        let r = run(&two, std::slice::from_ref(&ips), None, false, None, &h);
        assert_eq!(r.items[0].text, "patchArchiveMany: game.bin; other.bin");
        let r = run(
            &two,
            std::slice::from_ref(&ips),
            None,
            false,
            Some("nope"),
            &h,
        );
        assert_eq!(r.items[0].text, "patchArchiveNoSuch: nope");
        let r = run(
            &two,
            std::slice::from_ref(&ips),
            None,
            false,
            Some("other.bin"),
            &h,
        );
        assert_eq!(r.made, 1, "{:?}", r.items);
        let (_, m) = inarchive::read_all(&d.path().join("two (fix).zip"), 1 << 20).unwrap();
        assert_eq!(
            (m[0].name.as_str(), m[1].name.as_str()),
            ("game.bin", "other (fix).bin")
        );
        assert_eq!(m[0], rom, "the other ROM is left as it was");
        assert_eq!(archive_roms(&two).unwrap(), vec!["game.bin", "other.bin"]);
    }

    #[test]
    fn a_rom_in_a_rar_is_patched_into_a_zip() {
        let d = tempfile::tempdir().unwrap();
        let rar = d.path().join("beta.rar");
        std::fs::copy("../renome-core/tests/fixtures/rom-beta.rar", &rar).unwrap();
        let ips = d.path().join("fix.ips");
        std::fs::write(&ips, b"PATCH\x00\x00\x00\x00\x01\x2AEOF").unwrap();
        let h = History::new(d.path().join("hist"));
        let r = run_with(
            &rar,
            std::slice::from_ref(&ips),
            None,
            false,
            None,
            None,
            &h,
        );
        assert_eq!(r.made, 1, "{:?}", r.items);
        assert_eq!(r.items[0].notes, vec!["patchRarAsZip"]);
        let made = d.path().join("beta (fix).zip");
        assert_eq!(r.items[0].path, made);
        let (k, m) = renome_core::rom::inarchive::read_all(&made, 1 << 30).unwrap();
        assert_eq!(k, renome_core::rom::inarchive::Kind::Zip);
        assert!(
            m.iter()
                .any(|x| x.name.contains(" (fix)") && x.data[0] == 0x2A)
        );
    }

    #[test]
    fn a_rom_in_a_rar_stays_in_a_rar_with_a_rar_program() {
        let Some((exe, _)) = renome_core::rom::rartool::find("") else {
            return;
        };
        let d = tempfile::tempdir().unwrap();
        let rar = d.path().join("beta.rar");
        std::fs::copy("../renome-core/tests/fixtures/rom-beta.rar", &rar).unwrap();
        let ips = d.path().join("fix.ips");
        std::fs::write(&ips, b"PATCH\x00\x00\x00\x00\x01\x2AEOF").unwrap();
        let h = History::new(d.path().join("hist"));
        let r = run_with(
            &rar,
            std::slice::from_ref(&ips),
            None,
            false,
            None,
            Some(&exe),
            &h,
        );
        assert_eq!(r.made, 1, "{:?}", r.items);
        assert!(r.items[0].notes.is_empty());
        let made = d.path().join("beta (fix).rar");
        assert_eq!(r.items[0].path, made);
        let (k, m) = renome_core::rom::inarchive::read_all(&made, 1 << 30).unwrap();
        assert_eq!(k, renome_core::rom::inarchive::Kind::Rar);
        assert!(
            m.iter()
                .any(|x| x.name.contains(" (fix)") && x.data[0] == 0x2A)
        );
        let names: Vec<_> = std::fs::read_dir(d.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert!(names.iter().all(|n| !n.contains("renome")), "{names:?}");
    }
}
