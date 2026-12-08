//! The Game rule as the window and the command line both use it: the
//! program's own library (the DATs and track sheets it keeps), the choice
//! of one ROM per game kept for each DAT, and the saved collections. They
//! live in the options file; each function here takes the options (as
//! read, a JSON object) and changes them, so the window and the command
//! line decide the same way.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use renome_core::rom;
use renome_core::rules::Rule;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// A Game rule that names no track sheets reads the program's own sheet
/// library (when there is one): the exam then finds the sheets a disc
/// lacks, as the person added them.
pub fn with_library_sheets(mut rule: Rule) -> Rule {
    if let Rule::Rom { sheets, .. } = &mut rule
        && sheets.trim().is_empty()
    {
        let own = crate::rom_library_dir().join("sheets");
        if own.is_dir() {
            *sheets = own.display().to_string();
        }
    }
    rule
}

/// [`with_library_sheets`] for a rule kept as JSON (a step's `rule`).
pub fn with_library_sheets_json(rule: &mut Map<String, Value>) {
    if rule.get("type").and_then(Value::as_str) != Some("rom") {
        return;
    }
    let empty = rule
        .get("sheets")
        .and_then(Value::as_str)
        .is_none_or(|s| s.trim().is_empty());
    let own = crate::rom_library_dir().join("sheets");
    if empty && own.is_dir() {
        rule.insert("sheets".into(), Value::from(own.display().to_string()));
    }
}

/// The choice of one ROM per game, as the Game rule holds it (the fields
/// of the rule the selection window sets).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Choice {
    pub one_game: bool,
    pub regions: String,
    pub outside_regions: bool,
    pub only_regions: String,
    pub languages: String,
    pub kinds: String,
    pub criteria: String,
}

/// The key of the default choice among the kept ones.
pub const DEFAULT_CHOICE: &str = "*";

/// The key a DAT's choice is kept under ([`rom::DatFile::choice_key`]).
pub fn choice_key(d: &rom::DatFile) -> String {
    d.choice_key()
}

/// The choice a Game rule (as JSON) holds now.
pub fn choice_of(rule: &Map<String, Value>) -> Choice {
    let mut only = Map::new();
    for k in Choice::FIELDS {
        if let Some(v) = rule.get(*k) {
            only.insert((*k).into(), v.clone());
        }
    }
    serde_json::from_value(Value::Object(only)).unwrap_or_default()
}

/// Puts a choice in a Game rule (as JSON).
pub fn put_choice(rule: &mut Map<String, Value>, c: &Choice) {
    if let Ok(Value::Object(m)) = serde_json::to_value(c) {
        rule.extend(m);
    }
}

impl Choice {
    const FIELDS: &[&str] = &[
        "oneGame",
        "regions",
        "outsideRegions",
        "onlyRegions",
        "languages",
        "kinds",
        "criteria",
    ];

    /// Whether this choice takes every version (nothing chosen).
    pub fn is_empty(&self) -> bool {
        *self == Choice::default()
    }
}

fn obj(settings: &mut Value) -> &mut Map<String, Value> {
    if !settings.is_object() {
        *settings = Value::Object(Map::new());
    }
    settings.as_object_mut().expect("an object")
}

fn choices(settings: &Value) -> Map<String, Value> {
    settings
        .get("romChoices")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}

/// The choice kept for this DAT, else the default one, else none (the
/// selection window then fills the regions from the DAT).
pub fn recall_choice(settings: &Value, d: &rom::DatFile) -> Choice {
    let all = choices(settings);
    all.get(&choice_key(d))
        .or_else(|| all.get(DEFAULT_CHOICE))
        .and_then(|c| serde_json::from_value(c.clone()).ok())
        .unwrap_or_default()
}

/// Keeps the choice under this DAT; false when it was kept already.
pub fn remember_choice(settings: &mut Value, d: &rom::DatFile, c: &Choice) -> bool {
    let key = choice_key(d);
    let mut all = choices(settings);
    let now = serde_json::to_value(c).unwrap_or_default();
    if all.get(&key) == Some(&now) {
        return false;
    }
    all.insert(key, now);
    obj(settings).insert("romChoices".into(), Value::Object(all));
    true
}

/// Keeps the choice as the one new DATs start with.
pub fn save_default_choice(settings: &mut Value, c: &Choice) {
    let mut all = choices(settings);
    all.insert(
        DEFAULT_CHOICE.into(),
        serde_json::to_value(c).unwrap_or_default(),
    );
    obj(settings).insert("romChoices".into(), Value::Object(all));
}

/// The default choice, without the regions this DAT does not have (the
/// list is filled again with the DAT's own).
pub fn default_choice(settings: &Value, regions: &[String]) -> Option<Choice> {
    let mut c: Choice =
        serde_json::from_value(choices(settings).get(DEFAULT_CHOICE)?.clone()).ok()?;
    c.regions = c
        .regions
        .lines()
        .filter(|l| regions.iter().any(|r| r == l.trim()))
        .collect::<Vec<_>>()
        .join("\n");
    Some(c)
}

/// The lines of the DAT library.
pub fn library_lines(settings: &Value) -> Vec<String> {
    settings
        .get("romLibrary")
        .and_then(Value::as_array)
        .map(|v| {
            v.iter()
                .filter_map(|l| l.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

fn set_library(settings: &mut Value, lines: Vec<String>) {
    let mut seen = std::collections::HashSet::new();
    let lines: Vec<Value> = lines
        .into_iter()
        .filter(|l| seen.insert(l.clone()))
        .map(Value::from)
        .collect();
    obj(settings).insert("romLibrary".into(), Value::Array(lines));
}

/// The DATs of the library as read (a folder's files one by one), each
/// once: a DAT on its own line and found again through a folder line is
/// one DAT (the first stays).
pub fn library(settings: &Value) -> Vec<rom::DatFile> {
    let lines: Vec<PathBuf> = library_lines(settings).iter().map(PathBuf::from).collect();
    let mut seen = std::collections::HashSet::new();
    rom::library::index(&lines)
        .into_iter()
        .filter(|d| seen.insert(d.path.clone()))
        .collect()
}

/// The Game rules that name a DAT by an old path name the new one: the
/// steps given (the window's list), the saved rules and rule sets, and the
/// collections.
pub fn remap_dats(settings: &mut Value, steps: &mut [Value], to: &HashMap<String, String>) {
    if to.is_empty() {
        return;
    }
    let remap = |step: &mut Value| {
        let Some(rule) = step.get_mut("rule").and_then(Value::as_object_mut) else {
            return;
        };
        if rule.get("type").and_then(Value::as_str) != Some("rom") {
            return;
        }
        let Some(dats) = rule.get("dats").and_then(Value::as_str) else {
            return;
        };
        let next = dats
            .split('\n')
            .map(|l| to.get(l.trim()).cloned().unwrap_or_else(|| l.to_string()))
            .collect::<Vec<_>>()
            .join("\n");
        rule.insert("dats".into(), Value::from(next));
    };
    steps.iter_mut().for_each(remap);
    let o = obj(settings);
    if let Some(Value::Array(rules)) = o.get_mut("rules") {
        rules.iter_mut().for_each(remap);
    }
    if let Some(Value::Array(sets)) = o.get_mut("ruleSets") {
        for set in sets {
            if let Some(Value::Array(st)) = set.get_mut("steps") {
                st.iter_mut().for_each(remap);
            }
        }
    }
    if let Some(Value::Array(cs)) = o.get_mut("romCollections") {
        for c in cs {
            if let Some(step) = c.get_mut("step") {
                remap(step);
            }
        }
    }
}

/// What adding DATs to the library did.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Added {
    pub added: usize,
    pub skipped: usize,
    pub replaced: usize,
    /// Skipped because the library has a newer version.
    pub older: usize,
}

/// Adds DATs (files, folders of them, zips) to the library: each is copied
/// into the program's own folder, by project and system, and the library
/// reads the copy, so the original can be deleted. A newer DAT takes the
/// place of an older one: whatever named the old one (or the original)
/// names the copy (the choices stay, see [`choice_key`]).
pub fn add_to_library(
    settings: &mut Value,
    steps: &mut [Value],
    paths: &[PathBuf],
    keep_all: bool,
) -> Added {
    let r = rom::store::import_dats(paths, &crate::rom_library_dir(), keep_all);
    let gone: HashMap<String, String> = r.replaced.iter().cloned().collect();
    let mut lines: Vec<String> = library_lines(settings)
        .into_iter()
        .filter(|l| !gone.contains_key(l))
        .collect();
    lines.extend(r.stored.iter().map(|s| s.path.clone()));
    set_library(settings, lines);
    let mut to: HashMap<String, String> = r
        .stored
        .iter()
        .map(|s| (s.from.clone(), s.path.clone()))
        .collect();
    to.extend(gone);
    remap_dats(settings, steps, &to);
    Added {
        added: r.stored.len(),
        skipped: r.skipped.len(),
        replaced: r.replaced.len(),
        older: r
            .skipped
            .iter()
            .filter(|(_, k)| k == "romStoreOlder")
            .count(),
    }
}

/// The library from before the program kept its own copies is moved into
/// its folder: every line still outside it is copied there, and the rules
/// and collections that named the old file name the copy. A copy of the
/// options file is made first. What no longer exists stays a line that
/// says so, except a line of the program's own folder: the program put
/// that copy there and took it away (a newer version replaced it), so the
/// line goes. False when there was nothing to change.
pub fn migrate_library(settings: &mut Value, steps: &mut [Value]) -> bool {
    let root = crate::rom_library_dir().join("dats");
    let pruned = prune_library(settings, &root);
    let lines = library_lines(settings);
    let inside = |l: &String| Path::new(l).starts_with(&root);
    let outside: Vec<PathBuf> = lines
        .iter()
        .filter(|l| !inside(l))
        .map(PathBuf::from)
        .collect();
    if outside.is_empty() {
        return pruned;
    }
    let r = rom::store::import_dats(&outside, &crate::rom_library_dir(), false);
    if r.stored.is_empty() {
        return pruned;
    }
    let _ = crate::backup_settings();
    let to: HashMap<String, String> = r
        .stored
        .iter()
        .map(|s| (s.from.clone(), s.path.clone()))
        .collect();
    let gone: std::collections::HashSet<&str> = r
        .skipped
        .iter()
        .filter(|(_, why)| why == "datNotFound")
        .map(|(p, _)| p.as_str())
        .collect();
    let mut next: Vec<String> = lines.iter().filter(|l| inside(l)).cloned().collect();
    next.extend(r.stored.iter().map(|s| s.path.clone()));
    next.extend(
        lines
            .iter()
            .filter(|l| !inside(l) && gone.contains(l.as_str()))
            .cloned(),
    );
    set_library(settings, next);
    remap_dats(settings, steps, &to);
    true
}

/// Drops the lines of the program's own folder (`root`) whose copy is
/// gone: whether any went.
fn prune_library(settings: &mut Value, root: &Path) -> bool {
    let lines = library_lines(settings);
    let kept: Vec<String> = lines
        .iter()
        .filter(|l| !Path::new(l).starts_with(root) || Path::new(l).exists())
        .cloned()
        .collect();
    if kept.len() == lines.len() {
        return false;
    }
    set_library(settings, kept);
    true
}

/// Takes a DAT out of the library: its own line goes; one found through a
/// folder line turns that line into the folder's other files. The
/// program's own copy goes (a file of the person's never does).
pub fn remove_from_library(settings: &mut Value, f: &rom::DatFile, library: &[rom::DatFile]) {
    let mut lines = library_lines(settings);
    if f.in_folder && lines.get(f.line) != Some(&f.path) {
        let others: Vec<String> = library
            .iter()
            .filter(|x| x.line == f.line && x.path != f.path && x.error.is_none())
            .map(|x| x.path.clone())
            .collect();
        if f.line < lines.len() {
            lines.splice(f.line..=f.line, others);
        }
    } else if let Some(at) = lines.iter().position(|l| *l == f.path) {
        lines.remove(at);
    }
    obj(settings).insert(
        "romLibrary".into(),
        Value::Array(lines.into_iter().map(Value::from).collect()),
    );
    let _ = rom::store::forget(&crate::rom_library_dir(), Path::new(&f.path));
}

/// The DATs a rule names that the library lacks (not a line of it, not
/// in a folder of it, not read from it): a rule from before the library
/// brings them in.
pub fn not_in_library(settings: &Value, paths: &[String], library: &[rom::DatFile]) -> Vec<String> {
    let lines = library_lines(settings);
    paths
        .iter()
        .filter(|p| {
            !lines.iter().any(|l| l == *p || Path::new(p).starts_with(l))
                && !library.iter().any(|d| &d.path == *p)
        })
        .cloned()
        .collect()
}

/// The DAT the library found alone for the files, when it found one.
pub fn alone(r: &rom::library::Recognition) -> Option<&str> {
    match &r.verdict {
        rom::library::Verdict::One(p) => Some(p),
        _ => None,
    }
}

/// How an exam of a collection came out.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Exam {
    /// When (ISO).
    pub date: String,
    pub complete: usize,
    pub games: usize,
    pub partial: usize,
    pub unknown: usize,
    /// The DAT it was made with (empty in exams kept before it was noted):
    /// when the collection's DAT is a newer one, the collection waits for
    /// an exam with it.
    pub dat: String,
}

/// A saved collection: one system, the DAT in use, the folder where it
/// lives and the choices made for it (the rule), and how the last exam
/// came out.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Collection {
    pub id: String,
    pub name: String,
    /// The Game rule's step as it was (the DAT, the choices, the names).
    pub step: Value,
    pub dat_name: String,
    /// The DAT's [`choice_key`] (to know a newer version of it).
    pub dat_key: String,
    pub folder: String,
    pub exam: Option<Exam>,
}

/// The saved collections.
pub fn collections(settings: &Value) -> Vec<Collection> {
    settings
        .get("romCollections")
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default()
}

fn set_collections(settings: &mut Value, cs: &[Collection]) {
    obj(settings).insert(
        "romCollections".into(),
        serde_json::to_value(cs).unwrap_or(Value::Array(Vec::new())),
    );
}

/// The collection of this name (case ignored).
pub fn collection_named<'a>(cs: &'a [Collection], name: &str) -> Option<&'a Collection> {
    cs.iter().find(|c| c.name.eq_ignore_ascii_case(name.trim()))
}

/// The folder that holds every file (`""` when they share none).
pub fn common_folder(paths: &[PathBuf]) -> String {
    let mut parents = paths.iter().filter_map(|p| p.parent());
    let Some(first) = parents.next() else {
        return String::new();
    };
    let mut common: Vec<_> = first.components().collect();
    for p in parents {
        let n = common
            .iter()
            .zip(p.components())
            .take_while(|(a, b)| **a == *b)
            .count();
        common.truncate(n);
    }
    common.iter().collect::<PathBuf>().display().to_string()
}

/// How the exam made with `dat` came out, when it is of what lies in
/// `folder` (the collection's own): an exam of files elsewhere says
/// nothing of it.
pub fn exam_now(
    folder: &str,
    paths: &[PathBuf],
    totals: &rom::scan::Totals,
    dat: &rom::DatFile,
) -> Option<Exam> {
    if folder.is_empty() || paths.is_empty() {
        return None;
    }
    let root = Path::new(folder.trim_end_matches(['/', '\\']));
    if !paths.iter().all(|p| p.starts_with(root) && p != root) {
        return None;
    }
    Some(Exam {
        date: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        complete: totals.complete,
        games: totals.games,
        partial: totals.partial,
        unknown: totals.unknown,
        dat: dat.path.clone(),
    })
}

/// Saves the rule's step, with the folder, as a collection (one with the
/// same name is replaced, keeping its last exam unless one is given, and
/// only when it was of the same system and kind of DAT): its id. `exam` is
/// one made with this DAT, never another's.
pub fn save_collection(
    settings: &mut Value,
    name: &str,
    step: Value,
    dat: &rom::DatFile,
    folder: &str,
    exam: Option<Exam>,
) -> String {
    let mut cs = collections(settings);
    let kept = collection_named(&cs, name).cloned();
    let id = kept.as_ref().map(|c| c.id.clone()).unwrap_or_else(new_id);
    let c = Collection {
        id: id.clone(),
        name: name.trim().to_string(),
        step,
        dat_name: dat.name.clone(),
        dat_key: choice_key(dat),
        folder: folder.to_string(),
        exam: exam.or_else(|| {
            kept.filter(|k| k.dat_key == choice_key(dat))
                .and_then(|k| k.exam)
        }),
    };
    match cs.iter_mut().find(|x| x.id == id) {
        Some(x) => *x = c,
        None => cs.push(c),
    }
    set_collections(settings, &cs);
    id
}

/// After an exam of the collection's own system: keeps the step as it is
/// now (the DAT may be a newer version) and how the exam came out. False
/// when the exam was not of it.
pub fn note_exam(
    settings: &mut Value,
    id: &str,
    step: Value,
    dat: &rom::DatFile,
    paths: &[PathBuf],
    totals: &rom::scan::Totals,
) -> bool {
    let mut cs = collections(settings);
    let Some(c) = cs.iter_mut().find(|c| c.id == id) else {
        return false;
    };
    let Some(exam) = exam_now(&c.folder, paths, totals, dat) else {
        return false;
    };
    if choice_key(dat) != c.dat_key {
        return false;
    }
    c.step = step;
    c.dat_name = dat.name.clone();
    c.exam = Some(exam);
    set_collections(settings, &cs);
    true
}

/// A new collection's id: unique enough for the person's own list.
fn new_id() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    format!("{nanos:x}-{:x}", std::process::id())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn dat(system: &str, date: &str, versioned: bool) -> rom::DatFile {
        rom::DatFile {
            system: system.into(),
            project: "Proj".into(),
            parent_clone: true,
            date: date.into(),
            versioned,
            ..rom::DatFile::default()
        }
    }

    #[test]
    fn a_newer_dat_keeps_the_choice() {
        assert_eq!(
            choice_key(&dat("Sys", "1", false)),
            choice_key(&dat("Sys", "2", false))
        );
        assert_ne!(
            choice_key(&dat("Sys", "1", true)),
            choice_key(&dat("Sys", "2", true))
        );
        let mut s = json!({});
        let c = Choice {
            one_game: true,
            regions: "europe\nusa".into(),
            ..Choice::default()
        };
        assert!(remember_choice(&mut s, &dat("Sys", "1", false), &c));
        assert!(!remember_choice(&mut s, &dat("Sys", "1", false), &c));
        assert_eq!(recall_choice(&s, &dat("Sys", "2", false)), c);
        assert!(recall_choice(&s, &dat("Other", "1", false)).is_empty());
        save_default_choice(&mut s, &c);
        assert_eq!(recall_choice(&s, &dat("Other", "1", false)), c);
        let d = default_choice(&s, &["usa".into()]).unwrap();
        assert_eq!(d.regions, "usa");
    }

    #[test]
    fn old_paths_are_renamed_everywhere() {
        let mut s = json!({
            "rules": [{ "rule": { "type": "rom", "dats": "/old.dat" } }],
            "ruleSets": [{ "steps": [{ "rule": { "type": "rom", "dats": "/old.dat\n/b.dat" } }] }],
            "romCollections": [{ "step": { "rule": { "type": "rom", "dats": "/old.dat" } } }],
        });
        let mut steps = vec![json!({ "rule": { "type": "rom", "dats": "/old.dat" } })];
        let to = HashMap::from([("/old.dat".to_string(), "/new.dat".to_string())]);
        remap_dats(&mut s, &mut steps, &to);
        assert_eq!(steps[0]["rule"]["dats"], "/new.dat");
        assert_eq!(s["rules"][0]["rule"]["dats"], "/new.dat");
        assert_eq!(
            s["ruleSets"][0]["steps"][0]["rule"]["dats"],
            "/new.dat\n/b.dat"
        );
        assert_eq!(s["romCollections"][0]["step"]["rule"]["dats"], "/new.dat");
    }

    #[test]
    fn a_dat_of_a_folder_line_leaves_the_others() {
        let mut s = json!({ "romLibrary": ["/one.dat", "/dir"] });
        let lib = vec![
            rom::DatFile {
                line: 0,
                path: "/one.dat".into(),
                ..Default::default()
            },
            rom::DatFile {
                line: 1,
                path: "/dir/a.dat".into(),
                in_folder: true,
                ..Default::default()
            },
            rom::DatFile {
                line: 1,
                path: "/dir/b.dat".into(),
                in_folder: true,
                ..Default::default()
            },
        ];
        remove_from_library(&mut s, &lib[1], &lib);
        assert_eq!(s["romLibrary"], json!(["/one.dat", "/dir/b.dat"]));
        remove_from_library(&mut s, &lib[0], &lib);
        assert_eq!(s["romLibrary"], json!(["/dir/b.dat"]));
        assert_eq!(
            not_in_library(&s, &["/dir/b.dat".into(), "/x.dat".into()], &[]),
            vec!["/x.dat".to_string()]
        );
    }

    #[test]
    fn the_folder_every_file_shares() {
        let p = |s: &str| PathBuf::from(s);
        // Written with the system's separator (`\a\b` on Windows): compared
        // as paths, part by part.
        assert_eq!(
            p(&common_folder(&[p("/a/b/c.bin"), p("/a/b/d/e.bin")])),
            p("/a/b")
        );
        assert_eq!(common_folder(&[]), "");
        let totals = rom::Totals {
            games: 3,
            complete: 2,
            ..Default::default()
        };
        let d = dat("Sys", "1", false);
        let e = exam_now("/a/b/", &[p("/a/b/c.bin")], &totals, &d).unwrap();
        assert_eq!((e.games, e.complete), (3, 2));
        assert!(exam_now("/a/b", &[p("/elsewhere/c.bin")], &totals, &d).is_none());
        let mut s = json!({});
        let id = save_collection(&mut s, "Mine", json!({}), &d, "/a/b", None);
        assert_eq!(
            save_collection(&mut s, " mine ", json!({}), &d, "/a/b", None),
            id
        );
        assert_eq!(collections(&s).len(), 1);
        assert!(note_exam(
            &mut s,
            &id,
            json!({}),
            &d,
            &[p("/a/b/c.bin")],
            &totals
        ));
        assert!(!note_exam(
            &mut s,
            &id,
            json!({}),
            &dat("Other", "1", false),
            &[p("/a/b/c.bin")],
            &totals
        ));
        assert_eq!(collections(&s)[0].exam.as_ref().unwrap().complete, 2);
        assert_eq!(collections(&s)[0].exam.as_ref().unwrap().dat, d.path);
    }

    #[test]
    fn a_collection_keeps_only_an_exam_of_its_own_kind_of_dat() {
        let totals = rom::Totals {
            games: 10,
            complete: 4,
            ..Default::default()
        };
        let plain = rom::DatFile {
            parent_clone: false,
            path: "/lib/plain.dat".into(),
            ..dat("Sys", "1", false)
        };
        let pc = rom::DatFile {
            path: "/lib/pc.dat".into(),
            ..dat("Sys", "1", false)
        };
        let mut s = json!({});
        let exam = exam_now("/a", &[PathBuf::from("/a/x.bin")], &totals, &plain);
        save_collection(&mut s, "Mine", json!({}), &plain, "/a", exam);
        // Saved again under the same name with the parent/clone DAT and no
        // exam of it: the plain DAT's numbers do not stay.
        save_collection(&mut s, "Mine", json!({}), &pc, "/a", None);
        assert!(collections(&s)[0].exam.is_none());
    }

    #[test]
    fn lines_of_the_programs_folder_whose_copy_is_gone_are_dropped() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("dats");
        std::fs::create_dir_all(&root).unwrap();
        let here = root.join("here.dat");
        std::fs::write(&here, "x").unwrap();
        let gone = root.join("gone.dat").display().to_string();
        let theirs = "/elsewhere/missing.dat".to_string();
        let mut s = json!({ "romLibrary": [here.display().to_string(), gone, theirs.clone()] });
        assert!(prune_library(&mut s, &root));
        assert_eq!(library_lines(&s), vec![here.display().to_string(), theirs]);
        assert!(!prune_library(&mut s, &root));
    }
}
