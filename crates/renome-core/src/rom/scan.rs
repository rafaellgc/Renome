//! Finding which file is which: the files of some folders are read, matched
//! with the DATs by size and hash (never by name), and a report says what
//! is complete, partial, missing, unknown or repeated, and which renames
//! would put the right names on what was identified.
//!
//! Nothing is changed here: the renames come out as the operations the
//! rest of the program applies (with the History and undo).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::dat::{Dat, Entry, Item, Kind, Status};
use super::hash::{self, Container, HashStore, Hashes, Reading};
use crate::apply::Operation;

// ---------------------------------------------------------------- options

/// What a check does.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    Off,
    /// Tells what it finds.
    #[default]
    Verify,
    /// Tells, and puts it right in the plan.
    Fix,
}

impl Mode {
    pub fn on(self) -> bool {
        self != Mode::Off
    }
}

/// The checks, each on its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Checks {
    /// Items of the DAT that were not found. (Only tells.)
    pub missing: Mode,
    /// Files with another name than the DAT gives them.
    pub name: Mode,
    /// The same, when the name differs only in capitals.
    pub case: Mode,
    /// Files named as an item but of another size. (Only tells.)
    pub size: Mode,
    /// Files named as an item, of its size, with other content. (Only tells.)
    pub hash: Mode,
    /// Files that do not belong (by the ignore list). (Only tells.)
    pub unneeded: Mode,
}

impl Default for Checks {
    fn default() -> Self {
        Checks {
            missing: Mode::Verify,
            name: Mode::Verify,
            case: Mode::Verify,
            size: Mode::Verify,
            hash: Mode::Verify,
            unneeded: Mode::Verify,
        }
    }
}

impl Checks {
    /// Names and capitals put right.
    pub fn fixing() -> Checks {
        Checks {
            name: Mode::Fix,
            case: Mode::Fix,
            ..Checks::default()
        }
    }
}

/// Where identified files are sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dest {
    pub dir: PathBuf,
    /// Copied (the original stays); otherwise moved.
    pub copy: bool,
    /// In a folder named for the DAT.
    pub by_dat: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Options {
    pub checks: Checks,
    /// Only the DATs whose name has this text (capitals do not matter).
    pub system: String,
    /// Names (with `*` and `?`) of files that do not belong.
    pub ignore: Vec<String>,
    /// Only files with these extensions (empty: all).
    pub extensions: Vec<String>,
    /// Files read at once (0: as the computer has cores, up to 4).
    pub threads: usize,
    /// Read everything again, not trusting what was kept.
    pub fresh: bool,
    /// List the items nobody has dumped.
    pub show_nodump: bool,
    /// The name of a loose file, from the DAT's fields.
    pub loose_name: String,
    /// The name of an archive that holds a whole game.
    pub archive_name: String,
    pub dest: Option<Dest>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            checks: Checks::default(),
            system: String::new(),
            ignore: Vec::new(),
            extensions: Vec::new(),
            threads: 0,
            fresh: false,
            show_nodump: true,
            loose_name: "{file}".into(),
            archive_name: "{game}".into(),
            dest: None,
        }
    }
}

const FIELDS: [&str; 9] = [
    "file",
    "item",
    "ext",
    "game",
    "description",
    "year",
    "maker",
    "parent",
    "system",
];

/// `romTemplateField` when a name pattern has a `{field}` that does not
/// exist.
pub fn check_template(t: &str) -> Result<(), String> {
    let mut rest = t;
    while let Some(i) = rest.find('{') {
        let Some(j) = rest[i..].find('}') else {
            return Err("romTemplateField".into());
        };
        if !FIELDS.contains(&&rest[i + 1..i + j]) {
            return Err("romTemplateField".into());
        }
        rest = &rest[i + j + 1..];
    }
    Ok(())
}

// ----------------------------------------------------------------- report

/// Where a file is: loose, or inside an archive.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    pub path: PathBuf,
    pub inner: Option<String>,
}

/// What a game's file is like in the collection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum State {
    /// Found, named as the DAT says.
    Ok,
    /// Found, with another name.
    WrongName,
    /// Found, with the name's capitals different.
    CaseOnly,
    /// A file known to be a wrong dump, found.
    BadDump,
    Missing,
    /// Nobody has it: it cannot be found.
    NoDump,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemReport {
    pub name: String,
    pub status: Status,
    pub state: State,
    pub found: Vec<Place>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    Complete,
    Partial,
    Absent,
    /// Nothing in it can be found (all without dump).
    Empty,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryReport {
    pub name: String,
    pub description: String,
    pub verdict: Verdict,
    pub items: Vec<ItemReport>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatReport {
    pub name: String,
    pub description: String,
    pub version: String,
    pub entries: Vec<EntryReport>,
}

/// Why a file is not identified, when there is a hint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Hint {
    None,
    /// Named as an item, of another size.
    OtherSize,
    /// Named as an item, of its size, other content.
    OtherContent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Unknown {
    pub place: Place,
    pub size: u64,
    pub hint: Hint,
    /// The item it is named as, with `hint`.
    pub named: Option<String>,
}

/// A rename left out, and why.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Left {
    pub from: PathBuf,
    pub to: PathBuf,
    /// `exists`, `repeated`, `same`.
    pub why: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Totals {
    pub files: usize,
    pub bytes: u64,
    pub identified: usize,
    pub unknown: usize,
    pub repeated: usize,
    pub unreadable: usize,
    pub ignored: usize,
    pub games: usize,
    pub complete: usize,
    pub partial: usize,
    pub absent: usize,
    pub empty: usize,
    pub missing: usize,
    pub nodump: usize,
    pub bad_dumps: usize,
    pub renames: usize,
    pub not_renamed: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub dats: Vec<DatReport>,
    pub unknown: Vec<Unknown>,
    /// The same content in more than one place.
    pub repeated: Vec<Vec<Place>>,
    /// Named right, but not where they are to go (with a destination).
    pub misplaced: Vec<Place>,
    /// Identified files that fit several games and no name decides.
    pub ambiguous: Vec<Place>,
    /// Left out by the ignore list or the extensions.
    pub ignored: Vec<PathBuf>,
    pub unreadable: Vec<PathBuf>,
    pub operations: Vec<Operation>,
    pub left: Vec<Left>,
    pub totals: Totals,
}

impl Report {
    /// The games the lists show: leave out those whose verdict is not
    /// wanted.
    pub fn only(&mut self, complete: bool, partial: bool, absent: bool) {
        for d in &mut self.dats {
            d.entries.retain(|e| match e.verdict {
                Verdict::Complete => complete,
                Verdict::Partial => partial,
                Verdict::Absent | Verdict::Empty => absent,
            });
        }
    }

    /// The games of the verdicts wanted, at most `limit` of each DAT (the
    /// window shows long lists in parts).
    pub fn games(
        &self,
        complete: bool,
        partial: bool,
        absent: bool,
        limit: usize,
    ) -> Vec<DatReport> {
        self.dats
            .iter()
            .map(|d| DatReport {
                name: d.name.clone(),
                description: d.description.clone(),
                version: d.version.clone(),
                entries: d
                    .entries
                    .iter()
                    .filter(|e| match e.verdict {
                        Verdict::Complete => complete,
                        Verdict::Partial => partial,
                        Verdict::Absent | Verdict::Empty => absent,
                    })
                    .take(limit)
                    .cloned()
                    .collect(),
            })
            .collect()
    }

    /// The games found complete, one per line (with the description).
    pub fn present_list(&self, description: bool) -> Vec<String> {
        self.list(|v| v == Verdict::Complete, description)
    }

    /// The games not complete, one per line (with the description).
    pub fn missing_list(&self, description: bool) -> Vec<String> {
        self.list(
            |v| matches!(v, Verdict::Partial | Verdict::Absent),
            description,
        )
    }

    fn list(&self, want: impl Fn(Verdict) -> bool, description: bool) -> Vec<String> {
        let mut out = Vec::new();
        for d in &self.dats {
            for e in d.entries.iter().filter(|e| want(e.verdict)) {
                out.push(
                    if description && !e.description.is_empty() && e.description != e.name {
                        format!("{} — {}", e.name, e.description)
                    } else {
                        e.name.clone()
                    },
                );
            }
        }
        out
    }
}

// ------------------------------------------------------------------ index

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Ref {
    dat: u32,
    entry: u32,
    item: u32,
}

/// The DATs' files by what identifies them.
struct Index<'a> {
    dats: Vec<&'a Dat>,
    by_size_crc: HashMap<(u64, u32), Vec<Ref>>,
    by_crc: HashMap<u32, Vec<Ref>>,
    by_sha1: HashMap<[u8; 20], Vec<Ref>>,
    by_md5: HashMap<[u8; 16], Vec<Ref>>,
    by_name: HashMap<String, Vec<Ref>>,
    sizes: HashSet<u64>,
    sizeless: bool,
    needs_strong: bool,
}

fn base(name: &str) -> &str {
    name.rsplit(['/', '\\']).next().unwrap_or(name)
}

impl<'a> Index<'a> {
    fn new(dats: &[&'a Dat]) -> Self {
        let mut i = Index {
            dats: dats.to_vec(),
            by_size_crc: HashMap::new(),
            by_crc: HashMap::new(),
            by_sha1: HashMap::new(),
            by_md5: HashMap::new(),
            by_name: HashMap::new(),
            sizes: HashSet::new(),
            sizeless: false,
            needs_strong: false,
        };
        for (d, dat) in dats.iter().enumerate() {
            for (e, entry) in dat.entries.iter().enumerate() {
                for (n, item) in entry.items.iter().enumerate() {
                    let r = Ref {
                        dat: d as u32,
                        entry: e as u32,
                        item: n as u32,
                    };
                    i.by_name
                        .entry(base(&item.name).to_lowercase())
                        .or_default()
                        .push(r);
                    if item.status == Status::NoDump {
                        continue;
                    }
                    match item.size {
                        Some(s) => {
                            i.sizes.insert(s);
                        }
                        None => i.sizeless = true,
                    }
                    match (item.crc32, item.size) {
                        (Some(c), Some(s)) => i.by_size_crc.entry((s, c)).or_default().push(r),
                        (Some(c), None) => i.by_crc.entry(c).or_default().push(r),
                        (None, _) => {
                            i.needs_strong = true;
                            if let Some(h) = item.sha1 {
                                i.by_sha1.entry(h).or_default().push(r);
                            }
                            if let Some(h) = item.md5 {
                                i.by_md5.entry(h).or_default().push(r);
                            }
                        }
                    }
                }
            }
        }
        i
    }

    fn item(&self, r: Ref) -> &Item {
        &self.dats[r.dat as usize].entries[r.entry as usize].items[r.item as usize]
    }

    fn entry(&self, r: Ref) -> &Entry {
        &self.dats[r.dat as usize].entries[r.entry as usize]
    }

    fn wanted(&self, size: u64) -> bool {
        self.sizeless || self.sizes.contains(&size)
    }

    /// The items a file with these hashes can be.
    fn candidates(&self, h: &Hashes) -> Vec<Ref> {
        let mut all: Vec<Ref> = Vec::new();
        let mut add = |v: Option<&Vec<Ref>>| all.extend(v.into_iter().flatten().copied());
        add(self.by_size_crc.get(&(h.size, h.crc32)));
        add(self.by_crc.get(&h.crc32));
        add(h.sha1.as_ref().and_then(|s| self.by_sha1.get(s)));
        add(h.md5.as_ref().and_then(|s| self.by_md5.get(s)));
        let mut seen = HashSet::new();
        all.retain(|r| seen.insert(*r) && consistent(self.item(*r), h));
        all
    }

    /// Whether the candidates differ in a hash the file's weak reading
    /// lacks (two games alike by CRC, told apart by SHA-1).
    fn undecided(&self, cands: &[Ref], h: &Hashes) -> bool {
        if h.strong() || cands.len() < 2 {
            return false;
        }
        let first = self.item(cands[0]);
        cands[1..].iter().any(|r| {
            let i = self.item(*r);
            (i.sha1.is_some() && i.sha1 != first.sha1) || (i.md5.is_some() && i.md5 != first.md5)
        })
    }
}

fn consistent(item: &Item, h: &Hashes) -> bool {
    item.size.is_none_or(|s| s == h.size)
        && item.crc32.is_none_or(|c| c == h.crc32)
        && match (item.md5, h.md5) {
            (Some(a), Some(b)) => a == b,
            _ => true,
        }
        && match (item.sha1, h.sha1) {
            (Some(a), Some(b)) => a == b,
            _ => true,
        }
}

// --------------------------------------------------------------- the scan

struct Found {
    place: Place,
    size: u64,
    hashes: Option<Hashes>,
    refs: Vec<Ref>,
}

/// Characters a file name cannot have on some system, and the dots and
/// spaces that cannot end one.
fn clean(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    s.trim_end_matches(['.', ' ']).to_string()
}

/// A name pattern filled in from a game and one of its files.
fn render(pattern: &str, dat: &Dat, e: &Entry, item: Option<&Item>) -> String {
    let file = item.map(|i| base(&i.name).to_string()).unwrap_or_default();
    let (stem, ext) = match file.rsplit_once('.') {
        Some((s, x)) if !s.is_empty() => (s.to_string(), x.to_string()),
        _ => (file.clone(), String::new()),
    };
    let mut out = String::new();
    let mut rest = pattern;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        let Some(j) = rest[i..].find('}') else { break };
        out.push_str(match &rest[i + 1..i + j] {
            "file" => file.as_str(),
            "item" => stem.as_str(),
            "ext" => ext.as_str(),
            "game" => e.name.as_str(),
            "description" => e.description.as_str(),
            "year" => e.year.as_str(),
            "maker" => e.maker.as_str(),
            "parent" => e.parent.as_deref().unwrap_or(""),
            "system" => dat.name.as_str(),
            _ => "",
        });
        rest = &rest[i + j + 1..];
    }
    out.push_str(rest);
    clean(&out)
}

fn walk(roots: &[PathBuf]) -> Vec<(PathBuf, usize)> {
    let mut out = Vec::new();
    for (r, root) in roots.iter().enumerate() {
        if root.is_file() {
            out.push((root.clone(), r));
            continue;
        }
        for e in walkdir::WalkDir::new(root)
            .follow_links(false)
            .sort_by_file_name()
            .into_iter()
            .filter_entry(|e| e.depth() == 0 || !e.file_name().to_string_lossy().starts_with('.'))
            .filter_map(Result::ok)
            .filter(|e| e.file_type().is_file())
        {
            out.push((e.into_path(), r));
        }
    }
    out
}

fn globs(patterns: &[String]) -> Option<globset::GlobSet> {
    let mut b = globset::GlobSetBuilder::new();
    for p in patterns.iter().filter(|p| !p.trim().is_empty()) {
        b.add(
            globset::GlobBuilder::new(p.trim())
                .case_insensitive(true)
                .build()
                .ok()?,
        );
    }
    b.build().ok()
}

/// Examines the files in `roots` against `dats` and reports. `Ok(None)`
/// when `cancelled` said to stop; errors are `romTemplateField` and the
/// like.
pub fn scan(
    dats: &[Dat],
    roots: &[PathBuf],
    opts: &Options,
    store: &HashStore,
    progress: &mut dyn FnMut(u64, u64),
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<Option<Report>, String> {
    check_template(&opts.loose_name)?;
    check_template(&opts.archive_name)?;
    let system = opts.system.trim().to_lowercase();
    let chosen: Vec<&Dat> = dats
        .iter()
        .filter(|d| system.is_empty() || d.name.to_lowercase().contains(&system))
        .collect();
    let index = Index::new(&chosen);
    let mut report = Report::default();

    // Which files are looked at.
    let ignore = globs(&opts.ignore);
    let exts: HashSet<String> = opts
        .extensions
        .iter()
        .map(|e| e.trim().trim_start_matches('.').to_lowercase())
        .filter(|e| !e.is_empty())
        .collect();
    let mut paths = Vec::new();
    let mut root_of: HashMap<PathBuf, usize> = HashMap::new();
    for (p, r) in walk(roots) {
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let ext = p
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let skip = ignore.as_ref().is_some_and(|g| g.is_match(&name))
            || (!exts.is_empty() && !exts.contains(&ext));
        if skip {
            report.ignored.push(p);
        } else {
            root_of.insert(p.clone(), r);
            paths.push(p);
        }
    }

    // Reading.
    let threads = if opts.threads == 0 {
        std::thread::available_parallelism()
            .map_or(2, |n| n.get())
            .min(4)
    } else {
        opts.threads
    };
    let wanted = |s: u64| index.wanted(s);
    let how = Reading {
        wanted: &wanted,
        strong: index.needs_strong,
        threads,
        fresh: opts.fresh,
    };
    let Some(mut containers) = hash::examine_all(&paths, &how, store, progress, cancelled) else {
        return Ok(None);
    };
    let mut found = to_found(&containers, &index);

    // Two items the CRC cannot tell apart: read those files again, with MD5
    // and SHA-1.
    let undecided: Vec<PathBuf> = {
        let mut v: Vec<PathBuf> = found
            .iter()
            .filter(|f| {
                f.hashes
                    .as_ref()
                    .is_some_and(|h| index.undecided(&f.refs, h))
            })
            .map(|f| f.place.path.clone())
            .collect();
        v.sort();
        v.dedup();
        v
    };
    if !undecided.is_empty() {
        let again = Reading {
            strong: true,
            ..how
        };
        let Some(strong) = hash::examine_all(&undecided, &again, store, &mut |_, _| {}, cancelled)
        else {
            return Ok(None);
        };
        containers.retain(|c| !undecided.contains(&c.path));
        containers.extend(strong);
        found = to_found(&containers, &index);
    }
    for c in &containers {
        if c.broken || c.inners.iter().any(|i| i.unreadable) {
            report.unreadable.push(c.path.clone());
        }
    }

    // What each game has.
    let mut have: HashMap<Ref, Vec<usize>> = HashMap::new();
    for (n, f) in found.iter().enumerate() {
        for r in &f.refs {
            have.entry(*r).or_default().push(n);
        }
    }
    let name_state = |f: &Found, r: Ref| -> State {
        let item = index.item(r);
        // Folders do not count: the name is the last part.
        let have = match &f.place.inner {
            Some(i) => base(i).to_string(),
            None => f
                .place
                .path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
        };
        let want = base(&item.name);
        if have == want {
            State::Ok
        } else if have.to_lowercase() == want.to_lowercase() {
            State::CaseOnly
        } else {
            State::WrongName
        }
    };

    // The tree: games, their files.
    let mut t = Totals::default();
    for (d, dat) in index.dats.iter().enumerate() {
        let mut dr = DatReport {
            name: dat.name.clone(),
            description: dat.description.clone(),
            version: dat.version.clone(),
            entries: Vec::new(),
        };
        for (e, entry) in dat.entries.iter().enumerate() {
            let mut items = Vec::new();
            let (mut real, mut got) = (0usize, 0usize);
            for (n, item) in entry.items.iter().enumerate() {
                let r = Ref {
                    dat: d as u32,
                    entry: e as u32,
                    item: n as u32,
                };
                let places: Vec<usize> = have.get(&r).cloned().unwrap_or_default();
                let state = if item.status == Status::NoDump {
                    t.nodump += 1;
                    State::NoDump
                } else {
                    real += 1;
                    if places.is_empty() {
                        t.missing += 1;
                        State::Missing
                    } else {
                        got += 1;
                        let best = places
                            .iter()
                            .map(|p| name_state(&found[*p], r))
                            .min_by_key(|s| match s {
                                State::Ok => 0,
                                State::CaseOnly => 1,
                                _ => 2,
                            })
                            .unwrap_or(State::Ok);
                        if item.status == Status::BadDump {
                            t.bad_dumps += 1;
                            State::BadDump
                        } else {
                            best
                        }
                    }
                };
                if state == State::NoDump && !opts.show_nodump {
                    continue;
                }
                items.push(ItemReport {
                    name: item.name.clone(),
                    status: item.status,
                    state,
                    found: places.iter().map(|p| found[*p].place.clone()).collect(),
                });
            }
            let verdict = if real == 0 {
                Verdict::Empty
            } else if got == real {
                Verdict::Complete
            } else if got == 0 {
                Verdict::Absent
            } else {
                Verdict::Partial
            };
            t.games += 1;
            match verdict {
                Verdict::Complete => t.complete += 1,
                Verdict::Partial => t.partial += 1,
                Verdict::Absent => t.absent += 1,
                Verdict::Empty => t.empty += 1,
            }
            dr.entries.push(EntryReport {
                name: entry.name.clone(),
                description: entry.description.clone(),
                verdict,
                items,
            });
        }
        report.dats.push(dr);
    }

    // The files that are not in any DAT, with a hint when named as an item.
    for f in found.iter().filter(|f| f.refs.is_empty()) {
        let name = f
            .place
            .inner
            .as_deref()
            .map(base)
            .map(String::from)
            .or_else(|| {
                f.place
                    .path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
            })
            .unwrap_or_default();
        let mut hint = Hint::None;
        let mut named = None;
        if let Some(rs) = index.by_name.get(&name.to_lowercase()) {
            let r = rs[0];
            let item = index.item(r);
            if item.status != Status::NoDump {
                named = Some(item.name.clone());
                hint = match (item.size, &f.hashes) {
                    (Some(s), _) if s != f.size => Hint::OtherSize,
                    (_, Some(_)) => Hint::OtherContent,
                    _ => Hint::None,
                };
            }
        }
        if (hint == Hint::OtherSize && !opts.checks.size.on())
            || (hint == Hint::OtherContent && !opts.checks.hash.on())
        {
            hint = Hint::None;
            named = None;
        }
        report.unknown.push(Unknown {
            place: f.place.clone(),
            size: f.size,
            hint,
            named,
        });
    }

    // The same content in more than one place.
    let mut same: BTreeMap<(u64, u32), Vec<Place>> = BTreeMap::new();
    for f in found.iter().filter(|f| !f.refs.is_empty()) {
        if let Some(h) = &f.hashes {
            same.entry((h.size, h.crc32))
                .or_default()
                .push(f.place.clone());
        }
    }
    report.repeated = same.into_values().filter(|g| g.len() > 1).collect();

    // Renames and sends.
    plan(&index, &found, &root_of, roots, opts, &mut report);

    t.files = containers.len();
    t.bytes = containers.iter().map(|c| c.size).sum();
    t.identified = found.iter().filter(|f| !f.refs.is_empty()).count();
    t.unknown = report.unknown.len();
    t.repeated = report.repeated.len();
    t.ignored = report.ignored.len();
    t.unreadable = report.unreadable.len();
    t.renames = report.operations.len();
    t.not_renamed = report.left.len();
    report.totals = t;
    Ok(Some(report))
}

fn to_found(containers: &[Container], index: &Index) -> Vec<Found> {
    let mut out = Vec::new();
    for c in containers {
        for i in &c.inners {
            let place = Place {
                path: c.path.clone(),
                inner: c.archive.then(|| i.name.clone()),
            };
            let refs = i
                .hashes
                .as_ref()
                .map(|h| index.candidates(h))
                .unwrap_or_default();
            out.push(Found {
                place,
                size: i.size,
                hashes: i.hashes,
                refs,
            });
        }
        if c.broken {
            out.push(Found {
                place: Place {
                    path: c.path.clone(),
                    inner: None,
                },
                size: c.size,
                hashes: None,
                refs: Vec::new(),
            });
        }
    }
    out
}

/// The renames (and sends) that give the identified files their names.
fn plan(
    index: &Index,
    found: &[Found],
    root_of: &HashMap<PathBuf, usize>,
    roots: &[PathBuf],
    opts: &Options,
    report: &mut Report,
) {
    let fix_name = opts.checks.name == Mode::Fix;
    let fix_case = opts.checks.case == Mode::Fix;
    if !fix_name && !fix_case && opts.dest.is_none() {
        return;
    }
    // The files of each container.
    let mut by_path: BTreeMap<&Path, Vec<&Found>> = BTreeMap::new();
    for f in found {
        by_path.entry(f.place.path.as_path()).or_default().push(f);
    }
    let mut wanted_ops: Vec<(PathBuf, PathBuf, String)> = Vec::new();
    let mut taken_content: HashSet<(u64, u32)> = HashSet::new();
    for (path, parts) in &by_path {
        let archive = parts.iter().any(|f| f.place.inner.is_some());
        let target = if archive {
            archive_name(index, parts, opts)
        } else {
            loose_name(index, parts[0], opts, report)
        };
        let Some((new_stem_or_name, dat)) = target else {
            continue;
        };
        let current = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let new_name = if archive {
            let ext = path
                .extension()
                .map(|e| format!(".{}", e.to_string_lossy()))
                .unwrap_or_default();
            format!("{new_stem_or_name}{ext}")
        } else {
            new_stem_or_name
        };
        let differs = new_name != current;
        let case_only = differs && new_name.to_lowercase() == current.to_lowercase();
        let rename = differs && ((case_only && fix_case) || (!case_only && fix_name));
        // Two copies of one file: only the first is named.
        if !archive
            && let Some(h) = &parts[0].hashes
            && !taken_content.insert((h.size, h.crc32))
            && (rename || opts.dest.is_some())
        {
            report.left.push(Left {
                from: path.to_path_buf(),
                to: path.with_file_name(&new_name),
                why: "repeated".into(),
            });
            continue;
        }
        let final_name = if rename { new_name } else { current.clone() };
        match &opts.dest {
            Some(d) => {
                let mut dir = d.dir.clone();
                if d.by_dat {
                    dir.push(clean(&dat));
                }
                let to = dir.join(&final_name);
                if to == *path {
                    continue;
                }
                wanted_ops.push((path.to_path_buf(), to, String::new()));
            }
            None => {
                if rename {
                    wanted_ops.push((
                        path.to_path_buf(),
                        path.with_file_name(&final_name),
                        String::new(),
                    ));
                }
            }
        }
    }
    // Conflicts: a name already taken, or asked twice.
    let froms: HashSet<PathBuf> = wanted_ops.iter().map(|o| o.0.clone()).collect();
    let mut targets: HashSet<PathBuf> = HashSet::new();
    for (from, to, _) in wanted_ops {
        let exists = to.exists() && !froms.contains(&to) && !same_file(&from, &to);
        if exists || !targets.insert(to.clone()) {
            report.left.push(Left {
                from,
                to,
                why: if exists { "exists" } else { "repeated" }.into(),
            });
            continue;
        }
        let within = root_of
            .get(&from)
            .and_then(|r| roots.get(*r))
            .filter(|r| r.is_dir())
            .cloned();
        report.operations.push(Operation {
            copy: opts.dest.as_ref().is_some_and(|d| d.copy),
            within: opts.dest.is_some().then_some(within).flatten(),
            from,
            to,
        });
    }
    if let Some(d) = &opts.dest {
        // Named right and not where they go.
        let _ = d;
        for f in found
            .iter()
            .filter(|f| !f.refs.is_empty() && f.place.inner.is_none())
        {
            if !report.operations.iter().any(|o| o.from == f.place.path)
                && !report.left.iter().any(|l| l.from == f.place.path)
            {
                report.misplaced.push(f.place.clone());
            }
        }
    }
}

fn same_file(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(x), Ok(y)) if x == y)
}

/// The name of a loose file that was identified, and the DAT it is from.
fn loose_name(
    index: &Index,
    f: &Found,
    opts: &Options,
    report: &mut Report,
) -> Option<(String, String)> {
    if f.refs.is_empty() {
        return None;
    }
    let current = f
        .place
        .path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let names: Vec<(String, &Dat)> = f
        .refs
        .iter()
        .map(|r| {
            let dat = index.dats[r.dat as usize];
            (
                render(&opts.loose_name, dat, index.entry(*r), Some(index.item(*r))),
                dat,
            )
        })
        .collect();
    // Already named as one of them: left as it is.
    if let Some((n, dat)) = names.iter().find(|(n, _)| *n == current) {
        return Some((n.clone(), dat.name.clone()));
    }
    let distinct: HashSet<&String> = names.iter().map(|(n, _)| n).collect();
    if distinct.len() == 1 {
        return Some((names[0].0.clone(), names[0].1.name.clone()));
    }
    report.ambiguous.push(f.place.clone());
    None
}

/// The name an archive gets when it holds one whole game, and the DAT.
fn archive_name(index: &Index, parts: &[&Found], opts: &Options) -> Option<(String, String)> {
    if parts.iter().any(|f| f.refs.is_empty()) || parts.is_empty() {
        return None;
    }
    // The games every file belongs to, and that have nothing else to find.
    let mut games: Option<HashSet<(u32, u32)>> = None;
    for f in parts {
        let these: HashSet<(u32, u32)> = f.refs.iter().map(|r| (r.dat, r.entry)).collect();
        games = Some(match games {
            None => these,
            Some(g) => g.intersection(&these).copied().collect(),
        });
    }
    let mut whole: Vec<(u32, u32)> = games?
        .into_iter()
        .filter(|(d, e)| {
            let entry = &index.dats[*d as usize].entries[*e as usize];
            let real: Vec<usize> = entry
                .items
                .iter()
                .enumerate()
                .filter(|(_, i)| i.status != Status::NoDump && i.kind != Kind::Sample)
                .map(|(n, _)| n)
                .collect();
            real.iter().all(|n| {
                parts.iter().any(|f| {
                    f.refs
                        .iter()
                        .any(|r| r.dat == *d && r.entry == *e && r.item as usize == *n)
                })
            })
        })
        .collect();
    whole.sort();
    // A clone holds the parent's files too: the one with the fewest files
    // is the game itself.
    let size = |g: &(u32, u32)| index.dats[g.0 as usize].entries[g.1 as usize].items.len();
    let fewest = whole.iter().map(size).min()?;
    let best: Vec<&(u32, u32)> = whole.iter().filter(|g| size(g) == fewest).collect();
    let current = parts[0]
        .place
        .path
        .file_stem()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let named: Vec<(String, &Dat)> = best
        .iter()
        .map(|(d, e)| {
            let dat = index.dats[*d as usize];
            (
                render(&opts.archive_name, dat, &dat.entries[*e as usize], None),
                dat,
            )
        })
        .collect();
    if let Some((n, dat)) = named.iter().find(|(n, _)| *n == current) {
        return Some((n.clone(), dat.name.clone()));
    }
    if named.len() == 1 {
        return Some((named[0].0.clone(), named[0].1.name.clone()));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    /// A made-up system: three games, one of them a clone, one with a bad
    /// dump and one nobody dumped. Files of pseudo-random bytes.
    pub(crate) fn bytes(seed: u8, len: usize) -> Vec<u8> {
        let mut x = (seed as u32).wrapping_mul(2654435761).wrapping_add(12345);
        (0..len)
            .map(|_| {
                x = x.wrapping_mul(1664525).wrapping_add(1013904223);
                (x >> 24) as u8
            })
            .collect()
    }

    fn hex8(b: &[u8]) -> String {
        format!("{:08x}", crc32fast::hash(b))
    }

    pub(crate) fn dat_xml() -> String {
        let a = bytes(1, 300);
        let b = bytes(2, 500);
        let c = bytes(3, 40);
        let g = bytes(4, 20);
        format!(
            r#"<?xml version="1.0"?><datafile><header><name>Made Up System</name><version>7</version></header>
<game name="Alpha Tale"><description>Alpha Tale (made up)</description><rom name="Alpha Tale.bin" size="{}" crc="{}"/></game>
<game name="Beta Run"><rom name="beta.rom" size="{}" crc="{}"/><rom name="beta.dat" size="{}" crc="{}"/><rom name="beta.lost" status="nodump" size="9"/></game>
<game name="Gamma Dash" cloneof="Alpha Tale"><rom name="Gamma Dash.bin" size="{}" crc="{}" status="baddump"/></game>
</datafile>"#,
            a.len(),
            hex8(&a),
            b.len(),
            hex8(&b),
            c.len(),
            hex8(&c),
            g.len(),
            hex8(&g)
        )
    }

    fn run(dat: &str, root: &Path, opts: &Options) -> Report {
        let dats = vec![super::super::dat::parse(dat).unwrap()];
        scan(
            &dats,
            &[root.to_path_buf()],
            opts,
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap()
    }

    fn put(dir: &Path, name: &str, data: &[u8]) {
        let p = dir.join(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, data).unwrap();
    }

    #[test]
    fn files_are_identified_by_content_not_name() {
        let d = tempfile::tempdir().unwrap();
        put(d.path(), "wrong name.bin", &bytes(1, 300));
        put(d.path(), "ALPHA TALE.BIN.bak", &bytes(9, 300));
        let r = run(&dat_xml(), d.path(), &Options::default());
        let alpha = &r.dats[0].entries[0];
        assert_eq!(alpha.verdict, Verdict::Complete);
        assert_eq!(alpha.items[0].state, State::WrongName);
        // Same size, other content, a name like the item's: told apart.
        assert_eq!(r.totals.identified, 1);
        assert_eq!(r.unknown.len(), 1);
        assert_eq!(r.dats[0].entries[1].verdict, Verdict::Absent);
        assert_eq!(r.totals.nodump, 1);
        assert_eq!((r.totals.complete, r.totals.absent), (1, 2));
    }

    #[test]
    fn renaming_gives_the_names_of_the_dat() {
        let d = tempfile::tempdir().unwrap();
        put(d.path(), "x.bin", &bytes(1, 300));
        put(d.path(), "sub/beta.rom", &bytes(2, 500));
        put(d.path(), "BETA.DAT", &bytes(3, 40));
        let opts = Options {
            checks: Checks::fixing(),
            ..Options::default()
        };
        let r = run(&dat_xml(), d.path(), &opts);
        let to: Vec<String> = r
            .operations
            .iter()
            .map(|o| o.to.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(r.operations.len(), 2, "{to:?}");
        assert!(to.contains(&"Alpha Tale.bin".to_string()));
        assert!(to.contains(&"beta.dat".to_string()), "capitals put right");
        assert_eq!(r.dats[0].entries[1].verdict, Verdict::Complete);
        // Only verifying changes nothing and plans nothing.
        let r = run(&dat_xml(), d.path(), &Options::default());
        assert!(r.operations.is_empty());
    }

    #[test]
    fn a_name_already_taken_or_a_copy_is_left_alone() {
        let d = tempfile::tempdir().unwrap();
        put(d.path(), "a.bin", &bytes(1, 300));
        put(d.path(), "b.bin", &bytes(1, 300));
        put(d.path(), "other/Alpha Tale.bin", &bytes(7, 11));
        put(d.path(), "Alpha Tale.bin", &bytes(8, 12));
        let opts = Options {
            checks: Checks::fixing(),
            ..Options::default()
        };
        let r = run(&dat_xml(), d.path(), &opts);
        assert!(r.operations.is_empty(), "{:?}", r.operations);
        assert_eq!(r.left.len(), 2);
        assert_eq!(r.repeated.len(), 1);
    }

    #[test]
    fn archives_are_read_inside_and_named_for_the_game() {
        let d = tempfile::tempdir().unwrap();
        let zip = |name: &str, files: &[(&str, Vec<u8>)]| {
            let mut z = zip::ZipWriter::new(std::fs::File::create(d.path().join(name)).unwrap());
            let o = zip::write::SimpleFileOptions::default();
            for (n, b) in files {
                z.start_file(*n, o).unwrap();
                z.write_all(b).unwrap();
            }
            z.finish().unwrap();
        };
        zip(
            "one.zip",
            &[("beta.rom", bytes(2, 500)), ("beta.dat", bytes(3, 40))],
        );
        zip("half.zip", &[("beta.rom", bytes(2, 500))]);
        zip(
            "junk.zip",
            &[("beta.rom", bytes(2, 500)), ("readme.txt", bytes(5, 20))],
        );
        let opts = Options {
            checks: Checks::fixing(),
            ..Options::default()
        };
        let r = run(&dat_xml(), d.path(), &opts);
        let names: Vec<String> = r
            .operations
            .iter()
            .map(|o| o.to.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        // Only the archive that holds the whole game is named for it.
        assert_eq!(names, vec!["Beta Run.zip".to_string()], "{:?}", r.left);
        assert_eq!(r.dats[0].entries[1].verdict, Verdict::Complete);
        assert_eq!(r.unknown.len(), 1);
        assert_eq!(r.unknown[0].place.inner.as_deref(), Some("readme.txt"));
    }

    #[test]
    fn bad_dumps_and_hints_are_told() {
        let d = tempfile::tempdir().unwrap();
        // Content that matches the bad dump of the clone (4 bytes, CRC ffff... is not a real CRC: no match),
        // a file named as an item with another size, another content.
        put(d.path(), "beta.rom", &bytes(2, 501));
        put(d.path(), "beta.dat", &bytes(4, 40));
        let r = run(&dat_xml(), d.path(), &Options::default());
        let hints: Vec<(Hint, Option<String>)> = r
            .unknown
            .iter()
            .map(|u| (u.hint, u.named.clone()))
            .collect();
        assert!(
            hints.contains(&(Hint::OtherSize, Some("beta.rom".into()))),
            "{hints:?}"
        );
        assert!(
            hints.contains(&(Hint::OtherContent, Some("beta.dat".into()))),
            "{hints:?}"
        );
        let off = Options {
            checks: Checks {
                size: Mode::Off,
                hash: Mode::Off,
                ..Checks::default()
            },
            ..Options::default()
        };
        let r = run(&dat_xml(), d.path(), &off);
        assert!(r.unknown.iter().all(|u| u.hint == Hint::None));
    }

    #[test]
    fn the_filters_leave_files_out() {
        let d = tempfile::tempdir().unwrap();
        put(d.path(), "a.bin", &bytes(1, 300));
        put(d.path(), "notes.txt", b"hi");
        put(d.path(), ".hidden/b.bin", &bytes(2, 500));
        let opts = Options {
            ignore: vec!["*.TXT".into()],
            ..Options::default()
        };
        let r = run(&dat_xml(), d.path(), &opts);
        assert_eq!(r.ignored.len(), 1);
        assert_eq!(r.totals.files, 1, "hidden folders are not entered");
        let opts = Options {
            system: "no such system".into(),
            ..Options::default()
        };
        let r = run(&dat_xml(), d.path(), &opts);
        assert!(r.dats.is_empty());
        assert_eq!(r.unknown.len(), 2, "nothing to match: both unknown");
    }

    #[test]
    fn sending_to_a_folder_names_and_places() {
        let d = tempfile::tempdir().unwrap();
        let src = d.path().join("src");
        let out = d.path().join("out");
        put(&src, "x.bin", &bytes(1, 300));
        let opts = Options {
            checks: Checks::fixing(),
            dest: Some(Dest {
                dir: out.clone(),
                copy: true,
                by_dat: true,
            }),
            ..Options::default()
        };
        let r = run(&dat_xml(), &src, &opts);
        assert_eq!(r.operations.len(), 1);
        let o = &r.operations[0];
        assert!(o.copy && o.to == out.join("Made Up System").join("Alpha Tale.bin"));
    }

    #[test]
    fn templates_are_checked_and_filled() {
        assert!(check_template("{game} ({year})").is_ok());
        assert_eq!(check_template("{nope}").unwrap_err(), "romTemplateField");
        assert_eq!(check_template("{game").unwrap_err(), "romTemplateField");
        let dat = super::super::dat::parse(&dat_xml()).unwrap();
        let e = &dat.entries[0];
        assert_eq!(
            render("{system}/{game}.{ext}", &dat, e, Some(&e.items[0])),
            "Made Up System_Alpha Tale.bin"
        );
    }

    #[test]
    fn games_are_chosen_by_verdict_and_limited() {
        let d = tempfile::tempdir().unwrap();
        put(d.path(), "a.bin", &bytes(1, 300));
        let r = run(&dat_xml(), d.path(), &Options::default());
        let names = |g: Vec<DatReport>| -> Vec<String> {
            g.into_iter()
                .flat_map(|d| d.entries)
                .map(|e| e.name)
                .collect()
        };
        assert_eq!(names(r.games(true, false, false, 10)), vec!["Alpha Tale"]);
        assert_eq!(
            names(r.games(false, false, true, 10)),
            vec!["Beta Run", "Gamma Dash"]
        );
        assert_eq!(names(r.games(true, true, true, 2)).len(), 2);
    }

    #[test]
    fn lists_come_out_one_game_per_line() {
        let d = tempfile::tempdir().unwrap();
        put(d.path(), "a.bin", &bytes(1, 300));
        let r = run(&dat_xml(), d.path(), &Options::default());
        assert_eq!(r.present_list(false), vec!["Alpha Tale"]);
        assert_eq!(
            r.present_list(true),
            vec!["Alpha Tale — Alpha Tale (made up)"]
        );
        assert_eq!(r.missing_list(false), vec!["Beta Run", "Gamma Dash"]);
        let mut r = r;
        r.only(false, false, false);
        assert!(r.dats[0].entries.is_empty());
    }
}
