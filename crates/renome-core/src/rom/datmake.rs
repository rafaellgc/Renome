//! Making and comparing DATs: the DAT of what a scan did not find (to look
//! for it elsewhere), a DAT written from a folder, and what changed
//! between two versions of a DAT. The files written are Logiqx XML, the
//! form [`super::dat`] reads, ready to use.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs::File;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::dat::{Dat, Entry, Item, Kind, Status, hex};
use super::hash::{HashStore, Reading, examine_all, hash_stream, is_archive};
use super::scan::{Report, State, Verdict};

// ------------------------------------------------------------------ writing

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            c if (c as u32) < 0x20 && c != '\t' => {}
            c => o.push(c),
        }
    }
    o
}

/// The DAT as Logiqx XML.
pub fn to_xml(dat: &Dat) -> String {
    let mut o =
        String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<datafile>\n\t<header>\n");
    for (tag, v) in [
        ("name", &dat.name),
        ("description", &dat.description),
        ("version", &dat.version),
        ("date", &dat.date),
        ("author", &dat.author),
        ("url", &dat.url),
    ] {
        if !v.is_empty() {
            let _ = writeln!(o, "\t\t<{tag}>{}</{tag}>", esc(v));
        }
    }
    o.push_str("\t</header>\n");
    for e in &dat.entries {
        let _ = write!(o, "\t<game name=\"{}\"", esc(&e.name));
        if let Some(p) = &e.parent {
            let _ = write!(o, " cloneof=\"{}\"", esc(p));
        }
        if let Some(b) = &e.bios_of {
            let _ = write!(o, " romof=\"{}\"", esc(b));
        }
        o.push_str(">\n");
        let _ = writeln!(
            o,
            "\t\t<description>{}</description>",
            esc(if e.description.is_empty() {
                &e.name
            } else {
                &e.description
            })
        );
        if !e.year.is_empty() {
            let _ = writeln!(o, "\t\t<year>{}</year>", esc(&e.year));
        }
        if !e.maker.is_empty() {
            let _ = writeln!(o, "\t\t<manufacturer>{}</manufacturer>", esc(&e.maker));
        }
        for i in &e.items {
            let tag = match i.kind {
                Kind::Rom => "rom",
                Kind::Disk => "disk",
                Kind::Sample => "sample",
            };
            let _ = write!(o, "\t\t<{tag} name=\"{}\"", esc(&i.name));
            if let Some(s) = i.size
                && i.kind == Kind::Rom
            {
                let _ = write!(o, " size=\"{s}\"");
            }
            if let Some(c) = i.crc32 {
                let _ = write!(o, " crc=\"{c:08x}\"");
            }
            if let Some(m) = &i.md5 {
                let _ = write!(o, " md5=\"{}\"", hex(m));
            }
            if let Some(s) = &i.sha1 {
                let _ = write!(o, " sha1=\"{}\"", hex(s));
            }
            if let Some(m) = &i.merge {
                let _ = write!(o, " merge=\"{}\"", esc(m));
            }
            if let Some(b) = &i.bios {
                let _ = write!(o, " bios=\"{}\"", esc(b));
            }
            match i.status {
                Status::BadDump => o.push_str(" status=\"baddump\""),
                Status::NoDump => o.push_str(" status=\"nodump\""),
                Status::Verified => o.push_str(" status=\"verified\""),
                Status::Good => {}
            }
            o.push_str("/>\n");
        }
        o.push_str("\t</game>\n");
    }
    o.push_str("</datafile>\n");
    o
}

/// Writes the DAT to `path` (through a partial file, so a failure leaves
/// no half DAT).
pub fn write(dat: &Dat, path: &Path) -> Result<(), String> {
    let tmp = path.with_extension("dat.partial");
    std::fs::write(&tmp, to_xml(dat)).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        e.to_string()
    })
}

// ------------------------------------------------------------------- fixdat

/// Writes each DAT of `fixes` into `dir`, named after it (the window's
/// "fixDATs" and `rom fixdat` alike): the files written and how many games
/// each lists. Stops at the first that cannot be written.
pub fn write_fixdats(fixes: &[Dat], dir: &Path) -> Result<Vec<(PathBuf, usize)>, String> {
    let mut done = Vec::new();
    for f in fixes {
        let path = dir.join(format!("{}.dat", super::folder_name(&f.name)));
        write(f, &path).map_err(|e| format!("{}: {e}", path.display()))?;
        done.push((path, f.entries.len()));
    }
    Ok(done)
}

/// The DATs of what a scan did not find: one per DAT with something
/// missing, holding the games that are not complete, each with only the
/// files that were not found (files nobody dumped are not asked for).
/// `dats` are the DATs the report was made from.
pub fn fixdats(dats: &[Dat], report: &Report) -> Vec<Dat> {
    let mut out = Vec::new();
    for dat in dats {
        let rep = report.dats.iter().find(|r| r.name == dat.name);
        // Per game: Some(missing item names) when partial, None when absent.
        let mut known: HashMap<&str, Option<BTreeSet<&str>>> = HashMap::new();
        let mut complete: BTreeSet<&str> = BTreeSet::new();
        if let Some(r) = rep.filter(|r| !r.idle) {
            for e in &r.entries {
                match e.verdict {
                    Verdict::Complete | Verdict::Empty => {
                        complete.insert(e.name.as_str());
                    }
                    Verdict::Partial => {
                        let miss = e
                            .items
                            .iter()
                            .filter(|i| i.state == State::Missing)
                            .map(|i| i.name.as_str())
                            .collect();
                        known.insert(e.name.as_str(), Some(miss));
                    }
                    Verdict::Absent => {
                        known.insert(e.name.as_str(), None);
                    }
                }
            }
        }
        let mut fix = Dat {
            name: format!("fix_{}", dat.name),
            description: format!("fixDAT {}", dat.description_or_name()),
            version: dat.version.clone(),
            date: dat.date.clone(),
            author: dat.author.clone(),
            url: dat.url.clone(),
            ..Dat::default()
        };
        // With one game per family, only the games of the choice are asked
        // for (the others are not in the report).
        let chosen_only =
            (report.totals.one_game || report.totals.narrowed) && rep.is_some_and(|r| !r.idle);
        for e in &dat.entries {
            if complete.contains(e.name.as_str()) {
                continue;
            }
            if chosen_only && !known.contains_key(e.name.as_str()) {
                continue;
            }
            let wanted = |i: &Item| -> bool {
                if i.status == Status::NoDump {
                    return false;
                }
                match known.get(e.name.as_str()) {
                    Some(Some(miss)) => miss.contains(i.name.as_str()),
                    _ => true,
                }
            };
            let items: Vec<Item> = e.items.iter().filter(|i| wanted(i)).cloned().collect();
            if items.is_empty() {
                continue;
            }
            fix.entries.push(Entry { items, ..e.clone() });
        }
        if !fix.entries.is_empty() {
            out.push(fix);
        }
    }
    out
}

impl Dat {
    fn description_or_name(&self) -> &str {
        if self.description.is_empty() {
            &self.name
        } else {
            &self.description
        }
    }
}

// ------------------------------------------------------- DAT from a folder

/// How the files of a folder become games.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    /// A zip, 7z or RAR is a game with its files in it; any other file is
    /// a game of its own.
    #[default]
    Auto,
    /// Each folder just below the one chosen is a game, the files in it
    /// (at any depth) its files; loose files in the folder are games of
    /// their own. Archives count as plain files.
    Folders,
    /// Every file, archives included, is a game of its own, hashed whole.
    Whole,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FolderOptions {
    pub name: String,
    pub description: String,
    pub version: String,
    pub author: String,
    pub url: String,
    pub mode: Mode,
    pub md5: bool,
    pub sha1: bool,
    pub lowercase: bool,
    /// Games in a subfolder named for a game are its clones.
    pub clones_from_folders: bool,
    /// Names (with `*` and `?`) of files left out.
    pub ignore: Vec<String>,
    pub threads: usize,
    /// Description, year and maker taken from this DAT for games of the
    /// same name.
    pub inherit: Option<Dat>,
}

impl Default for FolderOptions {
    fn default() -> Self {
        FolderOptions {
            name: String::new(),
            description: String::new(),
            version: String::new(),
            author: String::new(),
            url: String::new(),
            mode: Mode::Auto,
            md5: true,
            sha1: true,
            lowercase: false,
            clones_from_folders: false,
            ignore: Vec::new(),
            threads: 0,
            inherit: None,
        }
    }
}

fn stem_of(name: &str) -> String {
    match name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() && e.len() <= 5 && !e.contains(' ') => s.to_string(),
        _ => name.to_string(),
    }
}

fn unique(taken: &mut BTreeSet<String>, name: String) -> String {
    if taken.insert(name.to_lowercase()) {
        return name;
    }
    for n in 2.. {
        let c = format!("{name} ({n})");
        if taken.insert(c.to_lowercase()) {
            return c;
        }
    }
    unreachable!()
}

/// The names (with `*` and `?`) of `o.ignore`, matched without case.
fn ignore_set(o: &FolderOptions) -> Option<globset::GlobSet> {
    let mut b = globset::GlobSetBuilder::new();
    let mut any = false;
    for g in &o.ignore {
        if let Ok(g) = globset::GlobBuilder::new(g).case_insensitive(true).build() {
            b.add(g);
            any = true;
        }
    }
    any.then(|| b.build().ok()).flatten()
}

/// The files under `dir` (hidden ones left out, and those `globs` names),
/// each with its path below `dir` joined by `/`, after `prefix`.
fn walk_into(
    dir: &Path,
    prefix: &str,
    globs: Option<&globset::GlobSet>,
    files: &mut Vec<(PathBuf, String)>,
) {
    for e in walkdir::WalkDir::new(dir)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|e| e.depth() == 0 || !e.file_name().to_string_lossy().starts_with('.'))
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
    {
        let name = e.file_name().to_string_lossy().into_owned();
        if globs.is_some_and(|g| g.is_match(&name)) {
            continue;
        }
        let Ok(below) = e.path().strip_prefix(dir) else {
            continue;
        };
        let rel = below
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/");
        let rel = if prefix.is_empty() {
            rel
        } else {
            format!("{prefix}/{rel}")
        };
        files.push((e.path().to_path_buf(), rel));
    }
}

/// Writes a DAT from the files under `root`. `Ok(None)` when `cancelled`
/// said to stop; `Err("romFolderEmpty")` when there is nothing to list.
pub fn from_folder(
    root: &Path,
    o: &FolderOptions,
    store: &HashStore,
    progress: &mut dyn FnMut(u64, u64),
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<Option<Dat>, String> {
    let mut files = Vec::new();
    walk_into(root, "", ignore_set(o).as_ref(), &mut files);
    let name = root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "folder".into());
    from_listing(files, &name, o, store, progress, cancelled)
}

/// Writes a DAT from some games picked one by one: files, and folders
/// taken whole, as if they had all been put in one folder (a file is at
/// its top, a folder is a folder of it). One folder alone is
/// [`from_folder`]. The DAT is named, when `o` gives no name, for the
/// folder the first pick is in.
pub fn from_picks(
    picks: &[PathBuf],
    o: &FolderOptions,
    store: &HashStore,
    progress: &mut dyn FnMut(u64, u64),
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<Option<Dat>, String> {
    if let [one] = picks
        && one.is_dir()
    {
        return from_folder(one, o, store, progress, cancelled);
    }
    let globs = ignore_set(o);
    let mut files = Vec::new();
    let mut seen = BTreeSet::new();
    for p in picks {
        let Some(name) = p.file_name().map(|n| n.to_string_lossy().into_owned()) else {
            continue;
        };
        if !seen.insert(p.clone()) {
            continue;
        }
        if p.is_dir() {
            walk_into(p, &name, globs.as_ref(), &mut files);
        } else if p.is_file() && !globs.as_ref().is_some_and(|g| g.is_match(&name)) {
            files.push((p.clone(), name));
        }
    }
    let name = picks
        .first()
        .and_then(|p| p.parent())
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "picks".into());
    from_listing(files, &name, o, store, progress, cancelled)
}

/// The DAT of `files` (path, place below the top joined by `/`); `name`
/// when `o` gives none.
fn from_listing(
    files: Vec<(PathBuf, String)>,
    default_name: &str,
    o: &FolderOptions,
    store: &HashStore,
    progress: &mut dyn FnMut(u64, u64),
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<Option<Dat>, String> {
    if files.is_empty() {
        return Err("romFolderEmpty".into());
    }

    // Hash: archives opened (Auto), everything whole, or folders' files.
    let open_archives = o.mode == Mode::Auto;
    let to_open: Vec<PathBuf> = files
        .iter()
        .filter(|(p, _)| open_archives || !is_archive(p))
        .map(|(p, _)| p.clone())
        .collect();
    let wanted = |_: u64| true;
    let how = Reading {
        wanted: &wanted,
        strong: true,
        threads: if o.threads == 0 { 4 } else { o.threads },
        fresh: false,
        gentle: false,
        changed: None,
    };
    // In Folders and Whole modes the archives are plain files: hashed
    // below, not opened.
    let plain_archives: Vec<&PathBuf> = files
        .iter()
        .map(|(p, _)| p)
        .filter(|p| !open_archives && is_archive(p))
        .collect();
    let plain_bytes: u64 = plain_archives
        .iter()
        .filter_map(|p| std::fs::metadata(p).ok())
        .map(|m| m.len())
        .sum();
    let Some(containers) = examine_all(&to_open, &how, store, progress, cancelled) else {
        return Ok(None);
    };
    let mut by_path: HashMap<PathBuf, super::hash::Container> = containers
        .into_iter()
        .map(|c| (c.path.clone(), c))
        .collect();
    let mut plain: HashMap<PathBuf, super::hash::Hashes> = HashMap::new();
    let mut done = 0u64;
    for p in plain_archives {
        let tick = |n: u64| {
            let _ = n;
            !cancelled()
        };
        let Ok(mut f) = File::open(p) else { continue };
        match hash_stream(&mut f, true, &tick) {
            Ok(Some(h)) => {
                done += h.size;
                progress(done, plain_bytes);
                plain.insert(p.clone(), h);
            }
            Ok(None) => return Ok(None),
            Err(_) => {}
        }
    }

    let case = |s: String| if o.lowercase { s.to_lowercase() } else { s };
    let item_of = |name: String, h: &super::hash::Hashes| Item {
        kind: Kind::Rom,
        name: case(name),
        size: Some(h.size),
        crc32: Some(h.crc32),
        md5: if o.md5 { h.md5 } else { None },
        sha1: if o.sha1 { h.sha1 } else { None },
        ..Item::default()
    };
    let mut taken = BTreeSet::new();
    let mut games: Vec<(Entry, usize)> = Vec::new(); // entry, depth below root
    let mut folder_games: BTreeMap<String, usize> = BTreeMap::new();
    for (path, rel) in &files {
        let depth = rel.matches('/').count();
        let file_name = rel.rsplit('/').next().unwrap_or(rel).to_string();
        let whole_hash = |p: &PathBuf| -> Option<super::hash::Hashes> {
            by_path
                .get(p)
                .and_then(|c| c.inners.first())
                .and_then(|i| i.hashes)
                .or_else(|| plain.get(p).copied())
        };
        match o.mode {
            Mode::Folders if depth > 0 => {
                let top = rel.split('/').next().unwrap_or("").to_string();
                let Some(h) = whole_hash(path) else { continue };
                let inside = rel[top.len() + 1..].to_string();
                let idx = *folder_games.entry(top.clone()).or_insert_with(|| {
                    let n = unique(&mut taken, case(top.clone()));
                    games.push((
                        Entry {
                            name: n,
                            ..Entry::default()
                        },
                        1,
                    ));
                    games.len() - 1
                });
                games[idx].0.items.push(item_of(inside, &h));
            }
            Mode::Auto if is_archive(path) => {
                let Some(c) = by_path.remove(path) else {
                    continue;
                };
                let items: Vec<Item> = c
                    .inners
                    .iter()
                    .filter_map(|i| i.hashes.map(|h| item_of(i.name.clone(), &h)))
                    .collect();
                if items.is_empty() {
                    continue;
                }
                let n = unique(&mut taken, case(stem_of(&file_name)));
                // The archive's folder (below root) is kept for clones.
                let parent = (depth > 0).then(|| rel.rsplit('/').nth(1).unwrap_or("").to_string());
                games.push((
                    Entry {
                        name: n,
                        items,
                        parent,
                        ..Entry::default()
                    },
                    depth,
                ));
            }
            _ => {
                let Some(h) = whole_hash(path) else { continue };
                let n = unique(&mut taken, case(stem_of(&file_name)));
                let mut e = Entry {
                    name: n,
                    items: vec![item_of(file_name, &h)],
                    ..Entry::default()
                };
                if depth > 0 {
                    e.parent = Some(rel.rsplit('/').nth(1).unwrap_or("").to_string());
                }
                games.push((e, depth));
            }
        }
    }
    // Clones: a game inside a folder named for another game.
    let names: BTreeMap<String, String> = games
        .iter()
        .map(|(e, _)| (e.name.to_lowercase(), e.name.clone()))
        .collect();
    let mut entries: Vec<Entry> = games
        .into_iter()
        .map(|(mut e, _)| {
            e.parent = if o.clones_from_folders && o.mode != Mode::Folders {
                e.parent
                    .and_then(|f| names.get(&case(f).to_lowercase()).cloned())
                    .filter(|p| *p != e.name)
            } else {
                None
            };
            e
        })
        .collect();
    if let Some(src) = &o.inherit {
        let by_name: HashMap<&str, &Entry> =
            src.entries.iter().map(|e| (e.name.as_str(), e)).collect();
        for e in &mut entries {
            if let Some(s) = by_name.get(e.name.as_str()) {
                e.description = s.description.clone();
                e.year = s.year.clone();
                e.maker = s.maker.clone();
            }
        }
    }
    if entries.is_empty() {
        return Err("romFolderEmpty".into());
    }
    entries.sort_by_key(|e| e.name.to_lowercase());
    for e in &mut entries {
        if e.description.is_empty() {
            e.description = e.name.clone();
        }
    }
    let name = if o.name.is_empty() {
        default_name.to_string()
    } else {
        o.name.clone()
    };
    Ok(Some(Dat {
        description: if o.description.is_empty() {
            name.clone()
        } else {
            o.description.clone()
        },
        name,
        version: o.version.clone(),
        date: chrono::Local::now().format("%Y-%m-%d").to_string(),
        author: o.author.clone(),
        url: o.url.clone(),
        entries,
        skipped: 0,
    }))
}

// -------------------------------------------------------------------- diff

/// A game that is in both versions of a DAT but is not the same.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Changed {
    pub name: String,
    /// Files only the new version has / only the old one had.
    pub added: Vec<String>,
    pub removed: Vec<String>,
    /// Files with the same name and other size or hashes.
    pub corrected: Vec<String>,
    /// Files with the same content under another name (old, new).
    pub renamed: Vec<(String, String)>,
}

/// What changed from one version of a DAT to another.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Diff {
    pub old_version: String,
    pub new_version: String,
    /// Games of the new version only.
    pub added: Vec<String>,
    /// Games of the old version only.
    pub removed: Vec<String>,
    /// Games with other names and the same files (old, new): the files
    /// of a collection named for the old one are named for the new one by
    /// a scan with the new DAT.
    pub renamed: Vec<(String, String)>,
    pub changed: Vec<Changed>,
    pub unchanged: usize,
}

type Sig = (Option<u64>, Option<u32>, Option<[u8; 16]>, Option<[u8; 20]>);

fn sig(i: &Item) -> Sig {
    (i.size, i.crc32, i.md5, i.sha1)
}

/// The games' files by content, when every file has some: `None` for a
/// game whose content cannot say who it is.
fn content_key(e: &Entry) -> Option<Vec<Sig>> {
    if e.items.is_empty() || e.items.iter().any(|i| !i.has_hash()) {
        return None;
    }
    let mut v: Vec<Sig> = e.items.iter().map(sig).collect();
    v.sort();
    Some(v)
}

pub fn diff(old: &Dat, new: &Dat) -> Diff {
    let mut d = Diff {
        old_version: old.version.clone(),
        new_version: new.version.clone(),
        ..Diff::default()
    };
    // A DAT can repeat a game name: the first one counts.
    let first = |dat: &'_ Dat| -> HashMap<String, usize> {
        let mut m = HashMap::new();
        for (i, e) in dat.entries.iter().enumerate() {
            m.entry(e.name.clone()).or_insert(i);
        }
        m
    };
    let (old_at, new_at) = (first(old), first(new));
    let old_by: HashMap<&str, &Entry> = old_at
        .iter()
        .map(|(n, i)| (n.as_str(), &old.entries[*i]))
        .collect();
    let new_by: HashMap<&str, &Entry> = new_at
        .iter()
        .map(|(n, i)| (n.as_str(), &new.entries[*i]))
        .collect();
    // Games only in the old version, by content, to find renames.
    let mut gone: HashMap<Vec<Sig>, Vec<&Entry>> = HashMap::new();
    for (i, e) in old.entries.iter().enumerate() {
        if old_at.get(&e.name) == Some(&i)
            && !new_by.contains_key(e.name.as_str())
            && let Some(k) = content_key(e)
        {
            gone.entry(k).or_default().push(e);
        }
    }
    let mut renamed_old: BTreeSet<&str> = BTreeSet::new();
    for (i, e) in new.entries.iter().enumerate() {
        if new_at.get(&e.name) != Some(&i) {
            continue;
        }
        match old_by.get(e.name.as_str()) {
            Some(o) => match compare(o, e) {
                Some(c) => d.changed.push(c),
                None => d.unchanged += 1,
            },
            None => {
                let from = content_key(e)
                    .and_then(|k| gone.get_mut(&k))
                    .and_then(|v| v.pop());
                match from {
                    Some(o) => {
                        renamed_old.insert(o.name.as_str());
                        d.renamed.push((o.name.clone(), e.name.clone()));
                    }
                    None => d.added.push(e.name.clone()),
                }
            }
        }
    }
    for (i, e) in old.entries.iter().enumerate() {
        if old_at.get(&e.name) != Some(&i) {
            continue;
        }
        if !new_by.contains_key(e.name.as_str()) && !renamed_old.contains(e.name.as_str()) {
            d.removed.push(e.name.clone());
        }
    }
    d.added.sort();
    d.removed.sort();
    d.renamed.sort();
    d.changed.sort_by(|a, b| a.name.cmp(&b.name));
    d
}

fn compare(old: &Entry, new: &Entry) -> Option<Changed> {
    let o: HashMap<&str, &Item> = old.items.iter().map(|i| (i.name.as_str(), i)).collect();
    let n: HashMap<&str, &Item> = new.items.iter().map(|i| (i.name.as_str(), i)).collect();
    let mut c = Changed {
        name: new.name.clone(),
        ..Changed::default()
    };
    let mut only_old: Vec<&Item> = Vec::new();
    for i in &old.items {
        match n.get(i.name.as_str()) {
            Some(j) if sig(i) == sig(j) => {}
            Some(_) => c.corrected.push(i.name.clone()),
            None => only_old.push(i),
        }
    }
    let mut only_new: Vec<&Item> = new
        .items
        .iter()
        .filter(|i| !o.contains_key(i.name.as_str()))
        .collect();
    for i in only_old {
        if i.has_hash()
            && let Some(p) = only_new.iter().position(|j| sig(j) == sig(i))
        {
            let j = only_new.remove(p);
            c.renamed.push((i.name.clone(), j.name.clone()));
        } else {
            c.removed.push(i.name.clone());
        }
    }
    c.added = only_new.iter().map(|i| i.name.clone()).collect();
    (!(c.added.is_empty()
        && c.removed.is_empty()
        && c.corrected.is_empty()
        && c.renamed.is_empty()))
    .then_some(c)
}

impl Diff {
    /// The text a person reads (and the CLI prints without `--json`).
    pub fn to_text(&self, label: &dyn Fn(&str) -> String) -> String {
        let mut o = String::new();
        let _ = writeln!(
            o,
            "{}: {} → {}",
            label("romDiffVersions"),
            if self.old_version.is_empty() {
                "?"
            } else {
                &self.old_version
            },
            if self.new_version.is_empty() {
                "?"
            } else {
                &self.new_version
            },
        );
        let _ = writeln!(
            o,
            "{}: {} · {}: {} · {}: {} · {}: {} · {}: {}",
            label("romDiffAdded"),
            self.added.len(),
            label("romDiffRemoved"),
            self.removed.len(),
            label("romDiffRenamed"),
            self.renamed.len(),
            label("romDiffChanged"),
            self.changed.len(),
            label("romDiffSame"),
            self.unchanged
        );
        let mut section = |title: &str, lines: Vec<String>| {
            if !lines.is_empty() {
                let _ = writeln!(o, "\n{title}");
                for l in lines {
                    let _ = writeln!(o, "  {l}");
                }
            }
        };
        section(&label("romDiffAdded"), self.added.clone());
        section(&label("romDiffRemoved"), self.removed.clone());
        section(
            &label("romDiffRenamed"),
            self.renamed
                .iter()
                .map(|(a, b)| format!("{a} → {b}"))
                .collect(),
        );
        let mut ch = Vec::new();
        for c in &self.changed {
            ch.push(c.name.clone());
            for a in &c.added {
                ch.push(format!("    + {a}"));
            }
            for r in &c.removed {
                ch.push(format!("    - {r}"));
            }
            for r in &c.corrected {
                ch.push(format!("    ≠ {r}"));
            }
            for (a, b) in &c.renamed {
                ch.push(format!("    {a} → {b}"));
            }
        }
        section(&label("romDiffChanged"), ch);
        o
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(name: &str, n: u8) -> Item {
        Item {
            name: name.into(),
            size: Some(u64::from(n)),
            crc32: Some(u32::from(n) * 7919),
            ..Item::default()
        }
    }

    fn entry(name: &str, items: Vec<Item>) -> Entry {
        Entry {
            name: name.into(),
            description: name.into(),
            items,
            ..Entry::default()
        }
    }

    #[test]
    fn picked_games_are_as_if_in_one_folder() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("snes");
        let b = d.path().join("other");
        std::fs::create_dir_all(a.join("Set Game")).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(a.join("Picked One.sfc"), b"one").unwrap();
        std::fs::write(a.join("Left Out.sfc"), b"no").unwrap();
        std::fs::write(b.join("Picked Two.sfc"), b"two").unwrap();
        std::fs::write(b.join("notes.txt"), b"x").unwrap();
        std::fs::write(a.join("Set Game").join("a.bin"), b"a").unwrap();
        std::fs::write(a.join("Set Game").join("b.bin"), b"b").unwrap();
        let o = FolderOptions {
            mode: Mode::Folders,
            md5: false,
            ignore: vec!["*.txt".into()],
            ..FolderOptions::default()
        };
        let picks = [
            a.join("Picked One.sfc"),
            b.join("Picked Two.sfc"),
            b.join("notes.txt"),
            a.join("Set Game"),
            a.join("Picked One.sfc"),
        ];
        let dat = from_picks(&picks, &o, &HashStore::memory(), &mut |_, _| {}, &|| false)
            .unwrap()
            .unwrap();
        assert_eq!(dat.name, "snes");
        let names: Vec<&str> = dat.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["Picked One", "Picked Two", "Set Game"]);
        let set = &dat.entries[2];
        let items: Vec<&str> = set.items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(items, ["a.bin", "b.bin"]);
        assert!(
            set.items
                .iter()
                .all(|i| i.md5.is_none() && i.sha1.is_some())
        );
        // One folder alone is the folder's DAT.
        let whole = from_picks(
            std::slice::from_ref(&b),
            &o,
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert_eq!(whole.name, "other");
        assert_eq!(whole.entries.len(), 1);
    }

    #[test]
    fn xml_round_trips_through_the_reader() {
        let dat = Dat {
            name: "Made <up> & more".into(),
            version: "1".into(),
            entries: vec![entry("One \"A\"", vec![item("a.bin", 1), item("b.bin", 2)])],
            ..Dat::default()
        };
        let back = super::super::dat::parse(&to_xml(&dat)).unwrap();
        assert_eq!(back.name, dat.name);
        assert_eq!(back.entries[0].name, "One \"A\"");
        assert_eq!(back.entries[0].items, dat.entries[0].items);
    }

    #[test]
    fn diff_finds_every_kind_of_change() {
        let old = Dat {
            version: "1".into(),
            entries: vec![
                entry("Same", vec![item("s", 1)]),
                entry("Old name", vec![item("x", 2)]),
                entry("Gone", vec![item("g", 3)]),
                entry("Fixed", vec![item("f", 4), item("h", 5)]),
                entry("Files", vec![item("p", 6), item("q", 7)]),
            ],
            ..Dat::default()
        };
        let new = Dat {
            version: "2".into(),
            entries: vec![
                entry("Same", vec![item("s", 1)]),
                entry("New name", vec![item("x", 2)]),
                entry("Fresh", vec![item("n", 8)]),
                entry("Fixed", vec![item("f", 9), item("h", 5)]),
                entry("Files", vec![item("p2", 6), item("r", 10)]),
            ],
            ..Dat::default()
        };
        let d = diff(&old, &new);
        assert_eq!(d.unchanged, 1);
        assert_eq!(d.added, vec!["Fresh"]);
        assert_eq!(d.removed, vec!["Gone"]);
        assert_eq!(d.renamed, vec![("Old name".into(), "New name".into())]);
        assert_eq!(d.changed.len(), 2);
        let fixed = d.changed.iter().find(|c| c.name == "Fixed").unwrap();
        assert_eq!(fixed.corrected, vec!["f"]);
        let files = d.changed.iter().find(|c| c.name == "Files").unwrap();
        assert_eq!(files.renamed, vec![("p".into(), "p2".into())]);
        assert_eq!(files.removed, vec!["q"]);
        assert_eq!(files.added, vec!["r"]);
    }
}
