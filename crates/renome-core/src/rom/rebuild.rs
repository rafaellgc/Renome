//! Rebuilding sets: files found anywhere in the folders given (loose, or
//! inside zip, 7z and RAR archives) are put where the DATs say they go,
//! one zip (or one folder) per game, in the arrangement asked for.
//!
//! Safety, in the order of the plan's principles: the originals stay
//! unless the person asks to move them, and even then they go to a
//! folder of their own, never to the bin; whatever is in the way of a
//! new set goes to a folder of replaced files; every set is written
//! beside its place, read back, and only then put there; and what was
//! done goes into the History as one entry the undo takes back (the new
//! sets deleted, the replaced and the moved files put back).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::dat::{Dat, Entry, Item, Kind, Status};
use super::hash::{Container, HashStore, Hashes, Reading, examine_all};
use super::headers::Swap;
use super::pack::{self, Source};
use super::scan::{clean, globs, walk};
use crate::apply::{History, Hooks, Operation};

/// How the games share files with their parents and with the BIOS, as the
/// DAT's `merge` and `cloneof` say (a DAT that has neither gives the same
/// sets in every arrangement).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    /// A clone holds only what the parent does not: the files marked as
    /// the parent's (or the BIOS's) are left out of it.
    #[default]
    Split,
    /// The parent holds its own files and those of all its clones; the
    /// clones have no set of their own.
    Merged,
    /// Every game holds every file it lists, whoever else has it.
    NonMerged,
    /// Like non-merged, with the files of the BIOS the game needs too.
    Standalone,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Output {
    /// One zip per game.
    #[default]
    Zip,
    /// One folder per game, the files in it.
    Folders,
    /// One zip per game with the files compressed with Zstandard (smaller
    /// and faster; fewer programs read it).
    ZipZstd,
    /// One 7z per game, every file compressed on its own (not solid), so
    /// one file can be read without unpacking the others.
    SevenZ,
    /// A game of one file is that file, loose in the folder (what a
    /// console's collection is); a game of several files is a folder, as
    /// with [`Output::Folders`].
    Loose,
    /// One RAR per game, written with the user's RAR program
    /// ([`crate::rartool`]). Not offered as a format: only a RAR the Game
    /// rule writes again (names inside, files left out) stays one.
    Rar,
}

/// How a loose file or a disk image gets into a set made as folders:
/// copied, or linked to the original (nothing is written twice).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Link {
    #[default]
    Copy,
    /// A hard link: the same data under two names; both in one volume.
    Hard,
    /// A symbolic link to the original (absolute path): works across
    /// volumes, breaks if the original moves.
    Soft,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Options {
    pub dest: PathBuf,
    pub mode: Mode,
    pub output: Output,
    /// A folder for each DAT, named for it.
    pub by_dat: bool,
    /// Also make the sets that lack some files (with what exists).
    pub partial: bool,
    /// Send the files used to this folder instead of leaving them
    /// (archives only when everything in them was used).
    pub quarantine: Option<PathBuf>,
    /// The folders the files were added with: given, what goes to the
    /// quarantine keeps there the folders it was in below them
    /// ([`quarantine_place`]) instead of all the names in one folder, and
    /// so does what a new set replaces under one of them (elsewhere, it
    /// keeps the folders below `dest`).
    pub quarantine_roots: Vec<PathBuf>,
    /// Link instead of copy (folders and loose output only, loose files
    /// and disk images);
    /// where the system does not allow it, the file is copied.
    pub link: Link,
    /// Where what a new set replaces goes (default: `_replaced` in `dest`).
    pub replaced: Option<PathBuf>,
    /// No copy of the originals is kept: what a new set replaces, and the
    /// archive it was made of (each set from one archive of
    /// [`Plan::movable`]), go to the trash (with their names) once the set
    /// is in its place. Undo brings the new set back to where its archive
    /// was (the original is in the trash). `quarantine` and `replaced` are
    /// not used.
    pub discard: bool,
    pub ignore: Vec<String>,
    pub extensions: Vec<String>,
    pub threads: usize,
    pub fresh: bool,
    /// Spare the computer: one file at a time, at a lower priority.
    pub gentle: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            dest: PathBuf::new(),
            mode: Mode::Split,
            output: Output::Zip,
            by_dat: false,
            partial: false,
            quarantine: None,
            quarantine_roots: Vec::new(),
            link: Link::Copy,
            replaced: None,
            discard: false,
            ignore: Vec::new(),
            extensions: Vec::new(),
            threads: 0,
            fresh: false,
            gentle: false,
        }
    }
}

/// Where a file comes from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Origin {
    pub path: PathBuf,
    pub inner: Option<String>,
    /// Bytes at the start of the file the DAT does not count (a header):
    /// the set gets the file without them.
    #[serde(default)]
    pub skip: usize,
    /// A Nintendo 64 image in another order of bytes: the set gets it in
    /// the DATs' order.
    #[serde(default)]
    pub swap: Option<super::headers::Swap>,
    /// A trimmed ROM: the byte and the size it is filled up to (the
    /// set gets the whole ROM).
    #[serde(default)]
    pub pad: Option<(u8, u64)>,
    /// Not a file: this text is what is written (a track sheet with the
    /// names of the DAT; see [`super::sheets`]). `path` is the sheet it
    /// came from.
    #[serde(default)]
    pub text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanItem {
    /// Its name in the set.
    pub name: String,
    pub size: u64,
    pub crc32: u32,
    pub from: Origin,
    /// A disk image (CHD): copied as it is, checked by the hash in its
    /// header; its `crc32` is 0.
    #[serde(default)]
    pub disk: bool,
    #[serde(default)]
    pub sha1: Option<[u8; 20]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    /// Nothing is there: made.
    Create,
    /// Something else is there: it goes to the replaced folder.
    Replace,
    /// What is there already has all of it.
    Same,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GamePlan {
    pub dat: String,
    pub name: String,
    pub target: PathBuf,
    pub action: Action,
    pub complete: bool,
    pub items: Vec<PlanItem>,
    /// Files of the set nobody gave.
    pub missing: Vec<String>,
    /// Not a set: one disk image (CHD) put in the folder named for its
    /// game, beside the game's zip or 7z. `items` has it alone.
    #[serde(default)]
    pub disk: bool,
    /// The kind of archive this one is made as, when not the run's.
    #[serde(default)]
    pub output: Option<Output>,
}

/// A set that cannot be made as asked.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Conflict {
    pub dat: String,
    pub game: String,
    pub item: String,
    /// `merged` (two files of one name and different content in a merged
    /// set), `name` (two games with one name in one folder), `path` (an
    /// item name that is not a plain relative path).
    pub why: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Totals {
    pub files: usize,
    pub complete: usize,
    pub partial: usize,
    pub absent: usize,
    pub same: usize,
    pub replaced: usize,
    pub bytes: u64,
    /// Disk images (CHD) the DATs list that no file was found for.
    pub disks: usize,
    pub conflicts: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub games: Vec<GamePlan>,
    pub conflicts: Vec<Conflict>,
    pub totals: Totals,
    /// Source files the plan would send to the quarantine, when asked.
    pub movable: Vec<PathBuf>,
}

// ------------------------------------------------------------------ sets

pub(super) struct SetItem<'a> {
    pub(super) name: String,
    pub(super) item: &'a Item,
}

pub(super) struct SetDef<'a> {
    pub(super) entry: &'a Entry,
    pub(super) items: Vec<SetItem<'a>>,
}

fn wanted(i: &Item) -> bool {
    i.status != Status::NoDump
}

/// The name a disk image has as a file.
fn disk_file(name: &str) -> String {
    if name.to_lowercase().ends_with(".chd") {
        name.to_string()
    } else {
        format!("{name}.chd")
    }
}

fn same_content(a: &Item, b: &Item) -> bool {
    a.size == b.size && a.crc32 == b.crc32 && a.md5 == b.md5 && a.sha1 == b.sha1
}

/// The sets a DAT gives in `mode`, and the conflicts met doing it.
pub(super) fn sets<'a>(dat: &'a Dat, mode: Mode, conflicts: &mut Vec<Conflict>) -> Vec<SetDef<'a>> {
    let by_name: HashMap<&str, &Entry> = dat.entries.iter().map(|e| (e.name.as_str(), e)).collect();
    let own = |e: &'a Entry| -> Vec<SetItem<'a>> {
        e.items
            .iter()
            .filter(|i| wanted(i) && i.merge.is_none())
            .map(|i| SetItem {
                name: i.name.clone(),
                item: i,
            })
            .collect()
    };
    let all = |e: &'a Entry| -> Vec<SetItem<'a>> {
        e.items
            .iter()
            .filter(|i| wanted(i))
            .map(|i| SetItem {
                name: i.name.clone(),
                item: i,
            })
            .collect()
    };
    match mode {
        Mode::Split => dat
            .entries
            .iter()
            .map(|e| SetDef {
                entry: e,
                items: own(e),
            })
            .collect(),
        Mode::NonMerged => dat
            .entries
            .iter()
            .map(|e| SetDef {
                entry: e,
                items: all(e),
            })
            .collect(),
        Mode::Standalone => dat
            .entries
            .iter()
            .map(|e| {
                let mut items = all(e);
                // The BIOS chain (a BIOS can have one of its own) and the
                // devices the machine uses, and theirs, each once.
                let mut have: HashSet<String> =
                    items.iter().map(|i| i.name.to_lowercase()).collect();
                let mut seen: HashSet<&str> = HashSet::from([e.name.as_str()]);
                let mut queue: Vec<&'a Entry> = Vec::new();
                let mut next = |from: &'a Entry, queue: &mut Vec<&'a Entry>| {
                    for n in from.bios_of.iter().chain(from.devices.iter()) {
                        if let Some(x) = by_name.get(n.as_str())
                            && seen.insert(x.name.as_str())
                        {
                            queue.push(x);
                        }
                    }
                };
                next(e, &mut queue);
                let mut at = 0;
                while at < queue.len() {
                    let x = queue[at];
                    at += 1;
                    next(x, &mut queue);
                    items.extend(
                        own(x)
                            .into_iter()
                            .filter(|i| have.insert(i.name.to_lowercase())),
                    );
                }
                SetDef { entry: e, items }
            })
            .collect(),
        Mode::Merged => {
            let mut clones: BTreeMap<&str, Vec<&'a Entry>> = BTreeMap::new();
            let mut roots: Vec<&'a Entry> = Vec::new();
            for e in &dat.entries {
                match e.parent.as_deref().filter(|p| by_name.contains_key(p)) {
                    Some(p) => clones.entry(p).or_default().push(e),
                    None => roots.push(e),
                }
            }
            roots
                .into_iter()
                .map(|e| {
                    let mut items = own(e);
                    let mut seen: HashMap<String, &Item> = items
                        .iter()
                        .map(|i| (i.name.to_lowercase(), i.item))
                        .collect();
                    // Clones of clones count as the root's clones too.
                    let mut queue: Vec<&Entry> =
                        clones.get(e.name.as_str()).cloned().unwrap_or_default();
                    let mut at = 0;
                    while at < queue.len() {
                        let c = queue[at];
                        at += 1;
                        queue.extend(clones.get(c.name.as_str()).cloned().unwrap_or_default());
                        for i in own(c) {
                            match seen.get(&i.name.to_lowercase()) {
                                Some(prev) if same_content(prev, i.item) => {}
                                Some(_) => conflicts.push(Conflict {
                                    dat: dat.name.clone(),
                                    game: e.name.clone(),
                                    item: i.name.clone(),
                                    why: "merged".into(),
                                }),
                                None => {
                                    seen.insert(i.name.to_lowercase(), i.item);
                                    items.push(i);
                                }
                            }
                        }
                    }
                    SetDef { entry: e, items }
                })
                .collect()
        }
    }
}

// --------------------------------------------------------------- sources

struct Src {
    origin: Origin,
    hashes: Hashes,
}

#[derive(Default)]
struct Sources {
    all: Vec<Src>,
    by_size_crc: HashMap<(u64, u32), Vec<usize>>,
    by_crc: HashMap<u32, Vec<usize>>,
    by_sha1: HashMap<[u8; 20], Vec<usize>>,
    by_md5: HashMap<[u8; 16], Vec<usize>>,
    /// Inner files of each archive that were read (to tell when all were used).
    inners: HashMap<PathBuf, usize>,
    /// Which root each file was found under.
    root_of: HashMap<PathBuf, usize>,
    /// Track sheets found (loose, small, text), for the DATs that list some.
    sheets: Vec<(PathBuf, String)>,
}

impl Sources {
    fn add(&mut self, origin: Origin, h: Hashes) {
        let i = self.all.len();
        self.by_size_crc
            .entry((h.size, h.crc32))
            .or_default()
            .push(i);
        self.by_crc.entry(h.crc32).or_default().push(i);
        if let Some(s) = h.sha1 {
            self.by_sha1.entry(s).or_default().push(i);
        }
        if let Some(m) = h.md5 {
            self.by_md5.entry(m).or_default().push(i);
        }
        self.all.push(Src { origin, hashes: h });
    }

    /// The best file for `item`: loose before archived, the first found
    /// otherwise; the strongest hash the item has decides.
    fn find(&self, item: &Item) -> Option<&Src> {
        let cands: &[usize] = match (item.size, item.crc32) {
            (Some(s), Some(c)) => self.by_size_crc.get(&(s, c))?,
            (None, Some(c)) => self.by_crc.get(&c)?,
            _ => match (&item.sha1, &item.md5) {
                (Some(s), _) => self.by_sha1.get(s)?,
                (None, Some(m)) => self.by_md5.get(m)?,
                _ => return None,
            },
        };
        cands
            .iter()
            .map(|&i| &self.all[i])
            .filter(|s| {
                item.sha1
                    .is_none_or(|x| s.hashes.sha1.is_none_or(|y| x == y))
                    && item.md5.is_none_or(|x| s.hashes.md5.is_none_or(|y| x == y))
                    && item.size.is_none_or(|x| x == s.hashes.size)
            })
            .min_by_key(|s| {
                (
                    s.origin.inner.is_some(),
                    s.origin.skip > 0 || s.origin.swap.is_some() || s.origin.pad.is_some(),
                )
            })
    }
}

fn read_sources(
    roots: &[PathBuf],
    dats: &[Dat],
    o: &Options,
    store: &HashStore,
    progress: &mut dyn FnMut(u64, u64),
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Option<Sources> {
    let ignore = globs(&o.ignore);
    let exts: HashSet<String> = o
        .extensions
        .iter()
        .map(|e| e.trim().trim_start_matches('.').to_lowercase())
        .filter(|e| !e.is_empty())
        .collect();
    let out_dirs: Vec<&Path> = [
        Some(o.dest.as_path()),
        o.quarantine.as_deref(),
        o.replaced.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect();
    let mut paths = Vec::new();
    let mut src = Sources::default();
    for (p, r) in walk(roots) {
        if out_dirs.iter().any(|d| p.starts_with(d)) {
            continue;
        }
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let ext = p
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if ignore.as_ref().is_some_and(|g| g.is_match(&name))
            || (!exts.is_empty() && !exts.contains(&ext))
        {
            continue;
        }
        src.root_of.insert(p.clone(), r);
        paths.push(p);
    }
    let lists_sheets = dats
        .iter()
        .flat_map(|d| d.entries.iter())
        .flat_map(|e| e.items.iter())
        .any(|i| super::sheets::is_sheet(&i.name));
    if lists_sheets {
        for p in &paths {
            let is = p
                .file_name()
                .is_some_and(|n| super::sheets::is_sheet(&n.to_string_lossy()));
            if is
                && fs::metadata(p).is_ok_and(|m| m.len() <= 1 << 20)
                && let Ok(text) = fs::read_to_string(p)
            {
                src.sheets.push((p.clone(), text));
            }
        }
    }
    let sizes: HashSet<u64> = dats
        .iter()
        .flat_map(|d| d.entries.iter())
        .flat_map(|e| e.items.iter())
        .filter_map(|i| i.size)
        .collect();
    let any_sizeless = dats
        .iter()
        .flat_map(|d| d.entries.iter())
        .flat_map(|e| e.items.iter())
        .any(|i| i.size.is_none() && i.kind != Kind::Disk && wanted(i));
    let want = |s: u64| any_sizeless || sizes.contains(&s);
    let how = Reading {
        wanted: &want,
        strong: true,
        threads: if o.threads == 0 { 4 } else { o.threads },
        fresh: o.fresh,
        gentle: o.gentle,
        changed: None,
    };
    let containers: Vec<Container> = examine_all(&paths, &how, store, progress, cancelled)?;
    for c in containers {
        if c.archive {
            let n = c.inners.len();
            for i in c.inners {
                if let Some(h) = i.hashes {
                    src.add(
                        Origin {
                            path: c.path.clone(),
                            inner: Some(i.name.clone()),
                            skip: 0,
                            text: None,
                            swap: None,
                            pad: None,
                        },
                        h,
                    );
                }
                // The same file without a header the DATs do not count.
                if let Some((skip, h)) = i.headerless {
                    src.add(
                        Origin {
                            path: c.path.clone(),
                            inner: Some(i.name.clone()),
                            skip,
                            text: None,
                            swap: None,
                            pad: None,
                        },
                        h,
                    );
                }
                // Or a ROM whose end was left off.
                for (fill, h) in &i.padded {
                    src.add(
                        Origin {
                            path: c.path.clone(),
                            inner: Some(i.name.clone()),
                            skip: 0,
                            text: None,
                            swap: None,
                            pad: Some((*fill, h.size)),
                        },
                        *h,
                    );
                }
                // Or in another order of bytes.
                if let Some((sw, h)) = i.swapped {
                    src.add(
                        Origin {
                            path: c.path.clone(),
                            inner: Some(i.name),
                            skip: 0,
                            text: None,
                            swap: Some(sw),
                            pad: None,
                        },
                        h,
                    );
                }
            }
            src.inners.insert(c.path, n);
        } else if let Some(i) = c.inners.into_iter().next() {
            if let Some(h) = i.hashes {
                src.add(
                    Origin {
                        path: c.path.clone(),
                        inner: None,
                        skip: 0,
                        text: None,
                        swap: None,
                        pad: None,
                    },
                    h,
                );
            }
            // The same file without a header the DATs do not count.
            if let Some((skip, h)) = i.headerless {
                src.add(
                    Origin {
                        path: c.path.clone(),
                        inner: None,
                        skip,
                        text: None,
                        swap: None,
                        pad: None,
                    },
                    h,
                );
            }
            for (fill, h) in &i.padded {
                src.add(
                    Origin {
                        path: c.path.clone(),
                        inner: None,
                        skip: 0,
                        text: None,
                        swap: None,
                        pad: Some((*fill, h.size)),
                    },
                    *h,
                );
            }
            if let Some((sw, h)) = i.swapped {
                src.add(
                    Origin {
                        path: c.path,
                        inner: None,
                        skip: 0,
                        text: None,
                        swap: Some(sw),
                        pad: None,
                    },
                    h,
                );
            }
        }
    }
    Some(src)
}

// ------------------------------------------------------------------ plan

/// The relative path of an item inside a set, cleaned; `None` when it is
/// not a plain relative path (`..`, an absolute path).
pub(super) fn inside(name: &str) -> Option<String> {
    let parts: Vec<String> = name
        .split(['/', '\\'])
        .filter(|p| !p.is_empty() && *p != ".")
        .map(|p| if p == ".." { String::new() } else { clean(p) })
        .collect();
    (!parts.is_empty() && parts.iter().all(|p| !p.is_empty())).then(|| parts.join("/"))
}

/// What a zip holds: name, size, CRC of each file.
fn zip_contents(path: &Path) -> Option<Vec<(String, u64, u32)>> {
    let mut z = zip::ZipArchive::new(File::open(path).ok()?).ok()?;
    let mut v = Vec::new();
    for i in 0..z.len() {
        let e = z.by_index_raw(i).ok()?;
        if e.is_dir() {
            continue;
        }
        v.push((
            e.name().map(|n| n.into_owned()).unwrap_or_default(),
            e.size(),
            e.crc32(),
        ));
    }
    Some(v)
}

/// What a 7z holds: name, size, CRC of each file.
fn sevenz_contents(path: &Path) -> Option<Vec<(String, u64, u32)>> {
    let r = sevenz_rust2::ArchiveReader::open(path, sevenz_rust2::Password::empty()).ok()?;
    Some(
        r.archive()
            .files
            .iter()
            .filter(|e| !e.is_directory())
            .map(|e| (e.name().to_string(), e.size(), e.crc as u32))
            .collect(),
    )
}

/// Writes the items into a RAR with the user's RAR program, then reads it
/// back and checks every file against the size and CRC the DAT gave.
fn write_rar(temp: &Path, items: &[PlanItem]) -> Result<bool, String> {
    let exe = crate::rartool::program().ok_or("romInsideSkip_rar")?;
    let files: Vec<(&str, &Path)> = items
        .iter()
        .map(|i| (i.name.as_str(), i.from.path.as_path()))
        .collect();
    let want: Vec<(String, u64, u32)> = items
        .iter()
        .map(|i| (i.name.clone(), i.size, i.crc32))
        .collect();
    crate::rartool::write_files(&exe, temp, &files, Some(&want))
        .map(|()| true)
        .map_err(|e| {
            if e == "rarVerify" {
                "romRebuildVerify".into()
            } else {
                e
            }
        })
}

/// Writes the items into a 7z, then reads it back and checks every file
/// against the size and CRC the DAT gave.
fn write_sevenz(
    temp: &Path,
    items: &[PlanItem],
    cancelled: &dyn Fn() -> bool,
) -> Result<bool, String> {
    let mut w = sevenz_rust2::ArchiveWriter::create(temp).map_err(|e| e.to_string())?;
    for i in items {
        if cancelled() {
            return Ok(false);
        }
        let f = File::open(&i.from.path).map_err(|e| e.to_string())?;
        w.push_archive_entry(sevenz_rust2::ArchiveEntry::new_file(&i.name), Some(f))
            .map_err(|e| e.to_string())?;
    }
    w.finish().map_err(|e| e.to_string())?;
    // Read it back: the real bytes, not the sizes the header claims.
    let mut have: HashSet<(String, u64, u32)> = HashSet::new();
    let mut r = sevenz_rust2::ArchiveReader::open(temp, sevenz_rust2::Password::empty())
        .map_err(|e| e.to_string())?;
    r.for_each_entries(|e, data| {
        if e.is_directory() {
            return Ok(true);
        }
        let mut h = crc32fast::Hasher::new();
        let mut n = 0u64;
        let mut buf = [0u8; 64 * 1024];
        loop {
            let k = data.read(&mut buf)?;
            if k == 0 {
                break;
            }
            h.update(&buf[..k]);
            n += k as u64;
        }
        have.insert((e.name().to_string(), n, h.finalize()));
        Ok(true)
    })
    .map_err(|e| e.to_string())?;
    if items
        .iter()
        .all(|i| have.contains(&(i.name.clone(), i.size, i.crc32)))
    {
        Ok(true)
    } else {
        Err("romRebuildVerify".into())
    }
}

fn folder_contents(dir: &Path, disks: &HashSet<String>) -> Option<Vec<(String, u64, u32)>> {
    let mut v = Vec::new();
    for e in walkdir::WalkDir::new(dir).sort_by_file_name() {
        let e = e.ok()?;
        if !e.file_type().is_file() {
            continue;
        }
        let rel = e
            .path()
            .strip_prefix(dir)
            .ok()?
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/");
        if disks.contains(&rel) {
            // A disk image: the size tells (reading it all would take long).
            v.push((rel, e.metadata().ok()?.len(), 0));
            continue;
        }
        let mut f = File::open(e.path()).ok()?;
        let h = super::hash::hash_stream(&mut f, false, &|_| true).ok()??;
        v.push((rel, h.size, h.crc32));
    }
    Some(v)
}

/// Whether what is at `target` already holds every item.
fn action_for(target: &Path, output: Output, items: &[PlanItem]) -> Action {
    if !target.exists() {
        return Action::Create;
    }
    let have = match (output, target.is_dir()) {
        (Output::Zip | Output::ZipZstd, false) => zip_contents(target),
        (Output::Folders, true) => folder_contents(
            target,
            &items
                .iter()
                .filter(|i| i.disk)
                .map(|i| i.name.clone())
                .collect(),
        ),
        (Output::SevenZ, false) => sevenz_contents(target),
        (Output::Rar, false) => crate::rartool::contents(target),
        (Output::Loose, false) => match items {
            [i] if i.disk => return disk_action(target, i),
            [i] => file_sum(target).map(|(size, crc)| vec![(i.name.clone(), size, crc)]),
            _ => None,
        },
        _ => None,
    };
    let Some(have) = have else {
        return Action::Replace;
    };
    let have: HashSet<(String, u64, u32)> = have.into_iter().collect();
    if items
        .iter()
        .all(|i| have.contains(&(i.name.clone(), i.size, i.crc32)))
    {
        Action::Same
    } else {
        Action::Replace
    }
}

/// The size and CRC32 of whole files (with their header), loose or in a
/// zip or 7z (read from its list); kept, an archive's list is read once.
#[derive(Default)]
struct Wholes {
    lists: HashMap<PathBuf, Option<Contents>>,
}

/// What an archive holds: name, size, CRC of each file.
type Contents = Vec<(String, u64, u32)>;

impl Wholes {
    fn of(&mut self, o: &Origin) -> Option<(u64, u32)> {
        let Some(inner) = &o.inner else {
            return file_sum(&o.path);
        };
        let list = self.lists.entry(o.path.clone()).or_insert_with(|| {
            match o
                .path
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .as_deref()
            {
                Some("zip") => zip_contents(&o.path),
                Some("7z") => sevenz_contents(&o.path),
                _ => None,
            }
        });
        list.as_ref()?
            .iter()
            .find(|(n, _, _)| n == inner)
            .map(|(_, size, crc)| (*size, *crc))
    }
}

/// The size and CRC32 of a file.
fn file_sum(path: &Path) -> Option<(u64, u32)> {
    let mut f = File::open(path).ok()?;
    let mut h = crc32fast::Hasher::new();
    let mut buf = vec![0u8; 256 * 1024];
    let mut size = 0u64;
    loop {
        let n = f.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
        size += n as u64;
    }
    Some((size, h.finalize()))
}

/// The name of a file as it was found: the last part of its path, or of its
/// name inside the archive.
fn found_name(o: &Origin) -> String {
    let n = o
        .inner
        .clone()
        .unwrap_or_else(|| o.path.to_string_lossy().into_owned());
    n.rsplit(['/', '\\']).next().unwrap_or(&n).to_lowercase()
}

/// The track sheet `si` asks for, made from a sheet found that names the
/// set's tracks by the names they were found under: it is taken only when,
/// with the DAT's names put in, it is the file the DAT lists.
fn sheet_item(si: &SetItem, items: &[PlanItem], sources: &Sources) -> Option<PlanItem> {
    let rel = inside(&si.name)?;
    let mut map: HashMap<String, String> = HashMap::new();
    for i in items.iter().filter(|i| !i.disk) {
        map.insert(found_name(&i.from), i.name.clone());
        map.insert(
            i.name.rsplit('/').next().unwrap_or(&i.name).to_lowercase(),
            i.name.clone(),
        );
    }
    sources.sheets.iter().find_map(|(path, text)| {
        let made = super::sheets::rewrite(text, &si.name, &map)?;
        let h = super::hash::hash_stream(&mut made.as_bytes(), true, &|_| true)
            .ok()
            .flatten()?;
        let it = si.item;
        let right = it.size == Some(h.size)
            && it.crc32.is_none_or(|c| c == h.crc32)
            && it.md5.is_none_or(|m| Some(m) == h.md5)
            && it.sha1.is_none_or(|s| Some(s) == h.sha1)
            && (it.crc32.is_some() || it.md5.is_some() || it.sha1.is_some());
        right.then(|| PlanItem {
            name: rel.clone(),
            size: h.size,
            crc32: h.crc32,
            from: Origin {
                path: path.clone(),
                inner: None,
                skip: 0,
                swap: None,
                pad: None,
                text: Some(made),
            },
            disk: false,
            sha1: None,
        })
    })
}

/// Whether a disk image at `target` is the one the plan gives: the size
/// and the hash in its header (the whole file is not read).
fn disk_action(target: &Path, d: &PlanItem) -> Action {
    if !target.exists() {
        return Action::Create;
    }
    let same = fs::metadata(target).is_ok_and(|m| m.is_file() && m.len() == d.size)
        && super::chd::read(target)
            .ok()
            .is_some_and(|i| Some(i.sha1) == d.sha1);
    if same { Action::Same } else { Action::Replace }
}

/// A disk image copied as it is, then checked: the size, and the hash in
/// the copy's header against the original's.
fn copy_disk(from: &Path, to: &Path, size: u64, sha1: Option<[u8; 20]>) -> Result<(), String> {
    if let Some(dir) = to.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let n = fs::copy(from, to).map_err(|e| e.to_string())?;
    let ok = n == size
        && super::chd::read(to)
            .ok()
            .is_some_and(|i| sha1.is_none_or(|x| i.sha1 == x));
    if !ok {
        let _ = fs::remove_file(to);
        return Err("romPackVerify".into());
    }
    Ok(())
}

/// Whether an item can be linked to: a whole loose file (not a member of
/// an archive, not without a header, not a text made for the set).
fn linkable(link: Link, i: &PlanItem) -> bool {
    link != Link::Copy
        && i.from.inner.is_none()
        && i.from.skip == 0
        && i.from.swap.is_none()
        && i.from.pad.is_none()
        && i.from.text.is_none()
}

/// Makes `to` a link to `from`; an `Err` when the system does not allow
/// it (another volume, no right to make symbolic links).
fn make_link(link: Link, from: &Path, to: &Path) -> std::io::Result<()> {
    if let Some(dir) = to.parent() {
        fs::create_dir_all(dir)?;
    }
    match link {
        Link::Hard => fs::hard_link(from, to),
        Link::Soft => {
            let abs = canonical(from);
            #[cfg(unix)]
            {
                std::os::unix::fs::symlink(abs, to)
            }
            #[cfg(windows)]
            {
                std::os::windows::fs::symlink_file(abs, to)
            }
            #[cfg(not(any(unix, windows)))]
            {
                let _ = (abs, to);
                Err(std::io::Error::other("no links"))
            }
        }
        Link::Copy => Err(std::io::Error::other("copy")),
    }
}

/// A loose file put in a set by link (checked by size: the plan found it
/// by its hash), or copied when a link cannot be made.
fn place_file(link: Link, from: &Path, to: &Path, size: u64, crc: u32) -> Result<(), String> {
    if make_link(link, from, to).is_ok() {
        if fs::metadata(to).is_ok_and(|m| m.len() == size) {
            return Ok(());
        }
        let _ = fs::remove_file(to);
        return Err("romPackVerify".into());
    }
    copy_checked(from, to, size, crc)
}

/// A disk image put in a set by link (the size and the hash in its header
/// are checked in the link), or copied when a link cannot be made.
fn place_disk(
    link: Link,
    from: &Path,
    to: &Path,
    size: u64,
    sha1: Option<[u8; 20]>,
) -> Result<(), String> {
    if link != Link::Copy && make_link(link, from, to).is_ok() {
        let ok = fs::metadata(to).is_ok_and(|m| m.len() == size)
            && super::chd::read(to)
                .ok()
                .is_some_and(|i| sha1.is_none_or(|x| i.sha1 == x));
        if ok {
            return Ok(());
        }
        let _ = fs::remove_file(to);
        return Err("romPackVerify".into());
    }
    copy_disk(from, to, size, sha1)
}

/// The path with the links in it resolved, also when the end of it does
/// not exist yet (its nearest existing folder is resolved, the rest added
/// back), so two spellings of one place compare equal.
fn canonical(p: &Path) -> PathBuf {
    let mut rest: Vec<std::ffi::OsString> = Vec::new();
    let mut at = p.to_path_buf();
    loop {
        if let Ok(c) = fs::canonicalize(&at) {
            return rest.iter().rev().fold(c, |acc, part| acc.join(part));
        }
        match (at.file_name().map(|n| n.to_os_string()), at.parent()) {
            (Some(name), Some(parent)) => {
                rest.push(name);
                at = parent.to_path_buf();
            }
            _ => return p.to_path_buf(),
        }
    }
}

/// Works out what to make: which sets, from which files. `Ok(None)` when
/// `cancelled` said to stop. Error keys: `romRebuildNoDest`,
/// `romRebuildDestInSource`.
pub fn plan(
    dats: &[Dat],
    roots: &[PathBuf],
    o: &Options,
    store: &HashStore,
    progress: &mut dyn FnMut(u64, u64),
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<Option<Plan>, String> {
    if o.dest.as_os_str().is_empty() {
        return Err("romRebuildNoDest".into());
    }
    if o.link != Link::Copy {
        // A link points at the original: it cannot go anywhere, and a set
        // that is an archive has nothing to link to.
        if o.quarantine.is_some() {
            return Err("romLinkQuarantine".into());
        }
        if !matches!(o.output, Output::Folders | Output::Loose) {
            return Err("romLinkFolders".into());
        }
    }
    let dest = canonical(&o.dest);
    for r in roots {
        let r = canonical(r);
        if dest.starts_with(&r) {
            return Err("romRebuildDestInSource".into());
        }
    }
    let Some(sources) = read_sources(roots, dats, o, store, progress, cancelled) else {
        return Ok(None);
    };
    let mut plan = Plan::default();
    let mut taken: HashSet<PathBuf> = HashSet::new();
    let mut used: HashMap<PathBuf, HashSet<Option<String>>> = HashMap::new();
    let mut wholes = Wholes::default();
    for dat in dats {
        let keep_headers = !super::headers::headerless_dat(&dat.name, &dat.description);
        let folder = if o.by_dat {
            o.dest.join(clean(&dat.name))
        } else {
            o.dest.clone()
        };
        for set in sets(dat, o.mode, &mut plan.conflicts) {
            if set.items.is_empty() {
                continue;
            }
            let mut items = Vec::new();
            let mut disks: Vec<PlanItem> = Vec::new();
            let mut pending: Vec<&SetItem> = Vec::new();
            let mut missing = Vec::new();
            for si in &set.items {
                let is_disk = si.item.kind == Kind::Disk;
                let Some(rel) = inside(&si.name) else {
                    plan.conflicts.push(Conflict {
                        dat: dat.name.clone(),
                        game: set.entry.name.clone(),
                        item: si.name.clone(),
                        why: "path".into(),
                    });
                    continue;
                };
                match sources.find(si.item) {
                    Some(s) => {
                        let mut it = PlanItem {
                            name: if is_disk { disk_file(&rel) } else { rel },
                            size: s.hashes.size,
                            crc32: s.hashes.crc32,
                            from: s.origin.clone(),
                            disk: is_disk,
                            sha1: s.hashes.sha1.filter(|_| is_disk),
                        };
                        // A header the DAT does not count stays, but for a
                        // DAT that says it is headerless: emulators want it.
                        if keep_headers
                            && it.from.skip > 0
                            && let Some((size, crc)) = wholes.of(&it.from)
                        {
                            it.from.skip = 0;
                            it.size = size;
                            it.crc32 = crc;
                        }
                        // Beside the game's zip or 7z, a disk is a file of its own.
                        if is_disk && !matches!(o.output, Output::Folders | Output::Loose) {
                            disks.push(it);
                        } else {
                            items.push(it);
                        }
                    }
                    None => {
                        if is_disk {
                            plan.totals.disks += 1;
                        }
                        if super::sheets::is_sheet(&si.name) {
                            pending.push(si);
                        }
                        // A MIA item nobody has does not keep the set from
                        // being whole.
                        if !si.item.mia {
                            missing.push(si.name.clone());
                        }
                    }
                }
            }
            // A track sheet nobody has as the DAT lists it: the person's own,
            // with the track names of the DAT, when that is the DAT's file.
            for si in pending {
                if let Some(it) = sheet_item(si, &items, &sources) {
                    items.push(it);
                    missing.retain(|m| m != &si.name);
                }
            }
            if items.is_empty() && disks.is_empty() {
                plan.totals.absent += 1;
                continue;
            }
            let complete = missing.is_empty();
            if !complete && !o.partial {
                plan.totals.partial += 1;
                continue;
            }
            let file = clean(&set.entry.name);
            if file.is_empty() {
                continue;
            }
            for d in disks {
                let target = folder.join(&file).join(&d.name);
                if !taken.insert(PathBuf::from(target.to_string_lossy().to_lowercase())) {
                    continue;
                }
                let action = disk_action(&target, &d);
                match action {
                    Action::Same => plan.totals.same += 1,
                    Action::Replace => plan.totals.replaced += 1,
                    Action::Create => {}
                }
                if action != Action::Same {
                    plan.totals.files += 1;
                    plan.totals.bytes += d.size;
                }
                used.entry(d.from.path.clone()).or_default().insert(None);
                plan.games.push(GamePlan {
                    dat: dat.name.clone(),
                    name: format!("{}/{}", set.entry.name, d.name),
                    target,
                    action,
                    complete: true,
                    items: vec![d],
                    missing: Vec::new(),
                    disk: true,
                    output: None,
                });
            }
            if items.is_empty() {
                if complete {
                    plan.totals.complete += 1;
                } else {
                    plan.totals.partial += 1;
                }
                continue;
            }
            // Loose: a game of one file is the file; of several, a folder.
            let own = match o.output {
                Output::Loose if items.len() > 1 => Some(Output::Folders),
                _ => None,
            };
            let target = match own.unwrap_or(o.output) {
                Output::Zip | Output::ZipZstd => folder.join(format!("{file}.zip")),
                Output::Folders => folder.join(&file),
                Output::SevenZ => folder.join(format!("{file}.7z")),
                Output::Rar => folder.join(format!("{file}.rar")),
                Output::Loose => folder.join(&items[0].name),
            };
            if !taken.insert(PathBuf::from(target.to_string_lossy().to_lowercase())) {
                plan.conflicts.push(Conflict {
                    dat: dat.name.clone(),
                    game: set.entry.name.clone(),
                    item: String::new(),
                    why: "name".into(),
                });
                continue;
            }
            let action = action_for(&target, own.unwrap_or(o.output), &items);
            if complete {
                plan.totals.complete += 1;
            } else {
                plan.totals.partial += 1;
            }
            match action {
                Action::Same => plan.totals.same += 1,
                Action::Replace => plan.totals.replaced += 1,
                Action::Create => {}
            }
            for i in &items {
                if action != Action::Same {
                    plan.totals.files += 1;
                    plan.totals.bytes += i.size;
                }
                // A file whose set is in place already is a spare copy.
                used.entry(i.from.path.clone())
                    .or_default()
                    .insert(i.from.inner.clone());
            }
            plan.games.push(GamePlan {
                dat: dat.name.clone(),
                name: set.entry.name.clone(),
                target,
                action,
                complete,
                items,
                missing,
                disk: false,
                output: own,
            });
        }
    }
    // Files that can go to the quarantine: loose ones used, archives
    // whose every file was used.
    for (path, inners) in &used {
        let all_used = match sources.inners.get(path) {
            None => true,
            Some(n) => inners.iter().flatten().count() >= *n,
        };
        if all_used {
            plan.movable.push(path.clone());
        }
    }
    plan.movable.sort();
    plan.totals.conflicts = plan.conflicts.len();
    // The roots are kept for the quarantine's mirror of the folders.
    let _ = &sources.root_of;
    Ok(Some(plan))
}

// ------------------------------------------------------------- execution

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    pub history_id: Option<String>,
    pub made: usize,
    pub replaced: usize,
    pub same: usize,
    pub moved: usize,
    /// Originals sent to the trash (with [`Options::discard`]).
    pub discarded: usize,
    /// (what, why: text keys or system messages).
    pub errors: Vec<(PathBuf, String)>,
    pub stopped: bool,
}

/// Takes the files out of 7z and RAR archives (and zips) that the sets
/// need, into `stage`, and points the plan at them. Loose files are used
/// where they are.
fn stage(
    games: &mut [&mut GamePlan],
    stage_dir: &Path,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<bool, String> {
    let mut wanted: BTreeMap<PathBuf, BTreeSet<String>> = BTreeMap::new();
    for g in games.iter() {
        for i in &g.items {
            if let Some(inner) = &i.from.inner {
                wanted
                    .entry(i.from.path.clone())
                    .or_default()
                    .insert(inner.clone());
            }
        }
    }
    let headers = games.iter().any(|g| {
        g.items.iter().any(|i| {
            i.from.skip > 0
                || i.from.swap.is_some()
                || i.from.pad.is_some()
                || i.from.text.is_some()
        })
    });
    if wanted.is_empty() && !headers {
        return Ok(true);
    }
    fs::create_dir_all(stage_dir).map_err(|e| e.to_string())?;
    let mut staged: HashMap<(PathBuf, String), PathBuf> = HashMap::new();
    let mut n = 0usize;
    let mut next = |dir: &Path| {
        n += 1;
        dir.join(format!("{n}.part"))
    };
    for (path, inners) in &wanted {
        if cancelled() {
            return Ok(false);
        }
        let ext = path
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        match ext.as_str() {
            "zip" => {
                let mut z = zip::ZipArchive::new(File::open(path).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?;
                for name in inners {
                    let mut e = z.by_name(name).map_err(|e| e.to_string())?;
                    let to = next(stage_dir);
                    let mut f = File::create(&to).map_err(|e| e.to_string())?;
                    std::io::copy(&mut e, &mut f).map_err(|e| e.to_string())?;
                    staged.insert((path.clone(), name.clone()), to);
                }
            }
            "7z" => {
                let mut reader =
                    sevenz_rust2::ArchiveReader::open(path, sevenz_rust2::Password::empty())
                        .map_err(|e| e.to_string())?;
                let mut failed: Option<String> = None;
                reader
                    .for_each_entries(|entry, data| {
                        if entry.is_directory() || !inners.contains(entry.name()) {
                            return Ok(true);
                        }
                        let to = next(stage_dir);
                        let r = File::create(&to).and_then(|mut f| std::io::copy(data, &mut f));
                        match r {
                            Ok(_) => {
                                staged.insert((path.clone(), entry.name().to_string()), to);
                                Ok(true)
                            }
                            Err(e) => {
                                failed = Some(e.to_string());
                                Ok(false)
                            }
                        }
                    })
                    .map_err(|e| e.to_string())?;
                if let Some(e) = failed {
                    return Err(e);
                }
            }
            _ => {
                let mut failed: Option<String> = None;
                renome_archive::read(path, |e, data| {
                    if e.dir || e.other || e.encrypted || !inners.contains(&e.name) {
                        return Ok(true);
                    }
                    let to = next(stage_dir);
                    let r = File::create(&to).and_then(|mut f| std::io::copy(data, &mut f));
                    match r {
                        Ok(_) => {
                            staged.insert((path.clone(), e.name.clone()), to);
                            Ok(true)
                        }
                        Err(err) => {
                            failed = Some(err.to_string());
                            Ok(false)
                        }
                    }
                })?;
                if let Some(e) = failed {
                    return Err(e);
                }
            }
        }
    }
    // Track sheets made with the DAT's names: the text is written out.
    for g in games.iter_mut() {
        for i in &mut g.items {
            if let Some(text) = i.from.text.take() {
                let to = next(stage_dir);
                fs::write(&to, text).map_err(|e| e.to_string())?;
                i.from.path = to;
            }
        }
    }
    for g in games.iter_mut() {
        for i in &mut g.items {
            if let Some(inner) = i.from.inner.take() {
                let key = (i.from.path.clone(), inner);
                match staged.get(&key) {
                    Some(p) => i.from.path = p.clone(),
                    None => return Err("romRebuildSource".into()),
                }
            }
        }
    }
    // Files with a header the DAT does not count, or in another order of
    // bytes: what the DAT counts is written out to be the file (the
    // original is never touched).
    let mut cut: HashMap<CutKey, PathBuf> = HashMap::new();
    for g in games.iter_mut() {
        for i in &mut g.items {
            if i.from.skip == 0 && i.from.swap.is_none() && i.from.pad.is_none() {
                continue;
            }
            let key = (i.from.path.clone(), i.from.skip, i.from.swap, i.from.pad);
            if !cut.contains_key(&key) {
                if cancelled() {
                    return Ok(false);
                }
                let to = next(stage_dir);
                let mut f = File::open(&i.from.path).map_err(|e| e.to_string())?;
                std::io::Seek::seek(&mut f, std::io::SeekFrom::Start(i.from.skip as u64))
                    .map_err(|e| e.to_string())?;
                let mut o = File::create(&to).map_err(|e| e.to_string())?;
                match i.from.swap {
                    None => {
                        std::io::copy(&mut f, &mut o).map_err(|e| e.to_string())?;
                    }
                    Some(sw) => {
                        let mut buf = vec![0u8; 1 << 20];
                        loop {
                            let n = read_full(&mut f, &mut buf).map_err(|e| e.to_string())?;
                            if n == 0 {
                                break;
                            }
                            sw.apply(&mut buf[..n]);
                            o.write_all(&buf[..n]).map_err(|e| e.to_string())?;
                        }
                    }
                }
                // A trimmed ROM: its end is given back.
                if let Some((fill, total)) = i.from.pad {
                    let have = o.metadata().map_err(|e| e.to_string())?.len();
                    let chunk = vec![fill; 1 << 20];
                    let mut left = total.saturating_sub(have);
                    while left > 0 {
                        let n = left.min(chunk.len() as u64) as usize;
                        o.write_all(&chunk[..n]).map_err(|e| e.to_string())?;
                        left -= n as u64;
                    }
                }
                cut.insert(key.clone(), to);
            }
            i.from.path = cut[&key].clone();
            i.from.skip = 0;
            i.from.swap = None;
            i.from.pad = None;
        }
    }
    Ok(true)
}

/// What a staged copy of a source file is made from: the file, the header
/// left off, the order of bytes, the fill of a trimmed ROM.
type CutKey = (PathBuf, usize, Option<Swap>, Option<(u8, u64)>);

/// Fills `buf` as far as the file goes.
fn read_full(r: &mut dyn Read, buf: &mut [u8]) -> std::io::Result<usize> {
    let mut have = 0;
    while have < buf.len() {
        let n = r.read(&mut buf[have..])?;
        if n == 0 {
            break;
        }
        have += n;
    }
    Ok(have)
}

/// Where `file` goes in the quarantine folder `q`: in the folders it was
/// in, as they are below the folder it was added with (the longest of
/// `roots` it is under, whose own name is kept: `q/Coleção/bkp/x.zip`),
/// so files of one name from different folders never meet; a file under
/// none of them goes under its own folder's name. A place taken (on the
/// disk, or in `taken`) gets `name (2)`…
pub fn quarantine_place(
    q: &Path,
    file: &Path,
    roots: &[PathBuf],
    taken: &HashSet<PathBuf>,
) -> PathBuf {
    let under = roots
        .iter()
        .filter(|r| file.starts_with(r) && file != r.as_path())
        .max_by_key(|r| r.components().count())
        .and_then(|r| file.strip_prefix(r.parent().unwrap_or(r)).ok())
        .map(Path::to_path_buf);
    let rel = under.unwrap_or_else(|| {
        let name = PathBuf::from(file.file_name().unwrap_or_default());
        match file.parent().and_then(Path::file_name) {
            Some(dir) => Path::new(dir).join(name),
            None => name,
        }
    });
    let want = q.join(rel);
    free_name(want.parent().unwrap_or(q), &want, taken)
}

/// Where `file` goes in the folder `dir`: with its name, or `name (2).ext`,
/// `(3)`… when a file there (or one of `taken`) has it.
pub fn free_name(dir: &Path, file: &Path, taken: &HashSet<PathBuf>) -> PathBuf {
    let name = file.file_name().unwrap_or_default();
    let first = dir.join(name);
    let free = |p: &PathBuf| !taken.contains(p) && p.symlink_metadata().is_err();
    if free(&first) {
        return first;
    }
    let stem = file
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let ext = file
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    (2..)
        .map(|n| dir.join(format!("{stem} ({n}){ext}")))
        .find(free)
        .unwrap_or(first)
}

fn new_path(target: &Path) -> PathBuf {
    let mut n = target.file_name().unwrap_or_default().to_os_string();
    n.push(".renome-new");
    target.with_file_name(n)
}

/// A copy of a file, checked against the sum it must have.
fn copy_checked(from: &Path, to: &Path, size: u64, crc: u32) -> Result<(), String> {
    if let Some(dir) = to.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let mut src = File::open(from).map_err(|e| e.to_string())?;
    let mut out = File::create(to).map_err(|e| e.to_string())?;
    let mut hasher = crc32fast::Hasher::new();
    let mut total = 0u64;
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = src.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        total += n as u64;
    }
    out.sync_all().map_err(|e| e.to_string())?;
    if total != size || hasher.finalize() != crc {
        let _ = fs::remove_file(to);
        return Err("romPackVerify".into());
    }
    Ok(())
}

/// Makes what the plan says. The sets are written beside their places
/// first; what is in their way and the files to send to the quarantine
/// move next (one History entry); the sets are then put in place. Stop
/// works until the moves; after them the rest is finished. Error keys:
/// `romRebuildSource`, `romPackVerify`, `romPackExists`.
pub fn run(
    plan: &Plan,
    o: &Options,
    history: &History,
    hooks: &Hooks,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Outcome {
    let mut out = Outcome {
        same: plan
            .games
            .iter()
            .filter(|g| g.action == Action::Same)
            .count(),
        ..Outcome::default()
    };
    let mut todo: Vec<GamePlan> = plan
        .games
        .iter()
        .filter(|g| g.action != Action::Same)
        .cloned()
        .collect();
    // The one archive each set is made of (before the staging points the
    // sets at what it takes out of 7z and RAR).
    let sources: Vec<Option<PathBuf>> = todo
        .iter()
        .map(|g| {
            let s = &g.items.first()?.from.path;
            g.items.iter().all(|i| &i.from.path == s).then(|| s.clone())
        })
        .collect();
    let stage_dir = o.dest.join(format!(".renome-stage-{}", std::process::id()));
    let mut refs: Vec<&mut GamePlan> = todo.iter_mut().collect();
    match stage(&mut refs, &stage_dir, cancelled) {
        Ok(true) => {}
        Ok(false) => {
            let _ = fs::remove_dir_all(&stage_dir);
            out.stopped = true;
            return out;
        }
        Err(e) => {
            let _ = fs::remove_dir_all(&stage_dir);
            out.errors.push((o.dest.clone(), e));
            return out;
        }
    }
    // 1. Every set beside its place.
    let mut built: Vec<(usize, PathBuf)> = Vec::new();
    let mut failed: HashSet<usize> = HashSet::new();
    let mut new_dirs: BTreeSet<PathBuf> = BTreeSet::new();
    for (n, g) in todo.iter().enumerate() {
        if cancelled() {
            out.stopped = true;
            break;
        }
        // The sets written so far, of all (the moves after count bytes).
        (hooks.progress)(n as u64, todo.len() as u64);
        let temp = new_path(&g.target);
        let output = g.output.unwrap_or(o.output);
        if (g.disk || output == Output::Loose)
            && let Some(dir) = temp.parent()
        {
            // The folders this makes are the run's, so the undo takes them.
            let mut d = dir.to_path_buf();
            while !d.exists() && d != o.dest && d.starts_with(&o.dest) {
                new_dirs.insert(d.clone());
                if !d.pop() {
                    break;
                }
            }
        }
        if let Some(dir) = temp.parent()
            && let Err(e) = fs::create_dir_all(dir)
        {
            out.errors.push((g.target.clone(), e.to_string()));
            failed.insert(n);
            continue;
        }
        let _ = fs::remove_file(&temp);
        let _ = fs::remove_dir_all(&temp);
        let r: Result<bool, String> = match output {
            _ if g.disk => g
                .items
                .first()
                .ok_or_else(|| "romRebuildSource".to_string())
                .and_then(|d| place_disk(o.link, &d.from.path, &temp, d.size, d.sha1))
                .map(|()| true),
            Output::Zip | Output::ZipZstd => {
                let sources: Vec<Source> = g
                    .items
                    .iter()
                    .map(|i| Source {
                        path: i.from.path.clone(),
                        name: i.name.clone(),
                    })
                    .collect();
                pack::pack_as(&temp, &sources, output == Output::ZipZstd, cancelled)
                    .map(|p| p.is_some())
            }
            Output::SevenZ => write_sevenz(&temp, &g.items, cancelled),
            Output::Rar => write_rar(&temp, &g.items),
            Output::Loose => match g.items.as_slice() {
                [i] if i.disk => place_disk(o.link, &i.from.path, &temp, i.size, i.sha1),
                [i] if linkable(o.link, i) => {
                    place_file(o.link, &i.from.path, &temp, i.size, i.crc32)
                }
                [i] => copy_checked(&i.from.path, &temp, i.size, i.crc32),
                _ => Err("romRebuildSource".to_string()),
            }
            .map(|()| true),
            Output::Folders => g
                .items
                .iter()
                .try_for_each(|i| {
                    if i.disk {
                        place_disk(o.link, &i.from.path, &temp.join(&i.name), i.size, i.sha1)
                    } else if linkable(o.link, i) {
                        place_file(o.link, &i.from.path, &temp.join(&i.name), i.size, i.crc32)
                    } else {
                        copy_checked(&i.from.path, &temp.join(&i.name), i.size, i.crc32)
                    }
                })
                .map(|()| true),
        };
        match r {
            Ok(true) => built.push((n, temp)),
            Ok(false) => {
                out.stopped = true;
                break;
            }
            Err(e) => {
                let _ = fs::remove_file(&temp);
                let _ = fs::remove_dir_all(&temp);
                out.errors.push((g.target.clone(), e));
                failed.insert(n);
            }
        }
    }
    let cleanup = |built: &[(usize, PathBuf)]| {
        for (_, t) in built {
            let _ = fs::remove_file(t);
            let _ = fs::remove_dir_all(t);
        }
        let _ = fs::remove_dir_all(&stage_dir);
    };
    if out.stopped {
        cleanup(&built);
        return out;
    }
    // 2. What is in the way, and the quarantine, in one entry.
    let replaced_dir = o
        .replaced
        .clone()
        .unwrap_or_else(|| o.dest.join("_replaced"));
    let mut ops: Vec<Operation> = Vec::new();
    let mut replaced_at: HashMap<PathBuf, usize> = HashMap::new();
    for (n, _) in &built {
        let g = &todo[*n];
        if g.action == Action::Replace
            && !o.discard
            && o.quarantine_roots.iter().any(|r| g.target.starts_with(r))
        {
            let taken: HashSet<PathBuf> = ops.iter().map(|op| op.to.clone()).collect();
            let to = quarantine_place(&replaced_dir, &g.target, &o.quarantine_roots, &taken);
            replaced_at.insert(g.target.clone(), ops.len());
            ops.push(Operation {
                from: g.target.clone(),
                to,
                copy: false,
                within: None,
            });
        } else if g.action == Action::Replace && !o.discard {
            let rel = g.target.strip_prefix(&o.dest).unwrap_or(&g.target);
            let mut to = replaced_dir.join(rel);
            let mut k = 1;
            while to.exists() {
                let mut name = replaced_dir
                    .join(rel)
                    .file_name()
                    .unwrap_or_default()
                    .to_os_string();
                name.push(format!(".{k}"));
                to = replaced_dir.join(rel).with_file_name(name);
                k += 1;
            }
            replaced_at.insert(g.target.clone(), ops.len());
            ops.push(Operation {
                from: g.target.clone(),
                to,
                copy: false,
                within: Some(o.dest.clone()),
            });
        }
    }
    let replaced_n = ops.len();
    let mut quarantined = 0usize;
    if let Some(q) = o.quarantine.as_ref().filter(|_| !o.discard) {
        // Only when every set that was to be made was made.
        if built.len() < todo.len() {
            out.errors
                .push((q.clone(), "romRebuildQuarantineSkipped".into()));
        }
        let mut taken: HashSet<PathBuf> = ops.iter().map(|op| op.to.clone()).collect();
        for p in plan.movable.iter().filter(|_| built.len() == todo.len()) {
            let to = if o.quarantine_roots.is_empty() {
                free_name(q, p, &taken)
            } else {
                quarantine_place(q, p, &o.quarantine_roots, &taken)
            };
            taken.insert(to.clone());
            ops.push(Operation {
                from: p.clone(),
                to,
                copy: false,
                within: None,
            });
            quarantined += 1;
        }
    }
    let applied = history.apply_with(&ops, hooks);
    let moved_ok: HashSet<&PathBuf> = applied.done.iter().map(|d| &d.from).collect();
    let id = applied
        .history_id
        .clone()
        .or_else(|| history.record_packs(Vec::new()).ok());
    for e in &applied.errors {
        out.errors.push((e.from.clone(), e.detail.clone()));
    }
    out.moved = ops[replaced_n..]
        .iter()
        .filter(|op| moved_ok.contains(&op.from))
        .count()
        .min(quarantined);
    // 3. The sets into their places.
    let mut created: Vec<PathBuf> = Vec::new();
    // Without copies: the archives each set was made of, gone once it is
    // placed; undo brings the set back to where its archive was.
    let movable: HashSet<&PathBuf> = plan.movable.iter().collect();
    let mut back: Vec<Operation> = Vec::new();
    for (n, temp) in &built {
        let g = &todo[*n];
        let blocked = replaced_at
            .get(&g.target)
            .is_some_and(|k| !moved_ok.contains(&ops[*k].from))
            || (g.action == Action::Create && g.target.exists());
        if blocked {
            let _ = fs::remove_file(temp);
            let _ = fs::remove_dir_all(temp);
            out.errors.push((g.target.clone(), "romPackExists".into()));
            continue;
        }
        // Without copies, what the set replaces steps aside (with its
        // name, in a folder of its own beside it) until the set is in, then
        // goes to the trash.
        let old = (o.discard && g.action == Action::Replace && g.target.exists()).then(|| {
            let aside = g
                .target
                .with_file_name(format!(".renome-old-{}", std::process::id()));
            aside.join(g.target.file_name().unwrap_or_default())
        });
        if let Some(old) = &old
            && let Err(e) = old
                .parent()
                .map_or(Ok(()), fs::create_dir_all)
                .and_then(|()| fs::rename(&g.target, old))
        {
            let _ = old.parent().map(fs::remove_dir);
            let _ = fs::remove_file(temp);
            let _ = fs::remove_dir_all(temp);
            out.errors.push((g.target.clone(), e.to_string()));
            continue;
        }
        match fs::rename(temp, &g.target) {
            Ok(()) => {
                if let Some(old) = &old {
                    match crate::files::to_trash(old) {
                        Ok(()) => {
                            let _ = old.parent().map(fs::remove_dir);
                            out.discarded += 1;
                        }
                        // Left where it stepped aside, and told.
                        Err(e) => out.errors.push((old.clone(), e)),
                    }
                }
                let source = sources[*n]
                    .as_ref()
                    .filter(|s| o.discard && movable.contains(s) && **s != g.target);
                if let Some(source) = source
                    && crate::files::to_trash(source)
                        .map_err(|e| out.errors.push((source.clone(), e)))
                        .is_ok()
                {
                    out.discarded += 1;
                    // The set alone stands for its archive now: undo takes
                    // it back there (with the set's own extension).
                    let mut to = source.clone();
                    if let Some(e) = g.target.extension() {
                        to.set_extension(e);
                    }
                    back.push(Operation {
                        from: to,
                        to: g.target.clone(),
                        copy: false,
                        within: None,
                    });
                    out.made += 1;
                    continue;
                }
                out.made += 1;
                if g.action == Action::Replace {
                    out.replaced += 1;
                }
                match g.output.unwrap_or(o.output) {
                    _ if g.disk => created.push(g.target.clone()),
                    Output::Zip
                    | Output::ZipZstd
                    | Output::SevenZ
                    | Output::Rar
                    | Output::Loose => created.push(g.target.clone()),
                    Output::Folders => {
                        for i in &g.items {
                            created.push(g.target.join(&i.name));
                        }
                        // Folders last: the undo takes the files first.
                        let mut dirs: BTreeSet<PathBuf> = BTreeSet::new();
                        for i in &g.items {
                            let mut d = g.target.join(&i.name);
                            while d.pop() && d.starts_with(&g.target) {
                                dirs.insert(d.clone());
                            }
                        }
                        let mut dirs: Vec<PathBuf> = dirs.into_iter().collect();
                        dirs.sort_by_key(|d| std::cmp::Reverse(d.components().count()));
                        created.extend(dirs);
                    }
                }
            }
            Err(e) => {
                if let Some(old) = &old {
                    let _ = fs::rename(old, &g.target);
                    let _ = old.parent().map(fs::remove_dir);
                }
                let _ = fs::remove_file(temp);
                let _ = fs::remove_dir_all(temp);
                out.errors.push((g.target.clone(), e.to_string()));
            }
        }
    }
    if let Some(id) = &id
        && !back.is_empty()
    {
        let _ = history.add_moved(id, &back);
    }
    // New folders last: the undo takes the files first, deepest folder first.
    let mut dirs: Vec<PathBuf> = new_dirs.into_iter().filter(|d| d.exists()).collect();
    dirs.sort_by_key(|d| std::cmp::Reverse(d.components().count()));
    created.extend(dirs);
    if let Some(id) = &id {
        let _ = history.add_created(id, &created);
    }
    out.history_id = id;
    let _ = fs::remove_dir_all(&stage_dir);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rom::dat::parse;

    #[test]
    fn the_quarantine_keeps_the_folders_files_were_in() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("Coleção");
        let q = d.path().join("q");
        let roots = vec![root.clone()];
        let none = HashSet::new();
        // Two files of one name in two folders: each in its own.
        let a = quarantine_place(&q, &root.join("bkp/x.zip"), &roots, &none);
        let b = quarantine_place(&q, &root.join("NOVO BKP/x.zip"), &roots, &none);
        assert_eq!(a, q.join("Coleção/bkp/x.zip"));
        assert_eq!(b, q.join("Coleção/NOVO BKP/x.zip"));
        // At the top of the folder added.
        assert_eq!(
            quarantine_place(&q, &root.join("y.md"), &roots, &none),
            q.join("Coleção/y.md")
        );
        // The deepest folder added wins.
        let inner = vec![root.clone(), root.join("bkp")];
        assert_eq!(
            quarantine_place(&q, &root.join("bkp/x.zip"), &inner, &none),
            q.join("bkp/x.zip")
        );
        // Under none: under its own folder's name.
        assert_eq!(
            quarantine_place(&q, Path::new("/outro/lugar/z.zip"), &roots, &none),
            q.join("lugar/z.zip")
        );
        // A place taken: `name (2)` beside it.
        let taken = HashSet::from([a.clone()]);
        assert_eq!(
            quarantine_place(&q, &root.join("bkp/x.zip"), &roots, &taken),
            q.join("Coleção/bkp/x (2).zip")
        );
    }

    fn bytes(seed: u8, len: usize) -> Vec<u8> {
        let mut x = u32::from(seed).wrapping_mul(2654435761).wrapping_add(12345);
        (0..len)
            .map(|_| {
                x = x.wrapping_mul(1664525).wrapping_add(1013904223);
                (x >> 24) as u8
            })
            .collect()
    }

    fn rom(name: &str, b: &[u8], merge: Option<&str>) -> String {
        format!(
            "<rom name=\"{name}\" size=\"{}\" crc=\"{:08x}\"{}/>",
            b.len(),
            crc32fast::hash(b),
            merge.map(|m| format!(" merge=\"{m}\"")).unwrap_or_default()
        )
    }

    fn dat() -> Dat {
        let (p, c, k) = (bytes(1, 300), bytes(2, 200), bytes(3, 100));
        parse(&format!(
            "<datafile><header><name>Made Up</name></header>\
             <game name=\"Parent\">{}{}</game>\
             <game name=\"Clone\" cloneof=\"Parent\">{}{}</game>\
             <game name=\"Lonely\">{}</game></datafile>",
            rom("p.rom", &p, None),
            rom("shared.rom", &c, None),
            rom("shared.rom", &c, Some("shared.rom")),
            rom("c.rom", &k, None),
            rom("l.rom", &bytes(9, 50), None),
        ))
        .unwrap()
    }

    fn names(plan: &Plan) -> Vec<(String, Vec<String>)> {
        let mut v: Vec<_> = plan
            .games
            .iter()
            .map(|g| {
                let mut i: Vec<String> = g.items.iter().map(|i| i.name.clone()).collect();
                i.sort();
                (g.name.clone(), i)
            })
            .collect();
        v.sort();
        v
    }

    fn make(mode: Mode) -> Plan {
        let d = tempfile::tempdir().unwrap();
        let src = d.path().join("src");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("a.bin"), bytes(1, 300)).unwrap();
        fs::write(src.join("b.bin"), bytes(2, 200)).unwrap();
        fs::write(src.join("c.bin"), bytes(3, 100)).unwrap();
        let o = Options {
            dest: d.path().join("out"),
            mode,
            ..Options::default()
        };
        plan(
            &[dat()],
            &[src],
            &o,
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap()
    }

    #[cfg(unix)]
    #[test]
    fn a_place_that_does_not_exist_yet_is_compared_by_where_it_would_be() {
        let d = tempfile::tempdir().unwrap();
        let real = d.path().join("real");
        fs::create_dir_all(&real).unwrap();
        let link = d.path().join("link");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        assert_eq!(
            canonical(&link.join("new/deeper")),
            canonical(&real).join("new/deeper")
        );
        assert!(canonical(&link.join("new")).starts_with(canonical(&real)));
    }

    #[test]
    fn the_four_arrangements_give_the_sets_a_second_count_says() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        // Lonely's file is not there: not built (a set needs all, by default).
        let split = make(Mode::Split);
        assert_eq!(
            names(&split),
            vec![
                ("Clone".to_string(), s(&["c.rom"])),
                ("Parent".to_string(), s(&["p.rom", "shared.rom"])),
            ]
        );
        let non = make(Mode::NonMerged);
        assert_eq!(
            names(&non),
            vec![
                ("Clone".to_string(), s(&["c.rom", "shared.rom"])),
                ("Parent".to_string(), s(&["p.rom", "shared.rom"])),
            ]
        );
        let merged = make(Mode::Merged);
        assert_eq!(
            names(&merged),
            vec![("Parent".to_string(), s(&["c.rom", "p.rom", "shared.rom"]))]
        );
        assert_eq!(merged.totals.conflicts, 0);
        assert_eq!(split.totals.absent, 1);
    }

    /// The three ways the MAME collections are published come as three DATs
    /// with no `cloneof`/`romof` in them: what each says is the form. A
    /// rebuild with one of them gives that form, from files wherever they are.
    #[test]
    fn a_dat_of_each_published_form_gives_that_form_from_the_same_files() {
        let (p, c, k, b) = (bytes(1, 300), bytes(2, 200), bytes(3, 100), bytes(4, 80));
        let dat_of = |games: &str| {
            parse(&format!(
                "<datafile><header><name>Made Up</name></header>{games}</datafile>"
            ))
            .unwrap()
        };
        let m = |name: &str, extra: &[String], isbios: bool| {
            format!(
                "<machine name=\"{name}\"{}>{}</machine>",
                if isbios { " isbios=\"yes\"" } else { "" },
                extra.concat()
            )
        };
        let (rp, rs, rc, rb) = (
            rom("p.rom", &p, None),
            rom("shared.rom", &c, None),
            rom("c.rom", &k, None),
            rom("bios.rom", &b, None),
        );
        // Split: the clone has only what differs; the BIOS is its own set.
        let split = dat_of(&format!(
            "{}{}{}",
            m("bios", std::slice::from_ref(&rb), true),
            m("parent", &[rp.clone(), rs.clone()], false),
            m("clone", std::slice::from_ref(&rc), false)
        ));
        // Merged: the parent has its clones' files; the BIOS apart.
        let merged = dat_of(&format!(
            "{}{}",
            m("bios", std::slice::from_ref(&rb), true),
            m("parent", &[rp.clone(), rs.clone(), rc.clone()], false)
        ));
        // Non-merged: each set whole, the BIOS in each.
        let non = dat_of(&format!(
            "{}{}{}",
            m("bios", std::slice::from_ref(&rb), true),
            m("parent", &[rp.clone(), rs.clone(), rb.clone()], false),
            m("clone", &[rs.clone(), rc.clone(), rb.clone()], false)
        ));
        let d = tempfile::tempdir().unwrap();
        let src = d.path().join("src");
        fs::create_dir_all(&src).unwrap();
        for (n, by) in [("a", &p), ("b", &c), ("c", &k), ("d", &b)] {
            fs::write(src.join(n), by).unwrap();
        }
        let build = |dat: Dat, mode: Mode| {
            let o = Options {
                dest: d.path().join("out"),
                mode,
                ..Options::default()
            };
            plan(
                &[dat],
                std::slice::from_ref(&src),
                &o,
                &HashStore::memory(),
                &mut |_, _| {},
                &|| false,
            )
            .unwrap()
            .unwrap()
        };
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        for mode in [Mode::Split, Mode::Merged, Mode::NonMerged, Mode::Standalone] {
            assert_eq!(
                names(&build(split.clone(), mode)),
                vec![
                    ("bios".to_string(), s(&["bios.rom"])),
                    ("clone".to_string(), s(&["c.rom"])),
                    ("parent".to_string(), s(&["p.rom", "shared.rom"])),
                ],
                "split DAT, mode {mode:?}"
            );
            assert_eq!(
                names(&build(merged.clone(), mode)),
                vec![
                    ("bios".to_string(), s(&["bios.rom"])),
                    ("parent".to_string(), s(&["c.rom", "p.rom", "shared.rom"])),
                ],
                "merged DAT, mode {mode:?}"
            );
            assert_eq!(
                names(&build(non.clone(), mode)),
                vec![
                    ("bios".to_string(), s(&["bios.rom"])),
                    ("clone".to_string(), s(&["bios.rom", "c.rom", "shared.rom"])),
                    (
                        "parent".to_string(),
                        s(&["bios.rom", "p.rom", "shared.rom"])
                    ),
                ],
                "non-merged DAT, mode {mode:?}"
            );
        }
    }
}
