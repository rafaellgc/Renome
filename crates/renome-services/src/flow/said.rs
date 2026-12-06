//! What is said of an undo, of a rename put right at start, of each
//! History entry and of each file that failed: the same lines in the
//! window and on the command line (as `after::renamed` for a rename).

use std::path::Path;

use renome_core::apply::{ErrorKind, HistoryEntry, OpError, Recovered};
use renome_core::plan::LeftFolder;
use renome_core::{ApplyReport, Preview, PreviewItem};
use serde::Serialize;

use super::after::Line;

fn line(key: &'static str, n: usize) -> Line {
    Line {
        key,
        n,
        ..Line::default()
    }
}

fn name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.to_string_lossy().into_owned())
}

/// An undo: the files back under their old names, the copies taken away,
/// whether it was stopped.
pub fn undone(r: &ApplyReport) -> Vec<Line> {
    let restored = r.done.iter().filter(|op| !op.copy).count();
    let mut out = Vec::new();
    if restored > 0 || (r.copies_removed == 0 && r.created_removed == 0 && r.contents_restored == 0)
    {
        out.push(line("restoredN", restored));
    }
    if r.contents_restored > 0 {
        out.push(line("contentsRestoredN", r.contents_restored));
    }
    if r.copies_removed > 0 {
        out.push(line("copiesRemovedN", r.copies_removed));
    }
    if r.created_removed > 0 {
        out.push(line("createdRemovedN", r.created_removed));
    }
    if r.stopped {
        out.push(line("undoStopped", 1));
    }
    out
}

/// A file that failed: its name and why.
pub fn failed(e: &OpError) -> Line {
    let kind = serde_json::to_value(e.kind)
        .ok()
        .and_then(|v| v.as_str().map(|k| format!("err.{k}")))
        .unwrap_or_else(|| "err.io".into());
    let file = vec![("file", name(&e.from))];
    let (key, errors) = match e.kind {
        ErrorKind::History => (
            "opErrorParen",
            vec![("why", kind), ("detail", e.detail.clone())],
        ),
        ErrorKind::Io if !e.detail.is_empty() => ("opError", vec![("why", e.detail.clone())]),
        ErrorKind::Tags => (
            "opErrorDetail",
            vec![("why", kind), ("detail", e.detail.clone())],
        ),
        // The zip of a game that could not be undone: the text key says why.
        ErrorKind::Pack => (
            match e.detail.as_str() {
                "romPackChanged" => "romUndoPackChanged",
                "romPackTaken" => "romUndoPackTaken",
                _ => "romUndoPackVerify",
            },
            Vec::new(),
        ),
        // The temporary name it was left under, to find it.
        ErrorKind::RestoreFailed if !e.detail.is_empty() => (
            "opErrorDetail",
            vec![("why", kind), ("detail", name(Path::new(&e.detail)))],
        ),
        _ => ("opError", vec![("why", kind)]),
    };
    Line {
        key,
        n: 1,
        more: file,
        errors,
        ..Line::default()
    }
}

/// What is said of a rename the program had left halfway, put right at
/// start; `None` when there was nothing.
#[derive(Debug, Serialize)]
pub struct Recovery {
    pub title: &'static str,
    pub lines: Vec<Line>,
    /// Temporary files that could not be put back: where each is, and the
    /// name it should have.
    pub stuck: Vec<(String, String)>,
}

pub fn recovered(r: &Recovered) -> Option<Recovery> {
    let renames = r.restored + r.renamed + r.stuck.len() > 0;
    if !renames && r.undone == 0 && r.tagged == 0 {
        return None;
    }
    let mut lines = Vec::new();
    if renames {
        lines.push(Line {
            key: "recoverText",
            n: r.restored,
            more: vec![
                ("restored", r.restored.to_string()),
                ("renamed", r.renamed.to_string()),
            ],
            ..Line::default()
        });
    }
    if r.undone > 0 {
        lines.push(Line {
            key: "recoverUndone",
            n: r.undone,
            more: vec![("undone", r.undone.to_string())],
            ..Line::default()
        });
    }
    if r.tagged > 0 {
        lines.push(line("recoverTags", r.tagged));
    }
    if !r.stuck.is_empty() {
        lines.push(line("recoverStuck", r.stuck.len()));
    }
    Some(Recovery {
        title: if renames || r.undone > 0 {
            "recoverTitle"
        } else {
            "recoverTagsTitle"
        },
        lines,
        stuck: r
            .stuck
            .iter()
            .map(|s| (s.from.display().to_string(), s.to.display().to_string()))
            .collect(),
    })
}

/// A History entry: what it holds, and how it stands (undone, partly or
/// failed; `None`: can be undone).
#[derive(Debug, Serialize)]
pub struct Entry {
    pub counts: Vec<Line>,
    pub state: Option<Line>,
    /// An undo was tried and did not finish: it can be tried again.
    pub retry: bool,
}

pub fn entry(e: &HistoryEntry) -> Entry {
    let mut counts = Vec::new();
    // What it is, first, when more than renames: the entries one rename
    // makes have the same time.
    if let Some(kind) = &e.kind {
        counts.push(Line {
            key: kind_key(kind),
            ..Line::default()
        });
    }
    if e.count > 0 || (e.extra == 0 && e.tagged == 0) {
        counts.push(line("files", e.count));
    }
    // Only files made (sets rebuilt, CHDs, patched or fixed copies, the
    // `.nfo` and posters of a lookup): said as made, whatever they are.
    if e.count == 0 && e.extra > 0 {
        counts.push(line("createdN", e.extra));
    }
    if e.tagged > 0 {
        counts.push(line("taggedN", e.tagged));
    }
    let state = if e.undone {
        Some(line("undone", 0))
    } else if e.reverted > 0 {
        Some(Line {
            key: "partlyUndone",
            n: e.reverted,
            more: vec![("total", e.count.to_string())],
            ..Line::default()
        })
    } else if e.failed > 0 {
        Some(line("undoFailed", 0))
    } else {
        None
    };
    Entry {
        counts,
        retry: !e.undone && (e.failed > 0 || e.reverted > 0),
        state,
    }
}

/// The text key of an entry's kind, as one of the known ones (an entry
/// written by a newer version may name one this one does not know).
fn kind_key(kind: &str) -> &'static str {
    match kind {
        "historyKindRomInside" => "historyKindRomInside",
        "historyKindRomFix" => "historyKindRomFix",
        "historyKindRomConvert" => "historyKindRomConvert",
        "historyKindRomPack" => "historyKindRomPack",
        _ => "historyKindOther",
    }
}

/// What the media servers were told (`mediaserver::tell_all`): those
/// told about some folders, and those that could not be.
pub fn told(answers: &[crate::mediaserver::Told]) -> Vec<Line> {
    answers
        .iter()
        .filter_map(|a| match &a.folders {
            Ok(0) => None,
            Ok(n) => Some(Line {
                key: "serverTold",
                n: *n,
                more: vec![("name", a.name.clone())],
                ..Line::default()
            }),
            Err(e) => Some(Line {
                key: "serverNotToldWhy",
                n: 1,
                more: vec![("name", a.name.clone())],
                errors: vec![("why", e.clone())],
                ..Line::default()
            }),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use renome_core::Operation;
    use std::path::PathBuf;

    #[test]
    fn summaries_say_the_list_rule_against_the_files() {
        use renome_core::rules::Rule;
        let list = |names: &str, pairs: bool, only: &str| renome_core::Step {
            enabled: true,
            rule: Rule::List {
                names: names.into(),
                pairs,
            },
            only: only.into(),
        };
        let mut p = Preview::default();
        p.hints.files = 4;
        p.hints.pairs = 2;
        p.hints.steps = vec![
            renome_core::plan::StepHint {
                names: Some(3),
                parts: vec![],
            };
            3
        ];
        let said = summaries(
            &p,
            &[
                list("a\nb\nc", true, ""),
                list("a", false, "*.srt"),
                list(" ", false, ""),
            ],
        );
        let count = said[0].as_ref().unwrap();
        assert_eq!(count.key, "listCountN");
        assert_eq!(
            count.more,
            vec![("names", "3".to_string()), ("files", "2".to_string())]
        );
        assert_eq!(said[1].as_ref().unwrap().key, "listOrderN");
        assert!(said[2].is_none());
    }

    #[test]
    fn totals_count_only_real_conflicts_and_the_filter() {
        let p = Preview {
            total: 5,
            changed: 3,
            conflicts: 2,
            same_there: 1,
            left_folders: vec![LeftFolder {
                from: PathBuf::from("/m/Old"),
                to: PathBuf::from("/m/Old (more)"),
                files: 2,
            }],
            ..Preview::default()
        };
        let keys: Vec<_> = totals(&p, &Default::default())
            .iter()
            .map(|l| (l.key, l.n))
            .collect();
        // No item shown of the five: the filter's count.
        assert_eq!(
            keys,
            [
                ("shownOf", 5),
                ("changed", 3),
                ("conflicts", 1),
                ("sameThereN", 1),
                ("leftoverCount", 1)
            ]
        );
        let l = &left(&p.left_folders)[0];
        assert_eq!((l.key, l.n), ("confirmLeftoverItem", 2));
        assert_eq!(
            l.more,
            [("from", "Old".into()), ("to", "Old (more)".into())]
        );
    }

    #[test]
    fn the_rename_button_is_the_sum_of_what_the_totals_say_it_does() {
        let p = Preview {
            total: 10,
            changed: 3,
            rom: Some(renome_core::plan::RomCounts {
                discarded: 4,
                held: 2,
                ..Default::default()
            }),
            ..Preview::default()
        };
        let c = super::super::after::Counts {
            besides: 1,
            rom_drop: 4,
            ..Default::default()
        };
        let keys: Vec<_> = totals(&p, &c).iter().map(|l| (l.key, l.n)).collect();
        assert_eq!(
            keys,
            [
                ("shownOf", 10),
                ("changed", 3),
                ("otherWorkN", 1),
                ("discardedN", 4),
                ("romHeldN", 2)
            ]
        );
        let parts: usize = keys
            .iter()
            .filter(|(k, _)| ["changed", "otherWorkN", "discardedN"].contains(k))
            .map(|(_, n)| n)
            .sum();
        assert_eq!(work(&p, &c), parts);
    }

    #[test]
    fn rules_left_out_are_named_once() {
        assert!(dropped(&[]).is_none());
        let l = dropped(&["movie".into(), "comic".into(), "movie".into()]).unwrap();
        assert_eq!(
            l.names,
            [("rules", vec!["rule.movie".into(), "rule.comic".into()])]
        );
    }

    #[test]
    fn troubles_tell_warnings_from_errors() {
        let r = super::super::after::Report {
            troubles: vec![super::super::after::Trouble {
                stage: "subtitles",
                done: 2,
                errors: vec![
                    ("a.srt".into(), "subsLengthKept".into()),
                    ("b.srt".into(), "subsDownload: 404".into()),
                    (String::new(), "osQuota".into()),
                ],
            }],
            ..Default::default()
        };
        let t = &troubles(&r)[0];
        assert_eq!(t.title, "subsTitle");
        assert_eq!((t.text[0].key, t.text[0].n), ("subsSavedN", 2));
        assert_eq!(t.warnings.len(), 1);
        let keys: Vec<_> = t.errors.iter().map(|l| l.key).collect();
        assert_eq!(keys, ["troubleFile", "troubleWhy"]);
    }

    #[test]
    fn an_undo_tells_copies_apart() {
        let op = |copy| Operation {
            from: PathBuf::from("/a"),
            to: PathBuf::from("/b"),
            copy,
            within: None,
        };
        let r = ApplyReport {
            done: vec![op(false), op(true)],
            copies_removed: 1,
            stopped: true,
            ..ApplyReport::default()
        };
        let keys: Vec<_> = undone(&r).iter().map(|l| (l.key, l.n)).collect();
        assert_eq!(
            keys,
            [("restoredN", 1), ("copiesRemovedN", 1), ("undoStopped", 1)]
        );
        // Only files the entry made, deleted: no "0 restored".
        let r = ApplyReport {
            created_removed: 2,
            ..ApplyReport::default()
        };
        let keys: Vec<_> = undone(&r).iter().map(|l| (l.key, l.n)).collect();
        assert_eq!(keys, [("createdRemovedN", 2)]);
        // Only contents put back (details written into comics): no "0
        // restored" either.
        let r = ApplyReport {
            contents_restored: 3,
            ..ApplyReport::default()
        };
        let keys: Vec<_> = undone(&r).iter().map(|l| (l.key, l.n)).collect();
        assert_eq!(keys, [("contentsRestoredN", 3)]);
    }

    #[test]
    fn stuck_files_are_said() {
        let r = Recovered {
            stuck: vec![Operation {
                from: PathBuf::from("/x/.tmp"),
                to: PathBuf::from("/x/a"),
                copy: false,
                within: None,
            }],
            ..Recovered::default()
        };
        let said = recovered(&r).unwrap();
        assert_eq!(said.title, "recoverTitle");
        assert!(said.lines.iter().any(|l| l.key == "recoverStuck"));
        assert_eq!(said.stuck.len(), 1);
    }
}

/// What the Rename button does to the list, the number on it: the names
/// that change, the work on files that keep their names (see
/// [`super::after::Counts::besides`]) and the files the Game rule discards.
/// Each is one of the list's totals ([`totals`]), and the question before
/// renaming says each ([`super::after::ask`]).
pub fn work(p: &Preview, c: &super::after::Counts) -> usize {
    p.changed + c.besides + c.rom_drop
}

/// The list's totals under it: its files (those the filter shows), what the
/// Rename button does to them (the names that change, the other work, what
/// the Game rule discards: they add up to [`work`]), the Game rule's files
/// left as they are, the real conflicts, the files already where they go,
/// the files no lookup identified and the old folders left with files.
pub fn totals(p: &Preview, c: &super::after::Counts) -> Vec<Line> {
    let mut out = vec![if p.items.len() == p.total {
        line("files", p.total)
    } else {
        Line {
            key: "shownOf",
            n: p.total,
            more: vec![
                ("shown", p.items.len().to_string()),
                ("total", p.total.to_string()),
            ],
            ..Line::default()
        }
    }];
    out.push(line("changed", p.changed));
    for (key, n) in [
        ("otherWorkN", c.besides),
        ("discardedN", c.rom_drop),
        ("romHeldN", p.rom.map_or(0, |r| r.held)),
        ("conflicts", p.real_conflicts()),
        ("sameThereN", p.same_there),
        ("unidentifiedN", p.unidentified),
        ("leftoverCount", p.left_folders.len()),
    ] {
        if n > 0 {
            out.push(line(key, n));
        }
    }
    out
}

/// The list's totals and the number on the Rename button, from one look at
/// the list and the work after the renames: they always agree.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sum {
    /// Under the list ([`totals`]).
    pub totals: Vec<Line>,
    /// On the Rename button ([`work`]).
    pub work: usize,
    /// The work after the renames ([`super::after::counts`]).
    pub counts: super::after::Counts,
}

/// [`Sum`] of the list `p`, with the rules that are on and what the lookups
/// chose.
pub fn sum(p: &Preview, rules: &[serde_json::Value], chosen: &super::after::Chosen) -> Sum {
    let counts = super::after::counts(rules, p, chosen);
    Sum {
        totals: totals(p, &counts),
        work: work(p, &counts),
        counts,
    }
}

/// What each step's card says under it (the command line's preview says
/// it too), in the steps' order: songs without tags the music rule leaves
/// (or listens to), photos without a date, a list rule's names against
/// the files they go to.
pub fn summaries(p: &Preview, steps: &[renome_core::Step]) -> Vec<Option<Line>> {
    use renome_core::rules::Rule;
    let untagged = p.items.iter().filter(|i| i.untagged).count();
    let undated = p
        .items
        .iter()
        .filter(|i| i.photo_date == Some(renome_core::photos::DateFrom::None))
        .count();
    steps
        .iter()
        .enumerate()
        .map(|(at, s)| {
            let names = p.hints.steps.get(at).and_then(|h| h.names).unwrap_or(0);
            match &s.rule {
                Rule::Music { listen, .. } if s.enabled && untagged > 0 => Some(line(
                    if *listen {
                        "musicUntaggedListenN"
                    } else {
                        "musicUntaggedN"
                    },
                    untagged,
                )),
                Rule::Photo { .. } if s.enabled && undated > 0 => {
                    Some(line("photoUndatedN", undated))
                }
                Rule::List { names: typed, .. } if typed.trim().is_empty() => None,
                Rule::List { .. } if !s.only.trim().is_empty() => Some(line("listOrderN", names)),
                Rule::List { pairs, .. } => Some(Line {
                    key: "listCountN",
                    more: vec![
                        ("names", names.to_string()),
                        (
                            "files",
                            if *pairs { p.hints.pairs } else { p.hints.files }.to_string(),
                        ),
                    ],
                    ..Line::default()
                }),
                _ => None,
            }
        })
        .collect()
}

/// Each old folder left with files that do not go to the new one: its
/// name, how many it keeps and the name it gets.
pub fn left(folders: &[LeftFolder]) -> Vec<Line> {
    folders
        .iter()
        .map(|f| Line {
            key: "confirmLeftoverItem",
            n: f.files,
            more: vec![("from", name(&f.from)), ("to", name(&f.to))],
            ..Line::default()
        })
        .collect()
}

/// The rules left out of saved ones (one lookup rule at a time; types
/// not known), each named once; `None` when none was.
pub fn dropped(types: &[String]) -> Option<Line> {
    let mut names: Vec<String> = Vec::new();
    for k in types {
        let key = format!("rule.{k}");
        if !names.contains(&key) {
            names.push(key);
        }
    }
    (!names.is_empty()).then(|| Line {
        key: "lookupsDropped",
        n: names.len(),
        names: vec![("rules", names)],
        ..Line::default()
    })
}

/// A tag a row of the list carries: a few words, and why at more length.
#[derive(Debug, Clone, Serialize)]
pub struct Tag {
    /// Where the window shows it: `name` beside the current name, `new`
    /// beside the new one, `note` as the new name's note.
    pub at: &'static str,
    /// Said joined by ` · `.
    pub text: Vec<Line>,
    /// Said one per line.
    pub tip: Vec<Line>,
}

fn tag(at: &'static str, text: Line, tip: Line) -> Tag {
    Tag {
        at,
        text: vec![text],
        tip: vec![tip],
    }
}

fn with(key: &'static str, n: usize, more: Vec<(&'static str, String)>) -> Line {
    Line {
        key,
        n,
        more,
        ..Line::default()
    }
}

/// What the ROM rule says of a file the scan looked at: the DAT it was
/// identified in, or why it was not.
fn rom_tag(r: &renome_core::rom::FileResult) -> Option<(Line, Line)> {
    use renome_core::rom::Fate;
    Some(match r.fate {
        // One DAT is in use: the list's ✓ says it, with no words beside
        // every name.
        Fate::Identified => return None,
        Fate::Repeated => (line("romRowRepeated", 1), line("romRowRepeatedTip", 1)),
        Fate::Ambiguous => (line("romRowAmbiguous", 1), line("romRowAmbiguousTip", 1)),
        Fate::Unreadable => (line("romRowUnreadable", 1), line("romRowUnreadableTip", 1)),
        // How the game falls short in the archive: what is missing, and
        // what is there that the DAT does not know.
        Fate::Partial => (
            with("romRowPartial", r.missing, vec![("game", r.game.clone())]),
            with(
                "romRowPartialTip",
                r.missing,
                vec![("game", r.game.clone())],
            ),
        ),
        Fate::Extras => (
            with("romRowExtras", r.extra, vec![("game", r.game.clone())]),
            with(
                "romRowExtrasTip",
                r.extra,
                vec![("game", r.game.clone()), ("missing", r.missing.to_string())],
            ),
        ),
        Fate::Unknown => (line("romRowUnknown", 1), line("romRowUnknownTip", 1)),
        Fate::Ignored => (line("romRowIgnored", 1), line("romRowIgnoredTip", 1)),
        Fate::Pending => return None,
    })
}

/// What a row of the list is tagged with besides its name (the window's
/// list and the command line's preview alike): left alone by the lookup
/// rule, pages drawn, locked by DRM, a movie's extra, a release's advert,
/// what the subtitle rule does, a name typed by hand, a name Windows does
/// not take (`warn_windows`: when asked to warn).
pub fn tags(i: &PreviewItem, warn_windows: bool) -> Vec<Tag> {
    let mut out = Vec::new();
    if let Some(kind) = i.outside {
        let mut k = kind.chars();
        let cap = k
            .next()
            .map(|c| c.to_uppercase().collect::<String>() + k.as_str())
            .unwrap_or_default();
        let why: &'static str = match cap.as_str() {
            "Movie" => "outsideMovie",
            "Series" => "outsideSeries",
            "Music" => "outsideMusic",
            "Book" => "outsideBook",
            _ => "outsideComic",
        };
        out.push(tag("name", line("outsideRow", 1), line(why, 1)));
    }
    if let Some(n) = i.drawn {
        out.push(tag("name", line("drawnRow", n), line("drawnRowTip", n)));
    }
    if i.drm {
        out.push(tag("name", line("drmRow", 1), line("drmRowTip", 1)));
    }
    if let Some(folder) = &i.extra {
        out.push(tag(
            "name",
            line("extraRow", 1),
            with("extraRowTip", 1, vec![("folder", folder.clone())]),
        ));
    }
    if i.release_junk {
        let (text, tip) = if i.to_trash {
            ("junkRowTrash", "junkRowTrashTip")
        } else {
            ("junkRow", "junkRowTip")
        };
        out.push(tag("name", line(text, 1), line(tip, 1)));
    }
    if i.unidentified || i.unidentified_ok {
        // The ROM rule's files are told by what the DATs know of them
        // (see `rom_tag`), not by TMDB; an archive that falls short says
        // how, and is still sent by clicking the mark.
        let held = i.rom.as_ref().and_then(|r| match r.fate {
            renome_core::rom::Fate::Partial => Some((r, r.missing, "romHeldPartial")),
            renome_core::rom::Fate::Extras => Some((r, r.extra, "romHeldExtras")),
            renome_core::rom::Fate::Identified
                if r.pick == Some(renome_core::rom::select::Pick::Outside) =>
            {
                Some((r, 1, "romHeldOutside"))
            }
            _ => None,
        });
        if let Some((r, n, base)) = held {
            let (text, tip) = match (base, i.unidentified_ok) {
                ("romHeldPartial", false) => ("romHeldPartial", "romHeldPartialTip"),
                ("romHeldPartial", true) => ("romHeldPartialOk", "romHeldPartialOkTip"),
                ("romHeldOutside", false) => ("romHeldOutside", "romHeldOutsideTip"),
                ("romHeldOutside", true) => ("romHeldOutsideOk", "romHeldOutsideOkTip"),
                (_, false) => ("romHeldExtras", "romHeldExtrasTip"),
                (_, true) => ("romHeldExtrasOk", "romHeldExtrasOkTip"),
            };
            let more = vec![
                ("game", r.game.clone()),
                ("missing", r.missing.to_string()),
                ("extra", r.extra.to_string()),
            ];
            out.push(tag("name", with(text, n, more.clone()), with(tip, n, more)));
        } else {
            let rom = i.rom.is_some();
            let (text, tip) = match (i.unidentified_ok, rom) {
                (true, false) => ("unidentifiedOkRow", "unidentifiedOkTip"),
                (false, false) => ("unidentifiedRow", "unidentifiedTip"),
                (true, true) => ("unidentifiedOkRow", "romUnidentifiedOkTip"),
                (false, true) => ("unidentifiedRow", "romUnidentifiedTip"),
            };
            out.push(tag("name", line(text, 1), line(tip, 1)));
        }
    }
    if let Some(r) = &i.rom
        && !(i.unidentified || i.unidentified_ok)
        && let Some((text, tip)) = rom_tag(r)
    {
        out.push(tag("name", text, tip));
    }
    // The game's state besides: what of it is missing, for a file that is
    // part of a game.
    if let Some(r) = &i.rom
        && r.fate == renome_core::rom::Fate::Identified
        && r.missing > 0
    {
        out.push(tag(
            "name",
            with(
                "romRowGameIncomplete",
                r.missing,
                vec![("game", r.game.clone())],
            ),
            with(
                "romRowGameIncompleteTip",
                r.missing,
                vec![("game", r.game.clone())],
            ),
        ));
    }
    // A whole game with files no DAT knows: written again without them.
    if let Some(r) = &i.rom
        && r.fate == renome_core::rom::Fate::Identified
        && r.extra > 0
    {
        out.push(tag(
            "name",
            line("romRowDropped", r.extra),
            line("romRowDroppedTip", r.extra),
        ));
    }
    // A loose ROM written as the DAT's file when it is renamed.
    if let Some(r) = &i.rom
        && r.fate == renome_core::rom::Fate::Identified
        && let Some(f) = &r.fix
    {
        let (key, tip) = if f.pad.is_some() {
            ("romRowUntrim", "romRowUntrimTip")
        } else if f.swap.is_some() {
            ("romRowUnswap", "romRowUnswapTip")
        } else {
            ("romRowUnheader", "romRowUnheaderTip")
        };
        out.push(tag("name", line(key, 1), line(tip, 1)));
    }
    // One game per family: a version kept with a better one in the DAT,
    // or a version outside the choice.
    if let Some(r) = &i.rom
        && r.fate == renome_core::rom::Fate::Identified
    {
        match &r.pick {
            Some(renome_core::rom::select::Pick::Better(ideal)) => out.push(tag(
                "name",
                with("romRowBetter", 1, vec![("ideal", ideal.clone())]),
                with("romRowBetterTip", 1, vec![("ideal", ideal.clone())]),
            )),
            Some(renome_core::rom::select::Pick::Outside)
                if !(i.unidentified || i.unidentified_ok) =>
            {
                out.push(tag(
                    "name",
                    with("romRowOutside", 1, vec![("game", r.game.clone())]),
                    with("romRowOutsideTip", 1, vec![("game", r.game.clone())]),
                ));
            }
            _ => {}
        }
    }
    if let Some(f) = &i.sub_fix {
        if f.no_fps {
            out.push(tag("name", line("subNoFpsRow", 1), line("subNoFpsTip", 1)));
        } else {
            let mut text = Vec::new();
            let mut tip = Vec::new();
            if f.convert {
                text.push(line("subRowSrt", 1));
                tip.push(line("subTipConvert", 1));
            }
            if let Some(enc) = f.encoding {
                text.push(line("subRowUtf8", 1));
                tip.push(with("subTipEncoding", 1, vec![("enc", enc.to_string())]));
            }
            if f.ads > 0 {
                text.push(line("subRowAds", f.ads));
                tip.push(line("subTipAds", f.ads));
            }
            if f.hearing > 0 {
                text.push(line("subRowHearing", f.hearing));
                tip.push(line("subTipHearing", f.hearing));
            }
            if f.retime {
                text.push(line("subRowRetime", 1));
                tip.push(line("subTipRetime", 1));
            }
            if !text.is_empty() {
                out.push(Tag {
                    at: "name",
                    text,
                    tip,
                });
            }
        }
    }
    if i.sub_extract > 0 {
        out.push(tag(
            "name",
            line("subExtractRow", i.sub_extract),
            line("subExtractTip", i.sub_extract),
        ));
    }
    if i.sub_pictures > 0 {
        out.push(tag(
            "name",
            line("subPicturesRow", i.sub_pictures),
            line("subPicturesTip", i.sub_pictures),
        ));
    }
    if i.manual {
        out.push(tag("new", line("manualRow", 1), line("manualRowTip", 1)));
    }
    if i.windows_unsafe && warn_windows {
        out.push(tag(
            "note",
            line("windowsUnsafe", 1),
            line("windowsUnsafe", 1),
        ));
    }
    out
}

/// What is said of one stage that went wrong after the renames: its
/// title, what it did all the same, and each file's reason (`warnings`:
/// done all the same, maybe less well).
#[derive(Debug, Serialize)]
pub struct Trouble {
    pub title: &'static str,
    pub text: Vec<Line>,
    pub errors: Vec<Line>,
    pub warnings: Vec<Line>,
}

/// What is said of each stage of `r` that went wrong.
pub fn troubles(r: &super::after::Report) -> Vec<Trouble> {
    r.troubles
        .iter()
        .map(|x| {
            let count = |key| vec![line(key, x.done)];
            let (title, text) = match x.stage {
                "sidecars" => ("sidecarsTitle", count("sidecarsN")),
                "tags" => ("tagsTitle", count("tagsN")),
                "audioTags" => ("tagsTitle", count("audioTagsN")),
                "inside" => ("insideTitle", count("insideN")),
                "packing" => ("romPackTitle", count("romPacksN")),
                "romInside" => ("romInsideStage", count("romInsideN")),
                "romConvert" => ("romConvertStage", count("romConvertedN")),
                "romFix" => ("romFixStage", count("romFixedN")),
                "romDrop" => ("romDropStage", count("romDroppedN")),
                "romSheets" => ("romSheetsStage", count("romSheetsN")),
                "subTools" => (
                    "subToolsTitle",
                    r.lines
                        .iter()
                        .filter(|l| l.key.starts_with("subTools"))
                        .cloned()
                        .collect(),
                ),
                "subtitles" => ("subsTitle", count("subsSavedN")),
                _ => ("resultTitle", Vec::new()),
            };
            let mut errors = Vec::new();
            let mut warnings = Vec::new();
            for (file, why) in &x.errors {
                let said = if file.is_empty() {
                    Line {
                        key: "troubleWhy",
                        errors: vec![("why", why.clone())],
                        ..Line::default()
                    }
                } else {
                    Line {
                        key: "troubleFile",
                        more: vec![("file", file.clone())],
                        errors: vec![("why", why.clone())],
                        ..Line::default()
                    }
                };
                // Saved all the same, maybe out of time.
                if why == "subsLengthKept" {
                    warnings.push(said);
                } else {
                    errors.push(said);
                }
            }
            Trouble {
                title,
                text,
                errors,
                warnings,
            }
        })
        .collect()
}
