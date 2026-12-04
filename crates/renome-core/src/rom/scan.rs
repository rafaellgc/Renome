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
use super::export::Groups;
use super::hash::{self, Container, HashStore, Hashes, Reading};
use crate::apply::Operation;

mod setexam;
pub use setexam::{SetIssue, SetState};

// ---------------------------------------------------------------- options

/// Where identified files are sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dest {
    pub dir: PathBuf,
    /// Copied (the original stays); otherwise moved.
    pub copy: bool,
    /// In a folder named for the DAT.
    pub by_dat: bool,
    /// In the folders this pattern says, levels apart by `/` (see
    /// [`folder_levels`]); instead of `by_dat` when not empty.
    #[serde(default)]
    pub folders: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Options {
    /// Names (with `*` and `?`) of files that do not belong.
    pub ignore: Vec<String>,
    /// Only files with these extensions (empty: all).
    pub extensions: Vec<String>,
    /// Files read at once (0: as the computer has cores, up to 4).
    pub threads: usize,
    /// Read everything again, not trusting what was kept.
    pub fresh: bool,
    /// Spare the computer: one file at a time, at a lower priority.
    pub gentle: bool,
    /// List the items nobody has dumped.
    pub show_nodump: bool,
    /// The name of a loose file, from the DAT's fields.
    pub loose_name: String,
    /// The name of an archive that holds a whole game.
    pub archive_name: String,
    pub dest: Option<Dest>,
    /// A loose ROM found trimmed is written whole (filled up to the DAT's
    /// size) when it is named.
    pub untrim: bool,
    /// A loose Nintendo 64 image in another order of bytes is written in
    /// the DATs' order (and named `.z64`, as the DAT) when it is named.
    pub unswap: bool,
    /// A loose ROM found through what follows its header is written
    /// without it when it is named, for a DAT that says it is headerless
    /// ([`super::headers::headerless_dat`]).
    pub unheader: bool,
    /// How the sets are kept (see [`super::rebuild::Mode`]): the exam is by
    /// set, against what that arrangement asks of each. `None`: not by set.
    pub arrangement: Option<super::rebuild::Mode>,
    /// Where the track sheets (`.cue`, `.gdi`) the person keeps are: a
    /// game that lacks only a sheet the DAT lists is told the one to put.
    pub sheets: Vec<PathBuf>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            ignore: Vec::new(),
            extensions: Vec::new(),
            threads: 0,
            fresh: false,
            gentle: false,
            show_nodump: true,
            loose_name: "{file}".into(),
            archive_name: "{game}".into(),
            dest: None,
            untrim: false,
            unswap: false,
            unheader: false,
            arrangement: None,
            sheets: Vec::new(),
        }
    }
}

const FIELDS: [&str; 13] = [
    "file",
    "item",
    "ext",
    "game",
    "description",
    "year",
    "maker",
    "parent",
    "system",
    "title",
    "letter",
    "region",
    "languages",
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
    /// Not found, and in no public collection (MIA): not counted as
    /// missing. Found, it is any other file.
    Mia,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemReport {
    pub name: String,
    pub status: Status,
    pub state: State,
    pub found: Vec<Place>,
    /// What the DAT says the file is (kept as numbers; [`Report::filled`]
    /// turns what a list shows into text in `expect`).
    #[serde(skip)]
    pub want: Want,
    /// The size and hashes of a missing file, as text, to look for it by.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expect: Option<Expected>,
}

/// The size and hashes a DAT gives a file.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Want {
    pub size: Option<u64>,
    pub crc32: Option<u32>,
    pub md5: Option<[u8; 16]>,
    pub sha1: Option<[u8; 20]>,
}

/// [`Want`] as text.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Expected {
    pub size: Option<u64>,
    pub crc32: String,
    pub md5: String,
    pub sha1: String,
}

impl Want {
    pub fn text(&self) -> Expected {
        Expected {
            size: self.size,
            crc32: self.crc32.map(|c| format!("{c:08x}")).unwrap_or_default(),
            md5: self.md5.map(|h| super::dat::hex(&h)).unwrap_or_default(),
            sha1: self.sha1.map(|h| super::dat::hex(&h)).unwrap_or_default(),
        }
    }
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
    /// How many files the game has in the DAT (those of a game nothing
    /// was found of are not kept: a collection can hold hundreds of
    /// thousands of them).
    #[serde(default)]
    pub files: usize,
    pub items: Vec<ItemReport>,
    /// Files inside archives that hold this game and something the DAT
    /// does not know (the leftovers).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extras: Vec<Place>,
    /// With one game per family: what became of it in the choice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pick: Option<super::select::Pick>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatReport {
    pub name: String,
    pub description: String,
    pub version: String,
    /// How many games the DAT has.
    #[serde(default)]
    pub games: usize,
    /// No file of the list is any game of it: its games are not listed
    /// (they would all be missing) and are not counted in the totals.
    #[serde(default)]
    pub idle: bool,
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
    /// Files of games kept, copies and files no DAT knows: as `lots` counts
    /// them (each file of the list once, as the list tells it).
    pub identified: usize,
    pub unknown: usize,
    pub repeated: usize,
    /// The files by what the Game rule does with them.
    #[serde(default)]
    pub lots: Tally,
    pub unreadable: usize,
    pub ignored: usize,
    pub games: usize,
    pub complete: usize,
    pub partial: usize,
    pub absent: usize,
    pub empty: usize,
    pub missing: usize,
    pub nodump: usize,
    /// Items in no public collection (MIA) that were not found: they are not
    /// in the count of missing.
    #[serde(default)]
    pub mia: usize,
    pub bad_dumps: usize,
    pub renames: usize,
    pub not_renamed: usize,
    /// DATs none of whose games has a file in the list, and their games
    /// (not in the counts of games above).
    #[serde(default)]
    pub idle_dats: usize,
    #[serde(default)]
    pub idle_games: usize,
    /// One game per family was chosen: the counts of games above are of
    /// the chosen ones.
    #[serde(default)]
    pub one_game: bool,
    /// The game selection left kinds or languages out: the counts of
    /// games above are without them.
    #[serde(default)]
    pub narrowed: bool,
    /// Kept versions with a better one in the DAT.
    #[serde(default)]
    pub upgrades: usize,
    /// Versions owned outside the choice.
    #[serde(default)]
    pub outside: usize,
    /// With an arrangement: the sets as it asks, and those that are not.
    #[serde(default)]
    pub sets_ok: usize,
    #[serde(default)]
    pub sets_bad: usize,
}

/// What became of a file (loose, or an archive) in the scan: the rule
/// names the file by it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Fate {
    /// Nothing in it is in a DAT.
    #[default]
    Unknown,
    /// Identified (and named, unless it already is).
    Identified,
    /// An archive that holds some of a game's files and nothing else, but
    /// not all of them: the game is incomplete in it.
    Partial,
    /// An archive that holds files the DAT does not know besides (or
    /// instead of) a game's: it has leftovers.
    Extras,
    /// The same content as an earlier file, which took the name.
    Repeated,
    /// Fits several games and no name decides.
    Ambiguous,
    /// Could not be read.
    Unreadable,
    /// Left out by the ignore list or the extensions.
    Ignored,
    /// Not looked at yet (the list changed since the last scan).
    Pending,
}

impl Fate {
    /// A file the program cannot say what it is (or has not looked at):
    /// it is not sent anywhere until the person says.
    pub fn unidentified(self) -> bool {
        !matches!(self, Fate::Identified | Fate::Repeated)
    }
}

/// What the Game rule does with a file of the list, by what the exam made
/// of it: the one way the list, its totals, the question before renaming,
/// the report and the command line tell the files apart (each counted
/// once, in one of these).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Lot {
    /// A game the collection keeps: renamed, moved, written again or left
    /// as it is.
    Kept,
    /// A copy of a game (or of a file) another file of the list holds.
    Repeated,
    /// A version the selection of games leaves out.
    Outside,
    /// Nothing in it is in a DAT.
    Unknown,
    /// Stays as it is: part of a game, a game with files no DAT knows, one
    /// that fits several games, one that could not be read, one left out
    /// by the ignore list or the extensions.
    Held,
    /// Not examined yet (the list changed since the exam).
    Pending,
}

impl Lot {
    /// What renaming discards (to the quarantine folder, or the trash).
    pub fn discarded(self) -> bool {
        matches!(self, Lot::Repeated | Lot::Outside | Lot::Unknown)
    }
}

/// How many files of each [`Lot`] (they add up to `files`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Tally {
    pub files: usize,
    pub kept: usize,
    pub repeated: usize,
    pub outside: usize,
    pub unknown: usize,
    pub held: usize,
    pub pending: usize,
}

impl Tally {
    pub fn add(&mut self, lot: Lot) {
        self.files += 1;
        *match lot {
            Lot::Kept => &mut self.kept,
            Lot::Repeated => &mut self.repeated,
            Lot::Outside => &mut self.outside,
            Lot::Unknown => &mut self.unknown,
            Lot::Held => &mut self.held,
            Lot::Pending => &mut self.pending,
        } += 1;
    }

    pub fn of<'a>(results: impl IntoIterator<Item = &'a FileResult>) -> Tally {
        let mut t = Tally::default();
        for r in results {
            t.add(r.lot());
        }
        t
    }

    /// The files renaming discards.
    pub fn discarded(&self) -> usize {
        self.repeated + self.outside + self.unknown
    }
}

/// One file's result: what the rom rule reads to name it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FileResult {
    pub fate: Fate,
    /// The whole file name it is to have, when it is not that already.
    pub name: Option<String>,
    /// The DAT it was identified in.
    pub dat: String,
    /// The game (its name in the DAT); for an archive left alone, the
    /// game it comes closest to.
    pub game: String,
    /// For a loose file, its name in the DAT (the name it has in a zip made
    /// of the game).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub item: String,
    /// For a loose file, the name a zip made of its game has (without the
    /// extension).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub pack: String,
    /// For a loose file, how many files the game has that can be found
    /// (what a zip of it holds when whole).
    pub game_files: usize,
    /// How many of the game's files are missing: in the collection for a
    /// loose or whole file, in the archive for one left alone.
    pub missing: usize,
    /// How many files in an archive the DAT does not know (or that are
    /// not the game's); for one identified, those it is written without.
    pub extra: usize,
    /// For an archive that holds a whole game: the files inside whose
    /// names are not the DAT's, as (name now, name in the DAT), and the
    /// files no DAT knows, which are left out (name now, empty).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub inside: Vec<(String, String)>,
    /// For a loose file: what it needs to be the DAT's file, when it is
    /// written so as it is named (trimmed, another order of bytes, a
    /// header the DAT does not count; see [`Options::untrim`] and the two
    /// after it).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<super::headers::Fix>,
    /// With one game per family: what became of its game in the choice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pick: Option<super::select::Pick>,
    /// For a loose file of a game that lacks track sheets the DAT lists:
    /// those the person's sheet library has exactly as listed, to be put
    /// beside the game as it is named. For an archive that lacks only
    /// such sheets: the same, to be written inside it (`name` is then the
    /// path inside), and the archive counts as the whole game.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sheets: Vec<SheetFill>,
    /// For a copy ([`Fate::Repeated`]): the file of the list that holds
    /// the same game (or the same content), the one that stays.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_of: Option<PathBuf>,
}

impl Report {
    /// The files counted by what the Game rule does with them (see
    /// [`Lot`]), in the totals: again once the choice of games marks the
    /// versions it leaves out.
    pub fn count_lots(&mut self) {
        let lots = Tally::of(self.files.values());
        self.totals.lots = lots;
        self.totals.identified = lots.kept;
        self.totals.unknown = lots.unknown;
        self.totals.repeated = lots.repeated;
    }
}

impl FileResult {
    /// The folder of its own a loose file of a game of several files goes
    /// into while the game is incomplete (named as its archive would be),
    /// so its files stay together, apart from the whole games; none for
    /// anything else (a whole game, an archive, one file).
    pub fn own_folder(&self) -> Option<String> {
        (self.lot() == Lot::Kept
            && !self.item.is_empty()
            && self.game_files > 1
            && self.missing > 0)
            .then(|| {
                if self.pack.is_empty() {
                    clean(&self.game)
                } else {
                    self.pack.clone()
                }
            })
            .filter(|f| !f.is_empty())
    }

    /// What the Game rule does with the file (see [`Lot`]).
    pub fn lot(&self) -> Lot {
        match self.fate {
            Fate::Identified if self.pick == Some(super::select::Pick::Outside) => Lot::Outside,
            Fate::Identified => Lot::Kept,
            Fate::Repeated => Lot::Repeated,
            Fate::Unknown => Lot::Unknown,
            Fate::Pending => Lot::Pending,
            Fate::Partial | Fate::Extras | Fate::Ambiguous | Fate::Unreadable | Fate::Ignored => {
                Lot::Held
            }
        }
    }
}

/// A track sheet the library has for a game that lacks it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetFill {
    /// Its name in the DAT (the last part).
    pub name: String,
    /// The file of the library that is it.
    pub from: PathBuf,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    /// What became of each file examined (the rule's view of the scan).
    #[serde(default)]
    pub files: BTreeMap<PathBuf, FileResult>,
    pub dats: Vec<DatReport>,
    pub unknown: Vec<Unknown>,
    /// The same content in more than one place.
    pub repeated: Vec<Vec<Place>>,
    /// Named right, but not where they are to go (with a destination).
    pub misplaced: Vec<Place>,
    /// With an arrangement: the sets that are not as it asks.
    #[serde(default)]
    pub sets: Vec<SetIssue>,
    /// Identified files that fit several games and no name decides.
    pub ambiguous: Vec<Place>,
    /// Left out by the ignore list or the extensions.
    pub ignored: Vec<PathBuf>,
    pub unreadable: Vec<PathBuf>,
    /// Read again from scratch: files whose content changed with no change
    /// of size or date since they were last read (silent damage).
    #[serde(default)]
    pub changed: Vec<Place>,
    /// The lists above by folder (see [`Report::grouped`]); what the
    /// window's report and the exports show.
    #[serde(default)]
    pub groups: Groups,
    pub operations: Vec<Operation>,
    pub left: Vec<Left>,
    pub totals: Totals,
}

impl Report {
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
                games: d.games,
                idle: d.idle,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Ref {
    dat: u32,
    entry: u32,
    item: u32,
}

/// Items by a key, kept sorted: a lookup is a binary search, and nothing
/// is allocated per key (a collection of DATs can hold millions of items).
struct Sorted<K>(Vec<(K, Ref)>);

impl<K: Ord + Copy> Sorted<K> {
    fn new() -> Self {
        Sorted(Vec::new())
    }

    fn add(&mut self, key: K, r: Ref) {
        self.0.push((key, r));
    }

    /// Once all are added: by key, and by place in the DATs within a key
    /// (so the first item of a DAT comes first).
    fn finish(&mut self) {
        self.0.sort_unstable();
        self.0.shrink_to_fit();
    }

    /// The items with this key, in the order of the DATs.
    fn get<'s>(&'s self, key: &'s K) -> impl Iterator<Item = Ref> + 's {
        let at = self.0.partition_point(|e| e.0 < *key);
        self.0[at..]
            .iter()
            .take_while(move |e| e.0 == *key)
            .map(|e| e.1)
    }
}

/// The DATs' files by what identifies them.
struct Index<'a> {
    dats: Vec<&'a Dat>,
    by_size_crc: Sorted<(u64, u32)>,
    by_crc: Sorted<u32>,
    by_sha1: Sorted<[u8; 20]>,
    by_md5: Sorted<[u8; 16]>,
    sizes: HashSet<u64>,
    sizeless: bool,
    needs_strong: bool,
}

/// For each game on a BIOS (`romof` up to an `isbios` entry), which of
/// its items are the BIOS's own files (same hash, or the same name as
/// one of the BIOS's when there is no hash to compare).
fn bios_files(dat: &Dat) -> HashMap<usize, HashSet<usize>> {
    let by_name: HashMap<&str, usize> = dat
        .entries
        .iter()
        .enumerate()
        .map(|(i, e)| (e.name.as_str(), i))
        .collect();
    let bios_of = |mut i: usize| -> Option<usize> {
        // A short walk: game, parent, BIOS (a loop in a bad DAT ends).
        for _ in 0..8 {
            let e = &dat.entries[i];
            if e.is_bios {
                return Some(i);
            }
            i = *by_name.get(e.bios_of.as_deref()?)?;
        }
        None
    };
    let mut out = HashMap::new();
    for (i, e) in dat.entries.iter().enumerate() {
        if e.is_bios || e.bios_of.is_none() {
            continue;
        }
        let Some(b) = bios_of(i) else { continue };
        let bios = &dat.entries[b];
        let same = |a: &Item, x: &Item| match (a.sha1, x.sha1, a.crc32, x.crc32) {
            (Some(p), Some(q), _, _) => p == q,
            (_, _, Some(p), Some(q)) => p == q && a.size == x.size,
            _ => a.name == x.name,
        };
        let items: HashSet<usize> = e
            .items
            .iter()
            .enumerate()
            .filter(|(_, it)| bios.items.iter().any(|x| same(it, x)))
            .map(|(n, _)| n)
            .collect();
        if !items.is_empty() {
            out.insert(i, items);
        }
    }
    out
}

fn base(name: &str) -> &str {
    name.rsplit(['/', '\\']).next().unwrap_or(name)
}

impl<'a> Index<'a> {
    fn new(dats: &[&'a Dat]) -> Self {
        let mut i = Index {
            dats: dats.to_vec(),
            by_size_crc: Sorted::new(),
            by_crc: Sorted::new(),
            by_sha1: Sorted::new(),
            by_md5: Sorted::new(),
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
                        (Some(c), Some(s)) => i.by_size_crc.add((s, c), r),
                        (Some(c), None) => i.by_crc.add(c, r),
                        (None, _) => {
                            i.needs_strong = true;
                            if let Some(h) = item.sha1 {
                                i.by_sha1.add(h, r);
                            }
                            if let Some(h) = item.md5 {
                                i.by_md5.add(h, r);
                            }
                        }
                    }
                }
            }
        }
        i.by_size_crc.finish();
        i.by_crc.finish();
        i.by_sha1.finish();
        i.by_md5.finish();
        i
    }

    /// The first item of the DATs for each of these names (lower case, the
    /// last part of the name): what an unknown file is named like.
    fn first_named(&self, names: &HashSet<String>) -> HashMap<String, Ref> {
        let mut out = HashMap::new();
        if names.is_empty() {
            return out;
        }
        for (d, dat) in self.dats.iter().enumerate() {
            for (e, entry) in dat.entries.iter().enumerate() {
                for (n, item) in entry.items.iter().enumerate() {
                    let low = base(&item.name).to_lowercase();
                    if names.contains(&low) {
                        out.entry(low).or_insert(Ref {
                            dat: d as u32,
                            entry: e as u32,
                            item: n as u32,
                        });
                    }
                }
            }
        }
        out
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
        let mut all: Vec<Ref> = self.by_size_crc.get(&(h.size, h.crc32)).collect();
        all.extend(self.by_crc.get(&h.crc32));
        if let Some(s) = &h.sha1 {
            all.extend(self.by_sha1.get(s));
        }
        if let Some(s) = &h.md5 {
            all.extend(self.by_md5.get(s));
        }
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
    /// A Nintendo 64 image found through the DATs' order of its bytes.
    swap: Option<super::headers::Swap>,
    /// How it was found when not as it is: the header left off, the order
    /// of bytes, the fill of a trimmed ROM (`size`/`crc32`: what it is
    /// then).
    fix: Option<super::headers::Fix>,
}

/// Characters a file name cannot have on some system, and the dots and
/// spaces that cannot end one.
/// The words a folder pattern may have.
const FOLDER_FIELDS: [&str; 6] = ["system", "game", "title", "letter", "region", "languages"];

/// `romTemplateField` when a folder pattern has a `{field}` it cannot.
pub fn check_folders(t: &str) -> Result<(), String> {
    let mut rest = t;
    while let Some(i) = rest.find('{') {
        let Some(j) = rest[i..].find('}') else {
            return Err("romTemplateField".into());
        };
        if !FOLDER_FIELDS.contains(&&rest[i + 1..i + j]) {
            return Err("romTemplateField".into());
        }
        rest = &rest[i + j + 1..];
    }
    Ok(())
}

/// The folders of a game's file by a pattern (`{region}/{letter}`): the
/// levels are apart by `/` in the pattern, each filled in and made fit for a
/// folder name; a level that comes out empty is left out. `{region}` is
/// one region here (see `filter::folder_region`), so a game of
/// several does not make a folder of its own.
pub fn folder_levels(pattern: &str, dat: &str, game: &str) -> Vec<String> {
    pattern
        .split(['/', '\\'])
        .map(|level| {
            let mut out = String::new();
            let mut rest = level;
            while let Some(i) = rest.find('{') {
                out.push_str(&rest[..i]);
                let Some(j) = rest[i..].find('}') else { break };
                match &rest[i + 1..i + j] {
                    "system" => out.push_str(dat),
                    "game" => out.push_str(game),
                    "title" => out.push_str(super::filter::title(game)),
                    "letter" => out.push_str(&super::filter::letter(game)),
                    "region" => out.push_str(&super::filter::folder_region(game)),
                    "languages" => {
                        out.push_str(&super::filter::languages(game).collect::<Vec<_>>().join(","))
                    }
                    _ => {}
                }
                rest = &rest[i + j + 1..];
            }
            out.push_str(rest);
            clean(out.trim())
        })
        .filter(|l| !l.is_empty() && l != "." && l != "..")
        .collect()
}

pub(super) fn clean(name: &str) -> String {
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
    // A disk image's name in a DAT has no extension; the file's is `.chd`.
    let file = item
        .map(|i| {
            let n = base(&i.name);
            if i.kind == Kind::Disk && !n.to_lowercase().ends_with(".chd") {
                format!("{n}.chd")
            } else {
                n.to_string()
            }
        })
        .unwrap_or_default();
    let (stem, ext) = match file.rsplit_once('.') {
        Some((s, x)) if !s.is_empty() => (s.to_string(), x.to_string()),
        _ => (file.clone(), String::new()),
    };
    let mut out = String::new();
    let mut rest = pattern;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        let Some(j) = rest[i..].find('}') else { break };
        use std::borrow::Cow::{Borrowed, Owned};
        out.push_str(&match &rest[i + 1..i + j] {
            "file" => Borrowed(file.as_str()),
            "item" => Borrowed(stem.as_str()),
            "ext" => Borrowed(ext.as_str()),
            "game" => Borrowed(e.name.as_str()),
            "description" => Borrowed(e.description.as_str()),
            "year" => Borrowed(e.year.as_str()),
            "maker" => Borrowed(e.maker.as_str()),
            "parent" => Borrowed(e.parent.as_deref().unwrap_or("")),
            "system" => Borrowed(dat.name.as_str()),
            "title" => Borrowed(super::filter::title(&e.name)),
            "letter" => Owned(super::filter::letter(&e.name)),
            "region" => Owned(super::filter::region(&e.name)),
            "languages" => Owned(
                super::filter::languages(&e.name)
                    .collect::<Vec<_>>()
                    .join(","),
            ),
            _ => Borrowed(""),
        });
        rest = &rest[i + j + 1..];
    }
    out.push_str(rest);
    clean(&out)
}

/// The folder the originals of rewritten archives (and whatever was in
/// the way) are kept in, beside them.
pub const REPLACED: &str = "_replaced";

/// Whether `p` lies in a `_replaced` folder: the originals kept there are
/// backups for the History, never files to rename, fix or convert again
/// (that would leave the entry that put them there unable to undo).
pub fn in_replaced(p: &Path) -> bool {
    p.parent()
        .is_some_and(|d| d.components().any(|c| c.as_os_str() == REPLACED))
}

/// The files under `roots` (a file given is itself), with the root each
/// is under. `_replaced` folders below a root are left out (see
/// [`in_replaced`]).
pub fn walk(roots: &[PathBuf]) -> Vec<(PathBuf, usize)> {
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
            .filter_entry(|e| {
                e.depth() == 0
                    || !(e.file_name().to_string_lossy().starts_with('.')
                        || (e.file_type().is_dir() && e.file_name() == REPLACED))
            })
            .filter_map(Result::ok)
            .filter(|e| e.file_type().is_file())
        {
            out.push((e.into_path(), r));
        }
    }
    out
}

pub(super) fn globs(patterns: &[String]) -> Option<globset::GlobSet> {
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
    let chosen: Vec<&Dat> = dats.iter().collect();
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
            || (!exts.is_empty() && !exts.contains(&ext))
            || in_replaced(&p);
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
    let changed = std::sync::Mutex::new(Vec::new());
    let how = Reading {
        wanted: &wanted,
        strong: index.needs_strong,
        threads,
        fresh: opts.fresh,
        gentle: opts.gentle,
        changed: opts.fresh.then_some(&changed),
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
    report.changed = std::mem::take(&mut *changed.lock().unwrap_or_else(|e| e.into_inner()))
        .into_iter()
        .map(|(path, inner)| Place { path, inner })
        .collect();
    report
        .changed
        .sort_by(|a, b| a.path.cmp(&b.path).then(a.inner.cmp(&b.inner)));

    // An archive that lacks only track sheets the library has exactly: it
    // counts as the whole game (the sheets go in when it is renamed).
    let sheet_lib = (!opts.sheets.is_empty()).then(|| super::sheets::Library::new(&opts.sheets));
    let listed = found.len();
    if let Some(lib) = &sheet_lib {
        let mut by_archive: BTreeMap<&Path, Vec<&Found>> = BTreeMap::new();
        for f in found.iter().filter(|f| f.place.inner.is_some()) {
            by_archive
                .entry(f.place.path.as_path())
                .or_default()
                .push(f);
        }
        let stand_ins: Vec<Found> = by_archive
            .values()
            .flat_map(|parts| {
                let known: Vec<&Found> = parts
                    .iter()
                    .copied()
                    .filter(|f| !f.refs.is_empty())
                    .collect();
                archive_fills(&index, &known, Some(lib))
            })
            .map(|(f, _)| f)
            .collect();
        found.extend(stand_ins);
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
    // The DATs a file of the list is a game of: only those are listed (a
    // DAT nothing was found for would list all its games as missing).
    let touched: HashSet<u32> = have.keys().map(|r| r.dat).collect();
    for (d, dat) in index.dats.iter().enumerate() {
        let mut dr = DatReport {
            name: dat.name.clone(),
            description: dat.description.clone(),
            version: dat.version.clone(),
            games: dat.entries.len(),
            idle: !touched.contains(&(d as u32)),
            entries: Vec::new(),
        };
        if dr.idle {
            t.idle_dats += 1;
            t.idle_games += dat.entries.len();
            report.dats.push(dr);
            continue;
        }
        let shared = bios_files(dat);
        for (e, entry) in dat.entries.iter().enumerate() {
            let mut items = Vec::new();
            let (mut real, mut got) = (0usize, 0usize);
            // Of them, the game's own files (not its BIOS's).
            let (mut own, mut got_own) = (0usize, 0usize);
            let from_bios = shared.get(&e);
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
                    let mine = from_bios.is_none_or(|b| !b.contains(&n));
                    own += usize::from(mine);
                    if places.is_empty() && item.mia {
                        // Nobody is expected to have it: not a loss.
                        real -= 1;
                        own -= usize::from(mine);
                        t.mia += 1;
                        State::Mia
                    } else if places.is_empty() {
                        t.missing += 1;
                        State::Missing
                    } else {
                        got += 1;
                        got_own += usize::from(mine);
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
                    want: Want {
                        size: item.size,
                        crc32: item.crc32,
                        md5: item.md5,
                        sha1: item.sha1,
                    },
                    expect: None,
                });
            }
            let verdict = if real == 0 {
                Verdict::Empty
            } else if got == real {
                Verdict::Complete
            } else if got == 0 || (own > 0 && got_own == 0) {
                // Only the BIOS (shared by every game on it) is no more
                // the game than nothing.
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
            let files = items.len();
            if verdict == Verdict::Absent {
                items = Vec::new();
            }
            dr.entries.push(EntryReport {
                name: entry.name.clone(),
                description: entry.description.clone(),
                verdict,
                files,
                items,
                extras: Vec::new(),
                pick: None,
            });
        }
        report.dats.push(dr);
    }

    // A game that only shares tracks with one the list has whole (another
    // region or revision of it) is not a game the list holds part of.
    let claimed: HashSet<(PathBuf, Option<String>)> = report
        .dats
        .iter()
        .flat_map(|d| d.entries.iter())
        .filter(|e| e.verdict == Verdict::Complete)
        .flat_map(|e| e.items.iter())
        .flat_map(|i| i.found.iter())
        .map(|p| (p.path.clone(), p.inner.clone()))
        .collect();
    for e in report
        .dats
        .iter_mut()
        .flat_map(|d| d.entries.iter_mut())
        .filter(|e| e.verdict == Verdict::Partial)
    {
        let mut places = e.items.iter().flat_map(|i| i.found.iter()).peekable();
        if places.peek().is_some()
            && places.all(|p| claimed.contains(&(p.path.clone(), p.inner.clone())))
        {
            e.verdict = Verdict::Absent;
            e.items = Vec::new();
            t.partial -= 1;
            t.absent += 1;
        }
    }

    // The files that are not in any DAT, with a hint when named as an item.
    let name_of = |f: &Found| -> String {
        f.place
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
            .unwrap_or_default()
    };
    let names: HashSet<String> = found
        .iter()
        .filter(|f| f.refs.is_empty())
        .map(|f| name_of(f).to_lowercase())
        .collect();
    let named_like = index.first_named(&names);
    for f in found.iter().filter(|f| f.refs.is_empty()) {
        let mut hint = Hint::None;
        let mut named = None;
        if let Some(r) = named_like.get(&name_of(f).to_lowercase()) {
            let item = index.item(*r);
            if item.status != Status::NoDump {
                named = Some(item.name.clone());
                hint = match (item.size, &f.hashes) {
                    (Some(s), _) if s != f.size => Hint::OtherSize,
                    (_, Some(_)) => Hint::OtherContent,
                    _ => Hint::None,
                };
            }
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
    let extras = plan(
        &index,
        &found[..listed],
        sheet_lib.as_ref(),
        &root_of,
        roots,
        opts,
        &mut report,
    );
    for ((d, e), places) in extras {
        report.dats[d as usize].entries[e as usize].extras = places;
    }
    for p in &report.unreadable {
        report.files.entry(p.clone()).or_default().fate = Fate::Unreadable;
    }
    for p in &report.ignored {
        report.files.entry(p.clone()).or_default().fate = Fate::Ignored;
    }

    if let Some(mode) = opts.arrangement {
        setexam::examine(&index, &found[..listed], mode, &mut report, &mut t);
    }
    t.files = containers.len();
    t.bytes = containers.iter().map(|c| c.size).sum();
    t.ignored = report.ignored.len();
    t.unreadable = report.unreadable.len();
    t.renames = report.operations.len();
    t.not_renamed = report.left.len();
    report.totals = t;
    report.count_lots();
    report.grouped();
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
            let mut hashes = i.hashes;
            let mut swap = None;
            let mut fix = None;
            let fixed = |h: &Hashes, skip: usize, swap, pad| super::headers::Fix {
                skip,
                swap,
                pad,
                size: h.size,
                crc32: h.crc32,
            };
            let mut refs = hashes
                .as_ref()
                .map(|h| index.candidates(h))
                .unwrap_or_default();
            // Nothing as it is: the file may be a ROM with a header the DATs
            // do not count (it is named for what follows the header).
            if refs.is_empty()
                && let Some((skip, h)) = &i.headerless
            {
                let r = index.candidates(h);
                if !r.is_empty() {
                    refs = r;
                    hashes = Some(*h);
                    fix = Some(fixed(h, *skip, None, None));
                }
            }
            // Or an image whose bytes are in another order.
            if refs.is_empty()
                && let Some((sw, h)) = &i.swapped
            {
                let r = index.candidates(h);
                if !r.is_empty() {
                    refs = r;
                    hashes = Some(*h);
                    swap = Some(*sw);
                    fix = Some(fixed(h, 0, Some(*sw), None));
                }
            }
            // Or a ROM whose end was left off.
            if refs.is_empty() {
                for (fill, h) in &i.padded {
                    let r = index.candidates(h);
                    if !r.is_empty() {
                        refs = r;
                        hashes = Some(*h);
                        fix = Some(fixed(h, 0, None, Some((*fill, h.size))));
                        break;
                    }
                }
            }
            out.push(Found {
                place,
                size: i.size,
                hashes,
                refs,
                swap,
                fix,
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
                swap: None,
                fix: None,
            });
        }
    }
    out
}

/// The sheets of a game that nobody has as the DAT lists and the library
/// does.
fn sheet_fills(
    index: &Index,
    r: Ref,
    have: Option<&HashSet<u32>>,
    lib: &super::sheets::Library,
) -> Vec<SheetFill> {
    index
        .entry(r)
        .items
        .iter()
        .enumerate()
        .filter(|(n, i)| {
            i.status != Status::NoDump
                && super::sheets::is_sheet(&i.name)
                && !have.is_some_and(|h| h.contains(&(*n as u32)))
        })
        .filter_map(|(_, i)| {
            let from = lib.find(&Want {
                size: i.size,
                crc32: i.crc32,
                md5: i.md5,
                sha1: i.sha1,
            })?;
            Some(SheetFill {
                name: base(&i.name).to_string(),
                from,
            })
        })
        .collect()
}

/// The renames (and sends) that give the identified files their names.
fn plan(
    index: &Index,
    found: &[Found],
    sheet_lib: Option<&super::sheets::Library>,
    root_of: &HashMap<PathBuf, usize>,
    roots: &[PathBuf],
    opts: &Options,
    report: &mut Report,
) -> HashMap<(u32, u32), Vec<Place>> {
    // The leftovers of archives, by the game they come closest to.
    let mut extras: HashMap<(u32, u32), Vec<Place>> = HashMap::new();
    // What of each game was found anywhere.
    let mut game_have: HashMap<(u32, u32), HashSet<u32>> = HashMap::new();
    for f in found {
        for r in &f.refs {
            game_have
                .entry((r.dat, r.entry))
                .or_default()
                .insert(r.item);
        }
    }
    let game_missing = |d: u32, e: u32| -> usize {
        let have = game_have.get(&(d, e));
        index.dats[d as usize].entries[e as usize]
            .items
            .iter()
            .enumerate()
            .filter(|(n, i)| {
                i.status != Status::NoDump && !have.is_some_and(|h| h.contains(&(*n as u32)))
            })
            .count()
    };
    // The files of each container.
    let mut by_path: BTreeMap<&Path, Vec<&Found>> = BTreeMap::new();
    for f in found {
        by_path.entry(f.place.path.as_path()).or_default().push(f);
    }
    let mut wanted_ops: Vec<(PathBuf, PathBuf, String)> = Vec::new();
    // Each file as the rule would name it, first: which of the copies of a
    // game stays is chosen by that (see below). What no game is made of is
    // left alone now.
    struct Ready<'a> {
        path: &'a Path,
        archive: bool,
        trimmed: bool,
        parts: Vec<&'a Found>,
        unknown: Vec<&'a Found>,
        filled: Vec<(Found, SheetFill)>,
        current: String,
        new_name: String,
        dat: String,
        game: String,
        /// How many folders below the one all the files are under.
        depth: usize,
    }
    // The folder all the files are under: how deep each is is counted from
    // it, so the same files give the same choice however they were given
    // (a folder, or its files one by one, as the window does).
    let mut common: Option<&Path> = None;
    for path in by_path.keys() {
        let dir = path.parent().unwrap_or(Path::new(""));
        common = Some(match common {
            None => dir,
            Some(c) => c
                .ancestors()
                .find(|a| dir.starts_with(a))
                .unwrap_or(Path::new("")),
        });
    }
    let common = common.unwrap_or(Path::new(""));
    let mut ready: Vec<Ready> = Vec::new();
    for (path, parts) in &by_path {
        let archive = parts.iter().any(|f| f.place.inner.is_some());
        // An archive with a whole game and files no DAT knows: it is named
        // for the game, and those files are left out when it is written
        // again (the old one is kept, as for the names inside).
        let (known, unknown): (Vec<&Found>, Vec<&Found>) =
            parts.iter().copied().partition(|f| !f.refs.is_empty());
        let trimmed = archive && !unknown.is_empty() && !known.is_empty();
        let parts: Vec<&Found> = if trimmed {
            known.clone()
        } else {
            parts.clone()
        };
        // An archive that lacks only track sheets the library has exactly:
        // they are written inside, and it is the whole game.
        let filled = if archive {
            archive_fills(index, &parts, sheet_lib)
        } else {
            Vec::new()
        };
        let target = if archive {
            if filled.is_empty() {
                archive_name(index, &parts, opts)
            } else {
                let full: Vec<&Found> = parts
                    .iter()
                    .copied()
                    .chain(filled.iter().map(|(f, _)| f))
                    .collect();
                archive_name(index, &full, opts)
            }
        } else {
            loose_name(index, parts[0], opts, report)
        };
        let target = match target {
            None if trimmed => {
                // Not a whole game without them either: as it was.
                let all: Vec<&Found> = known.iter().chain(&unknown).copied().collect();
                plan_left_alone(index, &all, path, report, &mut extras);
                continue;
            }
            t => t,
        };
        let Some((new_stem_or_name, dat, game)) = target else {
            plan_left_alone(index, &parts, path, report, &mut extras);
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
        let depth = path
            .strip_prefix(common)
            .map_or(usize::MAX, |rel| rel.components().count());
        ready.push(Ready {
            path,
            archive,
            trimmed,
            parts,
            unknown,
            filled,
            current,
            new_name,
            dat,
            game,
            depth,
        });
    }
    // Of the copies of a game, the one that stays is, in this order: an
    // archive (of one game found loose and in an archive, the archive is
    // kept: nothing to write), one already named as the rule names it, the
    // one in the fewest folders below the one all are under (a collection
    // over the backups kept in its subfolders), then by path. So the file already
    // where and as it should be stays, and the same files always give the
    // same choice, however they were found.
    ready.sort_by(|a, b| {
        (!a.archive, a.new_name != a.current, a.depth, a.path).cmp(&(
            !b.archive,
            b.new_name != b.current,
            b.depth,
            b.path,
        ))
    });
    // The file each content and each game was given to (one file each): a
    // second one of the same is a copy of it, wherever it is.
    let mut taken_content: HashMap<(u64, u32), PathBuf> = HashMap::new();
    let mut taken_games: HashMap<(String, String), PathBuf> = HashMap::new();
    for r in ready {
        let Ready {
            path,
            archive,
            trimmed,
            parts,
            unknown,
            filled,
            current,
            new_name,
            dat,
            game,
            ..
        } = r;
        let path = &path;
        let parts = &parts;
        let differs = new_name != current;
        let rename = differs;
        let (item, missing, pack, game_files) = match locate(index, parts[0], &dat, &game) {
            // A loose file: its name in the DAT, what the game still lacks
            // anywhere, and the name of a zip of the game.
            Some(r) if !archive => (
                base(&index.item(r).name).to_string(),
                game_missing(r.dat, r.entry),
                render(
                    &opts.archive_name,
                    index.dats[r.dat as usize],
                    index.entry(r),
                    None,
                ),
                index
                    .entry(r)
                    .items
                    .iter()
                    .filter(|i| i.status != Status::NoDump)
                    .count(),
            ),
            _ => (String::new(), 0, String::new(), 0),
        };
        let mut inside = if archive {
            locate(index, parts[0], &dat, &game)
                .map(|r| inner_renames(index, parts, r.dat, r.entry))
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        if trimmed {
            // Left out: an empty new name.
            for f in &unknown {
                inside.push((f.place.inner.clone().unwrap_or_default(), String::new()));
            }
            inside.sort();
            if let Some(r) = locate(index, parts[0], &dat, &game) {
                extras
                    .entry((r.dat, r.entry))
                    .or_default()
                    .extend(unknown.iter().map(|f| f.place.clone()));
            }
        }
        let mut result = FileResult {
            fate: Fate::Identified,
            name: rename.then(|| new_name.clone()),
            dat: dat.clone(),
            game: game.clone(),
            item,
            pack,
            game_files,
            missing,
            extra: if trimmed { unknown.len() } else { 0 },
            inside,
            fix: if archive {
                None
            } else {
                loose_fix(index, parts[0], &dat, &game, opts)
            },
            pick: None,
            sheets: filled.into_iter().map(|(_, s)| s).collect(),
            copy_of: None,
        };
        if !archive
            && let Some(lib) = sheet_lib
            && let Some(r) = locate(index, parts[0], &dat, &game)
        {
            result.sheets = sheet_fills(index, r, game_have.get(&(r.dat, r.entry)), lib);
        }
        // Two copies of one file: only the first is named.
        let content = (!archive)
            .then(|| parts[0].hashes.as_ref().map(|h| (h.size, h.crc32)))
            .flatten();
        let whole = archive || result.game_files <= 1;
        if let Some(first) = content.and_then(|c| taken_content.get(&c)) {
            result.fate = Fate::Repeated;
            result.copy_of = Some(first.clone());
            result.name = None;
            result.fix = None;
        } else if let Some(first) = taken_games.get(&(dat.clone(), game.clone())) {
            // Another file holds the game whole (only whole ones are
            // taken): this one is a copy of it, whole or one loose part of
            // it (a part would stay as an incomplete game beside it).
            result.fate = Fate::Repeated;
            result.copy_of = Some(first.clone());
            result.name = None;
            result.fix = None;
            result.inside.clear();
            result.sheets.clear();
        } else {
            if let Some(c) = content {
                taken_content.insert(c, path.to_path_buf());
            }
            if whole {
                taken_games.insert((dat.clone(), game.clone()), path.to_path_buf());
            }
        }
        report.files.insert(path.to_path_buf(), result);
        if report
            .files
            .get(*path)
            .is_some_and(|r| r.fate == Fate::Repeated)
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
                if !d.folders.trim().is_empty() {
                    for level in folder_levels(&d.folders, &dat, &game) {
                        dir.push(level);
                    }
                } else if d.by_dat {
                    dir.push(clean(&dat));
                }
                if let Some(own) = report.files.get(*path).and_then(FileResult::own_folder) {
                    dir.push(own);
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
    // A game some file already holds whole: an archive with only part of it
    // (and nothing else: no leftovers, no other game's files, which would
    // be lost) is one more copy, not a game to complete.
    for r in report.files.values_mut() {
        if r.fate == Fate::Partial
            && r.extra == 0
            && !r.game.is_empty()
            && let Some(first) = taken_games.get(&(r.dat.clone(), r.game.clone()))
        {
            r.fate = Fate::Repeated;
            r.copy_of = Some(first.clone());
            r.name = None;
            r.fix = None;
            r.inside.clear();
            r.sheets.clear();
            r.missing = 0;
            r.extra = 0;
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
    extras
}

/// An archive or file no DAT names: unknown, an archive that holds only
/// part of a game (or more than one, or another game's files beside it),
/// or a file that fits several. Its leftovers go to `extras`.
fn plan_left_alone(
    index: &Index,
    parts: &[&Found],
    path: &Path,
    report: &mut Report,
    extras: &mut HashMap<(u32, u32), Vec<Place>>,
) {
    let mut result = FileResult::default();
    if report.ambiguous.iter().any(|p| p.path == *path) {
        result.fate = Fate::Ambiguous;
    } else if parts.iter().all(|f| f.refs.is_empty()) {
        result.fate = Fate::Unknown;
    } else if let Some(c) = closest(index, parts) {
        result.fate = if c.extra > 0 {
            Fate::Extras
        } else {
            Fate::Partial
        };
        result.dat = index.dats[c.key.0 as usize].name.clone();
        result.game = index.dats[c.key.0 as usize].entries[c.key.1 as usize]
            .name
            .clone();
        result.missing = c.missing;
        result.extra = c.extra;
        if !c.leftovers.is_empty() {
            extras.entry(c.key).or_default().extend(c.leftovers);
        }
    } else {
        result.fate = Fate::Partial;
    }
    report.files.insert(path.to_path_buf(), result);
}

/// What a loose file needs to be written as the DAT's file, when the
/// options say it is (a header only for a DAT that is headerless).
fn loose_fix(
    index: &Index,
    f: &Found,
    dat: &str,
    game: &str,
    opts: &Options,
) -> Option<super::headers::Fix> {
    f.fix.filter(|x| {
        (x.pad.is_some() && opts.untrim)
            || (x.swap.is_some() && opts.unswap)
            || (x.skip > 0
                && opts.unheader
                && locate(index, f, dat, game).is_some_and(|r| {
                    let d = index.dats[r.dat as usize];
                    super::headers::headerless_dat(&d.name, &d.description)
                }))
    })
}

/// The reference of the DAT and game named, among what `f` was found to be.
fn locate(index: &Index, f: &Found, dat: &str, game: &str) -> Option<Ref> {
    f.refs
        .iter()
        .copied()
        .find(|r| index.dats[r.dat as usize].name == dat && index.entry(*r).name == game)
}

/// The files of an archive that holds the whole game `(dat, entry)` whose
/// names are not the DAT's: (name now, name in the DAT). Empty when the
/// names cannot be told one to one, or are not plain paths.
fn inner_renames(index: &Index, parts: &[&Found], dat: u32, entry: u32) -> Vec<(String, String)> {
    let mut used: HashSet<u32> = HashSet::new();
    let mut out: Vec<(String, String)> = Vec::new();
    let mut news: HashSet<String> = HashSet::new();
    // Files already named right take their item first.
    let mut order: Vec<&&Found> = parts.iter().collect();
    order.sort_by_key(|f| {
        let old = f.place.inner.clone().unwrap_or_default();
        !f.refs.iter().any(|r| {
            (r.dat, r.entry) == (dat, entry) && index.item(*r).name.replace('\\', "/") == old
        })
    });
    for f in order {
        let old = f.place.inner.clone().unwrap_or_default();
        let Some(r) = f
            .refs
            .iter()
            .filter(|r| (r.dat, r.entry) == (dat, entry) && !used.contains(&r.item))
            .min_by_key(|r| index.item(**r).name.replace('\\', "/") != old)
        else {
            return Vec::new();
        };
        used.insert(r.item);
        let Some(new) = super::rebuild::inside(&index.item(*r).name) else {
            return Vec::new();
        };
        let new = swapped_extension(new, f.swap, &old);
        if !news.insert(new.to_lowercase()) {
            return Vec::new();
        }
        if new != old {
            out.push((old, new));
        }
    }
    out.sort();
    out
}

/// The track sheets an archive lacks to be a whole game, when the library
/// has every one exactly as the DAT lists it (and nothing else is
/// lacking): each as a stand-in file of the game, with what to write.
fn archive_fills(
    index: &Index,
    parts: &[&Found],
    lib: Option<&super::sheets::Library>,
) -> Vec<(Found, SheetFill)> {
    let Some(lib) = lib else {
        return Vec::new();
    };
    if parts.is_empty() || parts.iter().any(|f| f.refs.is_empty()) {
        return Vec::new();
    }
    let Some(c) = closest(index, parts) else {
        return Vec::new();
    };
    if c.extra > 0 {
        return Vec::new();
    }
    let matched: HashSet<u32> = parts
        .iter()
        .flat_map(|f| f.refs.iter())
        .filter(|r| (r.dat, r.entry) == c.key)
        .map(|r| r.item)
        .collect();
    let entry = &index.dats[c.key.0 as usize].entries[c.key.1 as usize];
    let mut out = Vec::new();
    for (n, i) in entry.items.iter().enumerate() {
        if i.status == Status::NoDump || i.kind == Kind::Sample || matched.contains(&(n as u32)) {
            continue;
        }
        let found = super::sheets::is_sheet(&i.name)
            .then(|| {
                lib.find(&Want {
                    size: i.size,
                    crc32: i.crc32,
                    md5: i.md5,
                    sha1: i.sha1,
                })
            })
            .flatten();
        let (Some(from), Some(name)) = (found, super::rebuild::inside(&i.name)) else {
            // Something else is lacking: not this archive's to fill.
            return Vec::new();
        };
        out.push((
            Found {
                place: Place {
                    path: from.clone(),
                    inner: None,
                },
                size: i.size.unwrap_or(0),
                hashes: None,
                refs: vec![Ref {
                    dat: c.key.0,
                    entry: c.key.1,
                    item: n as u32,
                }],
                swap: None,
                fix: None,
            },
            SheetFill { name, from },
        ));
    }
    out
}

/// The game an archive left alone comes closest to, and how it falls
/// short.
struct Closest {
    key: (u32, u32),
    /// Files of the game (that can be found) the archive lacks.
    missing: usize,
    /// Files in the archive that are not the game's.
    extra: usize,
    leftovers: Vec<Place>,
}

fn closest(index: &Index, parts: &[&Found]) -> Option<Closest> {
    let mut by_game: HashMap<(u32, u32), HashSet<u32>> = HashMap::new();
    for f in parts {
        for r in &f.refs {
            by_game.entry((r.dat, r.entry)).or_default().insert(r.item);
        }
    }
    let size = |g: &(u32, u32)| index.dats[g.0 as usize].entries[g.1 as usize].items.len();
    let key = by_game
        .iter()
        .max_by(|a, b| {
            a.1.len()
                .cmp(&b.1.len())
                .then(size(b.0).cmp(&size(a.0)))
                .then(b.0.cmp(a.0))
        })
        .map(|(k, _)| *k)?;
    let matched = &by_game[&key];
    let entry = &index.dats[key.0 as usize].entries[key.1 as usize];
    let missing = entry
        .items
        .iter()
        .enumerate()
        .filter(|(n, i)| i.status != Status::NoDump && !matched.contains(&(*n as u32)))
        .count();
    let leftovers: Vec<Place> = parts
        .iter()
        .filter(|f| !f.refs.iter().any(|r| (r.dat, r.entry) == key))
        .map(|f| f.place.clone())
        .collect();
    Some(Closest {
        key,
        missing,
        extra: leftovers.len(),
        leftovers,
    })
}

fn same_file(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(x), Ok(y)) if x == y)
}

/// What a file is called by a DAT: the name, the DAT and the game.
type Named = (String, String, String);

/// A Nintendo 64 image in another order of bytes is not what the DAT's
/// extension says (`.z64`): it keeps its own (`.v64`, `.n64`), or the one
/// that tells its order when it has none of those.
fn swapped_extension(name: String, swap: Option<super::headers::Swap>, current: &str) -> String {
    let Some(sw) = swap else { return name };
    let own = Path::new(current)
        .extension()
        .and_then(|e| e.to_str())
        .filter(|e| ["v64", "n64"].iter().any(|k| e.eq_ignore_ascii_case(k)))
        .unwrap_or_else(|| sw.extension());
    let cut = name
        .rfind('.')
        .filter(|i| name[*i..].find(['/', '\\']).is_none())
        .unwrap_or(name.len());
    format!("{}.{own}", &name[..cut])
}

/// The name of a loose file that was identified, and the DAT and game it
/// is from.
fn loose_name(index: &Index, f: &Found, opts: &Options, report: &mut Report) -> Option<Named> {
    if f.refs.is_empty() {
        return None;
    }
    let current = f
        .place
        .path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let names: Vec<(String, &Dat, &str)> = f
        .refs
        .iter()
        .map(|r| {
            let dat = index.dats[r.dat as usize];
            let entry = index.entry(*r);
            let name = render(&opts.loose_name, dat, entry, Some(index.item(*r)));
            (
                swapped_extension(name, f.swap.filter(|_| !opts.unswap), &current),
                dat,
                entry.name.as_str(),
            )
        })
        .collect();
    // Already named as one of them: left as it is.
    if let Some((n, dat, game)) = names.iter().find(|(n, _, _)| *n == current) {
        return Some((n.clone(), dat.name.clone(), game.to_string()));
    }
    let distinct: HashSet<&String> = names.iter().map(|(n, _, _)| n).collect();
    if distinct.len() == 1 {
        return Some((
            names[0].0.clone(),
            names[0].1.name.clone(),
            names[0].2.to_string(),
        ));
    }
    report.ambiguous.push(f.place.clone());
    None
}

/// The name an archive gets when it holds one whole game, and the DAT.
fn archive_name(index: &Index, parts: &[&Found], opts: &Options) -> Option<Named> {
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
    let named: Vec<(String, &Dat, &str)> = best
        .iter()
        .map(|(d, e)| {
            let dat = index.dats[*d as usize];
            let entry = &dat.entries[*e as usize];
            (
                render(&opts.archive_name, dat, entry, None),
                dat,
                entry.name.as_str(),
            )
        })
        .collect();
    if let Some((n, dat, game)) = named.iter().find(|(n, _, _)| *n == current) {
        return Some((n.clone(), dat.name.clone(), game.to_string()));
    }
    if named.len() == 1 {
        return Some((
            named[0].0.clone(),
            named[0].1.name.clone(),
            named[0].2.to_string(),
        ));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::super::export::{Format, export};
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

    /// A disc game: one track and its sheet.
    fn disc_dat(sheet: &[u8]) -> (String, Vec<u8>) {
        let track = bytes(7, 400);
        let dat = format!(
            r#"<?xml version="1.0"?><datafile><header><name>Discs</name></header>
<game name="Disc Tale"><rom name="Disc Tale (Track 1).bin" size="{}" crc="{}"/><rom name="Disc Tale.cue" size="{}" crc="{}"/></game>
</datafile>"#,
            track.len(),
            hex8(&track),
            sheet.len(),
            hex8(sheet),
        );
        (dat, track)
    }

    #[test]
    fn a_game_lacking_only_its_sheet_is_told_the_one_the_library_has() {
        let sheet = b"FILE \"Disc Tale (Track 1).bin\" BINARY\r\n  TRACK 01 MODE1/2352\r\n";
        let (dat, track) = disc_dat(sheet);
        let d = tempfile::tempdir().unwrap();
        put(d.path(), "disc/old name.bin", &track);
        // An old version of the sheet, beside it; and two in the library:
        // another game's, and the right one under another name.
        put(
            d.path(),
            "disc/Disc Tale.cue",
            b"FILE \"old name.bin\" BINARY\r\n",
        );
        put(d.path(), "sheets/other/x.cue", b"FILE \"x.bin\" BINARY\r\n");
        put(d.path(), "sheets/Disc Tale (v2).cue", sheet);
        let opts = Options {
            sheets: vec![d.path().join("sheets")],
            ..Options::default()
        };
        let r = run(&dat, &d.path().join("disc"), &opts);
        let bin = r.files.get(&d.path().join("disc/old name.bin")).unwrap();
        assert_eq!(bin.fate, Fate::Identified);
        assert_eq!(bin.missing, 1);
        assert_eq!(
            bin.sheets,
            vec![SheetFill {
                name: "Disc Tale.cue".into(),
                from: d.path().join("sheets/Disc Tale (v2).cue"),
            }]
        );
        // Without the library, nothing is told.
        let r = run(&dat, &d.path().join("disc"), &Options::default());
        assert!(
            r.files[&d.path().join("disc/old name.bin")]
                .sheets
                .is_empty()
        );
    }

    /// An archive with the track and an old sheet is the whole game once
    /// the library's sheet goes in and the old one leaves.
    #[test]
    fn an_archive_with_an_old_sheet_is_completed_from_the_library() {
        use std::io::Write;
        let sheet = b"FILE \"Disc Tale (Track 1).bin\" BINARY\r\n  TRACK 01 MODE1/2352\r\n";
        let (dat, track) = disc_dat(sheet);
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("disc")).unwrap();
        {
            let f = std::fs::File::create(d.path().join("disc/Disc Tale v1.zip")).unwrap();
            let mut z = zip::ZipWriter::new(f);
            let o = zip::write::SimpleFileOptions::default();
            z.start_file("Disc Tale (Track 1).bin", o).unwrap();
            z.write_all(&track).unwrap();
            z.start_file("Disc Tale v1.cue", o).unwrap();
            z.write_all(b"FILE \"old.bin\" BINARY\r\n").unwrap();
            z.finish().unwrap();
        }
        put(d.path(), "sheets/Disc Tale (v2).cue", sheet);
        let opts = Options {
            sheets: vec![d.path().join("sheets")],
            ..Options::default()
        };
        let r = run(&dat, &d.path().join("disc"), &opts);
        let z = r
            .files
            .get(&d.path().join("disc/Disc Tale v1.zip"))
            .unwrap();
        assert_eq!(z.fate, Fate::Identified);
        assert_eq!(
            z.sheets,
            vec![SheetFill {
                name: "Disc Tale.cue".into(),
                from: d.path().join("sheets/Disc Tale (v2).cue"),
            }]
        );
        assert_eq!(
            z.inside.last(),
            Some(&("Disc Tale v1.cue".to_string(), String::new()))
        );
        // The report counts the game as whole: the sheet goes in when it
        // is renamed. The files listed are only the archive's.
        assert_eq!((r.totals.complete, r.totals.partial), (1, 0));
        assert_eq!(r.totals.files, 1);
        // The sheet the library does not have: left alone as before.
        let r = run(&dat, &d.path().join("disc"), &Options::default());
        let z = &r.files[&d.path().join("disc/Disc Tale v1.zip")];
        assert_ne!(z.fate, Fate::Identified);
        assert!(z.sheets.is_empty());
        assert_eq!((r.totals.complete, r.totals.partial), (0, 1));
    }

    /// Another region of a game that shares its track is not a game the
    /// list holds part of; a game with a track of its own that is there is.
    #[test]
    fn a_game_sharing_only_the_tracks_of_a_whole_one_is_not_incomplete() {
        let track = bytes(7, 400);
        let other = bytes(9, 300);
        let (a, b) = (b"FILE a\r\n".to_vec(), b"FILE b\r\n".to_vec());
        let dat = format!(
            r#"<?xml version="1.0"?><datafile><header><name>Discs</name></header>
<game name="Tale (USA)"><rom name="Tale (USA).bin" size="{}" crc="{}"/><rom name="Tale (USA).cue" size="{}" crc="{}"/></game>
<game name="Tale (Germany)"><rom name="Tale (Germany).bin" size="{}" crc="{}"/><rom name="Tale (Germany).cue" size="{}" crc="{}"/></game>
<game name="Other"><rom name="Other.bin" size="{}" crc="{}"/><rom name="Other.cue" size="{}" crc="{}"/></game>
</datafile>"#,
            track.len(),
            hex8(&track),
            a.len(),
            hex8(&a),
            track.len(),
            hex8(&track),
            b.len(),
            hex8(&b),
            other.len(),
            hex8(&other),
            a.len(),
            hex8(&a),
        );
        let d = tempfile::tempdir().unwrap();
        put(d.path(), "d/Tale (USA).bin", &track);
        put(d.path(), "d/Tale (USA).cue", &a);
        let r = run(&dat, &d.path().join("d"), &Options::default());
        // The USA game is whole; Germany shares its track and its cue is
        // the USA's (same sheet content is not in Germany's list): not partial.
        assert_eq!(r.totals.complete, 1, "{:?}", r.totals);
        assert_eq!(r.totals.partial, 0, "{:?}", r.totals);
        // Only the track of a game that is not whole anywhere: incomplete.
        let e = tempfile::tempdir().unwrap();
        put(e.path(), "d/Other.bin", &other);
        let r = run(&dat, &e.path().join("d"), &Options::default());
        assert_eq!(r.totals.partial, 1, "{:?}", r.totals);
    }

    #[test]
    fn a_sheet_the_game_has_as_listed_is_not_filled() {
        let sheet = b"FILE \"Disc Tale (Track 1).bin\" BINARY\r\n";
        let (dat, track) = disc_dat(sheet);
        let d = tempfile::tempdir().unwrap();
        put(d.path(), "disc/Disc Tale (Track 1).bin", &track);
        put(d.path(), "disc/Disc Tale.cue", sheet);
        put(d.path(), "sheets/a.cue", sheet);
        let opts = Options {
            sheets: vec![d.path().join("sheets")],
            ..Options::default()
        };
        let r = run(&dat, &d.path().join("disc"), &opts);
        assert!(r.files.values().all(|f| f.sheets.is_empty()));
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
    fn a_mia_item_nobody_has_is_not_missing_but_one_found_is_a_file() {
        let (a, b, lost) = (bytes(1, 30), bytes(2, 40), bytes(3, 50));
        let dat = format!(
            r#"<datafile><header><name>Made Up</name></header>
<game name="One"><rom name="a.bin" size="{}" crc="{}"/><rom name="m.bin" size="{}" crc="{}" mia="yes"/></game>
<game name="Two"><rom name="b.bin" size="{}" crc="{}"/><rom name="n.bin" size="{}" crc="{}" mia="yes"/></game>
<game name="Three"><rom name="o.bin" size="{}" crc="{}" mia="yes"/></game>
</datafile>"#,
            a.len(),
            hex8(&a),
            lost.len(),
            hex8(&lost),
            b.len(),
            hex8(&b),
            lost.len() + 1,
            hex8(&bytes(4, lost.len() + 1)),
            lost.len() + 2,
            hex8(&bytes(5, lost.len() + 2)),
        );
        let d = tempfile::tempdir().unwrap();
        put(d.path(), "a.bin", &a);
        put(d.path(), "b.bin", &b);
        // The MIA file of "One" happens to be had by someone.
        put(d.path(), "m.bin", &lost);
        let r = run(&dat, d.path(), &Options::default());
        let e = &r.dats[0].entries;
        // "One" has both (the MIA one found counts like any file).
        assert_eq!(e[0].verdict, Verdict::Complete);
        assert!(e[0].items.iter().all(|i| i.state != State::Mia));
        // "Two" lacks only a MIA item: complete, and that item says MIA.
        assert_eq!(e[1].verdict, Verdict::Complete);
        assert!(e[1].items.iter().any(|i| i.state == State::Mia));
        // "Three" has only a MIA item: nothing to find.
        assert_eq!(e[2].verdict, Verdict::Empty);
        assert_eq!((r.totals.mia, r.totals.missing), (2, 0));
    }

    #[test]
    fn a_game_with_only_its_bios_found_is_absent() {
        let (bios, own1, own2) = (bytes(11, 64), bytes(12, 128), bytes(13, 96));
        let dat = format!(
            r#"<datafile><header><name>Arcade</name></header>
<machine name="sysbios" isbios="yes"><rom name="bios.bin" size="{}" crc="{}"/></machine>
<machine name="one" romof="sysbios"><rom name="bios.bin" merge="bios.bin" size="{}" crc="{}"/><rom name="one.bin" size="{}" crc="{}"/></machine>
<machine name="two" romof="sysbios"><rom name="bios.bin" merge="bios.bin" size="{}" crc="{}"/><rom name="two.bin" size="{}" crc="{}"/></machine>
</datafile>"#,
            bios.len(),
            hex8(&bios),
            bios.len(),
            hex8(&bios),
            own1.len(),
            hex8(&own1),
            bios.len(),
            hex8(&bios),
            own2.len(),
            hex8(&own2)
        );
        let d = tempfile::tempdir().unwrap();
        put(d.path(), "bios.bin", &bios);
        put(d.path(), "one.bin", &own1);
        let r = run(&dat, d.path(), &Options::default());
        let v: Vec<(&str, Verdict)> = r.dats[0]
            .entries
            .iter()
            .map(|e| (e.name.as_str(), e.verdict))
            .collect();
        assert!(v.contains(&("sysbios", Verdict::Complete)), "{v:?}");
        assert!(v.contains(&("one", Verdict::Complete)), "{v:?}");
        // Only the BIOS every game shares: not partly there.
        assert!(v.contains(&("two", Verdict::Absent)), "{v:?}");
    }

    #[test]
    fn the_originals_kept_in_replaced_are_left_alone() {
        let d = tempfile::tempdir().unwrap();
        put(d.path(), "x.bin", &bytes(1, 300));
        put(d.path(), "_replaced/00000-beta.rom", &bytes(2, 500));
        let r = run(&dat_xml(), d.path(), &Options::default());
        assert_eq!(r.totals.identified, 1);
        assert!(
            r.operations.iter().all(|o| !in_replaced(&o.from)),
            "{:?}",
            r.operations
        );
        assert!(in_replaced(Path::new("/a/_replaced/b.zip")));
        assert!(!in_replaced(Path::new("/a/_replaced")));
        // Given on their own (the window's list), they are ignored too.
        let dats = vec![super::super::dat::parse(&dat_xml()).unwrap()];
        let one = d.path().join("_replaced/00000-beta.rom");
        let r = scan(
            &dats,
            std::slice::from_ref(&one),
            &Options::default(),
            &HashStore::memory(),
            &mut |_, _| {},
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert!(r.operations.is_empty());
        assert_eq!(r.ignored, vec![one]);
    }

    #[test]
    fn renaming_gives_the_names_of_the_dat() {
        let d = tempfile::tempdir().unwrap();
        put(d.path(), "x.bin", &bytes(1, 300));
        put(d.path(), "sub/beta.rom", &bytes(2, 500));
        put(d.path(), "BETA.DAT", &bytes(3, 40));
        let opts = Options {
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
        // Once named, nothing is left to plan.
        for o in &r.operations {
            std::fs::rename(&o.from, &o.to).unwrap();
        }
        let r = run(&dat_xml(), d.path(), &Options::default());
        assert!(r.operations.is_empty(), "{:?}", r.operations);
    }

    #[test]
    fn a_name_already_taken_or_a_copy_is_left_alone() {
        let d = tempfile::tempdir().unwrap();
        put(d.path(), "a.bin", &bytes(1, 300));
        put(d.path(), "b.bin", &bytes(1, 300));
        put(d.path(), "other/Alpha Tale.bin", &bytes(7, 11));
        put(d.path(), "Alpha Tale.bin", &bytes(8, 12));
        let opts = Options {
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
    }

    #[test]
    fn sending_to_a_folder_names_and_places() {
        let d = tempfile::tempdir().unwrap();
        let src = d.path().join("src");
        let out = d.path().join("out");
        put(&src, "x.bin", &bytes(1, 300));
        let opts = Options {
            dest: Some(Dest {
                dir: out.clone(),
                copy: true,
                by_dat: true,
                folders: String::new(),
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
    fn folder_patterns_are_filled_and_checked() {
        let dat_name = "Made Up System";
        assert_eq!(
            folder_levels("{letter}", dat_name, "Alpha Tale (USA)"),
            ["A"]
        );
        assert_eq!(
            folder_levels("{region}//{title}", dat_name, "Pac (USA)"),
            ["USA", "Pac"]
        );
        assert_eq!(
            folder_levels("{region}/{letter}", dat_name, "Pac (Japan, USA)"),
            ["USA", "P"]
        );
        assert!(check_folders("{system}/{letter}").is_ok());
        assert!(check_folders("{file}").is_err());
        assert!(check_folders("{folder}").is_err());
        assert!(check_template("{folder}-{file}").is_err());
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
        // Nothing of a verdict shown: an empty page.
        let none = crate::rom::Show {
            complete: false,
            partial: false,
            absent: false,
        };
        assert!(r.games_page(0, none, "", 0, 10).entries.is_empty());
    }

    fn zip_of(dir: &Path, name: &str, files: &[(&str, Vec<u8>)]) {
        let mut z = zip::ZipWriter::new(std::fs::File::create(dir.join(name)).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        for (n, b) in files {
            z.start_file(*n, o).unwrap();
            z.write_all(b).unwrap();
        }
        z.finish().unwrap();
    }

    #[test]
    fn a_game_that_falls_short_says_how() {
        let d = tempfile::tempdir().unwrap();
        zip_of(d.path(), "half.zip", &[("beta.rom", bytes(2, 500))]);
        zip_of(
            d.path(),
            "junk.zip",
            &[("beta.rom", bytes(2, 500)), ("readme.txt", bytes(5, 20))],
        );
        put(d.path(), "loose/beta.rom", &bytes(2, 500));
        let r = run(&dat_xml(), d.path(), &Options::default());
        let by = |n: &str| {
            r.files
                .iter()
                .find(|(p, _)| p.file_name().is_some_and(|f| f == n))
                .map(|(_, f)| f.clone())
                .unwrap()
        };
        // Some of the game, and nothing else: incomplete, with what is lacking.
        let half = by("half.zip");
        assert_eq!(
            (half.fate, half.missing, half.extra, half.game.as_str()),
            (Fate::Partial, 1, 0, "Beta Run")
        );
        // Something the DAT does not know besides: leftovers (and the lack).
        let junk = by("junk.zip");
        assert_eq!((junk.fate, junk.missing, junk.extra), (Fate::Extras, 1, 1));
        assert!(Fate::Extras.unidentified() && Fate::Partial.unidentified());
        // A loose file of the game: named, and the game is told incomplete.
        let loose = by("beta.rom");
        assert_eq!(
            (
                loose.fate,
                loose.missing,
                loose.item.as_str(),
                loose.pack.as_str()
            ),
            (Fate::Identified, 1, "beta.rom", "Beta Run")
        );
        assert_eq!(loose.game_files, 2);
        // None of them is renamed for the game.
        assert!(half.name.is_none() && junk.name.is_none());
        // The leftovers are listed with the game they come closest to.
        let beta = &r.dats[0].entries[1];
        assert_eq!(beta.extras.len(), 1);
        assert_eq!(beta.extras[0].inner.as_deref(), Some("readme.txt"));
    }

    #[test]
    fn the_report_lists_files_by_folder_and_exports() {
        let d = tempfile::tempdir().unwrap();
        put(d.path(), "deep/er/a.bin", &bytes(1, 300));
        put(d.path(), "deep/er/stray.dat", &bytes(9, 33));
        put(d.path(), "deep/other.dat", &bytes(8, 31));
        put(d.path(), "beta.rom", &bytes(2, 500));
        let r = run(&dat_xml(), d.path(), &Options::default());
        let label = |k: &str| k.to_string();
        let txt = export(&r, Format::Txt, (true, true, true), &label);
        // The folder once, the names under it: no full path on a file's line.
        let er = d
            .path()
            .join("deep")
            .join("er")
            .to_string_lossy()
            .into_owned();
        assert_eq!(txt.matches(&er).count(), 2, "{txt}");
        let line = txt.lines().find(|l| l.contains("stray.dat")).unwrap();
        assert!(!line.contains(&er), "{line}");
        // The missing file of a partial game says what to look for it by.
        let want = format!("{:08x}", crc32fast::hash(&bytes(3, 40)));
        assert!(txt.contains("beta.dat") && txt.contains(&want), "{txt}");
        assert!(txt.contains("romExpSize 40"), "{txt}");
        // CSV: one row per file, the folder in a column of its own.
        let csv = export(&r, Format::Csv, (true, true, true), &label);
        let head = csv.lines().next().unwrap();
        assert!(head.starts_with("romCsvSection,romCsvDat"), "{head}");
        let row = csv.lines().find(|l| l.contains("stray.dat")).unwrap();
        assert!(row.starts_with("unknown,") && row.contains(&er), "{row}");
        assert!(csv.lines().all(|l| l.matches(',').count() >= 12));
        // JSON: the report as it is, with the groups and what to look for.
        let json = export(&r, Format::Json, (true, true, true), &label);
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(v["groups"]["unknown"].as_array().unwrap().len() >= 2);
        let missing = &v["dats"][0]["entries"][1]["items"];
        assert!(missing.to_string().contains(&want));
        // What is not shown is not written.
        let none = export(&r, Format::Txt, (false, false, false), &label);
        assert!(!none.contains("Alpha Tale"), "{none}");
    }
}
