//! A game's files made into one zip, and taken out again by the undo.
//!
//! The zip is written the same way every time (the files in a fixed
//! order, one fixed date, the best deflate level, no extra fields), so
//! the same game always gives the same bytes. How close that is to the
//! canonical zips of the preservation scene depends on what the `zip`
//! crate allows; it is not claimed to be identical to them.
//!
//! The originals are not touched until the zip is written, read back
//! whole and found to hold what was put in. Then [`finish`] takes them
//! away, after the History has the record to undo it with [`unpack`].

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// A file to put in: where it is and the name it has in the zip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub path: PathBuf,
    pub name: String,
}

/// A file that went into a zip, as it was (to put it back).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Member {
    /// Where it was (and is put back).
    pub path: PathBuf,
    /// Its name in the zip.
    pub name: String,
    pub size: u64,
    pub crc32: u32,
    /// Its change date: seconds and nanoseconds since 1970.
    pub modified: Option<(i64, u32)>,
}

/// A zip made, with what went into it: the record the History keeps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Packed {
    pub zip: PathBuf,
    /// The zip as it was left, to tell whether it changed since.
    pub zip_size: u64,
    pub zip_modified: Option<(i64, u32)>,
    pub members: Vec<Member>,
}

const CHUNK: usize = 256 * 1024;

fn stamp(t: SystemTime) -> Option<(i64, u32)> {
    let d = t.duration_since(UNIX_EPOCH).ok()?;
    Some((d.as_secs() as i64, d.subsec_nanos()))
}

fn modified(path: &Path) -> Option<(i64, u32)> {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(stamp)
}

/// The zip's name while it is written.
fn part_of(zip: &Path) -> PathBuf {
    let mut name = zip.file_name().unwrap_or_default().to_os_string();
    name.push(".renome-part");
    zip.with_file_name(name)
}

/// Makes `zip` of `sources` (text keys of errors: `romPackExists`,
/// `romPackVerify`, `romPackNothing`); `Ok(None)` when `cancelled` said to
/// stop (nothing is left behind). The sources stay where they are.
pub fn pack(
    zip: &Path,
    sources: &[Source],
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<Option<Packed>, String> {
    pack_as(zip, sources, false, cancelled)
}

/// [`pack`], with the files compressed with Zstandard when `zstd` (a
/// smaller and faster zip that fewer programs read).
pub fn pack_as(
    zip: &Path,
    sources: &[Source],
    zstd: bool,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<Option<Packed>, String> {
    if sources.is_empty() {
        return Err("romPackNothing".into());
    }
    if zip.exists() {
        return Err("romPackExists".into());
    }
    let mut sorted: Vec<&Source> = sources.iter().collect();
    sorted.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then(a.name.cmp(&b.name))
    });
    let part = part_of(zip);
    let result = write(&part, &sorted, zstd, cancelled);
    let members = match result {
        Ok(Some(m)) => m,
        Ok(None) => {
            let _ = fs::remove_file(&part);
            return Ok(None);
        }
        Err(e) => {
            let _ = fs::remove_file(&part);
            return Err(e);
        }
    };
    if let Err(e) = verify(&part, &members) {
        let _ = fs::remove_file(&part);
        return Err(e);
    }
    if zip.exists() || fs::rename(&part, zip).is_err() {
        let _ = fs::remove_file(&part);
        return Err("romPackExists".into());
    }
    let meta = fs::metadata(zip).map_err(|e| e.to_string())?;
    Ok(Some(Packed {
        zip: zip.to_path_buf(),
        zip_size: meta.len(),
        zip_modified: modified(zip),
        members,
    }))
}

/// The same date for every file: what the zip format can say first among
/// those a scene archive uses (24 December 1996, 23:32:00).
pub(crate) fn fixed_date() -> zip::DateTime {
    zip::DateTime::from_date_and_time(1996, 12, 24, 23, 32, 0).unwrap_or_default()
}

fn write(
    part: &Path,
    sorted: &[&Source],
    zstd: bool,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<Option<Vec<Member>>, String> {
    let file = File::create(part).map_err(|e| e.to_string())?;
    let mut z = zip::ZipWriter::new(std::io::BufWriter::new(file));
    let mut members = Vec::new();
    let mut buf = vec![0u8; CHUNK];
    for s in sorted {
        let mut f = File::open(&s.path).map_err(|e| e.to_string())?;
        let meta = f.metadata().map_err(|e| e.to_string())?;
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(if zstd {
                zip::CompressionMethod::Zstd
            } else {
                zip::CompressionMethod::Deflated
            })
            .compression_level(Some(if zstd { 15 } else { 9 }))
            .last_modified_time(fixed_date())
            .unix_permissions(0o644)
            .large_file(meta.len() >= u64::from(u32::MAX));
        z.start_file(s.name.as_str(), opts)
            .map_err(|e| e.to_string())?;
        let mut crc = crc32fast::Hasher::new();
        let mut size = 0u64;
        loop {
            if cancelled() {
                return Ok(None);
            }
            let n = f.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            crc.update(&buf[..n]);
            z.write_all(&buf[..n]).map_err(|e| e.to_string())?;
            size += n as u64;
        }
        members.push(Member {
            path: s.path.clone(),
            name: s.name.clone(),
            size,
            crc32: crc.finalize(),
            modified: meta.modified().ok().and_then(stamp),
        });
    }
    let mut out = z.finish().map_err(|e| e.to_string())?;
    out.flush().map_err(|e| e.to_string())?;
    out.get_ref().sync_all().map_err(|e| e.to_string())?;
    Ok(Some(members))
}

/// The zip read whole: every file in it, its size and its check sum,
/// against what was put in.
fn verify(part: &Path, members: &[Member]) -> Result<(), String> {
    let bad = || "romPackVerify".to_string();
    let mut z = zip::ZipArchive::new(File::open(part).map_err(|_| bad())?).map_err(|_| bad())?;
    if z.len() != members.len() {
        return Err(bad());
    }
    let mut buf = vec![0u8; CHUNK];
    for m in members {
        let mut e = z.by_name(&m.name).map_err(|_| bad())?;
        if e.size() != m.size || e.crc32() != m.crc32 {
            return Err(bad());
        }
        // Read through: the reader checks the sum at the end.
        loop {
            match e.read(&mut buf) {
                Ok(0) => break,
                Ok(_) => {}
                Err(_) => return Err(bad()),
            }
        }
    }
    Ok(())
}

/// Takes the originals away once the zip is made (what could not be taken
/// stays; it is not lost). How many were taken.
pub fn finish(p: &Packed) -> usize {
    p.members
        .iter()
        .filter(|m| fs::remove_file(&m.path).is_ok())
        .count()
}

/// Whether a file is what the member was (by size and sum).
fn same(path: &Path, m: &Member) -> bool {
    let Ok(mut f) = File::open(path) else {
        return false;
    };
    if f.metadata().map(|x| x.len()).ok() != Some(m.size) {
        return false;
    }
    let mut crc = crc32fast::Hasher::new();
    let mut buf = vec![0u8; CHUNK];
    loop {
        match f.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => crc.update(&buf[..n]),
            Err(_) => return false,
        }
    }
    crc.finalize() == m.crc32
}

/// Puts the files back where they were and takes the zip away. Text keys
/// of errors: `romPackChanged` (the zip is not what was made),
/// `romPackTaken` (something else is where a file goes), `romPackVerify`.
/// Nothing is deleted unless every file is back.
pub fn unpack(p: &Packed) -> Result<(), String> {
    let meta = fs::metadata(&p.zip).map_err(|_| "romPackChanged".to_string())?;
    if meta.len() != p.zip_size || modified(&p.zip) != p.zip_modified {
        return Err("romPackChanged".into());
    }
    let mut z = zip::ZipArchive::new(File::open(&p.zip).map_err(|e| e.to_string())?)
        .map_err(|_| "romPackChanged".to_string())?;
    let mut buf = vec![0u8; CHUNK];
    for m in &p.members {
        // Already there (the undo of an interrupted pack): fine.
        if m.path.exists() {
            if same(&m.path, m) {
                continue;
            }
            return Err("romPackTaken".into());
        }
        let mut e = z
            .by_name(&m.name)
            .map_err(|_| "romPackChanged".to_string())?;
        if let Some(dir) = m.path.parent() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let part = part_of(&m.path);
        let mut out = File::create(&part).map_err(|e| e.to_string())?;
        let mut crc = crc32fast::Hasher::new();
        let mut size = 0u64;
        loop {
            let n = match e.read(&mut buf) {
                Ok(n) => n,
                Err(_) => {
                    let _ = fs::remove_file(&part);
                    return Err("romPackVerify".into());
                }
            };
            if n == 0 {
                break;
            }
            crc.update(&buf[..n]);
            size += n as u64;
            if out.write_all(&buf[..n]).is_err() {
                let _ = fs::remove_file(&part);
                return Err("romPackVerify".into());
            }
        }
        if size != m.size || crc.finalize() != m.crc32 {
            let _ = fs::remove_file(&part);
            return Err("romPackVerify".into());
        }
        if let Some((s, n)) = m.modified
            && let Ok(s) = u64::try_from(s)
        {
            let _ = out.set_modified(UNIX_EPOCH + Duration::new(s, n));
        }
        let _ = out.sync_all();
        drop(out);
        fs::rename(&part, &m.path).map_err(|e| {
            let _ = fs::remove_file(&part);
            e.to_string()
        })?;
    }
    drop(z);
    fs::remove_file(&p.zip).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make(dir: &Path, name: &str, data: &[u8]) -> Source {
        let p = dir.join(name);
        fs::write(&p, data).unwrap();
        Source {
            path: p,
            name: name.to_string(),
        }
    }

    #[test]
    fn same_bytes_every_time_and_back_again() {
        let d = tempfile::tempdir().unwrap();
        let a = make(d.path(), "b.rom", &[7u8; 5000]);
        let b = make(d.path(), "A.bin", b"hello hello hello");
        let one = d.path().join("one.zip");
        let two = d.path().join("two.zip");
        let p1 = pack(&one, &[a.clone(), b.clone()], &|| false)
            .unwrap()
            .unwrap();
        // The files were not touched, and the other order gives the same zip.
        assert!(a.path.exists() && b.path.exists());
        let p2 = pack(&two, &[b.clone(), a.clone()], &|| false)
            .unwrap()
            .unwrap();
        assert_eq!(fs::read(&one).unwrap(), fs::read(&two).unwrap());
        assert_eq!(p1.members.len(), 2);
        assert_eq!(p1.members[0].name, "A.bin", "in a fixed order");
        let _ = p2;
        // Taken away, then put back as they were.
        assert_eq!(finish(&p1), 2);
        assert!(!a.path.exists() && !b.path.exists());
        unpack(&p1).unwrap();
        assert_eq!(fs::read(&a.path).unwrap(), vec![7u8; 5000]);
        assert_eq!(fs::read(&b.path).unwrap(), b"hello hello hello");
        assert!(!one.exists(), "the zip goes once the files are back");
    }

    #[test]
    fn nothing_is_overwritten_or_left_behind() {
        let d = tempfile::tempdir().unwrap();
        let a = make(d.path(), "a.rom", b"abc");
        let z = d.path().join("g.zip");
        fs::write(&z, b"mine").unwrap();
        assert_eq!(
            pack(&z, std::slice::from_ref(&a), &|| false).unwrap_err(),
            "romPackExists"
        );
        assert_eq!(fs::read(&z).unwrap(), b"mine");
        fs::remove_file(&z).unwrap();
        // Stopped: no zip, no part.
        assert!(
            pack(&z, std::slice::from_ref(&a), &|| true)
                .unwrap()
                .is_none()
        );
        assert!(!z.exists() && !part_of(&z).exists());
        assert_eq!(pack(&z, &[], &|| false).unwrap_err(), "romPackNothing");
    }

    #[test]
    fn a_changed_zip_or_a_taken_place_is_not_undone() {
        let d = tempfile::tempdir().unwrap();
        let a = make(d.path(), "a.rom", b"abcabcabc");
        let z = d.path().join("g.zip");
        let p = pack(&z, std::slice::from_ref(&a), &|| false)
            .unwrap()
            .unwrap();
        finish(&p);
        // Something else took the place.
        fs::write(&a.path, b"other").unwrap();
        assert_eq!(unpack(&p).unwrap_err(), "romPackTaken");
        assert!(z.exists());
        fs::remove_file(&a.path).unwrap();
        // The zip changed.
        let mut f = fs::OpenOptions::new().append(true).open(&z).unwrap();
        f.write_all(b"x").unwrap();
        drop(f);
        assert_eq!(unpack(&p).unwrap_err(), "romPackChanged");
        assert!(!a.path.exists(), "nothing was put back from a changed zip");
    }
}
