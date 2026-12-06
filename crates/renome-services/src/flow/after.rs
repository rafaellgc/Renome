//! What is written once the files are renamed, decided and done the same
//! way for the window and the command line: the release's adverts to the
//! trash, `.nfo` files and images, album covers and playlists, the details
//! inside songs, audiobooks, videos, books and comics, conversions, the
//! subtitle rule's fixes and the subtitles downloaded.
//!
//! [`plan`] says which files get what, from the rules that are on, the
//! list as it was renamed (a file renamed, or already named right) and
//! what the lookups chose; [`run`] does it, in the window's order,
//! reporting each stage (`after-stage`) and recording what it creates or
//! changes in the rename's history entry, so undo takes it back.

use super::books::Part;
use super::comics::Named;
use crate::Host;
use crate::after::{self as aft, AudiobookTagJob, InsideJob, SubJob, TagJob, VideoTagOptions};
use crate::musicbrainz as mbs;
use crate::openlibrary as ol;
use crate::subtitles as subs;
use crate::tmdb;
use renome_core::books::{BookMatch, Candidate, Guess};
use renome_core::musicbrainz::SongMatch;
use renome_core::tv::EpisodeMatch;
use renome_core::{History, Operation, Preview, PreviewItem, Status};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

pub use renome_core::readers::pdf_page;

/// A book found in a catalogue: what the file was taken for and the one
/// chosen.
#[derive(Clone, Debug, Deserialize)]
pub struct BookFound {
    pub guess: Guess,
    pub choice: Candidate,
}

/// The subtitles found for a video, with the one picked per language (an
/// index in `candidates`; -1: none).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct SubsFound {
    pub have: Vec<String>,
    pub candidates: Vec<renome_core::subtitles::Candidate>,
    pub pick: BTreeMap<String, i64>,
}

/// What the lookups chose, by each file's path before renaming.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Chosen {
    /// Each movie's TMDB id.
    pub movies: HashMap<PathBuf, u64>,
    pub episodes: HashMap<PathBuf, EpisodeMatch>,
    /// Each song's details (chosen or typed in).
    pub songs: HashMap<PathBuf, SongMatch>,
    /// Each album chosen: its release and songs.
    pub albums: Vec<(String, Vec<PathBuf>)>,
    /// Each book's details as the rule names it (chosen or typed in).
    pub books: HashMap<PathBuf, BookMatch>,
    /// What was found for each book (an audiobook's under its first file).
    pub book_found: HashMap<PathBuf, BookFound>,
    /// The books whose details were typed in.
    pub book_typed: HashSet<PathBuf>,
    /// The audiobooks' files.
    pub book_parts: HashMap<PathBuf, Part>,
    /// Each comic's details with its catalogue page (typed in: no page).
    pub comics: HashMap<PathBuf, Named>,
    /// The subtitles found for each video, and the languages asked for.
    pub subtitles: HashMap<PathBuf, SubsFound>,
    pub sub_langs: Vec<String>,
}

/// The options of the rules that are on (each a rule as saved, with its
/// `type`); an option left out takes its default.
#[derive(Clone, Copy)]
pub(crate) struct Opts<'a> {
    kind: &'a str,
    rule: Option<&'a Value>,
}

impl<'a> Opts<'a> {
    pub(crate) fn of(rules: &'a [Value], kind: &'a str) -> Self {
        Opts {
            kind,
            rule: rules
                .iter()
                .find(|r| r.get("type").and_then(Value::as_str) == Some(kind)),
        }
    }
    fn on(&self) -> bool {
        self.rule.is_some()
    }
    fn value(&self, key: &str) -> Value {
        let Some(rule) = self.rule else {
            return Value::Null;
        };
        // An option that does nothing as the rule is set is off (see
        // `catalog::inert`: the window hides it).
        if renome_core::catalog::inert(rule).contains(&key) {
            return Value::Bool(false);
        }
        if let Some(v) = rule.get(key).filter(|v| !v.is_null()) {
            return v.clone();
        }
        renome_core::catalog::rule(self.kind)
            .and_then(|s| s.option(key))
            .map(|o| renome_core::catalog::default_value(o, "en"))
            .unwrap_or(Value::Null)
    }
    /// An option that is on (off when the rule is not).
    pub(crate) fn bool(&self, key: &str) -> bool {
        self.value(key).as_bool().unwrap_or(false)
    }
    fn text(&self, key: &str) -> String {
        self.value(key).as_str().unwrap_or_default().to_string()
    }
    fn number(&self, key: &str, default: u64) -> u64 {
        self.value(key).as_u64().unwrap_or(default)
    }
}

fn ext(p: &Path) -> String {
    p.extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}
fn is_video(p: &Path) -> bool {
    renome_core::tmdb::is_video(&ext(p))
}
fn is_audio(p: &Path) -> bool {
    renome_core::music::is_audio(&ext(p))
}
fn is_book(p: &Path) -> bool {
    renome_core::ebook::is_book(&ext(p))
}

/// A file of the list that is (or will be) where it goes: renamed, or
/// named right already.
struct Pair<'a> {
    from: &'a PathBuf,
    to: PathBuf,
    item: &'a PreviewItem,
    renamed: bool,
    /// Not moved by the renames: an archive rewritten straight from where
    /// it is (`from`) to where it goes (`to`, not there yet); see
    /// [`rom_direct`].
    direct: bool,
}

impl Pair<'_> {
    /// Where the file is now: read from here.
    fn now(&self) -> &PathBuf {
        if self.direct { self.from } else { &self.to }
    }
}

fn pairs<'a>(
    preview: &'a Preview,
    moved: &HashMap<PathBuf, PathBuf>,
    direct: &HashSet<PathBuf>,
) -> Vec<Pair<'a>> {
    preview
        .items
        .iter()
        // Held back (sent to another folder, it stays): nothing is written.
        // What the Game rule discards is not worked on either.
        .filter(|i| !i.unidentified && !discarded(i))
        .filter_map(|i| match moved.get(&i.path) {
            Some(to) => Some(Pair {
                from: &i.path,
                to: to.clone(),
                item: i,
                renamed: true,
                direct: false,
            }),
            None if direct.contains(&i.path) => Some(Pair {
                from: &i.path,
                to: i.target(),
                item: i,
                renamed: true,
                direct: true,
            }),
            None => (i.status == Status::Unchanged).then(|| Pair {
                from: &i.path,
                to: i.path.clone(),
                item: i,
                renamed: false,
                direct: false,
            }),
        })
        .collect()
}

/// The archives of the ROM rule that are rewritten after the renames
/// (their files inside take the DAT's names, files no DAT knows leave, or
/// they change format), and the loose ROMs written as the DAT's file
/// (trimmed, swapped, with a header; see `FileResult::fix`): the renames
/// leave them where they are, and the new file is written straight where
/// the file goes, the original going to the quarantine folder (or the
/// trash; copying, it stays). A RAR is only rewritten to change its format.
pub fn rom_direct(rules: &[Value], preview: &Preview) -> HashSet<PathBuf> {
    let rom = Opts::of(rules, "rom");
    if !rom.on() {
        return HashSet::new();
    }
    let format = rom_format(&rom);
    preview
        .items
        .iter()
        .filter(|i| i.status == Status::Ok && !i.unidentified && !i.is_dir)
        .filter(|i| {
            i.rom.as_ref().is_some_and(|r| {
                r.fate == renome_core::rom::Fate::Identified
                    && if is_archive_name(&i.path) {
                        (!r.inside.is_empty() || !r.sheets.is_empty())
                            && (ext(&i.path) != "rar" || renome_core::rartool::program().is_some())
                            || format.is_some_and(|f| renome_core::rom::convert::needs(&i.path, f))
                    } else {
                        // A loose ROM written as the DAT's file.
                        r.fix.is_some()
                    }
            })
        })
        .map(|i| i.path.clone())
        .collect()
}

/// The renames to make: those of the list, but the archives rewritten
/// straight to their place ([`rom_direct`]).
pub fn operations(
    preview: &Preview,
    direct: &HashSet<PathBuf>,
) -> Vec<renome_core::apply::Operation> {
    let mut ops = preview.operations();
    // Nor an old folder that holds one of them: it is read there after.
    ops.retain(|op| {
        !direct.contains(&op.from)
            && !direct
                .iter()
                .any(|d| d.starts_with(&op.from) && *d != op.from)
    });
    ops
}

/// Runs the renames of a preview, as the window and the command line both
/// do: the archives rewritten after the renames left out ([`rom_direct`]),
/// the rest renamed (moved, copied) and recorded in the History, the ROM
/// hashes kept following their files, and the photos' dates set (the photo
/// rule's "set the file date") on the files where they are now.
pub fn rename(
    history: &renome_core::History,
    preview: &Preview,
    rules: &[Value],
    hooks: &renome_core::apply::Hooks,
) -> renome_core::ApplyReport {
    let direct = rom_direct(rules, preview);
    let ops = operations(preview, &direct);
    let touch: HashMap<PathBuf, i64> = preview
        .items
        .iter()
        .filter_map(|i| Some((i.path.clone(), i.touch?)))
        .collect();
    let report = history.apply_with(&ops, hooks);
    crate::rom_follow(preview, &report.done);
    if let Some(id) = &report.history_id {
        let times: Vec<(PathBuf, i64)> = report
            .done
            .iter()
            .filter_map(|op| Some((op.to.clone(), *touch.get(&op.from)?)))
            .collect();
        if !times.is_empty() {
            let _ = history.set_times(id, &times);
        }
    }
    report
}

/// What is written, file by file (each where it is after renaming).
#[derive(Default)]
pub struct Jobs {
    /// The release's adverts, the folders they leave empty, and how many
    /// files of the list they are.
    pub trash: Option<(Vec<PathBuf>, Vec<PathBuf>, usize)>,
    pub movie_sidecars: Vec<tmdb::SidecarItem>,
    pub covers: Vec<mbs::CoverItem>,
    pub playlists: Vec<PathBuf>,
    pub song_tags: Vec<TagJob>,
    pub book_sidecars: Vec<ol::SidecarItem>,
    pub audiobook_tags: Vec<AudiobookTagJob>,
    pub inside: Vec<InsideJob>,
    pub tv_sidecars: Vec<tmdb::TvSidecarItem>,
    pub video_tags: Vec<tmdb::VideoTagItem>,
    pub sub_tools: Vec<SubJob>,
    pub subtitles: Vec<subs::Write>,
    /// Games made into zips (ROM rule).
    pub rom_packs: Vec<RomPack>,
    /// Archives whose files inside take the DAT's names (ROM rule): where
    /// each is now, and (name now, name in the DAT).
    pub rom_inside: Vec<(PathBuf, Vec<(String, String)>)>,
    /// The track sheets of the library written into archives that lack
    /// only them (by where each archive is now).
    pub rom_fills: std::collections::HashMap<PathBuf, Vec<renome_core::rom::SheetFill>>,
    /// The format the games are packed in, and the archives of the list
    /// (where each is now) to bring to it (ROM rule).
    pub rom_format: Option<renome_core::rom::rebuild::Output>,
    pub rom_convert: Vec<PathBuf>,
    /// The archives the renames left where they are, and where each goes:
    /// written there (see [`rom_direct`]); one not rewritten after all is
    /// moved there.
    pub rom_to: Vec<(PathBuf, PathBuf, Option<PathBuf>)>,
    /// Loose ROMs written as the DAT's file: where each is now, where it
    /// goes, and what it needs (ROM rule).
    pub rom_fix: Vec<(PathBuf, PathBuf, renome_core::rom::headers::Fix)>,
    /// What the ROM rule discards (files no DAT knows, copies, versions outside the selection): where each is now;
    /// they go to the trash, or to the quarantine folder when it is on.
    pub rom_drop: Vec<PathBuf>,
    /// The folders the files were added with: none above them is cleared.
    pub rom_roots: Vec<PathBuf>,
    /// The files of the rule, where they were: their folders are cleared of
    /// the empty ones at the end.
    pub rom_prune: Vec<PathBuf>,
    /// The Game rule's quarantine folder (none: the trash): what it
    /// discards, the originals of what it writes again, old track sheets.
    pub rom_quarantine: Option<PathBuf>,
    /// Track sheets the person's library has for games that lack them:
    /// where each goes, and the library's file.
    pub rom_sheets: Vec<(PathBuf, PathBuf)>,
    /// The list is copied, not moved: the originals stay where they are.
    pub rom_copy: bool,
}

/// The format the Game rule packs its games in, when it packs them.
fn rom_format(rom: &Opts) -> Option<renome_core::rom::rebuild::Output> {
    if !rom.on() || !rom.bool("pack") {
        return None;
    }
    let word = rom.text("packAs");
    Some(serde_json::from_value(Value::String(word)).unwrap_or_default())
}

/// An archive by its extension.
fn is_archive_name(p: &Path) -> bool {
    matches!(ext(p).as_str(), "zip" | "7z" | "rar")
}

/// The identified archives of the list (where they are after the renames):
/// those the format may change.
fn rom_convert_jobs(pairs: &[Pair]) -> Vec<PathBuf> {
    pairs
        .iter()
        .filter(|p| {
            p.item
                .rom
                .as_ref()
                .is_some_and(|r| r.fate == renome_core::rom::Fate::Identified)
                && is_archive_name(p.now())
        })
        .map(|p| p.now().clone())
        .collect()
}

/// Of these archives, how many are not in the format by their extension
/// (a zip's compression is only known once read).
fn rom_convert_count(files: &[PathBuf], format: renome_core::rom::rebuild::Output) -> usize {
    use renome_core::rom::rebuild::Output;
    files
        .iter()
        .filter(|p| match format {
            Output::Zip | Output::ZipZstd => ext(p) != "zip",
            Output::SevenZ => ext(p) != "7z",
            Output::Rar => ext(p) != "rar",
            Output::Folders | Output::Loose => true,
        })
        .count()
}

/// The archives of the list (where they are after the renames) whose
/// files inside have other names than the DAT's: renaming a game renames
/// what it holds too.
fn rom_fix_jobs(pairs: &[Pair]) -> Vec<(PathBuf, PathBuf, renome_core::rom::headers::Fix)> {
    pairs
        .iter()
        .filter(|p| !p.item.is_dir && !is_archive_name(p.from))
        .filter_map(|p| {
            let r = p.item.rom.as_ref()?;
            let fix = r
                .fix
                .filter(|_| r.fate == renome_core::rom::Fate::Identified)?;
            Some((p.now().clone(), p.to.clone(), fix))
        })
        .collect()
}

/// The track sheets of the person's library that games of the list lack:
/// where each goes (beside the game, as it is named) and the library's
/// file.
fn rom_sheet_jobs(pairs: &[Pair]) -> Vec<(PathBuf, PathBuf)> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for p in pairs
        .iter()
        .filter(|p| !p.item.is_dir && !is_archive_name(p.from))
    {
        let Some(r) = p.item.rom.as_ref() else {
            continue;
        };
        let Some(dir) = p.to.parent() else {
            continue;
        };
        if r.fate != renome_core::rom::Fate::Identified {
            continue;
        }
        for s in &r.sheets {
            let dest = dir.join(&s.name);
            if seen.insert(dest.clone()) {
                out.push((dest, s.from.clone()));
            }
        }
    }
    out
}

/// The Game rule's quarantine folder, when it is on and has a folder:
/// what the rule discards, the originals of what it writes again and the
/// old track sheets go there (none: to the trash).
fn rom_quarantine(rom: &Opts) -> Option<PathBuf> {
    let dir = rom.text("quarantineDir");
    (rom.bool("quarantine") && !dir.trim().is_empty()).then(|| PathBuf::from(dir.trim()))
}

/// What the Game rule does not keep: the files no DAT knows, the copies of
/// a game another file already has, and the versions the selection leaves
/// out (see [`PreviewItem::rom_discarded`]).
pub(crate) fn discarded(i: &PreviewItem) -> bool {
    i.rom_discarded()
}

/// The files the rule discards (where they are after the renames).
fn rom_drop_jobs(preview: &Preview, moved: &HashMap<PathBuf, PathBuf>) -> Vec<PathBuf> {
    // Copying leaves the source as it is: what is not kept is just not copied.
    if preview.copy {
        return Vec::new();
    }
    preview
        .items
        .iter()
        .filter(|i| discarded(i))
        .map(|i| {
            moved
                .get(&i.path)
                .cloned()
                .unwrap_or_else(|| i.path.clone())
        })
        .collect()
}

/// The folders the discarded files were in, when nothing but empty folders
/// is left in them (the files the rule kept went elsewhere): removed, and so
/// the empty folders above, one by one, up to the folder the person added
/// (`roots`: it goes too when empty, and nothing above it is touched). A
/// folder that still holds a file is left as it is, and so is everything in
/// it.
fn prune_empty_folders(files: &[PathBuf], roots: &[PathBuf]) {
    let has_file = |d: &Path| {
        walkdir::WalkDir::new(d)
            .into_iter()
            .filter_map(Result::ok)
            .any(|e| !e.file_type().is_dir())
    };
    let mut seen = HashSet::new();
    for f in files {
        let mut dir = f.parent();
        while let Some(d) = dir {
            if d.as_os_str().is_empty()
                || !roots.iter().any(|r| d.starts_with(r))
                || !seen.insert(d.to_path_buf())
                || std::fs::symlink_metadata(d).is_ok_and(|m| !m.is_dir())
                || has_file(d)
                || std::fs::remove_dir_all(d).is_err()
            {
                break;
            }
            dir = d.parent();
        }
    }
}

fn rom_inside_jobs(pairs: &[Pair]) -> Vec<(PathBuf, Vec<(String, String)>)> {
    pairs
        .iter()
        .filter_map(|p| {
            let r = p.item.rom.as_ref()?;
            (!r.inside.is_empty() || !r.sheets.is_empty())
                .then(|| (p.now().clone(), r.inside.clone()))
        })
        .collect()
}

/// The sheets to write inside the archives of the list.
fn rom_fill_map(
    pairs: &[Pair],
) -> std::collections::HashMap<PathBuf, Vec<renome_core::rom::SheetFill>> {
    pairs
        .iter()
        .filter(|p| is_archive_name(p.from))
        .filter_map(|p| {
            let r = p.item.rom.as_ref()?;
            (!r.sheets.is_empty()).then(|| (p.now().clone(), r.sheets.clone()))
        })
        .collect()
}

/// A game whole, made into a zip: where the zip goes and the files that
/// go into it with their names there.
pub struct RomPack {
    pub zip: PathBuf,
    pub members: Vec<(PathBuf, String)>,
}

/// How the archives of the list are made again (their names inside, their
/// format): each straight where it goes (`to`; not there: where it is),
/// from where it is. Its original goes to the quarantine folder, or to
/// the trash; copying the list, it stays where it is.
pub struct Rewrite {
    pub to: HashMap<PathBuf, PathBuf>,
    /// The archives sent to another folder (moved or copied).
    pub sent: HashSet<PathBuf>,
    /// The Game rule's quarantine folder (none: the trash).
    pub quarantine: Option<PathBuf>,
    /// The folders the files were added with: the originals keep the
    /// folders they were in below them, in the quarantine.
    pub roots: Vec<PathBuf>,
    pub copy: bool,
    pub format: Option<renome_core::rom::rebuild::Output>,
}

impl Rewrite {
    /// Points each archive of `plan` (made of one archive, where it is) at
    /// where it goes, in `format` when given (else as the plan says). One
    /// whose place is taken is not made (a conflict).
    fn place(
        &self,
        plan: &mut renome_core::rom::rebuild::Plan,
        format: Option<renome_core::rom::rebuild::Output>,
    ) {
        use renome_core::rom::rebuild::{Action, Conflict, Output};
        let mut kept = Vec::new();
        for mut g in std::mem::take(&mut plan.games) {
            let Some(from) = g.items.first().map(|i| i.from.path.clone()) else {
                continue;
            };
            if let Some(f) = format {
                g.output = Some(f);
            }
            let ext = match g.output {
                Some(Output::Zip | Output::ZipZstd) => Some("zip"),
                Some(Output::SevenZ) => Some("7z"),
                Some(Output::Rar) => Some("rar"),
                Some(Output::Folders) => Some(""),
                Some(Output::Loose) | None => None,
            };
            let mut target = self
                .to
                .get(&from)
                .cloned()
                .unwrap_or_else(|| g.target.clone());
            match ext {
                Some(e) => {
                    target.set_extension(e);
                }
                None => {
                    if let Some(e) = g.target.extension() {
                        target.set_extension(e);
                    }
                }
            }
            if target == from {
                g.action = Action::Replace;
            } else if target.exists() {
                plan.conflicts.push(Conflict {
                    dat: String::new(),
                    game: from.to_string_lossy().into_owned(),
                    item: String::new(),
                    why: "name".into(),
                });
                plan.movable.retain(|m| *m != from);
                continue;
            } else {
                g.action = Action::Create;
                if !plan.movable.contains(&from) {
                    plan.movable.push(from.clone());
                }
            }
            g.target = target;
            kept.push(g);
        }
        plan.games = kept;
    }
}

/// The games whose every file (that can be found) is among the files
/// that are where they go: one zip each, in the folder of the first.
fn rom_pack_jobs(pairs: &[Pair]) -> Vec<RomPack> {
    use renome_core::rom::Fate;
    /// The zip's name, how many files the game has, and the ones found.
    type Game = (String, usize, Vec<(PathBuf, String)>);
    let mut games: std::collections::BTreeMap<(String, String), Game> =
        std::collections::BTreeMap::new();
    for p in pairs {
        let Some(r) = p
            .item
            .rom
            .as_ref()
            .filter(|r| r.fate == Fate::Identified && !r.item.is_empty() && !r.pack.is_empty())
        else {
            continue;
        };
        let e = games
            .entry((r.dat.clone(), r.game.clone()))
            .or_insert_with(|| (r.pack.clone(), r.game_files, Vec::new()));
        if !e.2.iter().any(|(_, n)| *n == r.item) {
            e.2.push((p.to.clone(), r.item.clone()));
        }
    }
    games
        .into_values()
        .filter(|(_, files, members)| *files > 0 && members.len() == *files)
        .filter_map(|(pack, _, mut members)| {
            members.sort();
            let dir = members.first()?.0.parent()?.to_path_buf();
            Some(RomPack {
                zip: dir.join(format!("{pack}.zip")),
                members,
            })
        })
        .collect()
}

/// How much there is of each kind of work (for the question before
/// renaming and the Rename button).
#[derive(Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Counts {
    /// `.nfo` files and images of movies and episodes.
    pub sidecars: usize,
    /// Covers and `metadata.opf` of books.
    pub book_meta: usize,
    pub covers: usize,
    pub playlists: usize,
    /// Songs and audiobook files whose tags are written.
    pub tags: usize,
    /// Comics and books written, converted or polished.
    pub inside: usize,
    pub video_tags: usize,
    pub sub_tools: usize,
    /// Subtitle files to download.
    pub subtitles: usize,
    /// Games to make into zips.
    pub rom_packs: usize,
    /// Archives whose files inside take the DAT's names.
    pub rom_inside: usize,
    /// Archives converted to the collection's format.
    pub rom_convert: usize,
    /// Loose ROMs written as the DAT's file.
    pub rom_fix: usize,
    /// Files the Game rule discards (see [`PreviewItem::rom_discarded`]):
    /// to the quarantine folder, or the trash.
    pub rom_drop: usize,
    /// The Game rule's quarantine folder (none: the trash), where what it
    /// discards and the archives it writes again go.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quarantine: Option<PathBuf>,
    /// Games kept where they are: identified, named right already, nothing to do to them.
    pub rom_kept: usize,
    /// Track sheets put beside the games that lack them.
    pub rom_sheets: usize,
    /// Work on the files that keep their names (named right already),
    /// beside the renames and what is discarded: the three make the number
    /// on the Rename button (see [`super::said::work`]).
    pub besides: usize,
    /// What the question before renaming says of this work (see
    /// [`Counts::lines`]).
    pub lines: Vec<Line>,
}

/// A line said of the work: a text's key, its count and, for some, the
/// text's other fields (`dir`, `folders`).
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Line {
    pub key: &'static str,
    pub n: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub more: Vec<(&'static str, String)>,
    /// Fields that are errors (a text's key, maybe with `: detail`):
    /// said in the language as errors are (`err.tags: …`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<(&'static str, String)>,
    /// Fields that are lists of texts' keys (rules' names): each said in
    /// the language, joined by commas.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub names: Vec<(&'static str, Vec<String>)>,
}

fn line_of(key: &'static str, n: usize) -> Line {
    Line {
        key,
        n,
        ..Line::default()
    }
}

/// The lines with a count, in order.
fn lines(all: &[(&'static str, usize)]) -> Vec<Line> {
    all.iter()
        .filter(|(_, n)| *n > 0)
        .map(|&(key, n)| Line {
            key,
            n,
            ..Line::default()
        })
        .collect()
}

/// What is said before the list is renamed, the same in the window's
/// question and the command line's.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ask {
    /// The question itself: renaming the files, or moving or copying them
    /// to another folder (`dir`); none when no file is renamed.
    pub question: Option<Line>,
    /// What it says besides: the work besides the renames (see
    /// [`Counts::lines`]), the conflicts, the files already where they go
    /// and the release's adverts going to the trash.
    pub lines: Vec<Line>,
    /// Old folders left with files that do not go to the new one (they
    /// are renamed beside it), listed.
    /// (one line each: see [`super::said::left`]).
    pub left: Vec<Line>,
    /// What is said before them: how many, and the name they get.
    pub left_head: Option<Line>,
    /// Asked even when the options say not to ask: old folders left
    /// behind and adverts sent to the trash are always told.
    pub always: bool,
    /// The files that stay where they are (not identified, or archives
    /// that fall short): told even when nothing is asked.
    pub held: Vec<Line>,
}

/// What is said before renaming the list `preview`, with the work
/// `counts` besides; `send_to`: the folder the files go to and whether
/// they are copied there.
pub fn ask(preview: &Preview, counts: &Counts, send_to: Option<(&Path, bool)>) -> Ask {
    let renames = preview.changed;
    let ads = if renames > 0 {
        preview.items.iter().filter(|i| i.to_trash).count()
    } else {
        0
    };
    let question = (renames > 0).then(|| match send_to {
        Some((dir, copy)) => Line {
            key: if copy { "confirmCopy" } else { "confirmMove" },
            n: renames,
            more: vec![("dir", dir.display().to_string())],
            ..Line::default()
        },
        None => Line {
            key: "confirmText",
            n: renames,
            ..Line::default()
        },
    });
    // The Game rule's files left as they are, told by why (they add up to
    // the list's count of them, `RomCounts::held`): what falls short of a
    // game, the rest of what the exam could not take (or did not get to),
    // and, copying, the copies, unknown files and versions outside the
    // selection, which are not copied.
    use renome_core::rom::{Fate, Lot};
    let rom_held = preview.rom.map_or(0, |r| r.held);
    let held = |fate: Fate| {
        preview
            .items
            .iter()
            .filter(|i| {
                !i.unidentified_ok
                    && i.rom_lot() == Some(Lot::Held)
                    && i.rom.as_ref().is_some_and(|r| r.fate == fate)
            })
            .count()
    };
    let (held_partial, held_extras) = (held(Fate::Partial), held(Fate::Extras));
    let held_outside = if preview.copy {
        preview
            .items
            .iter()
            .filter(|i| !i.unidentified_ok && i.rom_lot().is_some_and(Lot::discarded))
            .count()
    } else {
        0
    };
    let held_other = rom_held.saturating_sub(held_partial + held_extras + held_outside);
    // The games of loose files the list holds only part of.
    let incomplete: HashSet<(&str, &str)> = preview
        .items
        .iter()
        .filter_map(|i| i.rom.as_ref())
        .filter(|r| r.fate == Fate::Identified && r.missing > 0)
        .map(|r| (r.dat.as_str(), r.game.as_str()))
        .collect();
    let held_lines = lines(&[
        ("confirmUnidentified", preview.unidentified),
        ("confirmRomHeldPartial", held_partial),
        ("confirmRomHeldExtras", held_extras),
        ("confirmRomNotCopied", held_outside),
        ("confirmRomHeldOther", held_other),
    ]);
    let mut said = counts.lines.clone();
    // What the Game rule discards: where it goes.
    if counts.rom_drop > 0 {
        said.push(match &counts.quarantine {
            Some(dir) => Line {
                key: "confirmRomDropTo",
                n: counts.rom_drop,
                more: vec![("dir", dir.display().to_string())],
                ..Line::default()
            },
            None => line_of("confirmRomDrop", counts.rom_drop),
        });
    }
    said.extend(lines(&[
        ("confirmConflicts", preview.real_conflicts()),
        ("confirmSameThere", preview.same_there),
    ]));
    said.extend(held_lines.clone());
    said.extend(lines(&[("confirmRomIncomplete", incomplete.len())]));
    if ads > 0 {
        said.push(Line {
            key: "confirmTrashAds",
            n: ads,
            more: vec![("folders", preview.trash_folders.len().to_string())],
            ..Line::default()
        });
    }
    Ask {
        question,
        lines: said,
        left: super::said::left(&preview.left_folders),
        left_head: (!preview.left_folders.is_empty()).then(|| Line {
            key: "confirmLeftoverHead",
            n: preview.left_folders.len(),
            names: vec![("suffix", vec!["leftoverSuffix".into()])],
            ..Line::default()
        }),
        always: !preview.left_folders.is_empty() || ads > 0 || counts.rom_drop > 0,
        held: held_lines,
    }
}

/// What is said once the list `preview` is renamed as `report` tells
/// (before the work besides the renames): the files renamed, moved or
/// copied (`sent`: to another folder, copied there), the old folders
/// renamed for their leftovers, the cue sheets and playlists updated or
/// deleted, and whether it was stopped.
pub fn renamed(
    preview: &Preview,
    report: &renome_core::ApplyReport,
    sent: Option<bool>,
) -> Vec<Line> {
    let left: HashSet<&PathBuf> = preview.left_folders.iter().map(|f| &f.from).collect();
    let folders = report
        .done
        .iter()
        .filter(|op| left.contains(&op.from))
        .count();
    let files = report.done.len() - folders;
    let key = match sent {
        Some(true) => "copiedN",
        Some(false) => "movedN",
        None => "renamedN",
    };
    lines(&[
        (key, files),
        ("leftFoldersN", folders),
        ("listsN", report.lists),
        ("listsRemovedN", report.lists_removed),
        // Stopped before the end: the rest stays as it was.
        ("applyStopped", usize::from(report.stopped)),
    ])
}

impl Counts {
    /// What the question before renaming says of the work besides the
    /// renames, in its order (the window's question and the command
    /// line's list are these).
    pub fn lines(&self) -> Vec<Line> {
        lines(&[
            ("confirmMeta", self.sidecars),
            ("confirmBookMeta", self.book_meta),
            ("confirmCovers", self.covers),
            ("confirmPlaylists", self.playlists),
            ("confirmTags", self.tags),
            ("confirmInside", self.inside + self.video_tags),
            ("confirmSubTools", self.sub_tools),
            ("confirmSubs", self.subtitles),
            ("confirmRomFix", self.rom_fix),
            ("confirmRomPacks", self.rom_packs),
            ("confirmRomInside", self.rom_inside),
            ("confirmRomConvert", self.rom_convert),
            ("confirmRomKept", self.rom_kept),
            ("confirmRomSheets", self.rom_sheets),
        ])
    }
}

impl Jobs {
    pub fn counts(&self) -> Counts {
        let mut c = Counts {
            sidecars: self.movie_sidecars.len() + self.tv_sidecars.len(),
            book_meta: self.book_sidecars.len(),
            covers: self.covers.len(),
            playlists: self.playlists.len(),
            tags: self.song_tags.len() + self.audiobook_tags.len(),
            inside: self.inside.len(),
            video_tags: self.video_tags.len(),
            sub_tools: self.sub_tools.len(),
            subtitles: self.subtitles.iter().map(|w| w.langs.len()).sum(),
            rom_packs: self.rom_packs.len(),
            rom_inside: self.rom_inside.len(),
            rom_fix: self.rom_fix.len(),
            rom_drop: self.rom_drop.len(),
            quarantine: self.rom_quarantine.clone(),
            rom_kept: 0,
            rom_sheets: self.rom_sheets.len(),
            rom_convert: self
                .rom_format
                .map_or(0, |f| rom_convert_count(&self.rom_convert, f)),
            besides: self.movie_sidecars.len()
                + self.tv_sidecars.len()
                + self.book_sidecars.len()
                + self.covers.len()
                + self.playlists.len()
                + self.song_tags.len()
                + self.audiobook_tags.len()
                + self.inside.len()
                + self.video_tags.len()
                + self.sub_tools.len()
                + self.subtitles.len()
                + self.rom_packs.len()
                + self.rom_inside.len()
                + self.rom_fix.len()
                + self.rom_sheets.len()
                + self
                    .rom_format
                    .map_or(0, |f| rom_convert_count(&self.rom_convert, f)),
            lines: Vec::new(),
        };
        c.lines = c.lines();
        c
    }
}

/// What a book's cover, `metadata.opf` and tags are written from: its
/// details and what the catalogue gave alongside (only while a book typed
/// in is still the catalogue's work).
fn book_sidecar(chosen: &Chosen, from: &PathBuf, to: &Path) -> Option<ol::SidecarItem> {
    let mut book = chosen.books.get(from)?.clone();
    // An audiobook's files: the book of its first, with their part.
    let part = chosen.book_parts.get(from);
    let leader = part.map_or(from, |g| &g.leader);
    if let Some(g) = part {
        book.part = g.part;
        book.parts = g.parts;
        if book.narrator.is_empty() {
            book.narrator = g.narrator.clone();
        }
    }
    let found = chosen.book_found.get(leader);
    if chosen.book_typed.contains(from) || chosen.book_typed.contains(leader) {
        let same = found.filter(|_| !book.work.is_empty()).map(|f| &f.choice);
        let language = book.extra.get("language").cloned().unwrap_or_default();
        return Some(ol::SidecarItem {
            path: to.to_path_buf(),
            cover: same.and_then(|c| c.cover),
            cover_url: same.map(|c| c.cover_url.clone()).unwrap_or_default(),
            description: same.map(|c| c.description.clone()).unwrap_or_default(),
            language,
            book,
        });
    }
    let f = found?;
    Some(ol::SidecarItem {
        path: to.to_path_buf(),
        cover: f.choice.cover,
        cover_url: f.choice.cover_url.clone(),
        description: f.choice.description.clone(),
        language: if f.choice.exact {
            f.choice.language.clone()
        } else {
            f.guess.language.clone()
        },
        book,
    })
}

/// Which files get what. `moved`: where each renamed file went (none
/// before renaming: then only the files already named right, the work
/// there is besides the renames).
pub fn plan(
    rules: &[Value],
    preview: &Preview,
    chosen: &Chosen,
    moved: &HashMap<PathBuf, PathBuf>,
) -> Jobs {
    plan_with(rules, preview, chosen, moved, &HashSet::new())
}

/// [`plan`], with the archives the renames left to be rewritten straight
/// to their place (`direct`: [`rom_direct`] of the list, as renamed).
pub fn plan_with(
    rules: &[Value],
    preview: &Preview,
    chosen: &Chosen,
    moved: &HashMap<PathBuf, PathBuf>,
    direct: &HashSet<PathBuf>,
) -> Jobs {
    let k = Kinds::of(rules);
    let pairs = pairs(preview, moved, direct);
    let mut jobs = Jobs {
        trash: trash_job(&k, preview, moved),
        ..Jobs::default()
    };
    for p in &pairs {
        movie_jobs(&k, chosen, p, &mut jobs);
        episode_jobs(&k, chosen, p, &mut jobs);
        song_job(&k, chosen, p, &mut jobs);
        book_side_jobs(&k, chosen, p, &mut jobs);
        if k.comic.on()
            && let Some(job) = comic_job(&k.comic, chosen, p)
        {
            jobs.inside.push(job);
        }
        if k.book.on()
            && !p.item.is_dir
            && let Some(job) = book_job(&k.book, chosen, p)
        {
            jobs.inside.push(job);
        }
        subtitle_tool_job(&k, p, &mut jobs);
    }
    if k.music.bool("cover") {
        jobs.covers = album_covers(chosen, &pairs, moved);
    }
    if k.music.bool("playlist") {
        jobs.playlists = playlist_dirs(preview, &pairs);
    }
    if k.movie.bool("subtitles") || k.series.bool("subtitles") {
        jobs.subtitles = subtitle_writes(chosen, &pairs);
    }
    if k.rom.on() && k.rom.bool("pack") {
        jobs.rom_packs = rom_pack_jobs(&pairs);
    }
    if k.rom.on() {
        jobs.rom_fix = rom_fix_jobs(&pairs);
        jobs.rom_inside = rom_inside_jobs(&pairs);
        jobs.rom_fills = rom_fill_map(&pairs);
        jobs.rom_sheets = rom_sheet_jobs(&pairs);
        jobs.rom_drop = rom_drop_jobs(preview, moved);
        // The folders the games and what is discarded came from are looked at
        // when everything is done (copying leaves them as they are).
        if !preview.copy {
            let mine = || {
                preview
                    .items
                    .iter()
                    .filter(|i| !i.is_dir && i.rom.is_some())
            };
            jobs.rom_prune = mine().map(|i| i.path.clone()).collect();
            jobs.rom_roots = mine()
                .filter_map(|i| i.root.clone())
                .collect::<HashSet<_>>()
                .into_iter()
                .collect();
        }
        jobs.rom_quarantine = rom_quarantine(&k.rom);
        jobs.rom_format = rom_format(&k.rom);
        if jobs.rom_format.is_some() {
            jobs.rom_convert = rom_convert_jobs(&pairs);
        }
        jobs.rom_to = pairs
            .iter()
            .filter(|p| p.direct)
            .map(|p| (p.from.clone(), p.to.clone(), p.item.within.clone()))
            .collect();
        jobs.rom_copy = preview.copy;
    }
    jobs
}

/// The options of each kind of rule.
#[derive(Clone, Copy)]
struct Kinds<'a> {
    movie: Opts<'a>,
    series: Opts<'a>,
    music: Opts<'a>,
    book: Opts<'a>,
    comic: Opts<'a>,
    subtitle: Opts<'a>,
    rom: Opts<'a>,
}

impl<'a> Kinds<'a> {
    fn of(rules: &'a [Value]) -> Self {
        Self {
            movie: Opts::of(rules, "movie"),
            series: Opts::of(rules, "series"),
            music: Opts::of(rules, "music"),
            book: Opts::of(rules, "book"),
            comic: Opts::of(rules, "comic"),
            subtitle: Opts::of(rules, "subtitle"),
            rom: Opts::of(rules, "rom"),
        }
    }
}

/// The release's adverts and the folders they leave empty, when the rules
/// say they go and files were renamed.
fn trash_job(
    k: &Kinds,
    preview: &Preview,
    moved: &HashMap<PathBuf, PathBuf>,
) -> Option<(Vec<PathBuf>, Vec<PathBuf>, usize)> {
    if (k.movie.bool("trashAds") || k.series.bool("trashAds"))
        && !moved.is_empty()
        && (!preview.trash.is_empty() || !preview.trash_folders.is_empty())
    {
        let ads = preview.items.iter().filter(|i| i.to_trash).count();
        return Some((preview.trash.clone(), preview.trash_folders.clone(), ads));
    }
    None
}

/// A movie's `.nfo` and details written inside the video.
fn movie_jobs(k: &Kinds, chosen: &Chosen, p: &Pair, jobs: &mut Jobs) {
    let video = !p.item.is_dir && is_video(&p.to);
    let Some(id) = chosen.movies.get(p.from).filter(|_| video) else {
        return;
    };
    if k.movie.bool("nfo") {
        jobs.movie_sidecars.push(tmdb::SidecarItem {
            path: p.to.clone(),
            id: *id,
        });
    }
    if k.movie.bool("videoTags") && renome_core::videotags::writable(&p.to) {
        jobs.video_tags.push(tmdb::VideoTagItem {
            path: p.to.clone(),
            movie: Some(*id),
            show: None,
            season: 0,
            episodes: vec![],
        });
    }
}

/// An episode's `.nfo` and details written inside the video.
fn episode_jobs(k: &Kinds, chosen: &Chosen, p: &Pair, jobs: &mut Jobs) {
    let video = !p.item.is_dir && is_video(&p.to);
    // AniList's shows get neither (`catalog::inert`: off).
    let Some(m) = chosen.episodes.get(p.from).filter(|_| video) else {
        return;
    };
    if k.series.bool("nfo") {
        jobs.tv_sidecars.push(tmdb::TvSidecarItem {
            path: p.to.clone(),
            id: m.id,
            season: m.season,
            episodes: m.episodes.clone(),
            titles: m.titles.clone(),
        });
    }
    if k.series.bool("videoTags") && m.id > 0 && renome_core::videotags::writable(&p.to) {
        jobs.video_tags.push(tmdb::VideoTagItem {
            path: p.to.clone(),
            movie: None,
            show: Some(m.id),
            season: m.season,
            episodes: m.episodes.clone(),
        });
    }
}

/// A song's tags.
fn song_job(k: &Kinds, chosen: &Chosen, p: &Pair, jobs: &mut Jobs) {
    if let Some(song) = chosen.songs.get(p.from)
        && k.music.bool("writeTags")
        && is_audio(&p.to)
        && (p.renamed || p.item.retag || (k.music.bool("cleanTags") && p.item.junk))
    {
        jobs.song_tags.push(TagJob {
            path: p.to.clone(),
            song: song.clone(),
        });
    }
}

/// A book's cover and `metadata.opf`, and an audiobook's tags.
fn book_side_jobs(k: &Kinds, chosen: &Chosen, p: &Pair, jobs: &mut Jobs) {
    let book = k.book;
    if !book.on() || p.item.is_dir || !chosen.books.contains_key(p.from) {
        return;
    }
    let leads = chosen
        .book_parts
        .get(p.from)
        .is_none_or(|g| &g.leader == p.from);
    if (book.bool("cover") || book.bool("metadataOpf"))
        && (is_book(&p.to) || (is_audio(&p.to) && leads))
        && let Some(s) = book_sidecar(chosen, p.from, &p.to)
    {
        jobs.book_sidecars.push(s);
    }
    if book.bool("audiobooks")
        && book.bool("audioTags")
        && is_audio(&p.to)
        && let Some(s) = book_sidecar(chosen, p.from, &p.to)
    {
        jobs.audiobook_tags.push(AudiobookTagJob {
            path: s.path,
            book: s.book,
            cover: s.cover,
            cover_url: s.cover_url,
            description: s.description,
            language: s.language,
        });
    }
}

/// A subtitle file to fix or to take out of a video.
fn subtitle_tool_job(k: &Kinds, p: &Pair, jobs: &mut Jobs) {
    if k.subtitle.on() && p.item.status != Status::Conflict {
        let fix = p.item.sub_fix.as_ref().is_some_and(|f| !f.no_fps);
        let extract = p.item.sub_extract > 0;
        if fix || extract {
            jobs.sub_tools.push(SubJob {
                path: p.to.clone(),
                fix,
                extract,
            });
        }
    }
}

/// Album covers: in the folder most of each album's renamed songs went to.
fn album_covers(
    chosen: &Chosen,
    pairs: &[Pair],
    moved: &HashMap<PathBuf, PathBuf>,
) -> Vec<mbs::CoverItem> {
    let here: HashSet<&PathBuf> = pairs.iter().map(|p| p.from).collect();
    let albums: Vec<(String, Vec<PathBuf>)> = chosen
        .albums
        .iter()
        .filter(|(_, songs)| songs.iter().any(|s| here.contains(s)))
        .cloned()
        .collect();
    super::music::cover_items(&albums, moved)
        .into_iter()
        .filter(|c| !mbs::has_cover(&c.dir))
        .collect()
}

/// Playlists: the folders the songs went to, and those whose songs all
/// keep their names (when they would get one).
fn playlist_dirs(preview: &Preview, pairs: &[Pair]) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut add = |d: PathBuf| {
        if !dirs.contains(&d) {
            dirs.push(d);
        }
    };
    for p in pairs.iter().filter(|p| p.renamed && is_audio(&p.to)) {
        if let Some(d) = p.to.parent() {
            add(d.to_path_buf());
        }
    }
    let changed: HashSet<&PathBuf> = preview
        .items
        .iter()
        .filter(|i| i.status != Status::Unchanged)
        .map(|i| &i.dir)
        .collect();
    for i in preview.items.iter().filter(|i| {
        !i.is_dir && i.status == Status::Unchanged && is_audio(&i.path) && !changed.contains(&i.dir)
    }) {
        if let Some(d) = renome_core::playlists::playlist_dir(&i.dir) {
            add(d);
        }
    }
    dirs
}

/// The subtitles picked for each video, downloaded beside it.
fn subtitle_writes(chosen: &Chosen, pairs: &[Pair]) -> Vec<subs::Write> {
    let picked: Vec<super::subtitles::Chosen> = pairs
        .iter()
        .filter(|p| !p.item.is_dir && is_video(&p.to))
        .filter_map(|p| {
            let s = chosen.subtitles.get(p.from)?;
            let e = chosen.episodes.get(p.from);
            Some(super::subtitles::Chosen {
                path: p.to.clone(),
                season: e.map(|e| u32::from(e.season)),
                episode: e.and_then(|e| e.episodes.first()).map(|n| u32::from(*n)),
                have: s.have.clone(),
                candidates: s.candidates.clone(),
                pick: s.pick.clone(),
            })
        })
        .collect();
    super::subtitles::writes(picked, &chosen.sub_langs)
}

/// What renaming the list would write besides the renames: for the files
/// already named right (the rest go with their renames), and the
/// subtitles of every file that is not in conflict.
pub fn counts(rules: &[Value], preview: &Preview, chosen: &Chosen) -> Counts {
    let mut c = plan(rules, preview, chosen, &HashMap::new()).counts();
    // The games to make into zips count where their files will be after the
    // renames (they are work of their own, not of the files named right).
    // So do the archives whose files inside take the DAT's names.
    let rom = Opts::of(rules, "rom");
    if rom.on() {
        let going: HashMap<PathBuf, PathBuf> = preview
            .items
            .iter()
            .filter(|i| i.status == Status::Ok)
            .map(|i| (i.path.clone(), i.target()))
            .collect();
        let all = pairs(preview, &going, &HashSet::new());
        if rom.bool("pack") {
            c.rom_packs = rom_pack_jobs(&all).len();
        }
        c.rom_inside = rom_inside_jobs(&all).len();
        c.rom_fix = rom_fix_jobs(&all).len();
        c.rom_sheets = rom_sheet_jobs(&all).len();
        // The files discarded (as the list counts them: `RomCounts`).
        c.rom_drop = rom_drop_jobs(preview, &going).len();
        // The games the rule keeps as they are: told beside what it discards.
        let packed: HashSet<PathBuf> = if rom.bool("pack") {
            rom_pack_jobs(&all)
                .into_iter()
                .flat_map(|j| j.members.into_iter().map(|(p, _)| p))
                .collect()
        } else {
            HashSet::new()
        };
        c.rom_kept = preview
            .items
            .iter()
            .filter(|i| {
                !i.is_dir
                    && i.status == Status::Unchanged
                    && !i.unidentified
                    && !discarded(i)
                    && !packed.contains(&i.path)
                    && i.rom.as_ref().is_some_and(|r| {
                        r.fate == renome_core::rom::Fate::Identified
                            && r.fix.is_none()
                            && r.inside.is_empty()
                            && r.sheets.is_empty()
                    })
            })
            .count();
        if let Some(f) = rom_format(&rom) {
            c.rom_convert = rom_convert_count(&rom_convert_jobs(&all), f);
        }
        c.lines = c.lines();
    }
    let subtitles =
        Opts::of(rules, "movie").bool("subtitles") || Opts::of(rules, "series").bool("subtitles");
    c.subtitles = if subtitles {
        let all: Vec<Pair> = preview
            .items
            .iter()
            .filter(|i| i.status != Status::Conflict)
            .map(|i| Pair {
                from: &i.path,
                to: i.path.clone(),
                item: i,
                renamed: i.status != Status::Unchanged,
                direct: false,
            })
            .collect();
        subtitle_writes(chosen, &all)
            .iter()
            .map(|w| w.langs.len())
            .sum()
    } else {
        0
    };
    c
}

/// What the comic rule writes into a comic (CBZ, or CBR with a RAR
/// program): its ComicInfo.xml (or
/// takes it out), a conversion to CBZ, an e-book made of it.
fn comic_job(rule: &Opts, chosen: &Chosen, p: &Pair) -> Option<InsideJob> {
    let named = chosen.comics.get(p.from);
    let write_info = rule.bool("writeInfo");
    let clean_info = rule.bool("cleanInfo");
    let convert = rule.bool("convert") && p.item.convert;
    let clears = clean_info && p.item.junk && !write_info;
    let original = || -> Option<renome_core::convert::Original> {
        serde_json::from_value(Value::from(rule.text("original"))).ok()
    };
    let mut job = InsideJob {
        path: p.to.clone(),
        comic: None,
        web: String::new(),
        manga: false,
        book: None,
        language: String::new(),
        fresh: clean_info,
        convert: None,
        pdf: renome_core::convert::PdfOptions {
            draw: rule.bool("drawPdfPages"),
            size: rule.number("pageSize", 2400) as u32,
            info: write_info,
        },
        book_to: None,
        pdf_page: None,
        polish: None,
        comic_to: None,
        ebook: Default::default(),
    };
    let details = |job: &mut InsideJob| {
        if let Some(n) = named {
            job.comic = Some(n.comic.clone());
            job.web = n.web.clone();
            job.manga = n.manga;
        }
    };
    if let Some(format) = p.item.comic_to {
        // The CBZ that is only renumbered or made smaller (no e-book
        // format named): done again with no harm, so also for a comic
        // that was not renamed. An e-book is made once, with the name.
        let plain = rule.text("ebook").is_empty();
        if !p.renamed && !plain {
            return None;
        }
        details(&mut job);
        job.fresh = false;
        job.comic_to = Some(format);
        job.convert = original();
        if plain {
            job.ebook = plain_options(rule);
            return Some(job);
        }
        let mut ebook = json!({
            "device": rule.value("device"),
            "width": rule.number("width", 0),
            "height": rule.number("height", 0),
            "crop": rule.value("crop").as_bool().unwrap_or(true),
            "numbers": rule.bool("cropPageNumbers"),
            "contrast": rule.value("contrast").as_bool().unwrap_or(true),
            "upscale": rule.bool("upscale"),
            "greys16": rule.bool("sixteenGreys"),
            "soften": rule.bool("reduceRainbow"),
            "webtoon": rule.bool("webtoon"),
            "join": rule.bool("join"),
            "maxMb": rule.number("maxMb", 0),
        });
        // Older rules said only whether double pages are split.
        ebook["spread"] = match rule.rule.and_then(|r| r.get("spread")) {
            Some(s) if !s.is_null() => s.clone(),
            _ if rule.rule.and_then(|r| r.get("split")) == Some(&Value::Bool(false)) => {
                Value::from("keep")
            }
            _ => Value::from("split"),
        };
        if ebook["device"].is_null() {
            ebook["device"] = Value::from("kindle-pw");
        }
        // A CBZ's pictures: the quality and format they are made in.
        if rule.text("ebook") == "cbz" {
            ebook["quality"] = Value::from(rule.number("pageQuality", 0));
            ebook["format"] = Value::from(page_format(rule));
        }
        job.ebook = serde_json::from_value(ebook).unwrap_or_default();
        return Some(job);
    }
    let cbz = renome_core::inside::comic_takes_details(&ext(&p.to));
    let writes =
        write_info && named.is_some() && (p.renamed || p.item.retag || (clean_info && p.item.junk));
    if !(convert || (cbz && (writes || clears))) {
        return None;
    }
    if write_info {
        details(&mut job);
    }
    if convert {
        job.convert = original();
    }
    Some(job)
}

/// The format of a CBZ's pages the rule asks for (`keep`, `webp`, `avif`).
fn page_format(rule: &Opts) -> &'static str {
    match rule.text("pageFormat").as_str() {
        "webp" => "webp",
        "avif" => "avif",
        _ => "keep",
    }
}

/// The options of the CBZ that is only renumbered or made smaller: the
/// pages as they are but for what is asked.
fn plain_options(rule: &Opts) -> renome_core::comicbook::EbookOptions {
    let reduce = rule.bool("reduce");
    serde_json::from_value(json!({
        "device": "original",
        "plain": true,
        "spread": "keep",
        "maxSide": if reduce { rule.number("reduceSide", 1600) } else { 0 },
        "quality": if reduce { rule.number("pageQuality", 85) } else { 0 },
        "format": if reduce { page_format(rule) } else { "keep" },
    }))
    .unwrap_or_default()
}

/// What the book rule writes into a book: its details, an EPUB polished,
/// a conversion to another format.
fn book_job(rule: &Opts, chosen: &Chosen, p: &Pair) -> Option<InsideJob> {
    let has = chosen.books.contains_key(p.from);
    let mut job = InsideJob {
        path: p.to.clone(),
        comic: None,
        web: String::new(),
        manga: false,
        book: None,
        language: String::new(),
        fresh: false,
        convert: None,
        pdf: Default::default(),
        book_to: None,
        pdf_page: None,
        polish: None,
        comic_to: None,
        ebook: Default::default(),
    };
    let details = |job: &mut InsideJob| {
        if let Some(s) = book_sidecar(chosen, p.from, &p.to) {
            job.book = Some(s.book);
            job.language = s.language;
        }
    };
    if let Some(target) = p.item.book_to {
        if rule.text("convertTo").is_empty() {
            return None;
        }
        if has {
            details(&mut job);
        }
        job.book_to = Some(target);
        job.convert = serde_json::from_value(Value::from(rule.text("original"))).ok();
        if target == renome_core::bookconv::Target::Pdf {
            job.pdf_page = pdf_page(&rule.text("model"));
        }
        return Some(job);
    }
    let epub = matches!(ext(&p.to).as_str(), "epub" | "kepub");
    let polish =
        (rule.bool("epub3") || rule.bool("shrinkImages")).then(|| renome_core::bookmeta::Polish {
            epub3: rule.bool("epub3"),
            shrink: rule.bool("shrinkImages"),
        });
    let writable =
        renome_core::inside::book_writable(&p.to) || renome_core::bookmeta::writable(&p.to);
    let writes = rule.bool("writeEpub") && has && writable;
    if !writes && !(epub && polish.is_some()) {
        return None;
    }
    if writes {
        details(&mut job);
    }
    if epub {
        job.polish = polish;
    }
    Some(job)
}

/// What [`run`] needs to reach the catalogues.
pub struct Services<'a> {
    pub tmdb_key: String,
    pub tmdb_lang: String,
    pub mb: &'a mbs::Client,
    pub dg: &'a crate::discogs::Client,
    pub ol: &'a ol::Client,
    /// The subtitle services' keys (only for downloading subtitles).
    pub subs: subs::Auth,
}

/// What went wrong in one stage: how much it did, and each file's reason
/// (an empty file: the whole stage failed).
#[derive(Debug, Serialize)]
pub struct Trouble {
    pub stage: &'static str,
    pub done: usize,
    pub errors: Vec<(String, String)>,
}

/// What [`run`] did.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub ads_trashed: usize,
    pub ads_failed: usize,
    /// Files made beside the renamed ones (`.nfo`, images, covers,
    /// playlists, `metadata.opf`).
    pub sidecars: usize,
    /// Albums whose playlist was there already (and follows the renames).
    pub kept_lists: usize,
    pub tags: usize,
    pub audio_tags: usize,
    /// Comics, books and videos written inside.
    pub inside: usize,
    /// PDF pages drawn while converting comics.
    pub drawn: usize,
    pub sub_fixed: usize,
    pub sub_extracted: usize,
    pub subtitles: usize,
    /// Games made into zips.
    #[serde(skip_serializing_if = "is_zero")]
    pub rom_packs: usize,
    /// Archives whose files inside took the DAT's names.
    #[serde(skip_serializing_if = "is_zero")]
    pub rom_inside: usize,
    /// Archives converted to the collection's format.
    #[serde(skip_serializing_if = "is_zero")]
    pub rom_converted: usize,
    /// Loose ROMs written as the DAT's file.
    #[serde(skip_serializing_if = "is_zero")]
    pub rom_fixed: usize,
    /// Files no DAT knows, sent to the trash.
    #[serde(skip_serializing_if = "is_zero")]
    pub rom_dropped: usize,
    /// Track sheets put beside the games that lacked them.
    #[serde(skip_serializing_if = "is_zero")]
    pub rom_sheeted: usize,
    /// Downloads left today on OpenSubtitles.
    pub remaining: Option<i64>,
    pub troubles: Vec<Trouble>,
    /// What went to the trash (the window takes it off its list).
    #[serde(skip)]
    pub trashed: Vec<PathBuf>,
    /// What went to the quarantine folder (the window takes it off its
    /// list too: it is not part of what was renamed).
    #[serde(skip)]
    pub quarantined: Vec<Operation>,
    /// Files whose tags changed (the window reads them again).
    #[serde(skip)]
    pub retagged: Vec<PathBuf>,
    /// Files a conversion moved (the window follows them).
    #[serde(skip)]
    pub moved: Vec<Operation>,
    /// Where each file of the window's list went with them (filled by the
    /// window, see `apply::Follow`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub followed: Vec<(std::path::PathBuf, std::path::PathBuf)>,
    /// What was done, as said once it is (see [`Report::lines`]).
    pub lines: Vec<Line>,
}

impl Report {
    /// What was done besides the renames, as the notice after renaming
    /// says it, in its order (the window's and the command line's).
    pub fn lines(&self) -> Vec<Line> {
        lines(&[
            ("adsTrashedN", self.ads_trashed),
            ("adsFailedN", self.ads_failed),
            ("sidecarsN", self.sidecars),
            ("subsSavedN", self.subtitles),
            ("subToolsN", self.sub_fixed),
            ("subToolsM", self.sub_extracted),
            ("playlistsKeptN", self.kept_lists),
            ("tagsN", self.tags),
            ("audioTagsN", self.audio_tags),
            ("insideN", self.inside),
            ("romFixedN", self.rom_fixed),
            ("romDroppedN", self.rom_dropped),
            ("romSheetsN", self.rom_sheeted),
            ("romPacksN", self.rom_packs),
            ("romInsideN", self.rom_inside),
            ("romConvertedN", self.rom_converted),
            ("insideDrawnN", self.drawn),
        ])
    }

    fn trouble(&mut self, stage: &'static str, done: usize, errors: Vec<(String, String)>) {
        if !errors.is_empty() {
            self.troubles.push(Trouble {
                stage,
                done,
                errors,
            });
        }
    }
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

fn stage(host: &dyn Host, name: &str, total: usize) {
    host.report("after-stage", json!({ "stage": name, "total": total }));
}

/// Does `jobs`, recording what is made or changed in the entry
/// `history_id` (when the rename made one; with renames but no entry,
/// only the adverts go: undo could not take the rest back).
pub async fn run(
    host: &dyn Host,
    history: &History,
    history_id: Option<String>,
    renamed: bool,
    rules: &[Value],
    jobs: Jobs,
    services: &Services<'_>,
) -> Report {
    let mut w = Work {
        host,
        history,
        id: history_id,
        rules,
        services,
        out: Report::default(),
    };
    w.trash(&jobs.trash);
    if renamed && w.id.is_none() {
        w.out.lines = w.out.lines();
        return w.out;
    }
    w.rom_drop(
        &jobs.rom_drop,
        &jobs.rom_roots,
        jobs.rom_quarantine.as_deref(),
    );
    w.movie_sidecars(jobs.movie_sidecars).await;
    w.covers(jobs.covers).await;
    w.playlists(jobs.playlists);
    w.song_tags(jobs.song_tags).await;
    w.book_sidecars(jobs.book_sidecars).await;
    // After the covers: a book without one in the catalogue takes the one
    // just saved in its folder.
    w.audiobook_tags(jobs.audiobook_tags).await;
    w.inside(jobs.inside).await;
    w.tv_sidecars(jobs.tv_sidecars).await;
    w.video_tags(jobs.video_tags).await;
    w.sub_tools(jobs.sub_tools).await;
    w.subtitles(jobs.subtitles).await;
    let rw = Rewrite {
        to: jobs
            .rom_to
            .iter()
            .map(|(a, b, _)| (a.clone(), b.clone()))
            .collect(),
        sent: jobs
            .rom_to
            .iter()
            .filter(|(_, _, within)| within.is_some())
            .map(|(a, _, _)| a.clone())
            .collect(),
        quarantine: jobs.rom_quarantine.clone(),
        roots: jobs.rom_roots.clone(),
        copy: jobs.rom_copy,
        format: jobs.rom_format,
    };
    // Loose ROMs first: a game made into a zip after takes them as fixed.
    let fixed = w.rom_fix(jobs.rom_fix, &rw);
    let fix_left: Vec<_> = jobs
        .rom_to
        .iter()
        .filter(|(from, _, _)| !is_archive_name(from))
        .cloned()
        .collect();
    w.rom_left(&fix_left, &fixed, jobs.rom_copy);
    w.rom_sheets(
        &jobs.rom_sheets,
        jobs.rom_quarantine.as_deref(),
        &jobs.rom_roots,
    );
    let packed = w.rom_packs(jobs.rom_packs);
    let mut rewritten = w.rom_inside(jobs.rom_inside, &jobs.rom_fills, &rw);
    if let Some(format) = jobs.rom_format {
        // The zips just made too: they are zips, the format may be another.
        let mut files = jobs.rom_convert;
        files.retain(|f| !rewritten.contains(f));
        files.extend(packed);
        rewritten.extend(w.rom_convert(files, format, &rw));
    }
    let archives_left: Vec<_> = jobs
        .rom_to
        .iter()
        .filter(|(from, _, _)| is_archive_name(from))
        .cloned()
        .collect();
    w.rom_left(&archives_left, &rewritten, jobs.rom_copy);
    prune_empty_folders(&jobs.rom_prune, &jobs.rom_roots);
    host.report("after-stage", json!({ "stage": Value::Null }));
    w.out.lines = w.out.lines();
    w.out
}

/// What the stages share: who runs the work, the history entry they
/// record into, the rules' options, and the report they fill.
struct Work<'a> {
    host: &'a dyn Host,
    history: &'a History,
    id: Option<String>,
    rules: &'a [Value],
    services: &'a Services<'a>,
    out: Report,
}

impl Work<'_> {
    fn opts<'r>(&'r self, kind: &'r str) -> Opts<'r> {
        Opts::of(self.rules, kind)
    }

    /// Counts the files a stage made; `own`: it recorded them in the
    /// history itself.
    fn sidecars(&mut self, mut r: tmdb::SidecarReport, own: bool) {
        if !own {
            aft::record_created(self.history, self.id.clone(), &mut r);
        }
        self.out.sidecars += r.created.len();
        self.out.kept_lists += r.kept;
        let done = self.out.sidecars;
        self.out.trouble("sidecars", done, r.errors);
    }

    /// The sheets the library has for games that lack them are put beside
    /// them. A sheet of the same name already there (an old version) goes
    /// to the quarantine folder (or to the trash) first; each one is read
    /// again once in place, to be sure it is the library's.
    fn rom_sheets(
        &mut self,
        jobs: &[(PathBuf, PathBuf)],
        quarantine: Option<&Path>,
        roots: &[PathBuf],
    ) {
        let jobs: Vec<&(PathBuf, PathBuf)> =
            jobs.iter().filter(|(_, from)| from.is_file()).collect();
        if jobs.is_empty() {
            return;
        }
        let stop = self.host.stop_signal();
        let hooks = renome_core::apply::Hooks {
            progress: &|_, _| {},
            stop: &*stop,
        };
        let mut errors: Vec<(String, String)> = Vec::new();
        // The old versions first.
        let mut aside = Vec::new();
        for (dest, _) in &jobs {
            if dest.symlink_metadata().is_err() {
                continue;
            }
            if let Some(q) = quarantine {
                let taken: HashSet<PathBuf> = aside
                    .iter()
                    .map(|o: &renome_core::apply::Operation| o.to.clone())
                    .collect();
                let to = renome_core::rom::rebuild::quarantine_place(q, dest, roots, &taken);
                aside.push(renome_core::apply::Operation {
                    from: dest.clone(),
                    to,
                    copy: false,
                    within: None,
                });
            } else if let Err(e) = renome_core::files::to_trash(dest) {
                errors.push((dest.display().to_string(), e));
            }
        }
        if !aside.is_empty() {
            let r = self.history.apply_with(&aside, &hooks);
            self.out.quarantined.extend(r.done);
            errors.extend(
                r.errors
                    .iter()
                    .map(|e| (e.from.display().to_string(), e.detail.clone())),
            );
        }
        let ops: Vec<renome_core::apply::Operation> = jobs
            .iter()
            .filter(|(dest, _)| dest.symlink_metadata().is_err())
            .map(|(dest, from)| renome_core::apply::Operation {
                from: from.clone(),
                to: dest.clone(),
                copy: true,
                within: None,
            })
            .collect();
        let r = self.history.apply_with(&ops, &hooks);
        errors.extend(
            r.errors
                .iter()
                .map(|e| (e.from.display().to_string(), e.detail.clone())),
        );
        let put = r
            .done
            .iter()
            .filter(|op| std::fs::read(&op.to).ok() == std::fs::read(&op.from).ok())
            .count();
        for op in &r.done {
            if std::fs::read(&op.to).ok() != std::fs::read(&op.from).ok() {
                errors.push((op.to.display().to_string(), "sheet differs".into()));
            }
        }
        self.out.rom_sheeted = put;
        self.out.trouble("romSheets", put, errors);
    }

    /// The files no DAT knows go to the quarantine folder (moved, and
    /// undone from the History) or, without one, to the trash (which keeps
    /// them: they can be put back from there).
    fn rom_drop(&mut self, files: &[PathBuf], roots: &[PathBuf], quarantine: Option<&Path>) {
        self.rom_discard(files, roots, quarantine);
    }

    fn rom_discard(&mut self, files: &[PathBuf], roots: &[PathBuf], quarantine: Option<&Path>) {
        if let Some(dir) = quarantine {
            // In the folders they were in below the folder added, with their
            // names (`name (2)`… when one is there).
            let mut taken: HashSet<PathBuf> = HashSet::new();
            let ops: Vec<renome_core::apply::Operation> = files
                .iter()
                .filter(|f| f.is_file())
                .map(|f| {
                    let to = renome_core::rom::rebuild::quarantine_place(dir, f, roots, &taken);
                    taken.insert(to.clone());
                    renome_core::apply::Operation {
                        from: f.clone(),
                        to,
                        copy: false,
                        within: None,
                    }
                })
                .collect();
            if ops.is_empty() {
                return;
            }
            let stop = self.host.stop_signal();
            let hooks = renome_core::apply::Hooks {
                progress: &|_, _| {},
                stop: &*stop,
            };
            let r = self.history.apply_with(&ops, &hooks);
            self.out.rom_dropped += r.done.len();
            // Off the list, as what goes to the trash.
            self.out.quarantined.extend(r.done);
            let errors: Vec<(String, String)> = r
                .errors
                .iter()
                .map(|e| (e.from.display().to_string(), e.detail.clone()))
                .collect();
            self.out.trouble("romDrop", self.out.rom_dropped, errors);
            return;
        }
        let mut failed = Vec::new();
        for f in files {
            match renome_core::files::to_trash(f) {
                Ok(()) => {
                    self.out.rom_dropped += 1;
                    self.out.trashed.push(f.clone());
                }
                Err(e) => failed.push((f.display().to_string(), e)),
            }
        }
        self.out.trouble("romDrop", self.out.rom_dropped, failed);
    }

    /// The release's adverts go to the trash.
    fn trash(&mut self, trash: &Option<(Vec<PathBuf>, Vec<PathBuf>, usize)>) {
        let Some((files, folders, ads)) = trash else {
            return;
        };
        let (trashed, failed) = renome_core::plan::trash_leftovers(files, folders);
        // Counted in files (a folder sent whole holds several), unless
        // some failed.
        self.out.ads_trashed = if failed.is_empty() {
            *ads
        } else {
            trashed.len()
        };
        self.out.ads_failed = failed.len();
        self.out.trashed = trashed;
    }

    async fn movie_sidecars(&mut self, items: Vec<tmdb::SidecarItem>) {
        if items.is_empty() {
            return;
        }
        stage(self.host, "sidecars", items.len());
        let movie = self.opts("movie");
        let (backdrop, folder) = (movie.bool("backdrop"), movie.bool("folder"));
        let r = aft::movie_sidecars(
            self.host,
            self.history,
            &self.services.tmdb_key,
            &self.services.tmdb_lang,
            self.id.clone(),
            items,
            backdrop,
            folder,
        )
        .await;
        self.sidecars(r, true);
    }

    async fn covers(&mut self, items: Vec<mbs::CoverItem>) {
        if items.is_empty() {
            return;
        }
        stage(self.host, "covers", items.len());
        let r = mbs::covers(self.host, self.services.mb, self.services.dg, items).await;
        self.sidecars(r, false);
    }

    fn playlists(&mut self, lists: Vec<PathBuf>) {
        if lists.is_empty() {
            return;
        }
        stage(self.host, "playlists", lists.len());
        let r = aft::playlists(self.history, self.id.clone(), lists);
        self.sidecars(r, true);
    }

    async fn song_tags(&mut self, jobs: Vec<TagJob>) {
        if jobs.is_empty() {
            return;
        }
        stage(self.host, "tags", jobs.len());
        let music = self.opts("music");
        let (embed, clean) = (music.bool("embedCover"), music.bool("cleanTags"));
        let size = Some(music.number("coverSize", 1200) as u32);
        match aft::song_tags(
            self.host,
            self.history,
            self.services.mb,
            self.services.dg,
            self.id.clone(),
            jobs,
            embed,
            clean,
            size,
        )
        .await
        {
            Ok((r, written)) => {
                self.out.tags = r.written;
                self.out.retagged.extend(written);
                self.out.trouble("tags", r.written, r.errors);
            }
            Err(e) => self.out.trouble("tags", 0, vec![(String::new(), e)]),
        }
    }

    async fn book_sidecars(&mut self, items: Vec<ol::SidecarItem>) {
        if items.is_empty() {
            return;
        }
        stage(self.host, "bookMeta", items.len());
        let book = self.opts("book");
        let (cover, opf, folders) = (
            book.bool("cover"),
            book.bool("metadataOpf"),
            book.bool("folders"),
        );
        let r = ol::sidecars(self.host, self.services.ol, items, cover, opf, folders).await;
        self.sidecars(r, false);
    }

    async fn audiobook_tags(&mut self, jobs: Vec<AudiobookTagJob>) {
        if jobs.is_empty() {
            return;
        }
        stage(self.host, "audioTags", jobs.len());
        let clean = self.opts("book").bool("audioClean");
        match aft::audiobook_tags(
            self.host,
            self.history,
            self.services.ol,
            self.id.clone(),
            jobs,
            true,
            clean,
        )
        .await
        {
            Ok((r, written)) => {
                self.out.audio_tags = r.written;
                self.out.retagged.extend(written);
                self.out.trouble("audioTags", r.written, r.errors);
            }
            Err(e) => self.out.trouble("audioTags", 0, vec![(String::new(), e)]),
        }
    }

    async fn inside(&mut self, jobs: Vec<InsideJob>) {
        if jobs.is_empty() {
            return;
        }
        stage(self.host, "inside", jobs.len());
        match aft::inside(self.host, self.history, self.id.clone(), jobs).await {
            Ok(o) => {
                self.out.inside += o.report.written;
                self.out.drawn = o.report.drawn;
                self.out.retagged.extend(o.written);
                self.out.moved.extend(o.moved);
                let done = self.out.inside;
                self.out.trouble("inside", done, o.report.errors);
            }
            Err(e) => self.out.trouble("inside", 0, vec![(String::new(), e)]),
        }
    }

    /// The archives whose files have other names than the DAT's are made
    /// again with the DAT's names (and without the files no DAT knows), in
    /// the run's format when there is one, each where it goes (see
    /// [`Rewrite`]; one History entry of their own: undo takes them back).
    /// A RAR is written again (as a RAR) only with the user's RAR program;
    /// without one it is left as it is. The archives rewritten, as they
    /// were.
    fn rom_inside(
        &mut self,
        jobs: Vec<(PathBuf, Vec<(String, String)>)>,
        fills: &std::collections::HashMap<PathBuf, Vec<renome_core::rom::SheetFill>>,
        rw: &Rewrite,
    ) -> HashSet<PathBuf> {
        if jobs.is_empty() {
            return HashSet::new();
        }
        stage(self.host, "romInside", jobs.len());
        let stop = self.host.stop_signal();
        let host = self.host;
        let jobs: Vec<_> = jobs.into_iter().filter(|(p, _)| p.is_file()).collect();
        let total = jobs.len() as u64;
        let report = |done: u64| {
            host.report("inside-progress", json!({ "done": done, "total": total }));
        };
        let mut plan = match renome_core::rom::convert::plan_inside_with(
            &jobs,
            fills,
            &mut |done, _| report(done / 2),
            &*stop,
        ) {
            Ok(Some(p)) => p,
            Ok(None) => return HashSet::new(),
            Err(e) => {
                self.out.trouble("romInside", 0, vec![(String::new(), e)]);
                return HashSet::new();
            }
        };
        rw.place(&mut plan, rw.format);
        let mut errors: Vec<(String, String)> = plan
            .conflicts
            .iter()
            .map(|c| (c.game.clone(), format!("romInsideSkip_{}", c.why)))
            .collect();
        let half = total / 2;
        let games = plan.games.len().max(1) as u64;
        let progress = |done: u64, all: u64| {
            if all == games {
                host.report(
                    "inside-progress",
                    json!({ "done": half + done * (total - half) / games, "total": total }),
                );
            }
        };
        let output = rw.format.unwrap_or_default();
        let (made, done, stopped) = self.rewrite(
            plan,
            output,
            rw,
            &progress,
            &mut errors,
            "historyKindRomInside",
        );
        if !stopped {
            self.out.rom_inside = made;
        }
        self.out.trouble("romInside", self.out.rom_inside, errors);
        done
    }

    /// The loose ROMs written as the DAT's file (the end of a trimmed one
    /// given back, the bytes put in the DATs' order, the header taken off),
    /// each where it goes (see [`Rewrite`]; one History entry of their own:
    /// undo takes them back). The files written, as they were.
    fn rom_fix(
        &mut self,
        jobs: Vec<(PathBuf, PathBuf, renome_core::rom::headers::Fix)>,
        rw: &Rewrite,
    ) -> HashSet<PathBuf> {
        use renome_core::rom::rebuild::{Action, GamePlan, Origin, Output, Plan, PlanItem};
        let jobs: Vec<_> = jobs.into_iter().filter(|(p, _, _)| p.is_file()).collect();
        if jobs.is_empty() {
            return HashSet::new();
        }
        stage(self.host, "romFix", jobs.len());
        let mut plan = Plan::default();
        for (now, to, fix) in &jobs {
            let name = to
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            plan.games.push(GamePlan {
                dat: String::new(),
                name: name.clone(),
                target: to.clone(),
                action: if now == to {
                    Action::Replace
                } else {
                    Action::Create
                },
                complete: true,
                items: vec![PlanItem {
                    name,
                    size: fix.size,
                    crc32: fix.crc32,
                    from: Origin {
                        path: now.clone(),
                        inner: None,
                        skip: fix.skip,
                        swap: fix.swap,
                        pad: fix.pad,
                        text: None,
                    },
                    disk: false,
                    sha1: None,
                }],
                missing: Vec::new(),
                disk: false,
                output: Some(Output::Loose),
            });
        }
        rw.place(&mut plan, None);
        let mut errors: Vec<(String, String)> = plan
            .conflicts
            .iter()
            .map(|c| (c.game.clone(), format!("romConvertSkip_{}", c.why)))
            .collect();
        let host = self.host;
        let games = plan.games.len().max(1) as u64;
        let progress = |done: u64, all: u64| {
            if all == games {
                host.report("inside-progress", json!({ "done": done, "total": games }));
            }
        };
        let (made, done, stopped) = self.rewrite(
            plan,
            Output::Loose,
            rw,
            &progress,
            &mut errors,
            "historyKindRomFix",
        );
        if !stopped {
            self.out.rom_fixed = made;
        }
        self.out.trouble("romFix", self.out.rom_fixed, errors);
        done
    }

    /// The games whose files are all there become zips: each is written
    /// and read back, recorded in the History, and only then do its files
    /// go (undo puts them back).
    fn rom_packs(&mut self, jobs: Vec<RomPack>) -> Vec<PathBuf> {
        let mut made = Vec::new();
        if jobs.is_empty() {
            return made;
        }
        stage(self.host, "packing", jobs.len());
        let stop = self.host.stop_signal();
        let total = jobs.len();
        let mut errors = Vec::new();
        for (n, job) in jobs.into_iter().enumerate() {
            if stop() {
                break;
            }
            self.host
                .report("inside-progress", json!({ "done": n, "total": total }));
            let sources: Vec<renome_core::rom::Source> = job
                .members
                .iter()
                .filter(|(p, _)| p.is_file())
                .map(|(path, name)| renome_core::rom::Source {
                    path: path.clone(),
                    name: name.clone(),
                })
                .collect();
            if sources.len() != job.members.len() {
                // A file of the game is no longer where it was: the game is
                // not packed (and is said so), its files stay as they are.
                let gone = job
                    .members
                    .iter()
                    .find(|(p, _)| !p.is_file())
                    .map(|(p, _)| p.display().to_string())
                    .unwrap_or_default();
                errors.push((gone, "err.notFound".into()));
                continue;
            }
            let packed = match renome_core::rom::pack::pack(&job.zip, &sources, &*stop) {
                Ok(Some(p)) => p,
                Ok(None) => break,
                Err(e) => {
                    errors.push((job.zip.display().to_string(), e));
                    continue;
                }
            };
            // The record first: with it, a stop right here is undone.
            let saved = match &self.id {
                Some(id) => self.history.add_packs(id, vec![packed.clone()]),
                None => self.history.record_packs(vec![packed.clone()]).map(|id| {
                    let _ = self.history.set_kind(&id, "historyKindRomPack");
                    self.id = Some(id);
                }),
            };
            if let Err(e) = saved {
                let _ = std::fs::remove_file(&packed.zip);
                errors.push((job.zip.display().to_string(), format!("err.history: {e}")));
                continue;
            }
            renome_core::rom::pack::finish(&packed);
            // The files are in the zip now: the window's row of the first
            // follows to the zip (the game is listed by it, and examined
            // again as it), the others leave the list.
            let mut gone = packed
                .members
                .iter()
                .filter(|m| !m.path.exists())
                .map(|m| m.path.clone());
            if let Some(first) = gone.next() {
                self.out.moved.push(renome_core::apply::Operation {
                    from: first,
                    to: packed.zip.clone(),
                    copy: false,
                    within: None,
                });
            }
            self.out.trashed.extend(gone);
            self.out.rom_packs += 1;
            made.push(packed.zip.clone());
        }
        let done = self.out.rom_packs;
        self.out.trouble("packing", done, errors);
        made
    }

    /// The archives of the list not in the collection's format are
    /// converted to it, each where it goes (see [`Rewrite`]; one History
    /// entry of their own: undo takes them back). The archives converted,
    /// as they were.
    fn rom_convert(
        &mut self,
        files: Vec<PathBuf>,
        format: renome_core::rom::rebuild::Output,
        rw: &Rewrite,
    ) -> HashSet<PathBuf> {
        let files: Vec<PathBuf> = files.into_iter().filter(|p| p.is_file()).collect();
        if files.is_empty() {
            return HashSet::new();
        }
        let stop = self.host.stop_signal();
        let host = self.host;
        let options = renome_core::rom::convert::files_options(&files, format, None);
        let mut plan =
            match renome_core::rom::convert::plan_files(&files, &options, &mut |_, _| {}, &*stop) {
                Ok(Some(p)) => p,
                Ok(None) => return HashSet::new(),
                Err(e) => {
                    self.out.trouble("romConvert", 0, vec![(String::new(), e)]);
                    return HashSet::new();
                }
            };
        rw.place(&mut plan, None);
        if plan.games.is_empty() && plan.conflicts.is_empty() {
            return HashSet::new();
        }
        stage(self.host, "romConvert", plan.games.len());
        let mut errors: Vec<(String, String)> = plan
            .conflicts
            .iter()
            .map(|c| (c.game.clone(), format!("romConvertSkip_{}", c.why)))
            .collect();
        let games = plan.games.len().max(1) as u64;
        let progress = |done: u64, all: u64| {
            if all == games {
                host.report("inside-progress", json!({ "done": done, "total": games }));
            }
        };
        let (made, done, stopped) = self.rewrite(
            plan,
            format,
            rw,
            &progress,
            &mut errors,
            "historyKindRomConvert",
        );
        if !stopped {
            self.out.rom_converted = made;
        }
        self.out
            .trouble("romConvert", self.out.rom_converted, errors);
        done
    }

    /// Runs a plan of archives made again (see [`Rewrite`]): those that
    /// stay in their folder apart from those that go to another, each with
    /// what becomes of its original. How many were made, the archives made
    /// again (as they were) and whether it was stopped.
    fn rewrite(
        &mut self,
        plan: renome_core::rom::rebuild::Plan,
        output: renome_core::rom::rebuild::Output,
        rw: &Rewrite,
        progress: &(dyn Fn(u64, u64) + Sync),
        errors: &mut Vec<(String, String)>,
        kind: &str,
    ) -> (usize, HashSet<PathBuf>, bool) {
        use renome_core::rom::rebuild::Plan;
        let stop = self.host.stop_signal();
        let source = |g: &renome_core::rom::rebuild::GamePlan| {
            g.items
                .first()
                .map(|i| i.from.path.clone())
                .unwrap_or_default()
        };
        let (away, here): (Vec<_>, Vec<_>) = plan
            .games
            .into_iter()
            .partition(|g| rw.sent.contains(&source(g)));
        let (mut made, mut done, mut stopped) = (0, HashSet::new(), false);
        for (games, in_place) in [(here, true), (away, false)] {
            if games.is_empty() || stopped {
                continue;
            }
            let sources: HashSet<PathBuf> = games.iter().map(&source).collect();
            let targets: Vec<PathBuf> = games.iter().map(|g| g.target.clone()).collect();
            let mut o =
                renome_core::rom::convert::files_options(&targets, output, rw.quarantine.clone());
            if !in_place && rw.copy {
                // Copied elsewhere: the original stays where it is.
                o.quarantine = None;
            } else {
                // The original goes to the quarantine folder (in the
                // folders it was in), or to the trash.
                o.discard = rw.quarantine.is_none();
                o.quarantine_roots = rw.roots.clone();
            }
            let part = Plan {
                movable: plan
                    .movable
                    .iter()
                    .filter(|m| sources.contains(*m))
                    .cloned()
                    .collect(),
                games,
                ..Plan::default()
            };
            let hooks = renome_core::apply::Hooks {
                progress,
                stop: &*stop,
            };
            let out = renome_core::rom::rebuild::run(&part, &o, self.history, &hooks, &*stop);
            errors.extend(
                out.errors
                    .iter()
                    .map(|(p, e)| (p.display().to_string(), e.clone())),
            );
            stopped |= out.stopped;
            made += out.made;
            let mut follow = Vec::new();
            for g in &part.games {
                let from = source(g);
                let placed = g.target.exists()
                    && (g.action == renome_core::rom::rebuild::Action::Replace
                        || !out.errors.iter().any(|(p, _)| *p == g.target));
                if !placed {
                    continue;
                }
                // The window follows each archive to its new place.
                if from != g.target {
                    let op = renome_core::apply::Operation {
                        from: from.clone(),
                        to: g.target.clone(),
                        copy: rw.copy,
                        within: None,
                    };
                    follow.push(op.clone());
                    // A row already following to this archive (a game just
                    // packed) goes on to where it is now.
                    match self.out.moved.iter_mut().find(|m| m.to == from) {
                        Some(m) => m.to = g.target.clone(),
                        None => self.out.moved.push(op),
                    }
                }
                done.insert(from);
            }
            // The entry says what it is, and the undo takes the list back
            // with it (`ApplyReport::followed`).
            if let Some(id) = &out.history_id {
                let _ = self.history.set_kind(id, kind);
                if !follow.is_empty() {
                    let _ = self.history.add_follow(id, &follow);
                }
            }
        }
        (made, done, stopped)
    }

    /// The archives the renames left to be rewritten that were not after
    /// all (nothing to change, a RAR, unreadable, stopped): moved (or
    /// copied) where they go, as the renames would have.
    fn rom_left(
        &mut self,
        to: &[(PathBuf, PathBuf, Option<PathBuf>)],
        rewritten: &HashSet<PathBuf>,
        copy: bool,
    ) {
        let ops: Vec<renome_core::apply::Operation> = to
            .iter()
            .filter(|(from, to, _)| !rewritten.contains(from) && from.is_file() && !to.exists())
            .map(|(from, to, within)| renome_core::apply::Operation {
                from: from.clone(),
                to: to.clone(),
                copy,
                within: within.clone(),
            })
            .collect();
        if ops.is_empty() {
            return;
        }
        let stop = self.host.stop_signal();
        let hooks = renome_core::apply::Hooks {
            progress: &|_, _| {},
            stop: &*stop,
        };
        let r = self.history.apply_with(&ops, &hooks);
        self.out.moved.extend(r.done);
        let errors: Vec<(String, String)> = r
            .errors
            .iter()
            .map(|e| (e.from.display().to_string(), e.detail.clone()))
            .collect();
        self.out
            .trouble("romLeft", ops.len() - errors.len(), errors);
    }

    async fn tv_sidecars(&mut self, items: Vec<tmdb::TvSidecarItem>) {
        if items.is_empty() {
            return;
        }
        stage(self.host, "sidecars", items.len());
        let client = tmdb::Client::new(&self.services.tmdb_key, &self.services.tmdb_lang);
        let series = self.opts("series");
        let (backdrop, folders) = (series.bool("backdrop"), series.bool("folders"));
        let r = tmdb::tv_sidecars(self.host, &client, items, backdrop, folders).await;
        self.sidecars(r, false);
    }

    async fn video_tags(&mut self, items: Vec<tmdb::VideoTagItem>) {
        if items.is_empty() {
            return;
        }
        stage(self.host, "inside", items.len());
        let movie = self.opts("movie");
        let vr = if movie.on() {
            movie
        } else {
            self.opts("series")
        };
        let options = VideoTagOptions {
            cover: true,
            clean: vr.bool("videoClean"),
            tracks: vr.bool("videoTracks"),
        };
        match aft::video_tags(
            self.host,
            self.history,
            &self.services.tmdb_key,
            &self.services.tmdb_lang,
            self.id.clone(),
            items,
            options,
        )
        .await
        {
            Ok(r) => {
                self.out.inside += r.written;
                let done = self.out.inside;
                self.out.trouble("inside", done, r.errors);
            }
            Err(e) => self.out.trouble("inside", 0, vec![(String::new(), e)]),
        }
    }

    async fn sub_tools(&mut self, jobs: Vec<SubJob>) {
        if jobs.is_empty() {
            return;
        }
        stage(self.host, "subTools", jobs.len());
        let subtitle = self.opts("subtitle");
        let tools: renome_core::subtext::Tools = subtitle
            .rule
            .and_then(|r| serde_json::from_value(r.clone()).ok())
            .unwrap_or_default();
        let original = match subtitle.text("original").as_str() {
            "delete" => renome_core::convert::Original::Delete,
            _ => renome_core::convert::Original::Keep,
        };
        let langs = if subtitle.bool("extract") {
            subtitle.text("extractLangs")
        } else {
            String::new()
        };
        match aft::subtitle_tools(
            self.host,
            self.history,
            self.id.clone(),
            jobs,
            tools,
            original,
            langs,
        )
        .await
        {
            Ok((r, changed)) => {
                self.out.sub_fixed = r.written;
                self.out.sub_extracted = r.created;
                self.out.retagged.extend(changed);
                self.out.trouble("subTools", r.written, r.errors);
            }
            Err(e) => self.out.trouble("subTools", 0, vec![(String::new(), e)]),
        }
    }

    async fn subtitles(&mut self, writes: Vec<subs::Write>) {
        if writes.is_empty() {
            return;
        }
        stage(
            self.host,
            "subtitles",
            writes.iter().map(|w| w.langs.len()).sum(),
        );
        let stop = self.host.stop_signal();
        let mut written = subs::write(self.host, self.services.subs.clone(), writes, move || {
            stop()
        })
        .await;
        let mut r = tmdb::SidecarReport {
            created: std::mem::take(&mut written.created),
            errors: std::mem::take(&mut written.errors),
            kept: 0,
        };
        aft::record_created(self.history, self.id.clone(), &mut r);
        self.out.subtitles = r.created.len();
        self.out.remaining = written.remaining;
        self.out.trouble("subtitles", r.created.len(), r.errors);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A zip of `(name, bytes)`.
    fn zip_of(path: &Path, files: &[(&str, &[u8])]) {
        use std::io::Write;
        let mut z = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        for (n, b) in files {
            z.start_file(*n, zip::write::SimpleFileOptions::default())
                .unwrap();
            z.write_all(b).unwrap();
        }
        z.finish().unwrap();
    }

    fn names_in(path: &Path) -> Vec<String> {
        let mut z = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
        (0..z.len())
            .map(|i| z.by_index(i).unwrap().name().unwrap().to_string())
            .collect()
    }

    /// What the quarantine folder of the case at `dir` holds (its files'
    /// bytes); a folder `_replaced` is never made.
    fn quarantined(dir: &Path) -> Vec<Vec<u8>> {
        assert!(
            !walkdir::WalkDir::new(dir)
                .into_iter()
                .flatten()
                .any(|e| e.file_name() == "_replaced")
        );
        walkdir::WalkDir::new(dir.join("quarentena"))
            .into_iter()
            .flatten()
            .filter(|e| e.file_type().is_file())
            .map(|e| std::fs::read(e.path()).unwrap())
            .collect()
    }

    /// The Game rule, with the quarantine folder of the case at `dir` on
    /// when `quarantine`.
    fn rom_rule(dir: &Path, folders: &str, quarantine: bool) -> Value {
        json!({
            "type": "rom",
            "folders": folders,
            "quarantine": quarantine,
            "quarantineDir": dir.join("quarentena"),
        })
    }

    /// A game's archive whose file inside takes the DAT's name, renamed by
    /// the ROM rule (to `Jogo (USA).zip`, in a `USA` folder when `send`
    /// to `out`), renamed and rewritten as the window does. The folder, the
    /// History, the archive as it was and where it goes.
    fn rewrite_case(
        send: bool,
        copy: bool,
        quarantine: bool,
        inner_to: &str,
    ) -> (tempfile::TempDir, renome_core::History, PathBuf, PathBuf) {
        rewrite_as(send, copy, quarantine, inner_to, None)
    }

    /// [`rewrite_case`], in a format (`packAs`) when given; an empty
    /// `inner_to`: the names inside are the DAT's already.
    fn rewrite_as(
        send: bool,
        copy: bool,
        quarantine: bool,
        inner_to: &str,
        format: Option<&str>,
    ) -> (tempfile::TempDir, renome_core::History, PathBuf, PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let src = d.path().join("baixando");
        let out = d.path().join("Jogos");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::create_dir_all(&out).unwrap();
        let old = src.join("velho.zip");
        zip_of(
            &old,
            &[("velho.bin", b"conteudo do jogo"), ("leiame.txt", b"x")],
        );
        let mut rule = rom_rule(d.path(), "{region}", quarantine);
        if let Some(f) = format {
            rule["pack"] = json!(true);
            rule["packAs"] = json!(f);
        }
        let steps: Vec<renome_core::Step> = serde_json::from_value(json!([
            { "enabled": true, "only": "", "rule": rule }
        ]))
        .unwrap();
        let files = renome_core::scan(
            std::slice::from_ref(&src),
            &renome_core::ScanOptions::default(),
            &HashSet::new(),
        )
        .files;
        let mut view = renome_core::View {
            send_to: send.then(|| renome_core::plan::SendTo {
                dir: out.clone(),
                copy,
            }),
            ..renome_core::View::default()
        };
        view.roms.insert(
            old.clone(),
            renome_core::rom::FileResult {
                fate: renome_core::rom::Fate::Identified,
                dat: "Sistema".into(),
                game: "Jogo (USA)".into(),
                name: Some("Jogo (USA).zip".into()),
                inside: if inner_to.is_empty() {
                    Vec::new()
                } else {
                    vec![
                        ("velho.bin".into(), inner_to.into()),
                        ("leiame.txt".into(), String::new()),
                    ]
                },
                ..Default::default()
            },
        );
        let preview = renome_core::preview(&files, &steps, &HashMap::new(), &view);
        let target = preview.items[0].target();
        let rules = vec![rule];
        let direct = rom_direct(&rules, &preview);
        assert!(direct.contains(&old));
        assert!(
            operations(&preview, &direct).is_empty(),
            "the renames leave it"
        );
        let history = renome_core::History::new(d.path().join("historico"));
        let jobs = plan_with(
            &rules,
            &preview,
            &Chosen::default(),
            &HashMap::new(),
            &direct,
        );
        let (mb, dg, ol) = (
            crate::musicbrainz::Client::default(),
            crate::discogs::Client::default(),
            crate::openlibrary::Client::default(),
        );
        let services = Services {
            tmdb_key: String::new(),
            tmdb_lang: String::new(),
            mb: &mb,
            dg: &dg,
            ol: &ol,
            subs: Default::default(),
        };
        tokio::runtime::Runtime::new().unwrap().block_on(run(
            &crate::Quiet,
            &history,
            None,
            false,
            &rules,
            jobs,
            &services,
        ));
        (d, history, old, target)
    }

    /// A trimmed loose ROM (`velho.gba`, 5 bytes of 8) renamed by the ROM
    /// rule to `name` (none: named right already), sent to `out` when
    /// `send`, as the window does. The folder, the History, the file as it
    /// was, where it goes, and the whole ROM.
    fn fix_case(
        send: bool,
        quarantine: bool,
        name: Option<&str>,
    ) -> (
        tempfile::TempDir,
        renome_core::History,
        PathBuf,
        PathBuf,
        Vec<u8>,
    ) {
        let d = tempfile::tempdir().unwrap();
        let src = d.path().join("baixando");
        let out = d.path().join("Jogos");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::create_dir_all(&out).unwrap();
        let old = src.join(name.map_or("Jogo (USA).gba", |_| "velho.gba"));
        std::fs::write(&old, b"abcde").unwrap();
        let whole = b"abcde\0\0\0".to_vec();
        let folders = if send { "{region}" } else { "" };
        let rule = rom_rule(d.path(), folders, quarantine);
        let steps: Vec<renome_core::Step> = serde_json::from_value(json!([
            { "enabled": true, "only": "", "rule": rule }
        ]))
        .unwrap();
        let files = renome_core::scan(
            std::slice::from_ref(&src),
            &renome_core::ScanOptions::default(),
            &HashSet::new(),
        )
        .files;
        let mut view = renome_core::View {
            send_to: send.then(|| renome_core::plan::SendTo {
                dir: out.clone(),
                copy: false,
            }),
            ..renome_core::View::default()
        };
        view.roms.insert(
            old.clone(),
            renome_core::rom::FileResult {
                fate: renome_core::rom::Fate::Identified,
                dat: "Sistema".into(),
                game: "Jogo (USA)".into(),
                name: name.map(String::from),
                fix: Some(renome_core::rom::headers::Fix {
                    pad: Some((0, 8)),
                    size: 8,
                    crc32: 0x8b6089c8,
                    ..Default::default()
                }),
                ..Default::default()
            },
        );
        let preview = renome_core::preview(&files, &steps, &HashMap::new(), &view);
        let target = preview.items[0].target();
        let rules = vec![rule];
        let direct = rom_direct(&rules, &preview);
        let history = renome_core::History::new(d.path().join("historico"));
        let report = renome_core::apply::History::apply_with(
            &history,
            &operations(&preview, &direct),
            &renome_core::apply::Hooks::none(),
        );
        let moved: HashMap<PathBuf, PathBuf> = report
            .done
            .iter()
            .map(|o| (o.from.clone(), o.to.clone()))
            .collect();
        let jobs = plan_with(&rules, &preview, &Chosen::default(), &moved, &direct);
        assert_eq!(jobs.rom_fix.len(), 1);
        let (mb, dg, ol) = (
            crate::musicbrainz::Client::default(),
            crate::discogs::Client::default(),
            crate::openlibrary::Client::default(),
        );
        let services = Services {
            tmdb_key: String::new(),
            tmdb_lang: String::new(),
            mb: &mb,
            dg: &dg,
            ol: &ol,
            subs: Default::default(),
        };
        let r = tokio::runtime::Runtime::new().unwrap().block_on(run(
            &crate::Quiet,
            &history,
            report.history_id,
            false,
            &rules,
            jobs,
            &services,
        ));
        assert_eq!(r.rom_fixed, 1, "{:?}", r.troubles);
        (d, history, old, target, whole)
    }

    #[test]
    fn a_trimmed_rom_renamed_in_place_is_written_whole() {
        let (d, h, old, target, whole) = fix_case(false, true, Some("Jogo (USA).gba"));
        assert!(target.ends_with("baixando/Jogo (USA).gba"), "{target:?}");
        assert_eq!(std::fs::read(&target).unwrap(), whole);
        assert!(!old.exists());
        // The original kept in the quarantine folder.
        assert_eq!(quarantined(d.path()), [b"abcde".to_vec()]);
        undo_all(&h);
        assert!(!target.exists());
        assert_eq!(std::fs::read(&old).unwrap(), b"abcde");
    }

    #[test]
    fn a_trimmed_rom_sent_elsewhere_puts_the_original_in_quarantine() {
        let (d, h, old, target, whole) = fix_case(true, true, Some("Jogo (USA).gba"));
        assert!(target.ends_with("Jogos/USA/Jogo (USA).gba"), "{target:?}");
        assert_eq!(std::fs::read(&target).unwrap(), whole);
        assert!(!old.exists());
        assert_eq!(quarantined(d.path()), [b"abcde".to_vec()]);
        undo_all(&h);
        assert!(!target.exists());
        assert_eq!(std::fs::read(&old).unwrap(), b"abcde");
    }

    #[test]
    fn a_trimmed_rom_named_right_is_written_whole_where_it_is() {
        let (d, h, old, target, whole) = fix_case(false, false, None);
        assert_eq!(target, old);
        assert_eq!(std::fs::read(&old).unwrap(), whole);
        assert!(quarantined(d.path()).is_empty(), "no quarantine: the trash");
        let _ = h;
    }

    fn undo_all(h: &renome_core::History) {
        for e in h.list() {
            h.undo(&e.id).unwrap();
        }
    }

    #[test]
    fn sent_with_the_quarantine_the_original_goes_there() {
        let (d, h, old, target) = rewrite_case(true, false, true, "Jogo (USA).bin");
        assert!(target.ends_with("Jogos/USA/Jogo (USA).zip"), "{target:?}");
        assert_eq!(names_in(&target), ["Jogo (USA).bin"]);
        assert!(!old.exists());
        assert_eq!(quarantined(d.path()).len(), 1);
        undo_all(&h);
        assert!(!target.exists());
        assert_eq!(names_in(&old), ["velho.bin", "leiame.txt"]);
    }

    #[test]
    fn sent_without_the_quarantine_the_original_goes_to_the_trash() {
        let (d, h, old, target) = rewrite_case(true, false, false, "Jogo (USA).bin");
        assert_eq!(names_in(&target), ["Jogo (USA).bin"]);
        assert!(!old.exists());
        assert!(quarantined(d.path()).is_empty());
        // Undo brings the new archive back where the old one was.
        undo_all(&h);
        assert!(!target.exists());
        assert_eq!(names_in(&old), ["Jogo (USA).bin"]);
    }

    #[test]
    fn copied_the_original_stays_even_with_the_quarantine() {
        for quarantine in [false, true] {
            let (d, _h, old, target) = rewrite_case(true, true, quarantine, "Jogo (USA).bin");
            assert_eq!(names_in(&target), ["Jogo (USA).bin"]);
            assert_eq!(names_in(&old), ["velho.bin", "leiame.txt"]);
            assert!(quarantined(d.path()).is_empty());
        }
    }

    #[test]
    fn renamed_in_place_the_original_is_in_quarantine() {
        let (d, h, old, target) = rewrite_case(false, false, true, "Jogo (USA).bin");
        assert!(
            target.ends_with("baixando/USA/Jogo (USA).zip"),
            "{target:?}"
        );
        assert_eq!(names_in(&target), ["Jogo (USA).bin"]);
        assert!(!old.exists());
        assert_eq!(quarantined(d.path()).len(), 1);
        undo_all(&h);
        assert!(!target.exists());
        assert_eq!(names_in(&old), ["velho.bin", "leiame.txt"]);
    }

    #[test]
    fn renamed_in_place_without_the_quarantine_the_original_goes_to_the_trash() {
        let (d, _h, old, target) = rewrite_case(false, false, false, "Jogo (USA).bin");
        assert_eq!(names_in(&target), ["Jogo (USA).bin"]);
        assert!(!old.exists());
        assert!(quarantined(d.path()).is_empty());
        // Nothing is left beside it where it stepped aside.
        let left: Vec<_> = std::fs::read_dir(target.parent().unwrap())
            .unwrap()
            .flatten()
            .map(|e| e.file_name())
            .collect();
        assert_eq!(left, [std::ffi::OsString::from("Jogo (USA).zip")]);
    }

    #[test]
    fn converted_straight_to_where_it_goes() {
        // Only the format changes.
        let (d, h, old, target) = rewrite_as(true, false, true, "", Some("sevenZ"));
        let made = target.with_extension("7z");
        assert!(made.is_file() && !target.exists(), "{made:?}");
        assert!(!old.exists());
        assert_eq!(quarantined(d.path()).len(), 1);
        undo_all(&h);
        assert!(!made.exists());
        assert_eq!(names_in(&old), ["velho.bin", "leiame.txt"]);
        // The names inside and the format at once: one archive written.
        let (_d, _h, old, target) =
            rewrite_as(true, false, false, "Jogo (USA).bin", Some("zipZstd"));
        assert_eq!(names_in(&target), ["Jogo (USA).bin"]);
        assert!(!old.exists());
        let mut z = zip::ZipArchive::new(std::fs::File::open(&target).unwrap()).unwrap();
        assert_eq!(
            z.by_index_raw(0).unwrap().compression(),
            zip::CompressionMethod::Zstd
        );
    }

    #[test]
    fn an_archive_not_rewritten_after_all_is_moved_as_it_is() {
        // A name inside that cannot be written: the archive is not made
        // again, and goes where it goes as the renames would have sent it.
        let (_d, _h, old, target) = rewrite_case(true, false, false, "..");
        assert!(!old.exists());
        assert_eq!(names_in(&target), ["velho.bin", "leiame.txt"]);
    }

    #[test]
    fn unidentified_files_left_in_place_are_said_before_renaming() {
        let preview = Preview {
            changed: 2,
            unidentified: 1,
            ..Preview::default()
        };
        let a = ask(
            &preview,
            &Counts::default(),
            Some((Path::new("/out"), false)),
        );
        let keys: Vec<(&str, usize)> = a.lines.iter().map(|l| (l.key, l.n)).collect();
        assert_eq!(keys, [("confirmUnidentified", 1)]);
        // Nothing left behind: nothing said.
        let none = ask(&Preview::default(), &Counts::default(), None);
        assert!(none.lines.is_empty());
    }

    #[test]
    fn the_question_and_the_result_say_the_same_in_both() {
        use renome_core::plan::LeftFolder;
        let old = PathBuf::from("/m/Show");
        let preview = Preview {
            changed: 3,
            conflicts: 2,
            same_there: 1,
            left_folders: vec![LeftFolder {
                from: old.clone(),
                to: PathBuf::from("/m/Show (extra)"),
                files: 2,
            }],
            ..Preview::default()
        };
        let counts = Counts::default();
        let a = ask(&preview, &counts, None);
        assert_eq!(
            a.question.as_ref().map(|l| (l.key, l.n)),
            Some(("confirmText", 3))
        );
        let keys: Vec<(&str, usize)> = a.lines.iter().map(|l| (l.key, l.n)).collect();
        assert_eq!(keys, [("confirmConflicts", 1), ("confirmSameThere", 1)]);
        // Old folders left behind: asked even with the question off.
        assert!(a.always && a.left.len() == 1);
        let sent = ask(&preview, &counts, Some((Path::new("/out"), true)));
        let q = sent.question.unwrap();
        assert_eq!(
            (q.key, q.more),
            ("confirmCopy", vec![("dir", "/out".to_string())])
        );
        // After: the old folder is not counted among the files.
        let op = |f: &str, t: &str| renome_core::Operation {
            from: PathBuf::from(f),
            to: PathBuf::from(t),
            copy: false,
            within: None,
        };
        let report = renome_core::ApplyReport {
            done: vec![
                op("/m/a.mkv", "/m/Show/a.mkv"),
                op("/m/Show", "/m/Show (extra)"),
            ],
            lists: 1,
            ..Default::default()
        };
        let said: Vec<(&str, usize)> = renamed(&preview, &report, None)
            .iter()
            .map(|l| (l.key, l.n))
            .collect();
        assert_eq!(said, [("renamedN", 1), ("leftFoldersN", 1), ("listsN", 1)]);
    }

    #[test]
    fn options_left_out_take_their_defaults() {
        let rules = vec![json!({ "type": "music", "writeTags": true })];
        let m = Opts::of(&rules, "music");
        assert!(m.bool("writeTags"));
        // Clean tags and embed the cover: on by default.
        assert!(m.bool("cleanTags"));
        assert!(m.bool("embedCover"));
        assert!(!m.bool("playlist"));
        assert!(!Opts::of(&rules, "movie").bool("nfo"));
    }

    /// Files with a result each, for the rule `{ "type": "rom", "pack": true }`:
    /// (name, fate, pick). Returns the preview.
    fn discard_preview(
        d: &Path,
        list: &[(
            &str,
            renome_core::rom::Fate,
            Option<renome_core::rom::select::Pick>,
        )],
    ) -> Preview {
        for (n, _, _) in list {
            std::fs::write(d.join(n), b"x").unwrap();
        }
        let files = renome_core::scan(
            &[d.to_path_buf()],
            &renome_core::ScanOptions::default(),
            &HashSet::new(),
        )
        .files;
        let mut view = renome_core::View::default();
        for (n, fate, pick) in list {
            view.roms.insert(
                d.join(n),
                renome_core::rom::FileResult {
                    fate: *fate,
                    dat: "Sistema".into(),
                    game: (*n).into(),
                    item: "item".into(),
                    pack: "Jogo".into(),
                    game_files: 1,
                    pick: pick.clone(),
                    ..Default::default()
                },
            );
        }
        let steps: Vec<renome_core::Step> = serde_json::from_value(json!([
            { "enabled": true, "only": "", "rule": { "type": "rom", "pack": true } }
        ]))
        .unwrap();
        renome_core::preview(&files, &steps, &HashMap::new(), &view)
    }

    #[test]
    fn folders_left_with_nothing_but_empty_folders_are_removed() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("added");
        let gone = root.join("a").join("b");
        std::fs::create_dir_all(&gone).unwrap();
        std::fs::create_dir_all(root.join("a").join("empty").join("deeper")).unwrap();
        std::fs::create_dir_all(root.join("keeps")).unwrap();
        std::fs::write(root.join("keeps").join("x.txt"), b"x").unwrap();
        std::fs::create_dir_all(root.join("keeps").join("sub")).unwrap();
        // The discarded files were in `a/b` and in `keeps`.
        prune_empty_folders(
            &[gone.join("junk.txt"), root.join("keeps").join("y.txt")],
            std::slice::from_ref(&root),
        );
        assert!(!root.join("a").exists(), "a and all its empty folders go");
        assert!(root.join("keeps").join("x.txt").exists());
        assert!(
            root.join("keeps").join("sub").exists(),
            "a folder with a file is left whole"
        );
        // The folder added goes when nothing is left in it; what is above stays.
        std::fs::remove_file(root.join("keeps").join("x.txt")).unwrap();
        prune_empty_folders(
            &[root.join("keeps").join("x.txt")],
            std::slice::from_ref(&root),
        );
        assert!(!root.exists() && d.path().exists());
        std::fs::create_dir_all(root.join("z")).unwrap();
        // Without a root nothing is cleared.
        prune_empty_folders(&[root.join("z").join("j")], &[]);
        assert!(root.join("z").exists());
    }

    #[test]
    fn the_rule_discards_unknown_copies_and_versions_outside_the_selection() {
        use renome_core::rom::{Fate, select::Pick};
        let d = tempfile::tempdir().unwrap();
        let p = discard_preview(
            d.path(),
            &[
                ("a-kept.bin", Fate::Identified, Some(Pick::Keep)),
                ("b-unknown.bin", Fate::Unknown, None),
                ("c-copy.bin", Fate::Repeated, None),
                ("d-outside.bin", Fate::Identified, Some(Pick::Outside)),
                ("e-partial.bin", Fate::Partial, None),
            ],
        );
        let mut names: Vec<String> = rom_drop_jobs(&p, &HashMap::new())
            .iter()
            .map(|f| f.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names, ["b-unknown.bin", "c-copy.bin", "d-outside.bin"]);
        // Only what is left is worked on (packed, renamed inside…).
        let left: Vec<String> = pairs(&p, &HashMap::new(), &HashSet::new())
            .iter()
            .map(|x| x.item.original.clone())
            .collect();
        assert!(left.contains(&"a-kept.bin".to_string()), "{left:?}");
        for gone in ["b-unknown.bin", "c-copy.bin", "d-outside.bin"] {
            assert!(!left.contains(&gone.to_string()), "{gone} in {left:?}");
        }
        // The version outside the selection is not renamed on its way out.
        let outside = p
            .items
            .iter()
            .find(|i| i.original == "d-outside.bin")
            .unwrap();
        assert_eq!(outside.status, Status::Unchanged);
        // Nor does it count for the Rename button.
        let c = counts(
            &[json!({ "type": "rom", "pack": true })],
            &p,
            &Chosen::default(),
        );
        assert_eq!(c.rom_drop, 3);
        // The one kept is packed, so it does not stay as it is…
        assert_eq!(c.rom_kept, 0);
        // …without packing, named right already, it is told as staying.
        let c = counts(
            &[json!({ "type": "rom", "pack": false })],
            &p,
            &Chosen::default(),
        );
        assert_eq!(c.rom_kept, 1);
        // One the person said to send anyway is not discarded.
        let mut keep = p.clone();
        keep.items
            .iter_mut()
            .find(|i| i.original == "b-unknown.bin")
            .unwrap()
            .unidentified_ok = true;
        assert_eq!(rom_drop_jobs(&keep, &HashMap::new()).len(), 2);
        // Copying discards nothing: the source stays as it is.
        let mut copying = p.clone();
        copying.copy = true;
        assert!(rom_drop_jobs(&copying, &HashMap::new()).is_empty());
        let c = counts(
            &[json!({ "type": "rom", "pack": true })],
            &copying,
            &Chosen::default(),
        );
        assert_eq!(c.rom_drop, 0);
    }

    fn unknown_case(
        quarantine: bool,
    ) -> (tempfile::TempDir, renome_core::History, PathBuf, PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let (unknown, known) = (d.path().join("lixo.bin"), d.path().join("jogo.bin"));
        std::fs::write(&unknown, b"x").unwrap();
        std::fs::write(&known, b"y").unwrap();
        let files = renome_core::scan(
            &[d.path().to_path_buf()],
            &renome_core::ScanOptions::default(),
            &HashSet::new(),
        )
        .files;
        let mut view = renome_core::View::default();
        for (p, fate) in [
            (&unknown, renome_core::rom::Fate::Unknown),
            (&known, renome_core::rom::Fate::Identified),
        ] {
            view.roms.insert(
                p.clone(),
                renome_core::rom::FileResult {
                    fate,
                    ..Default::default()
                },
            );
        }
        let steps: Vec<renome_core::Step> = serde_json::from_value(json!([
            { "enabled": true, "only": "", "rule": { "type": "rom" } }
        ]))
        .unwrap();
        let preview = renome_core::preview(&files, &steps, &HashMap::new(), &view);
        // Only what the scan found unknown goes.
        assert_eq!(
            rom_drop_jobs(&preview, &HashMap::new()),
            vec![unknown.clone()]
        );
        let q = d.path().join("quarentena");
        let (mb, dg, ol) = (
            crate::musicbrainz::Client::default(),
            crate::discogs::Client::default(),
            crate::openlibrary::Client::default(),
        );
        let services = Services {
            tmdb_key: String::new(),
            tmdb_lang: String::new(),
            mb: &mb,
            dg: &dg,
            ol: &ol,
            subs: Default::default(),
        };
        let history = renome_core::History::new(d.path().join("historico"));
        let jobs = Jobs {
            rom_drop: vec![unknown.clone()],
            rom_quarantine: quarantine.then(|| q.clone()),
            rom_roots: vec![d.path().to_path_buf()],
            ..Jobs::default()
        };
        let r = tokio::runtime::Runtime::new().unwrap().block_on(run(
            &crate::Quiet,
            &history,
            None,
            false,
            &[],
            jobs,
            &services,
        ));
        assert_eq!(r.rom_dropped, 1, "{:?}", r.troubles);
        assert!(known.exists());
        (d, history, unknown, q)
    }

    #[test]
    fn an_unknown_file_goes_to_the_quarantine_and_comes_back_with_the_undo() {
        let (_d, h, unknown, q) = unknown_case(true);
        assert!(!unknown.exists());
        // In the folder it was in, named for the folder added.
        assert!(
            q.join(_d.path().file_name().unwrap())
                .join("lixo.bin")
                .exists()
        );
        undo_all(&h);
        assert!(unknown.exists());
    }

    #[test]
    fn a_sheet_of_the_library_replaces_an_old_one_and_the_undo_brings_it_back() {
        let d = tempfile::tempdir().unwrap();
        let jogo = d.path().join("Jogo");
        let lib = d.path().join("folhas");
        std::fs::create_dir_all(&jogo).unwrap();
        std::fs::create_dir_all(&lib).unwrap();
        let (old, right) = (jogo.join("Jogo.cue"), lib.join("certa.cue"));
        std::fs::write(&old, b"velha").unwrap();
        std::fs::write(&right, b"certa").unwrap();
        // A game with no sheet at all gets one too.
        let (none, other) = (jogo.join("Outro.cue"), lib.join("outra.cue"));
        std::fs::write(&other, b"outra").unwrap();
        let (mb, dg, ol) = (
            crate::musicbrainz::Client::default(),
            crate::discogs::Client::default(),
            crate::openlibrary::Client::default(),
        );
        let services = Services {
            tmdb_key: String::new(),
            tmdb_lang: String::new(),
            mb: &mb,
            dg: &dg,
            ol: &ol,
            subs: Default::default(),
        };
        let history = renome_core::History::new(d.path().join("historico"));
        let jobs = Jobs {
            rom_sheets: vec![(old.clone(), right.clone()), (none.clone(), other.clone())],
            rom_quarantine: Some(d.path().join("quarentena")),
            ..Jobs::default()
        };
        let r = tokio::runtime::Runtime::new().unwrap().block_on(run(
            &crate::Quiet,
            &history,
            None,
            false,
            &[],
            jobs,
            &services,
        ));
        assert_eq!(r.rom_sheeted, 2, "{:?}", r.troubles);
        assert_eq!(std::fs::read(&old).unwrap(), b"certa");
        assert_eq!(std::fs::read(&none).unwrap(), b"outra");
        assert_eq!(
            std::fs::read(d.path().join("quarentena/Jogo/Jogo.cue")).unwrap(),
            b"velha"
        );
        // The library is not touched.
        assert!(right.exists() && other.exists());
        undo_all(&history);
        assert_eq!(std::fs::read(&old).unwrap(), b"velha");
        assert!(!none.exists());
    }
}
