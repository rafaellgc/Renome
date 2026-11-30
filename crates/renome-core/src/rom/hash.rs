//! Reading files to hash them: loose files and the files inside zip, 7z
//! and RAR archives, several at a time, with the results kept between
//! runs while a file's size and date stay the same.
//!
//! Only what can match is read: a file whose size no DAT item has is not
//! opened. CRC-32 is always worked out; MD5 and SHA-1 only when asked
//! (a DAT that lists them alone, or two items the CRC cannot tell apart).

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use md5::Md5;
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};

use super::dat::{from_hex, hex};
use crate::sync::MutexExt;

const CHUNK: usize = 1 << 20;

/// What a file's bytes are, as the DATs write them down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hashes {
    pub size: u64,
    pub crc32: u32,
    pub md5: Option<[u8; 16]>,
    pub sha1: Option<[u8; 20]>,
}

impl Hashes {
    pub fn strong(&self) -> bool {
        self.md5.is_some() && self.sha1.is_some()
    }
}

/// A file inside a container (the container itself, for a loose file,
/// named `""`).
#[derive(Debug, Clone, PartialEq)]
pub struct Inner {
    pub name: String,
    pub size: u64,
    /// `None`: not read (its size matches nothing) or unreadable.
    pub hashes: Option<Hashes>,
    /// For a loose file that starts with a header the DATs do not count
    /// (see [`super::headers`]): its length and the hashes of what follows.
    pub headerless: Option<(usize, Hashes)>,
    pub unreadable: bool,
}

/// One file of the folders given, and what is in it.
#[derive(Debug, Clone, PartialEq)]
pub struct Container {
    pub path: PathBuf,
    pub size: u64,
    pub archive: bool,
    pub inners: Vec<Inner>,
    /// The archive could not be opened (its inside is unknown).
    pub broken: bool,
    /// Which header rules the person added were used (0: none).
    pub rules: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Archive {
    Zip,
    SevenZ,
    Rar,
}

/// The kind of archive the extension says (`.zip`, `.7z`, `.rar`).
fn archive_by_extension(path: &Path) -> Option<Archive> {
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "zip" => Some(Archive::Zip),
        "7z" => Some(Archive::SevenZ),
        "rar" => Some(Archive::Rar),
        _ => None,
    }
}

/// The kind of archive the first bytes of the file say.
fn archive_by_signature(path: &Path) -> Option<Archive> {
    let mut head = [0u8; 8];
    let n = File::open(path).and_then(|mut f| f.read(&mut head)).ok()?;
    let head = &head[..n];
    if head.starts_with(b"PK\x03\x04") || head.starts_with(b"PK\x05\x06") {
        Some(Archive::Zip)
    } else if head.starts_with(&[b'7', b'z', 0xBC, 0xAF, 0x27, 0x1C]) {
        Some(Archive::SevenZ)
    } else if head.starts_with(b"Rar!\x1A\x07") {
        Some(Archive::Rar)
    } else {
        None
    }
}

/// The kind of archive a file is: what its first bytes say, so a `.zip`
/// that is a 7z, or an archive with another extension (`.dat`, none), is
/// read as what it is; else what the extension says.
fn archive_of(path: &Path) -> Option<Archive> {
    archive_by_signature(path).or_else(|| archive_by_extension(path))
}

/// Whether the file is one `examine` opens as an archive.
pub fn is_archive(path: &Path) -> bool {
    archive_of(path).is_some()
}

/// Hashes `r` to its end: `None` when `tick` (given the bytes just read)
/// said to stop.
pub fn hash_stream(
    r: &mut dyn Read,
    strong: bool,
    tick: &dyn Fn(u64) -> bool,
) -> std::io::Result<Option<Hashes>> {
    let mut crc = crc32fast::Hasher::new();
    let (mut md5, mut sha1) = (Md5::new(), Sha1::new());
    let mut size = 0u64;
    let mut buf = vec![0u8; CHUNK];
    loop {
        let n = r.read(&mut buf)?;
        if n == 0 {
            break;
        }
        crc.update(&buf[..n]);
        if strong {
            md5.update(&buf[..n]);
            sha1.update(&buf[..n]);
        }
        size += n as u64;
        if !tick(n as u64) {
            return Ok(None);
        }
    }
    Ok(Some(Hashes {
        size,
        crc32: crc.finalize(),
        md5: strong.then(|| md5.finalize().into()),
        sha1: strong.then(|| sha1.finalize().into()),
    }))
}

/// What is in the file at `path` and the hashes of what `wanted` (given a
/// size) says can match. `None` when stopped.
pub fn examine(
    path: &Path,
    wanted: &dyn Fn(u64) -> bool,
    strong: bool,
    tick: &dyn Fn(u64) -> bool,
) -> Option<Container> {
    examine_with(
        path,
        wanted,
        strong,
        &super::headers::Rules::default(),
        tick,
    )
}

/// [`examine`], with the header rules the person added.
pub fn examine_with(
    path: &Path,
    wanted: &dyn Fn(u64) -> bool,
    strong: bool,
    rules: &super::headers::Rules,
    tick: &dyn Fn(u64) -> bool,
) -> Option<Container> {
    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let mut c = Container {
        path: path.to_path_buf(),
        size,
        archive: false,
        inners: Vec::new(),
        broken: false,
        rules: rules.fingerprint(),
    };
    if let Some(kind) = archive_of(path) {
        c.archive = true;
        let done = match kind {
            Archive::Zip => zip_inners(path, wanted, strong, tick, &mut c),
            Archive::SevenZ => sevenz_inners(path, wanted, strong, tick, &mut c),
            Archive::Rar => rar_inners(path, wanted, strong, tick, &mut c),
        };
        match done {
            Ok(true) => return Some(c),
            Ok(false) => return None,
            Err(_) if archive_by_extension(path).is_some() => {
                c.broken = true;
                return Some(c);
            }
            // It only looked like an archive (its first bytes): it is a
            // file like the others.
            Err(_) => {
                c.archive = false;
                c.inners.clear();
            }
        }
    }
    let mut inner = Inner {
        name: String::new(),
        size,
        hashes: None,
        headerless: None,
        unreadable: false,
    };
    let is_chd = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("chd"));
    if is_chd {
        // A disk image: the hash the DATs list is in its header.
        match super::chd::read(path) {
            Ok(i) => {
                inner.hashes = Some(Hashes {
                    size,
                    crc32: 0,
                    md5: i.md5,
                    sha1: Some(i.sha1),
                });
            }
            Err(super::chd::Fault::NotChd) => {}
            Err(super::chd::Fault::Unsupported(_)) => inner.unreadable = true,
        }
    }
    if wanted(size) && inner.hashes.is_none() && !inner.unreadable {
        match File::open(path).and_then(|f| hash_stream(&mut BufReader::new(f), strong, tick)) {
            Ok(Some(h)) => inner.hashes = Some(h),
            Ok(None) => return None,
            Err(_) => inner.unreadable = true,
        }
    }
    // A header the DATs do not count: the file may be what follows it.
    if let Some(skip) = loose_header(path, size, rules)
        && wanted(size - skip as u64)
    {
        match File::open(path).and_then(|mut f| {
            use std::io::Seek;
            f.seek(std::io::SeekFrom::Start(skip as u64))?;
            hash_stream(&mut BufReader::new(f), strong, tick)
        }) {
            Ok(Some(h)) => inner.headerless = Some((skip, h)),
            Ok(None) => return None,
            Err(_) => inner.unreadable = true,
        }
    }
    c.inners.push(inner);
    Some(c)
}

/// The length of the header the file at `path` starts with, if any.
fn loose_header(path: &Path, size: u64, rules: &super::headers::Rules) -> Option<usize> {
    let mut head = vec![0u8; super::headers::PEEK.min(size as usize)];
    File::open(path)
        .and_then(|mut f| f.read_exact(&mut head))
        .ok()?;
    rules.header_len(&head, size).filter(|n| (*n as u64) < size)
}

/// An inner file read through `r` (or only listed).
fn inner_of(
    name: String,
    size: u64,
    r: Option<&mut dyn Read>,
    strong: bool,
    tick: &dyn Fn(u64) -> bool,
) -> Result<Option<Inner>, ()> {
    let mut inner = Inner {
        name,
        size,
        hashes: None,
        headerless: None,
        unreadable: false,
    };
    if let Some(r) = r {
        match hash_stream(r, strong, tick) {
            Ok(Some(h)) => inner.hashes = Some(h),
            Ok(None) => return Ok(None),
            Err(_) => inner.unreadable = true,
        }
    }
    Ok(Some(inner))
}

fn zip_inners(
    path: &Path,
    wanted: &dyn Fn(u64) -> bool,
    strong: bool,
    tick: &dyn Fn(u64) -> bool,
    c: &mut Container,
) -> Result<bool, String> {
    let f = File::open(path).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(BufReader::new(f)).map_err(|e| e.to_string())?;
    for i in 0..z.len() {
        // The header says the size and the CRC without unpacking.
        let (name, size, crc, dir) = {
            let e = z.by_index_raw(i).map_err(|e| e.to_string())?;
            (
                e.name().map(|n| n.into_owned()).unwrap_or_default(),
                e.size(),
                e.crc32(),
                e.is_dir(),
            )
        };
        if dir || name.ends_with('/') {
            continue;
        }
        let mut inner = Inner {
            name,
            size,
            hashes: None,
            headerless: None,
            unreadable: false,
        };
        if wanted(size) {
            if strong {
                match z.by_index(i) {
                    Ok(mut e) => match hash_stream(&mut e, true, tick) {
                        Ok(Some(h)) => inner.hashes = Some(h),
                        Ok(None) => return Ok(false),
                        Err(_) => inner.unreadable = true,
                    },
                    Err(_) => inner.unreadable = true,
                }
            } else {
                inner.hashes = Some(Hashes {
                    size,
                    crc32: crc,
                    md5: None,
                    sha1: None,
                });
            }
        }
        c.inners.push(inner);
        if !tick(0) {
            return Ok(false);
        }
    }
    Ok(true)
}

fn sevenz_inners(
    path: &Path,
    wanted: &dyn Fn(u64) -> bool,
    strong: bool,
    tick: &dyn Fn(u64) -> bool,
    c: &mut Container,
) -> Result<bool, String> {
    let mut reader = sevenz_rust2::ArchiveReader::open(path, sevenz_rust2::Password::empty())
        .map_err(|e| e.to_string())?;
    let mut stopped = false;
    reader
        .for_each_entries(|entry, data| {
            if entry.is_directory() {
                return Ok(true);
            }
            let size = entry.size();
            let r: Option<&mut dyn Read> = wanted(size).then_some(data);
            match inner_of(entry.name().to_string(), size, r, strong, tick) {
                Ok(Some(i)) => {
                    c.inners.push(i);
                    Ok(true)
                }
                _ => {
                    stopped = true;
                    Ok(false)
                }
            }
        })
        .map_err(|e| e.to_string())?;
    Ok(!stopped)
}

fn rar_inners(
    path: &Path,
    wanted: &dyn Fn(u64) -> bool,
    strong: bool,
    tick: &dyn Fn(u64) -> bool,
    c: &mut Container,
) -> Result<bool, String> {
    let mut stopped = false;
    renome_archive::read(path, |e, data| {
        if e.dir || e.other {
            return Ok(true);
        }
        let size = e.size.unwrap_or(0);
        let r: Option<&mut dyn Read> = (wanted(size) && !e.encrypted).then_some(data);
        match inner_of(e.name.clone(), size, r, strong, tick) {
            Ok(Some(mut i)) => {
                i.unreadable |= e.encrypted;
                c.inners.push(i);
                Ok(true)
            }
            _ => {
                stopped = true;
                Ok(false)
            }
        }
    })?;
    Ok(!stopped)
}

// ------------------------------------------------------------------ cache

/// What identifies a file's content on disk without reading it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Stamp {
    size: u64,
    secs: i64,
    nanos: u32,
}

fn stamp_of(path: &Path) -> Option<Stamp> {
    let m = std::fs::metadata(path).ok()?;
    let d = m.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some(Stamp {
        size: m.len(),
        secs: d.as_secs() as i64,
        nanos: d.subsec_nanos(),
    })
}

#[derive(Clone, Serialize, Deserialize)]
struct SavedHashes {
    size: u64,
    crc32: u32,
    md5: Option<String>,
    sha1: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
struct SavedInner {
    name: String,
    size: u64,
    hashes: Option<SavedHashes>,
    #[serde(default)]
    headerless: Option<(usize, SavedHashes)>,
    unreadable: bool,
}

#[derive(Clone, Serialize, Deserialize)]
struct SavedContainer {
    /// Made by a reader that looked for headers (older entries did not).
    #[serde(default)]
    headers: bool,
    /// Which header rules the person had added then (0: none).
    #[serde(default)]
    rules: u64,
    stamp: Stamp,
    archive: bool,
    broken: bool,
    inners: Vec<SavedInner>,
}

/// The hashes kept between runs, in a file of the program's cache folder.
#[derive(Default)]
pub struct HashStore {
    file: Option<PathBuf>,
    map: Mutex<HashMap<String, SavedContainer>>,
    dirty: AtomicBool,
}

impl HashStore {
    /// A store that is not kept anywhere.
    pub fn memory() -> HashStore {
        HashStore::default()
    }

    /// The store kept in `file`; what cannot be read is as if empty.
    pub fn open(file: &Path) -> HashStore {
        let map = std::fs::read(file)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        HashStore {
            file: Some(file.to_path_buf()),
            map: Mutex::new(map),
            dirty: AtomicBool::new(false),
        }
    }

    pub fn save(&self) {
        let Some(file) = &self.file else { return };
        if !self.dirty.swap(false, Ordering::Relaxed) {
            return;
        }
        let Ok(bytes) = serde_json::to_vec(&*self.map.locked()) else {
            return;
        };
        if let Some(dir) = file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let tmp = file.with_extension("tmp");
        if std::fs::write(&tmp, bytes).is_ok() {
            let _ = std::fs::rename(&tmp, file);
        }
    }

    /// What was kept for a file that was renamed (or copied) stays its own
    /// under the new name, as long as the file is as it was: a renaming
    /// does not make the next scan read everything again.
    pub fn follow(&self, done: &[crate::apply::Operation]) {
        let mut map = self.map.locked();
        for op in done {
            let (Some(from), Some(to)) = (op.from.to_str(), op.to.to_str()) else {
                continue;
            };
            let Some(now) = stamp_of(&op.to) else {
                continue;
            };
            let Some(old) = map.get(from).filter(|s| s.stamp == now).cloned() else {
                continue;
            };
            map.insert(to.to_string(), old);
            if !op.copy {
                map.remove(from);
            }
            self.dirty.store(true, Ordering::Relaxed);
        }
    }

    /// How many files are kept.
    pub fn len(&self) -> usize {
        self.map.locked().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// What was kept for a file whose size and date are still as they were,
    /// whatever was wanted when it was kept.
    pub fn recorded(&self, path: &Path) -> Option<Container> {
        self.get(path, &|_| false, false, None)
    }

    /// What was kept, when it was kept under the same added header rules
    /// as `rules` (`None`: whichever).
    fn get(
        &self,
        path: &Path,
        wanted: &dyn Fn(u64) -> bool,
        strong: bool,
        rules: Option<&super::headers::Rules>,
    ) -> Option<Container> {
        let stamp = stamp_of(path)?;
        let map = self.map.locked();
        let s = map.get(path.to_str()?)?;
        if s.stamp != stamp
            || (!s.archive && (!s.headers || rules.is_some_and(|r| s.rules != r.fingerprint())))
        {
            return None;
        }
        let mut inners = Vec::new();
        for i in &s.inners {
            let hashes = i.hashes.as_ref().map(|h| Hashes {
                size: h.size,
                crc32: h.crc32,
                md5: h.md5.as_deref().and_then(from_hex::<16>),
                sha1: h.sha1.as_deref().and_then(from_hex::<20>),
            });
            // What is wanted now must have been read, as strongly as now.
            if wanted(i.size) && !i.unreadable && !s.broken {
                match hashes {
                    None => return None,
                    Some(h) if strong && !h.strong() => return None,
                    Some(_) => {}
                }
            }
            // A header the DATs do not count, read as strongly as now.
            let headerless = i.headerless.as_ref().map(|(n, h)| {
                (
                    *n,
                    Hashes {
                        size: h.size,
                        crc32: h.crc32,
                        md5: h.md5.as_deref().and_then(from_hex::<16>),
                        sha1: h.sha1.as_deref().and_then(from_hex::<20>),
                    },
                )
            });
            if let Some((n, h)) = &headerless
                && (strong && !h.strong() || !wanted(i.size - *n as u64))
            {
                return None;
            }
            // A header whose rest is wanted now, and was not looked at before.
            if headerless.is_none()
                && !s.archive
                && loose_header(
                    path,
                    i.size,
                    rules.unwrap_or(&super::headers::Rules::default()),
                )
                .is_some_and(|n| wanted(i.size - n as u64))
            {
                return None;
            }
            inners.push(Inner {
                name: i.name.clone(),
                size: i.size,
                hashes,
                headerless,
                unreadable: i.unreadable,
            });
        }
        Some(Container {
            path: path.to_path_buf(),
            size: stamp.size,
            archive: s.archive,
            inners,
            broken: s.broken,
            rules: s.rules,
        })
    }

    /// Keeps what was read of a file (as it is now on disk).
    pub fn put(&self, c: &Container) {
        let (Some(stamp), Some(key)) = (stamp_of(&c.path), c.path.to_str()) else {
            return;
        };
        let inners = c
            .inners
            .iter()
            .map(|i| SavedInner {
                name: i.name.clone(),
                size: i.size,
                hashes: i.hashes.map(|h| SavedHashes {
                    size: h.size,
                    crc32: h.crc32,
                    md5: h.md5.map(|b| hex(&b)),
                    sha1: h.sha1.map(|b| hex(&b)),
                }),
                headerless: i.headerless.map(|(n, h)| {
                    (
                        n,
                        SavedHashes {
                            size: h.size,
                            crc32: h.crc32,
                            md5: h.md5.map(|b| hex(&b)),
                            sha1: h.sha1.map(|b| hex(&b)),
                        },
                    )
                }),
                unreadable: i.unreadable,
            })
            .collect();
        self.map.locked().insert(
            key.to_string(),
            SavedContainer {
                headers: true,
                rules: c.rules,
                stamp,
                archive: c.archive,
                broken: c.broken,
                inners,
            },
        );
        self.dirty.store(true, Ordering::Relaxed);
    }
}

// --------------------------------------------------------------- the pool

/// How the files are examined.
pub struct Reading<'a> {
    pub wanted: &'a (dyn Fn(u64) -> bool + Sync),
    pub strong: bool,
    pub threads: usize,
    /// Ignore what the store has kept (it is written anew).
    pub fresh: bool,
    /// The header rules the person added.
    pub rules: &'a super::headers::Rules,
    /// Spare the computer: one file at a time, at a lower priority.
    pub gentle: bool,
}

/// Asks the system to give the calling thread less of the processor than
/// the programs the person is using.
fn lower_priority() {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    // SAFETY: `setpriority` only changes the niceness of the calling thread.
    unsafe {
        libc::setpriority(libc::PRIO_PROCESS, 0, 10);
    }
}

/// Examines `paths` with a few threads at a time. `progress` gets the
/// bytes read and the bytes to read about every tenth of a second.
/// `None` when `cancelled` said to stop.
pub fn examine_all(
    paths: &[PathBuf],
    how: &Reading,
    store: &HashStore,
    progress: &mut dyn FnMut(u64, u64),
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Option<Vec<Container>> {
    let total: u64 = paths
        .iter()
        .filter_map(|p| std::fs::metadata(p).ok())
        .map(|m| m.len())
        .sum();
    let done = AtomicU64::new(0);
    let next = AtomicUsize::new(0);
    let finished = AtomicUsize::new(0);
    let out: Mutex<Vec<Option<Container>>> = Mutex::new(vec![None; paths.len()]);
    let stopped = Arc::new(AtomicBool::new(false));
    let threads = if how.gentle {
        1
    } else {
        how.threads.clamp(1, 16)
    }
    .min(paths.len().max(1));
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                if how.gentle {
                    lower_priority();
                }
                let tick = |n: u64| {
                    done.fetch_add(n, Ordering::Relaxed);
                    !cancelled() && !stopped.load(Ordering::Relaxed)
                };
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= paths.len() || !tick(0) {
                        break;
                    }
                    let p = &paths[i];
                    let kept = (!how.fresh)
                        .then(|| store.get(p, how.wanted, how.strong, Some(how.rules)))
                        .flatten();
                    let c = match kept {
                        Some(c) => {
                            done.fetch_add(c.size, Ordering::Relaxed);
                            Some(c)
                        }
                        None => {
                            let c = examine_with(p, how.wanted, how.strong, how.rules, &tick);
                            if let Some(c) = &c {
                                store.put(c);
                            }
                            c
                        }
                    };
                    match c {
                        Some(c) => out.locked()[i] = Some(c),
                        None => {
                            stopped.store(true, Ordering::Relaxed);
                            break;
                        }
                    }
                }
                finished.fetch_add(1, Ordering::Relaxed);
            });
        }
        while finished.load(Ordering::Relaxed) < threads {
            progress(done.load(Ordering::Relaxed).min(total), total);
            std::thread::sleep(Duration::from_millis(80));
        }
    });
    if stopped.load(Ordering::Relaxed) || cancelled() {
        return None;
    }
    progress(total, total);
    store.save();
    Some(
        out.into_inner()
            .unwrap_or_default()
            .into_iter()
            .flatten()
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn tempfile(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
        let p = dir.join(name);
        std::fs::write(&p, bytes).unwrap();
        p
    }

    #[test]
    fn known_hashes_of_a_small_stream() {
        let h = hash_stream(&mut &b"abc"[..], true, &|_| true)
            .unwrap()
            .unwrap();
        assert_eq!(h.size, 3);
        assert_eq!(h.crc32, 0x3524_41C2);
        assert_eq!(hex(&h.md5.unwrap()), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(
            hex(&h.sha1.unwrap()),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        let weak = hash_stream(&mut &b"abc"[..], false, &|_| true)
            .unwrap()
            .unwrap();
        assert!(weak.md5.is_none() && weak.sha1.is_none());
        assert!(
            hash_stream(&mut &b"abc"[..], false, &|_| false)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn only_what_can_match_is_read() {
        let d = tempfile::tempdir().unwrap();
        let a = tempfile(d.path(), "a.bin", b"abc");
        let b = tempfile(d.path(), "b.bin", b"abcdef");
        let store = HashStore::memory();
        let how = Reading {
            wanted: &|s| s == 3,
            strong: false,
            threads: 2,
            fresh: false,
            rules: &crate::rom::headers::Rules::default(),
            gentle: false,
        };
        let got = examine_all(&[a, b], &how, &store, &mut |_, _| {}, &|| false).unwrap();
        assert_eq!(got[0].inners[0].hashes.unwrap().crc32, 0x3524_41C2);
        assert!(
            got[1].inners[0].hashes.is_none(),
            "its size matches nothing"
        );
        assert_eq!(got[1].inners[0].size, 6);
    }

    #[test]
    fn a_zip_is_read_by_its_header_and_by_content() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("s.zip");
        let mut z = zip::ZipWriter::new(File::create(&p).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        z.start_file("one.bin", o).unwrap();
        z.write_all(b"abc").unwrap();
        z.add_directory("dir/", o).unwrap();
        z.start_file("dir/two.bin", o).unwrap();
        z.write_all(b"abcdef").unwrap();
        z.finish().unwrap();
        let tick = |_: u64| true;
        let c = examine(&p, &|_| true, false, &tick).unwrap();
        assert!(c.archive && !c.broken);
        assert_eq!(c.inners.len(), 2);
        assert_eq!(c.inners[0].hashes.unwrap().crc32, 0x3524_41C2);
        assert!(c.inners[0].hashes.unwrap().md5.is_none());
        let s = examine(&p, &|_| true, true, &tick).unwrap();
        assert_eq!(
            hex(&s.inners[0].hashes.unwrap().sha1.unwrap()),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        // A zip that is not one is broken, not a panic.
        let bad = tempfile(d.path(), "bad.zip", b"not a zip");
        assert!(examine(&bad, &|_| true, false, &tick).unwrap().broken);
    }

    #[test]
    fn the_store_is_kept_and_follows_the_file() {
        let d = tempfile::tempdir().unwrap();
        let a = tempfile(d.path(), "a.bin", b"abc");
        let file = d.path().join("cache").join("h.json");
        let how = Reading {
            wanted: &|_| true,
            strong: false,
            threads: 1,
            fresh: false,
            rules: &crate::rom::headers::Rules::default(),
            gentle: false,
        };
        let store = HashStore::open(&file);
        examine_all(
            std::slice::from_ref(&a),
            &how,
            &store,
            &mut |_, _| {},
            &|| false,
        )
        .unwrap();
        assert!(file.exists());
        let again = HashStore::open(&file);
        assert_eq!(again.len(), 1);
        assert!(again.get(&a, &|_| true, false, None).is_some());
        // Needing MD5 and SHA-1 now, what was kept is not enough.
        assert!(again.get(&a, &|_| true, true, None).is_none());
        // The file changed: nothing kept for it.
        std::fs::write(&a, b"abcd").unwrap();
        assert!(again.get(&a, &|_| true, false, None).is_none());
    }

    #[test]
    fn a_renamed_file_keeps_what_was_read() {
        let d = tempfile::tempdir().unwrap();
        let a = tempfile(d.path(), "a.bin", b"abc");
        let b = d.path().join("renamed.bin");
        let store = HashStore::memory();
        let how = Reading {
            wanted: &|_| true,
            strong: false,
            threads: 1,
            fresh: false,
            rules: &crate::rom::headers::Rules::default(),
            gentle: false,
        };
        examine_all(
            std::slice::from_ref(&a),
            &how,
            &store,
            &mut |_, _| {},
            &|| false,
        )
        .unwrap();
        std::fs::rename(&a, &b).unwrap();
        assert!(store.get(&b, &|_| true, false, None).is_none());
        let op = crate::apply::Operation {
            from: a.clone(),
            to: b.clone(),
            copy: false,
            within: None,
        };
        store.follow(&[op]);
        assert!(store.get(&b, &|_| true, false, None).is_some());
        assert_eq!(store.len(), 1, "the old name is gone");
        // A file changed since is not followed.
        let c = tempfile(d.path(), "c.bin", b"abcd");
        std::fs::write(&c, b"abcd").unwrap();
        examine_all(
            std::slice::from_ref(&c),
            &how,
            &store,
            &mut |_, _| {},
            &|| false,
        )
        .unwrap();
        std::fs::write(&c, b"xyz!!").unwrap();
        let e = d.path().join("e.bin");
        std::fs::rename(&c, &e).unwrap();
        store.follow(&[crate::apply::Operation {
            from: c,
            to: e.clone(),
            copy: false,
            within: None,
        }]);
        assert!(store.get(&e, &|_| true, false, None).is_none());
    }

    #[test]
    fn stopping_returns_nothing() {
        let d = tempfile::tempdir().unwrap();
        let a = tempfile(d.path(), "a.bin", b"abc");
        let how = Reading {
            wanted: &|_| true,
            strong: false,
            threads: 1,
            fresh: false,
            rules: &crate::rom::headers::Rules::default(),
            gentle: false,
        };
        let r = examine_all(&[a], &how, &HashStore::memory(), &mut |_, _| {}, &|| true);
        assert!(r.is_none());
    }
}
