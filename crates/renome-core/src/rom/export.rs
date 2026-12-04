//! The report as people read it: the files listed by folder (the path
//! once, then names), each game as a block with what was found, what is
//! missing (with the size and hashes to look for it by) and what is left
//! over, and the whole written as text, CSV or JSON. The window's report
//! and the command line's both show and export this, and nothing else.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::scan::{
    DatReport, EntryReport, Expected, Hint, ItemReport, Place, Report, State, Totals, Verdict,
};

/// A file of a list, by its name (the folder is the group's).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GroupFile {
    pub name: String,
    /// The file inside the archive, when it is that.
    pub inner: Option<String>,
    pub size: Option<u64>,
    /// For the unknown: why it looks like something else.
    pub hint: Option<Hint>,
    /// The item it is named as, or the name a left-out rename wanted.
    pub named: Option<String>,
    /// For a rename left out: `exists` or `repeated`; for a set: its
    /// state (`incomplete`, `surplus`, `repeated`, `unneeded`).
    pub why: String,
    /// For a set: what it lacks (`-`), what is another game's (`~`) and
    /// what no game has (`+`), each a file name with its mark.
    pub detail: Vec<String>,
}

/// The files of one folder.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Group {
    pub dir: String,
    pub files: Vec<GroupFile>,
}

/// The report's lists by folder.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Groups {
    pub unknown: Vec<Group>,
    pub ambiguous: Vec<Group>,
    pub unreadable: Vec<Group>,
    pub ignored: Vec<Group>,
    /// Renames left out, by the folder of the file.
    pub left: Vec<Group>,
    /// Each set of files with the same content, by folder.
    pub repeated: Vec<Vec<Group>>,
    /// Files whose content changed with no change of size or date.
    #[serde(default)]
    pub changed: Vec<Group>,
    /// With an arrangement: the sets that are not as it asks, by the folder
    /// of the archive (or the folder's parent).
    #[serde(default)]
    pub sets: Vec<Group>,
}

fn file_of(place: &Place) -> (String, GroupFile) {
    let dir = place
        .path
        .parent()
        .map(|d| d.to_string_lossy().into_owned())
        .unwrap_or_default();
    let name = place
        .path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    (
        dir,
        GroupFile {
            name,
            inner: place.inner.clone(),
            ..GroupFile::default()
        },
    )
}

/// The files by folder: folders in order, and in each the names in order.
fn group(files: Vec<(String, GroupFile)>) -> Vec<Group> {
    let mut by: BTreeMap<String, Vec<GroupFile>> = BTreeMap::new();
    for (dir, f) in files {
        by.entry(dir).or_default().push(f);
    }
    by.into_iter()
        .map(|(dir, mut files)| {
            files.sort_by(|a, b| (&a.name, &a.inner).cmp(&(&b.name, &b.inner)));
            Group { dir, files }
        })
        .collect()
}

fn of_places(places: &[Place]) -> Vec<Group> {
    group(places.iter().map(file_of).collect())
}

fn of_paths(paths: &[std::path::PathBuf]) -> Vec<Group> {
    group(
        paths
            .iter()
            .map(|p| {
                file_of(&Place {
                    path: p.clone(),
                    inner: None,
                })
            })
            .collect(),
    )
}

impl Report {
    /// The games of which nothing was found, by name (the list shows them
    /// as faded rows): (the DAT, the game).
    pub fn missing_games(&self) -> Vec<(String, String)> {
        self.dats
            .iter()
            .flat_map(|d| {
                d.entries
                    .iter()
                    .filter(|e| matches!(e.verdict, Verdict::Absent | Verdict::Empty))
                    .map(|e| (d.name.clone(), e.name.clone()))
            })
            .collect()
    }

    /// The renames left out, but for the copies of a file already in the
    /// list (those are in [`Report::repeated`]: said once, there).
    fn left_own(&self) -> impl Iterator<Item = &super::scan::Left> {
        self.left.iter().filter(|l| {
            !(l.why == "repeated"
                && self
                    .files
                    .get(&l.from)
                    .is_some_and(|f| f.fate == super::scan::Fate::Repeated))
        })
    }

    /// Fills [`Report::groups`] from the lists: the files of each by
    /// folder.
    pub fn grouped(&mut self) {
        use super::scan::Lot;
        // The files no DAT knows anything of (as the list tells them): a
        // loose one with what it looks like, an archive with the files in
        // it. What no DAT knows inside an archive kept, or one that falls
        // short, is told with its game (its leftovers).
        let mut inside: BTreeMap<&Path, Vec<&super::scan::Unknown>> = BTreeMap::new();
        for u in &self.unknown {
            inside.entry(u.place.path.as_path()).or_default().push(u);
        }
        let unknown = self
            .files
            .iter()
            .filter(|(_, r)| r.lot() == Lot::Unknown)
            .map(|(path, _)| {
                let (dir, mut f) = file_of(&Place {
                    path: path.clone(),
                    inner: None,
                });
                let parts = inside.get(path.as_path()).map(Vec::as_slice).unwrap_or(&[]);
                match parts {
                    [u] if u.place.inner.is_none() => {
                        f.size = Some(u.size);
                        if u.hint != Hint::None {
                            f.hint = Some(u.hint);
                            f.named = u.named.clone();
                        }
                    }
                    _ => {
                        let mut names: Vec<String> =
                            parts.iter().filter_map(|u| u.place.inner.clone()).collect();
                        names.sort();
                        f.detail = names;
                    }
                }
                (dir, f)
            })
            .collect();
        // Each game (or content) that has copies: the file that stays, then
        // its copies.
        let mut copies: BTreeMap<&Path, Vec<&Path>> = BTreeMap::new();
        for (path, r) in &self.files {
            if r.lot() == Lot::Repeated {
                let first = r.copy_of.as_deref().unwrap_or(path.as_path());
                copies.entry(first).or_default().push(path.as_path());
            }
        }
        let repeated: Vec<Vec<Group>> = copies
            .into_iter()
            .map(|(first, mut copies)| {
                copies.sort();
                let mut files = Vec::new();
                if self
                    .files
                    .get(first)
                    .is_some_and(|r| r.lot() != Lot::Repeated)
                {
                    let (dir, mut f) = file_of(&Place {
                        path: first.to_path_buf(),
                        inner: None,
                    });
                    f.why = "kept".into();
                    files.push((dir, f));
                }
                for c in copies {
                    let (dir, mut f) = file_of(&Place {
                        path: c.to_path_buf(),
                        inner: None,
                    });
                    f.why = "copy".into();
                    files.push((dir, f));
                }
                group(files)
            })
            .collect();
        let left = self
            .left_own()
            .map(|l| {
                let (dir, mut f) = file_of(&Place {
                    path: l.from.clone(),
                    inner: None,
                });
                f.named = l.to.file_name().map(|n| n.to_string_lossy().into_owned());
                f.why = l.why.clone();
                (dir, f)
            })
            .collect();
        let sets = self
            .sets
            .iter()
            .map(|i| {
                let (dir, mut f) = file_of(&Place {
                    path: i.path.clone(),
                    inner: None,
                });
                f.why = match i.state {
                    super::scan::SetState::Incomplete => "incomplete",
                    super::scan::SetState::Surplus => "surplus",
                    super::scan::SetState::Repeated => "repeatedSet",
                    super::scan::SetState::Unneeded => "unneeded",
                }
                .into();
                f.detail = i
                    .missing
                    .iter()
                    .map(|n| format!("- {n}"))
                    .chain(i.misplaced.iter().map(|n| format!("~ {n}")))
                    .chain(i.surplus.iter().map(|n| format!("+ {n}")))
                    .collect();
                (dir, f)
            })
            .collect();
        self.groups = Groups {
            sets: group(sets),
            unknown: group(unknown),
            ambiguous: of_places(&self.ambiguous),
            changed: of_places(&self.changed),
            unreadable: of_paths(&self.unreadable),
            ignored: of_paths(&self.ignored),
            left: group(left),
            repeated,
        };
    }

    /// The report with what a reader looks for: the files by folder, and
    /// the size and hashes of the files that are missing.
    pub fn filled(&self) -> Report {
        let mut r = self.clone();
        r.grouped();
        for d in &mut r.dats {
            for e in &mut d.entries {
                for i in &mut e.items {
                    if matches!(i.state, State::Missing) {
                        i.expect = Some(i.want.text());
                    }
                }
            }
        }
        r
    }
}

// ----------------------------------------------------------------- export

/// How the report is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Txt,
    Csv,
    Json,
}

impl Format {
    pub fn from_name(s: &str) -> Option<Format> {
        Some(match s {
            "txt" => Format::Txt,
            "csv" => Format::Csv,
            "json" => Format::Json,
            _ => return None,
        })
    }

    pub fn ext(self) -> &'static str {
        match self {
            Format::Txt => "txt",
            Format::Csv => "csv",
            Format::Json => "json",
        }
    }
}

/// The words the text and CSV use (their keys); the caller says them in
/// its language (a key it cannot say is written as it is).
pub const LABELS: &[&str] = &[
    "romExpTitle",
    "romExpFiles",
    "romExpIdentified",
    "romExpUnknown",
    "romExpRepeated",
    "romExpOutside",
    "romExpHeld",
    "romExpPending",
    "romCopyKept",
    "romCopyDiscarded",
    "romExpComplete",
    "romExpPartial",
    "romExpAbsent",
    "romExpMissing",
    "romExpIn",
    "romExpSize",
    "romExpLeftover",
    "romExpInside",
    "romExpUnknownSection",
    "romExpRepeatedSection",
    "romExpAmbiguousSection",
    "romExpChangedSection",
    "romExpUnreadableSection",
    "romExpIgnoredSection",
    "romExpMissingSection",
    "romExpLeftSection",
    "romExpNoGames",
    "romExpIdleDats",
    "romExpIdleGames",
    "romHintOtherSize",
    "romHintOtherContent",
    "romLeftExists",
    "romLeftRepeated",
    "romExpSetsSection",
    "romSetIncomplete",
    "romSetSurplus",
    "romSetRepeated",
    "romSetUnneeded",
    "romVerdictComplete",
    "romVerdictPartial",
    "romVerdictAbsent",
    "romVerdictEmpty",
    "romStateOk",
    "romStateWrongName",
    "romStateCaseOnly",
    "romStateBadDump",
    "romStateMissing",
    "romStateNoDump",
    "romStateMia",
    "romCsvSection",
    "romCsvDat",
    "romCsvGame",
    "romCsvVerdict",
    "romCsvItem",
    "romCsvState",
    "romCsvFolder",
    "romCsvFile",
    "romCsvInside",
    "romCsvSize",
    "romCsvCrc32",
    "romCsvMd5",
    "romCsvSha1",
];

fn verdict_word(v: Verdict, label: &dyn Fn(&str) -> String) -> String {
    label(match v {
        Verdict::Complete => "romVerdictComplete",
        Verdict::Partial => "romVerdictPartial",
        Verdict::Absent => "romVerdictAbsent",
        Verdict::Empty => "romVerdictEmpty",
    })
}

fn verdict_id(v: Verdict) -> &'static str {
    match v {
        Verdict::Complete => "complete",
        Verdict::Partial => "partial",
        Verdict::Absent => "absent",
        Verdict::Empty => "empty",
    }
}

fn state_word(s: State, label: &dyn Fn(&str) -> String) -> String {
    label(match s {
        State::Ok => "romStateOk",
        State::WrongName => "romStateWrongName",
        State::CaseOnly => "romStateCaseOnly",
        State::BadDump => "romStateBadDump",
        State::Missing => "romStateMissing",
        State::NoDump => "romStateNoDump",
        State::Mia => "romStateMia",
    })
}

fn state_id(s: State) -> &'static str {
    match s {
        State::Ok => "ok",
        State::WrongName => "wrongName",
        State::CaseOnly => "caseOnly",
        State::BadDump => "badDump",
        State::Missing => "missing",
        State::NoDump => "noDump",
        State::Mia => "mia",
    }
}

/// What to look for a missing file by, as text.
fn look_for(x: &Expected, label: &dyn Fn(&str) -> String) -> String {
    let mut parts = Vec::new();
    if let Some(s) = x.size {
        parts.push(format!("{} {s}", label("romExpSize")));
    }
    for (name, v) in [("CRC32", &x.crc32), ("MD5", &x.md5), ("SHA-1", &x.sha1)] {
        if !v.is_empty() {
            parts.push(format!("{name} {v}"));
        }
    }
    parts.join(", ")
}

fn name_of(p: &Place) -> String {
    let name = p
        .path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    match &p.inner {
        Some(i) => format!("{name} → {i}"),
        None => name,
    }
}

fn dir_of(p: &Path) -> String {
    p.parent()
        .map(|d| d.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The folders a game's files are in, each once.
fn folders(e: &EntryReport) -> Vec<String> {
    let mut v: Vec<String> = e
        .items
        .iter()
        .flat_map(|i| i.found.iter())
        .map(|p| dir_of(&p.path))
        .collect();
    v.sort();
    v.dedup();
    v
}

/// Where the export goes: what is written, counted, in chunks.
struct Sink<'a> {
    w: &'a mut dyn Write,
    bytes: u64,
}

impl Sink<'_> {
    /// Writes what `o` holds and empties it.
    fn put(&mut self, o: &mut String) -> std::io::Result<()> {
        self.w.write_all(o.as_bytes())?;
        self.bytes += o.len() as u64;
        o.clear();
        Ok(())
    }

    /// Writes `o` once it is big enough to be worth it (so the whole is
    /// never held at once).
    fn maybe(&mut self, o: &mut String) -> std::io::Result<()> {
        if o.len() >= 1 << 16 {
            self.put(o)?;
        }
        Ok(())
    }
}

fn wanted(v: Verdict, show: (bool, bool, bool)) -> bool {
    match v {
        Verdict::Complete => show.0,
        Verdict::Partial => show.1,
        Verdict::Absent | Verdict::Empty => show.2,
    }
}

type Progress<'a> = &'a mut dyn FnMut(usize, usize);

/// How many games an export writes at most (all, when `left` is `None`),
/// and how many it left out.
#[derive(Debug, Clone, Copy, Default)]
pub struct Cap {
    pub left: Option<usize>,
    pub omitted: usize,
}

impl Cap {
    pub fn of(max: Option<usize>) -> Cap {
        Cap {
            left: max,
            omitted: 0,
        }
    }

    /// Whether one more game is written (else it is counted as left out).
    fn take(&mut self) -> bool {
        match &mut self.left {
            Some(0) => {
                self.omitted += 1;
                false
            }
            Some(n) => {
                *n -= 1;
                true
            }
            None => true,
        }
    }
}

fn text(
    r: &Report,
    show: (bool, bool, bool),
    label: &dyn Fn(&str) -> String,
    sink: &mut Sink,
    progress: Progress,
    cap: &mut Cap,
) -> std::io::Result<()> {
    let mut o = String::new();
    let t = &r.totals;
    o.push_str(&format!("{}\n", label("romExpTitle")));
    // The files, each in one count (they add up to the first).
    let lots = &t.lots;
    let mut files = vec![
        format!("{}: {}", label("romExpFiles"), t.files),
        format!("{}: {}", label("romExpIdentified"), lots.kept),
        format!("{}: {}", label("romExpRepeated"), lots.repeated),
    ];
    for (key, n) in [
        ("romExpOutside", lots.outside),
        ("romExpUnknown", lots.unknown),
        ("romExpHeld", lots.held),
        ("romExpPending", lots.pending),
    ] {
        if n > 0 || key == "romExpUnknown" {
            files.push(format!("{}: {n}", label(key)));
        }
    }
    o.push_str(&files.join(" · "));
    o.push('\n');
    o.push_str(&format!(
        "{}: {} · {}: {} · {}: {} · {}: {}\n",
        label("romExpComplete"),
        t.complete,
        label("romExpPartial"),
        t.partial,
        label("romExpAbsent"),
        t.absent,
        label("romExpMissing"),
        t.missing
    ));
    if t.idle_dats > 0 {
        o.push_str(&format!(
            "{}: {} · {}: {}\n",
            label("romExpIdleDats"),
            t.idle_dats,
            label("romExpIdleGames"),
            t.idle_games
        ));
    }
    let mut any = false;
    for (n, d) in r.dats.iter().enumerate() {
        progress(n, r.dats.len());
        let mut head = false;
        for e in d.entries.iter().filter(|e| wanted(e.verdict, show)) {
            if !cap.take() {
                continue;
            }
            if !head {
                head = true;
                any = true;
                o.push_str(&format!("\n== {} ==\n", d.name));
            }
            game_text(&mut o, e, label);
            sink.maybe(&mut o)?;
        }
    }
    if !any && t.games > 0 {
        o.push_str(&format!("\n{}\n", label("romExpNoGames")));
    }
    let g = &r.groups;
    groups_text(&mut o, &label("romExpUnknownSection"), &g.unknown, label);
    if !g.repeated.is_empty() {
        o.push_str(&format!(
            "\n{} ({})\n",
            label("romExpRepeatedSection"),
            copies_in(&g.repeated)
        ));
        for set in &g.repeated {
            o.push_str("  --\n");
            for grp in set {
                folder_text(&mut o, grp, label, 2);
            }
        }
    }
    groups_text(
        &mut o,
        &label("romExpAmbiguousSection"),
        &g.ambiguous,
        label,
    );
    groups_text(&mut o, &label("romExpChangedSection"), &g.changed, label);
    groups_text(
        &mut o,
        &label("romExpUnreadableSection"),
        &g.unreadable,
        label,
    );
    groups_text(&mut o, &label("romExpLeftSection"), &g.left, label);
    groups_text(&mut o, &label("romExpSetsSection"), &g.sets, label);
    groups_text(&mut o, &label("romExpIgnoredSection"), &g.ignored, label);
    // At the end, what is missing: the games of which nothing was found,
    // a name per line (whatever else the report shows), in a whole report
    // (one cut short for the screen says its games and no more).
    let missing: usize = r
        .dats
        .iter()
        .map(|d| {
            d.entries
                .iter()
                .filter(|e| matches!(e.verdict, Verdict::Absent | Verdict::Empty))
                .count()
        })
        .sum();
    if missing > 0 && cap.left.is_none() {
        o.push_str(&format!(
            "\n{} ({missing})\n",
            label("romExpMissingSection")
        ));
        for d in &r.dats {
            for e in d
                .entries
                .iter()
                .filter(|e| matches!(e.verdict, Verdict::Absent | Verdict::Empty))
            {
                o.push_str(&format!("  {}\n", e.name));
                sink.maybe(&mut o)?;
            }
        }
    }
    sink.put(&mut o)
}

fn game_text(o: &mut String, e: &EntryReport, label: &dyn Fn(&str) -> String) {
    let desc = if !e.description.is_empty() && e.description != e.name {
        format!(" — {}", e.description)
    } else {
        String::new()
    };
    o.push_str(&format!(
        "\n[{}] {}{desc}\n",
        verdict_word(e.verdict, label),
        e.name
    ));
    if e.verdict == Verdict::Absent {
        return;
    }
    let dirs = folders(e);
    if !dirs.is_empty() {
        o.push_str(&format!(
            "    {}: {}\n",
            label("romExpIn"),
            dirs.join(" · ")
        ));
    }
    for i in &e.items {
        item_text(o, i, label);
    }
    for p in &e.extras {
        o.push_str(&format!(
            "    + {} ({})\n",
            name_of(p),
            label("romExpLeftover")
        ));
    }
}

fn item_text(o: &mut String, i: &ItemReport, label: &dyn Fn(&str) -> String) {
    let mark = match i.state {
        State::Ok => "✓",
        State::Missing => "✗",
        State::NoDump | State::Mia => "·",
        _ => "~",
    };
    let mut line = format!("    {mark} {}: {}", i.name, state_word(i.state, label));
    if i.state == State::Missing {
        let x = i.expect.clone().unwrap_or_else(|| i.want.text());
        let w = look_for(&x, label);
        if !w.is_empty() {
            line.push_str(&format!(" ({w})"));
        }
    } else if !i.found.is_empty() {
        let names: Vec<String> = i.found.iter().map(name_of).collect();
        line.push_str(&format!(" ← {}", names.join(", ")));
    }
    o.push_str(&line);
    o.push('\n');
}

fn groups_text(o: &mut String, title: &str, groups: &[Group], label: &dyn Fn(&str) -> String) {
    let n: usize = groups.iter().map(|g| g.files.len()).sum();
    if n == 0 {
        return;
    }
    o.push_str(&format!("\n{title} ({n})\n"));
    for g in groups {
        folder_text(o, g, label, 1);
    }
}

fn folder_text(o: &mut String, g: &Group, label: &dyn Fn(&str) -> String, depth: usize) {
    let pad = "  ".repeat(depth);
    o.push_str(&format!("{pad}{}\n", g.dir));
    for f in &g.files {
        let mut line = format!("{pad}    {}", f.name);
        if let Some(i) = &f.inner {
            line.push_str(&format!(" → {i}"));
        }
        match f.hint {
            Some(Hint::OtherSize) => line.push_str(&format!(" — {}", label("romHintOtherSize"))),
            Some(Hint::OtherContent) => {
                line.push_str(&format!(" — {}", label("romHintOtherContent")))
            }
            _ => {}
        }
        if let Some(n) = &f.named {
            line.push_str(&format!(" → {n}"));
        }
        match f.why.as_str() {
            "exists" => line.push_str(&format!(" ({})", label("romLeftExists"))),
            "repeated" => line.push_str(&format!(" ({})", label("romLeftRepeated"))),
            "repeatedSet" => line.push_str(&format!(" ({})", label("romSetRepeated"))),
            "incomplete" => line.push_str(&format!(" ({})", label("romSetIncomplete"))),
            "surplus" => line.push_str(&format!(" ({})", label("romSetSurplus"))),
            "unneeded" => line.push_str(&format!(" ({})", label("romSetUnneeded"))),
            "kept" => line.push_str(&format!(" ({})", label("romCopyKept"))),
            "copy" => line.push_str(&format!(" ({})", label("romCopyDiscarded"))),
            _ => {}
        }
        o.push_str(&line);
        o.push('\n');
        for d in &f.detail {
            o.push_str(&format!("{pad}        {d}\n"));
        }
    }
}

/// A CSV field: quoted when it holds a comma, a quote or a line break.
fn csv(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r', ';']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

fn row(o: &mut String, fields: &[String]) {
    o.push_str(&fields.iter().map(|f| csv(f)).collect::<Vec<_>>().join(","));
    o.push_str("\r\n");
}

fn csv_text(
    r: &Report,
    show: (bool, bool, bool),
    label: &dyn Fn(&str) -> String,
    sink: &mut Sink,
    progress: Progress,
    cap: &mut Cap,
) -> std::io::Result<()> {
    let mut o = String::new();
    row(
        &mut o,
        &[
            "romCsvSection",
            "romCsvDat",
            "romCsvGame",
            "romCsvVerdict",
            "romCsvItem",
            "romCsvState",
            "romCsvFolder",
            "romCsvFile",
            "romCsvInside",
            "romCsvSize",
            "romCsvCrc32",
            "romCsvMd5",
            "romCsvSha1",
        ]
        .map(label),
    );
    let s = |x: &str| x.to_string();
    for (n, d) in r.dats.iter().enumerate() {
        progress(n, r.dats.len());
        for e in d.entries.iter().filter(|e| wanted(e.verdict, show)) {
            if !cap.take() {
                continue;
            }
            game_rows(&mut o, d, e);
            sink.maybe(&mut o)?;
        }
    }
    let g = &r.groups;
    let files = |o: &mut String, section: &str, groups: &[Group]| {
        for grp in groups {
            for f in &grp.files {
                row(
                    o,
                    &[
                        s(section),
                        String::new(),
                        String::new(),
                        String::new(),
                        f.named.clone().unwrap_or_default(),
                        if f.detail.is_empty() {
                            f.why.clone()
                        } else {
                            format!("{} {}", f.why, f.detail.join("; "))
                                .trim()
                                .to_string()
                        },
                        grp.dir.clone(),
                        f.name.clone(),
                        f.inner.clone().unwrap_or_default(),
                        f.size.map(|n| n.to_string()).unwrap_or_default(),
                        String::new(),
                        String::new(),
                        String::new(),
                    ],
                );
            }
        }
    };
    files(&mut o, "unknown", &g.unknown);
    for set in &g.repeated {
        files(&mut o, "repeated", set);
    }
    files(&mut o, "ambiguous", &g.ambiguous);
    files(&mut o, "changed", &g.changed);
    files(&mut o, "unreadable", &g.unreadable);
    files(&mut o, "left", &g.left);
    files(&mut o, "sets", &g.sets);
    files(&mut o, "ignored", &g.ignored);
    sink.put(&mut o)
}

fn game_rows(o: &mut String, d: &DatReport, e: &EntryReport) {
    let verdict = verdict_id(e.verdict).to_string();
    if e.items.is_empty() && e.extras.is_empty() {
        // A game nothing was found of: one row, no files.
        row(
            o,
            &[
                "game".to_string(),
                d.name.clone(),
                e.name.clone(),
                verdict,
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            ],
        );
        return;
    }
    for i in &e.items {
        let x = i.want.text();
        let (size, crc, md5, sha1) = (
            x.size.map(|n| n.to_string()).unwrap_or_default(),
            x.crc32,
            x.md5,
            x.sha1,
        );
        let places: Vec<Option<&Place>> = if i.found.is_empty() {
            vec![None]
        } else {
            i.found.iter().map(Some).collect()
        };
        for p in places {
            row(
                o,
                &[
                    "game".to_string(),
                    d.name.clone(),
                    e.name.clone(),
                    verdict.clone(),
                    i.name.clone(),
                    state_id(i.state).to_string(),
                    p.map(|p| dir_of(&p.path)).unwrap_or_default(),
                    p.and_then(|p| p.path.file_name())
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                    p.and_then(|p| p.inner.clone()).unwrap_or_default(),
                    size.clone(),
                    crc.clone(),
                    md5.clone(),
                    sha1.clone(),
                ],
            );
        }
    }
    for p in &e.extras {
        row(
            o,
            &[
                "extra".to_string(),
                d.name.clone(),
                e.name.clone(),
                verdict.clone(),
                String::new(),
                String::new(),
                dir_of(&p.path),
                p.path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                p.inner.clone().unwrap_or_default(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            ],
        );
    }
}

/// The report written to `w` in `format`, with the games of the verdicts
/// asked for (`show`: complete, partial, absent), the words in `label`. A
/// DAT's games at a time, so a big report is never held whole; `progress`
/// is told the DATs done and all of them. Text groups the files by
/// folder; CSV has one row per file with its folder in a column of its
/// own; JSON is the report as it is. Returns the bytes written.
pub fn export_to(
    report: &Report,
    format: Format,
    show: (bool, bool, bool),
    label: &dyn Fn(&str) -> String,
    w: &mut dyn Write,
    progress: Progress,
) -> std::io::Result<u64> {
    export_capped(report, format, show, label, w, progress, &mut Cap::of(None))
}

/// [`export_to`] with at most `cap` games written; `cap.omitted` says how
/// many it left out (the command line shows a few on the screen and all
/// in a file).
pub fn export_capped(
    report: &Report,
    format: Format,
    show: (bool, bool, bool),
    label: &dyn Fn(&str) -> String,
    w: &mut dyn Write,
    progress: Progress,
    cap: &mut Cap,
) -> std::io::Result<u64> {
    let mut sink = Sink { w, bytes: 0 };
    match format {
        Format::Txt => text(report, show, label, &mut sink, progress, cap)?,
        Format::Csv => csv_text(report, show, label, &mut sink, progress, cap)?,
        Format::Json => json(report, show, &mut sink, progress, cap)?,
    }
    sink.w.flush()?;
    Ok(sink.bytes)
}

/// The report as JSON: everything but the games as it is, then the DATs
/// one at a time with the games of the verdicts shown (and the size and
/// hashes of the files missing).
fn json(
    r: &Report,
    show: (bool, bool, bool),
    sink: &mut Sink,
    progress: Progress,
    cap: &mut Cap,
) -> std::io::Result<()> {
    let head = Report {
        files: BTreeMap::new(),
        dats: Vec::new(),
        unknown: r.unknown.clone(),
        repeated: r.repeated.clone(),
        misplaced: r.misplaced.clone(),
        sets: r.sets.clone(),
        ambiguous: r.ambiguous.clone(),
        changed: r.changed.clone(),
        ignored: r.ignored.clone(),
        unreadable: r.unreadable.clone(),
        groups: r.groups.clone(),
        operations: r.operations.clone(),
        left: r.left.clone(),
        totals: r.totals.clone(),
    };
    let to_io = |e: serde_json::Error| std::io::Error::other(e.to_string());
    let value = serde_json::to_value(&head).map_err(to_io)?;
    let mut o = String::from("{\n");
    if let Some(map) = value.as_object() {
        for (k, v) in map.iter().filter(|(k, _)| k.as_str() != "dats") {
            o.push_str(&format!(
                "  {}: {},\n",
                serde_json::to_string(k).map_err(to_io)?,
                serde_json::to_string_pretty(v).map_err(to_io)?
            ));
        }
    }
    o.push_str("  \"dats\": [");
    let mut first = true;
    for (n, d) in r.dats.iter().enumerate() {
        progress(n, r.dats.len());
        let shown = DatReport {
            entries: d
                .entries
                .iter()
                .filter(|e| wanted(e.verdict, show) && cap.take())
                .cloned()
                .map(fill_expect)
                .collect(),
            ..d.clone_head()
        };
        o.push_str(if first { "\n" } else { ",\n" });
        first = false;
        o.push_str(&serde_json::to_string_pretty(&shown).map_err(to_io)?);
        sink.maybe(&mut o)?;
    }
    o.push_str("\n  ]\n}\n");
    sink.put(&mut o)
}

/// The size and hashes of the files of a game that are missing, as text.
fn fill_expect(mut e: EntryReport) -> EntryReport {
    for i in &mut e.items {
        if i.state == State::Missing && i.expect.is_none() {
            i.expect = Some(i.want.text());
        }
    }
    e
}

/// The report written in `format` as text (see [`export_to`]); for what
/// is small.
pub fn export(
    report: &Report,
    format: Format,
    show: (bool, bool, bool),
    label: &dyn Fn(&str) -> String,
) -> String {
    let mut out = Vec::new();
    let _ = export_to(report, format, show, label, &mut out, &mut |_, _| {});
    String::from_utf8_lossy(&out).into_owned()
}

// ------------------------------------------------------------------ pages

/// The most games (or files) one answer of the report holds, whatever is
/// asked: the window shows long lists a page at a time.
pub const PAGE_MAX: usize = 200;

/// Which verdicts of games are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Show {
    pub complete: bool,
    pub partial: bool,
    pub absent: bool,
}

impl Default for Show {
    /// The games the person has, complete or not (the missing ones are
    /// the rest of the DAT).
    fn default() -> Self {
        Show {
            complete: true,
            partial: true,
            absent: false,
        }
    }
}

impl Show {
    pub fn tuple(self) -> (bool, bool, bool) {
        (self.complete, self.partial, self.absent)
    }
}

/// What the report of a DAT comes to.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DatSummary {
    /// Where it is in the report (what [`Report::games_page`] asks for).
    pub index: usize,
    pub name: String,
    pub version: String,
    pub games: usize,
    pub complete: usize,
    pub partial: usize,
    pub absent: usize,
    /// No file of the list is a game of it (its games are not listed).
    pub idle: bool,
}

/// The report at a glance: the counts, the DATs a file was found for with
/// theirs, and how long each list is. Small whatever the DATs hold.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Overview {
    pub totals: Totals,
    /// The DATs with a file of the list, by name.
    pub dats: Vec<DatSummary>,
    pub unknown: usize,
    pub repeated: usize,
    pub ambiguous: usize,
    pub unreadable: usize,
    pub ignored: usize,
    pub left: usize,
    /// Files whose content changed with no change of size or date.
    pub changed: usize,
    /// With an arrangement: the sets that are not as it asks.
    #[serde(default)]
    pub sets: usize,
}

/// A page of the games of one DAT.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GamesPage {
    /// The games that fit what was asked, all pages together.
    pub total: usize,
    pub offset: usize,
    pub entries: Vec<EntryReport>,
}

/// The lists of files of the report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ListKind {
    Unknown,
    Repeated,
    Ambiguous,
    Unreadable,
    Ignored,
    Left,
    Changed,
    Sets,
}

/// A page of a list of files, by folder (a folder cut by the page comes
/// again, with its path, on the next).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ListPage {
    /// Files (for the repeated: sets of files) in the whole list.
    pub total: usize,
    pub offset: usize,
    pub groups: Vec<Group>,
    /// For the repeated: each set, by folder.
    pub sets: Vec<Vec<Group>>,
}

/// The copies in these sets of the repeated (the file that stays of each
/// is not one).
fn copies_in(sets: &[Vec<Group>]) -> usize {
    sets.iter()
        .flatten()
        .flat_map(|g| &g.files)
        .filter(|f| f.why != "kept")
        .count()
}

fn matches_search(e: &EntryReport, words: &[String]) -> bool {
    if words.is_empty() {
        return true;
    }
    let hay = format!("{} {}", e.name, e.description).to_lowercase();
    words.iter().all(|w| hay.contains(w))
}

impl DatReport {
    /// The DAT without its games.
    pub fn clone_head(&self) -> DatReport {
        DatReport {
            entries: Vec::new(),
            ..self.clone()
        }
    }
}

impl Report {
    /// The counts of the report and of each DAT with a file of the list;
    /// the DATs with none are only counted in the totals.
    pub fn overview(&self) -> Overview {
        Overview {
            totals: self.totals.clone(),
            dats: self
                .dats
                .iter()
                .enumerate()
                .filter(|(_, d)| !d.idle)
                .map(|(index, d)| {
                    // With one game per family, the versions outside the
                    // choice are not counted (the family is, once).
                    let by = |v: Verdict| {
                        d.entries
                            .iter()
                            .filter(|e| {
                                e.verdict == v && e.pick != Some(super::select::Pick::Outside)
                            })
                            .count()
                    };
                    DatSummary {
                        index,
                        name: d.name.clone(),
                        version: d.version.clone(),
                        games: d.games,
                        complete: by(Verdict::Complete),
                        partial: by(Verdict::Partial),
                        absent: by(Verdict::Absent) + by(Verdict::Empty),
                        idle: false,
                    }
                })
                .collect(),
            unknown: self.groups.unknown.iter().map(|g| g.files.len()).sum(),
            repeated: copies_in(&self.groups.repeated),
            ambiguous: self.ambiguous.len(),
            changed: self.changed.len(),
            unreadable: self.unreadable.len(),
            ignored: self.ignored.len(),
            left: self.left_own().count(),
            sets: self.sets.len(),
        }
    }

    /// A page of the games of the DAT at `dat` (see [`Overview`]): those of
    /// the verdicts in `show` whose name or description has all the words
    /// of `search`, `limit` of them from `offset` (at most [`PAGE_MAX`]),
    /// with the size and hashes of the files that are missing.
    pub fn games_page(
        &self,
        dat: usize,
        show: Show,
        search: &str,
        offset: usize,
        limit: usize,
    ) -> GamesPage {
        let Some(d) = self.dats.get(dat) else {
            return GamesPage::default();
        };
        let words: Vec<String> = search.split_whitespace().map(str::to_lowercase).collect();
        let mut total = 0usize;
        let mut entries = Vec::new();
        let limit = limit.min(PAGE_MAX);
        for e in d
            .entries
            .iter()
            .filter(|e| wanted(e.verdict, show.tuple()) && matches_search(e, &words))
        {
            if total >= offset && entries.len() < limit {
                entries.push(fill_expect(e.clone()));
            }
            total += 1;
        }
        GamesPage {
            total,
            offset,
            entries,
        }
    }

    /// A page of a list of files: `limit` files (at most [`PAGE_MAX`]) from
    /// `offset`, each folder once; for the repeated, sets.
    pub fn list_page(&self, kind: ListKind, offset: usize, limit: usize) -> ListPage {
        let limit = limit.min(PAGE_MAX);
        if kind == ListKind::Repeated {
            // Counted in copies (as the totals count them), a set whole on
            // one page: `offset` is where a set starts.
            let (mut seen, mut taken, mut full) = (0usize, 0usize, false);
            let mut sets = Vec::new();
            for set in &self.groups.repeated {
                let n = copies_in(std::slice::from_ref(set));
                if seen >= offset && !full {
                    if sets.is_empty() || taken + n <= limit {
                        sets.push(set.clone());
                        taken += n;
                    } else {
                        full = true;
                    }
                }
                seen += n;
            }
            return ListPage {
                total: seen,
                offset,
                groups: Vec::new(),
                sets,
            };
        }
        let source = match kind {
            ListKind::Unknown => &self.groups.unknown,
            ListKind::Ambiguous => &self.groups.ambiguous,
            ListKind::Unreadable => &self.groups.unreadable,
            ListKind::Ignored => &self.groups.ignored,
            ListKind::Changed => &self.groups.changed,
            ListKind::Sets => &self.groups.sets,
            _ => &self.groups.left,
        };
        let total: usize = source.iter().map(|g| g.files.len()).sum();
        let (mut skip, mut room) = (offset, limit);
        let mut groups = Vec::new();
        for g in source {
            if room == 0 {
                break;
            }
            if skip >= g.files.len() {
                skip -= g.files.len();
                continue;
            }
            let files: Vec<GroupFile> = g.files.iter().skip(skip).take(room).cloned().collect();
            skip = 0;
            room -= files.len();
            groups.push(Group {
                dir: g.dir.clone(),
                files,
            });
        }
        ListPage {
            total,
            offset,
            groups,
            sets: Vec::new(),
        }
    }

    /// The games complete (`present`) or not (`missing`) written to `w`,
    /// one per line, with the description when asked; returns how many.
    pub fn write_list(
        &self,
        present: bool,
        description: bool,
        w: &mut dyn Write,
    ) -> std::io::Result<usize> {
        let mut n = 0usize;
        let mut buf = String::new();
        for d in &self.dats {
            for e in &d.entries {
                let want = if present {
                    e.verdict == Verdict::Complete
                } else {
                    matches!(e.verdict, Verdict::Partial | Verdict::Absent)
                };
                if !want {
                    continue;
                }
                if description && !e.description.is_empty() && e.description != e.name {
                    buf.push_str(&format!("{} — {}\n", e.name, e.description));
                } else {
                    buf.push_str(&e.name);
                    buf.push('\n');
                }
                n += 1;
                if buf.len() >= 1 << 16 {
                    w.write_all(buf.as_bytes())?;
                    buf.clear();
                }
            }
        }
        w.write_all(buf.as_bytes())?;
        Ok(n)
    }
}
