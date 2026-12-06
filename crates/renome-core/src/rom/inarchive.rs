//! A ROM inside a zip, 7z or RAR archive, taken out whole into memory, and
//! a new zip or 7z written with the same files (one of them changed). Used
//! to patch a ROM without extracting it by hand: the archive given is never
//! touched, and the one written is read back whole before it counts.

use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use super::hash::{Archive, archive_of};

/// The kinds of archive read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Zip,
    SevenZ,
    Rar,
}

/// The kind of archive the file is (by its first bytes, else its
/// extension); `None` when it is not one.
pub fn kind(path: &Path) -> Option<Kind> {
    archive_of(path).map(|a| match a {
        Archive::Zip => Kind::Zip,
        Archive::SevenZ => Kind::SevenZ,
        Archive::Rar => Kind::Rar,
    })
}

/// One file in an archive (folders are not kept: they come back from the
/// names).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    /// The name in the archive, with `/` between folders.
    pub name: String,
    pub data: Vec<u8>,
}

/// Every file in the archive, in its order. Errors (text keys):
/// `patchArchiveLocked` (a file needs a password), `patchTooBig` (more than
/// `max` bytes in all), `patchArchiveRead: detail`.
pub fn read_all(path: &Path, max: u64) -> Result<(Kind, Vec<Member>), String> {
    let k = kind(path).ok_or_else(|| "patchArchiveRead".to_string())?;
    let bad = |e: &dyn std::fmt::Display| format!("patchArchiveRead: {e}");
    let mut out = Vec::new();
    let mut total = 0u64;
    let mut room = |size: u64| {
        total = total.saturating_add(size);
        if total > max {
            Err("patchTooBig".to_string())
        } else {
            Ok(())
        }
    };
    match k {
        Kind::Zip => {
            let mut z = zip::ZipArchive::new(File::open(path).map_err(|e| bad(&e))?)
                .map_err(|e| bad(&e))?;
            for i in 0..z.len() {
                let mut e = z.by_index(i).map_err(|e| match e {
                    zip::result::ZipError::UnsupportedArchive(m) if m.contains("assword") => {
                        "patchArchiveLocked".to_string()
                    }
                    e => bad(&e),
                })?;
                if e.is_dir() {
                    continue;
                }
                if e.encrypted() {
                    return Err("patchArchiveLocked".into());
                }
                room(e.size())?;
                let mut data = Vec::with_capacity(e.size() as usize);
                e.read_to_end(&mut data).map_err(|e| bad(&e))?;
                out.push(Member {
                    name: e.name().map(|n| n.replace('\\', "/")).unwrap_or_default(),
                    data,
                });
            }
        }
        Kind::SevenZ => {
            let locked = |e: sevenz_rust2::Error| match e {
                sevenz_rust2::Error::PasswordRequired
                | sevenz_rust2::Error::MaybeBadPassword(_) => "patchArchiveLocked".to_string(),
                e => bad(&e),
            };
            let mut r = sevenz_rust2::ArchiveReader::open(path, sevenz_rust2::Password::empty())
                .map_err(locked)?;
            let sizes: u64 = r
                .archive()
                .files
                .iter()
                .filter(|e| !e.is_directory())
                .map(|e| e.size())
                .sum();
            room(sizes)?;
            r.for_each_entries(|e, data| {
                if !e.is_directory() {
                    let mut d = Vec::with_capacity(e.size() as usize);
                    data.read_to_end(&mut d)?;
                    out.push(Member {
                        name: e.name().replace('\\', "/"),
                        data: d,
                    });
                }
                Ok(true)
            })
            .map_err(locked)?;
        }
        Kind::Rar => {
            let mut err: Option<String> = None;
            renome_archive::read(path, |e, data| {
                if e.dir || e.other {
                    return Ok(true);
                }
                if e.encrypted {
                    err = Some("patchArchiveLocked".into());
                    return Ok(false);
                }
                if let Err(x) = room(e.size.unwrap_or(0)) {
                    err = Some(x);
                    return Ok(false);
                }
                let mut d = Vec::new();
                data.read_to_end(&mut d).map_err(|e| e.to_string())?;
                out.push(Member {
                    name: e.name.clone(),
                    data: d,
                });
                Ok(true)
            })
            .map_err(|e| bad(&e))?;
            if let Some(e) = err {
                return Err(e);
            }
        }
    }
    Ok((k, out))
}

/// Files that go with a ROM and are never what a patch is for (not `.md`:
/// that is a Mega Drive ROM as often as a text).
const SIDE: &[&str] = &[
    "txt", "nfo", "diz", "htm", "html", "url", "pdf", "jpg", "jpeg", "png", "gif", "bmp", "webp",
    "xml", "dat", "sfv", "md5", "sha1", "crc", "log", "ini", "cfg", "m3u", "cue", "gdi", "ccd",
    "sub", "rtf", "doc", "ips", "ups", "bps", "ppf", "xdelta", "vcdiff",
];

/// The files in the archive a patch may be for (those that are not texts,
/// pictures, sheets or patches), by their place in `members`.
pub fn rom_candidates(members: &[Member]) -> Vec<usize> {
    members
        .iter()
        .enumerate()
        .filter(|(_, m)| {
            let ext = Path::new(&m.name)
                .extension()
                .map(|e| e.to_string_lossy().to_ascii_lowercase())
                .unwrap_or_default();
            !m.data.is_empty() && !SIDE.contains(&ext.as_str())
        })
        .map(|(i, _)| i)
        .collect()
}

/// Writes `members` into a new zip (deflate, the best level, one fixed
/// date), 7z, or RAR (only with the user's RAR program, `rar`) at `path`, which must not exist, then reads it back whole:
/// it counts only when it holds the same files with the same bytes. On any
/// error nothing is left at `path`. Errors: `patchExists`,
/// `patchArchiveWrite: detail`, `patchArchiveVerify`.
pub fn write(
    path: &Path,
    kind: Kind,
    members: &[Member],
    rar: Option<&Path>,
) -> Result<(), String> {
    if path.exists() {
        return Err("patchExists".into());
    }
    let made = write_raw(path, kind, members, rar).map_err(|e| format!("patchArchiveWrite: {e}"));
    let checked = made.and_then(|()| match read_all(path, u64::MAX) {
        Ok((_, back)) if back == members => Ok(()),
        _ => Err("patchArchiveVerify".to_string()),
    });
    if checked.is_err() {
        let _ = std::fs::remove_file(path);
    }
    checked
}

fn write_raw(
    path: &Path,
    kind: Kind,
    members: &[Member],
    rar: Option<&Path>,
) -> Result<(), String> {
    match kind {
        Kind::Zip => {
            let file = File::create_new(path).map_err(|e| e.to_string())?;
            let mut z = zip::ZipWriter::new(std::io::BufWriter::new(file));
            for m in members {
                let opts = zip::write::SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Deflated)
                    .compression_level(Some(9))
                    .last_modified_time(super::pack::fixed_date())
                    .unix_permissions(0o644)
                    .large_file(m.data.len() as u64 >= u64::from(u32::MAX));
                z.start_file(m.name.as_str(), opts)
                    .map_err(|e| e.to_string())?;
                z.write_all(&m.data).map_err(|e| e.to_string())?;
            }
            let mut out = z.finish().map_err(|e| e.to_string())?;
            out.flush().map_err(|e| e.to_string())?;
            out.get_ref().sync_all().map_err(|e| e.to_string())
        }
        Kind::SevenZ => {
            File::create_new(path).map_err(|e| e.to_string())?;
            let mut w = sevenz_rust2::ArchiveWriter::create(path).map_err(|e| e.to_string())?;
            for m in members {
                w.push_archive_entry(
                    sevenz_rust2::ArchiveEntry::new_file(&m.name),
                    Some(m.data.as_slice()),
                )
                .map_err(|e| e.to_string())?;
            }
            w.finish().map_err(|e| e.to_string())?;
            Ok(())
        }
        Kind::Rar => match rar {
            Some(exe) => {
                let files: Vec<(&str, &[u8])> = members
                    .iter()
                    .map(|m| (m.name.as_str(), m.data.as_slice()))
                    .collect();
                super::rartool::write(exe, path, &files)
            }
            None => Err("RAR is written only with a RAR program".into()),
        },
    }
}

/// `name` with ` (tag)` put before its extension, in the same folder
/// inside the archive (`dir/Game.sfc`, ` (fix)` → `dir/Game (fix).sfc`).
pub fn tagged(name: &str, tags: &str) -> String {
    let (dir, file) = name.rsplit_once('/').map_or(("", name), |(d, f)| (d, f));
    let (stem, ext) = match file.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s, format!(".{e}")),
        _ => (file, String::new()),
    };
    let file = format!("{stem}{tags}{ext}");
    if dir.is_empty() {
        file
    } else {
        format!("{dir}/{file}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn members() -> Vec<Member> {
        vec![
            Member {
                name: "Game.sfc".into(),
                data: (0..70_000u32).map(|i| (i * 7 % 251) as u8).collect(),
            },
            Member {
                name: "docs/read me.txt".into(),
                data: b"hello".to_vec(),
            },
        ]
    }

    #[test]
    fn zip_and_7z_are_written_read_back_and_never_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        for (k, ext) in [(Kind::Zip, "zip"), (Kind::SevenZ, "7z")] {
            let p = dir.path().join(format!("a.{ext}"));
            write(&p, k, &members(), None).unwrap();
            assert_eq!(kind(&p), Some(k));
            assert_eq!(read_all(&p, 1 << 30).unwrap(), (k, members()));
            assert_eq!(read_all(&p, 100).unwrap_err(), "patchTooBig");
            let before = std::fs::read(&p).unwrap();
            assert!(write(&p, k, &members(), None).is_err());
            assert_eq!(
                std::fs::read(&p).unwrap(),
                before,
                "an existing file is kept"
            );
        }
        assert!(write(&dir.path().join("a.rar"), Kind::Rar, &members(), None).is_err());
        assert!(!dir.path().join("a.rar").exists());
        // With a RAR program, when this machine has one.
        if let Some((exe, _)) = super::super::rartool::find("") {
            let p = dir.path().join("b.rar");
            write(&p, Kind::Rar, &members(), Some(&exe)).unwrap();
            assert_eq!(read_all(&p, 1 << 30).unwrap(), (Kind::Rar, members()));
            let leftovers: Vec<_> = std::fs::read_dir(dir.path())
                .unwrap()
                .filter_map(|e| e.ok())
                .filter(|e| e.file_name().to_string_lossy().contains("renome"))
                .collect();
            assert!(leftovers.is_empty(), "the work folder is taken away");
        }
    }

    #[test]
    fn the_rom_is_told_from_the_files_that_go_with_it() {
        let mut m = members();
        assert_eq!(rom_candidates(&m), vec![0]);
        m.push(Member {
            name: "Game (fix).ips".into(),
            data: b"PATCHEOF".to_vec(),
        });
        m.push(Member {
            name: "Sonic.md".into(),
            data: vec![2],
        });
        m.push(Member {
            name: "Other.smc".into(),
            data: vec![1],
        });
        assert_eq!(rom_candidates(&m), vec![0, 3, 4]);
    }

    #[test]
    fn tags_go_before_the_extension() {
        assert_eq!(tagged("Game.sfc", " (a) (b)"), "Game (a) (b).sfc");
        assert_eq!(tagged("d/e/Game.v1.sfc", " (a)"), "d/e/Game.v1 (a).sfc");
        assert_eq!(tagged("README", " (a)"), "README (a)");
        assert_eq!(tagged(".hidden", " (a)"), ".hidden (a)");
    }
}
