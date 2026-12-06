//! `rom scan` and `rom rename`: the ROM and disc image module (SPEC §2.7)
//! as the window's dialog runs it, with the same code.

use std::io::IsTerminal;
use std::path::PathBuf;

use clap::ArgMatches;
use renome_core::rom::{self, Dat, Dest, Format, Report};
use serde_json::{Value, json};

use renome_services::romlib;

use crate::Exit;
use crate::out;
use crate::text::t;

pub fn command(m: &ArgMatches) -> Result<Exit, String> {
    match m.subcommand() {
        Some(("scan", m)) => scan(m),
        Some(("rename", m)) => rename(m),
        Some(("fixdat", m)) => fixdat(m),
        Some(("rebuild", m)) => rebuild(m),
        Some(("empty-quarantine", m)) => empty_quarantine(m),
        Some(("batch", m)) => batch(m),
        Some(("convert", m)) => convert(m),
        Some(("chd", m)) => chd(m),
        Some(("playlist", m)) => playlist(m),
        Some(("patch", m)) => patch(m),
        Some(("adjust", m)) => adjust(m),
        Some(("rename-inside", m)) => rename_inside(m),
        Some(("library", m)) => library(m),
        Some(("collections", _)) => collections(),
        Some(("mkdat", m)) => mkdat(m),
        Some(("diff", m)) => diff(m),
        _ => Ok(Exit::Usage),
    }
}

fn many<'a>(m: &'a ArgMatches, name: &str) -> Vec<&'a String> {
    m.get_many::<String>(name)
        .map(|v| v.collect())
        .unwrap_or_default()
}

/// The rule's name of the arrangement asked for (`--arrangement`).
fn arrangement(m: &ArgMatches) -> Option<&'static str> {
    match m
        .try_get_one::<String>("arrangement")
        .ok()
        .flatten()?
        .as_str()
    {
        "split" => Some("split"),
        "merged" => Some("merged"),
        "non-merged" => Some("nonMerged"),
        "standalone" => Some("standalone"),
        _ => None,
    }
}

/// The folders of track sheets asked for (`--sheets`, repeated).
fn sheet_folders(m: &ArgMatches) -> Vec<String> {
    m.try_get_many::<String>("sheets")
        .ok()
        .flatten()
        .map(|v| v.cloned().collect())
        .unwrap_or_default()
}

/// The lines given for a repeated option, one per line (as the card keeps
/// them).
fn lines(m: &ArgMatches, name: &str) -> String {
    m.try_get_many::<String>(name)
        .ok()
        .flatten()
        .map(|v| v.cloned().collect::<Vec<_>>().join("\n"))
        .unwrap_or_default()
}

/// The Game rule the options say, as the window's card keeps it: the same
/// rule the window examines and renames with (`rom scan`, `rom fixdat`,
/// `rom rename-inside` and `rom rename` all go through it).
fn rule_json(m: &ArgMatches) -> Result<serde_json::Map<String, Value>, String> {
    let settings = renome_services::read_settings_file().unwrap_or(Value::Null);
    // A saved collection: its rule as the window keeps it, with where the
    // files go asked here.
    if let Some(c) = collection(m, &settings)? {
        let mut rule = c
            .step
            .get("rule")
            .and_then(Value::as_object)
            .cloned()
            .ok_or_else(|| t("romNoRule", &[]))?;
        destination(m, &mut rule)?;
        return Ok(rule);
    }
    let mut dats: Vec<String> = m
        .get_many::<PathBuf>("dat")
        .map(|v| v.map(|p| p.to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    if dats.is_empty() {
        // As the window does: the DAT of the library that alone knows the
        // files.
        dats.push(from_library(&settings, &roots(m, &settings)?)?);
    }
    let flag = |k: &str| {
        m.try_get_one::<bool>(k)
            .ok()
            .flatten()
            .copied()
            .unwrap_or(false)
    };
    let mut rule = serde_json::Map::new();
    rule.insert("type".into(), json!("rom"));
    rule.insert("dats".into(), json!(dats.join("\n")));
    rule.insert("ignore".into(), json!(lines(m, "ignore")));
    rule.insert("extensions".into(), json!(lines(m, "ext")));
    rule.insert("filter".into(), json!(lines(m, "filter")));
    rule.insert("fresh".into(), json!(flag("fresh")));
    rule.insert("gentle".into(), json!(flag("gentle")));
    rule.insert("showNodump".into(), json!(!flag("no-nodump")));
    rule.insert("untrim".into(), json!(!flag("no-untrim")));
    rule.insert("unswap".into(), json!(flag("unswap")));
    rule.insert("unheader".into(), json!(!flag("no-unheader")));
    if let Some(a) = arrangement(m) {
        rule.insert("arrangement".into(), json!(a));
    }
    rule.insert("sheets".into(), json!(sheet_folders(m).join("\n")));
    if let Some(n) = m.try_get_one::<String>("name").ok().flatten() {
        rule.insert("looseName".into(), json!(n));
    }
    if let Some(n) = m.try_get_one::<String>("archive-name").ok().flatten() {
        rule.insert("archiveName".into(), json!(n));
    }
    // The choice of the games, as the window's selection window makes it.
    rule.insert("oneGame".into(), json!(flag("one-game")));
    rule.insert("regions".into(), json!(lines(m, "region")));
    rule.insert("outsideRegions".into(), json!(flag("outside-regions")));
    rule.insert("onlyRegions".into(), json!(lines(m, "only-region")));
    rule.insert("languages".into(), json!(lines(m, "language")));
    let kinds: Vec<String> = m
        .try_get_many::<String>("leave-out")
        .ok()
        .flatten()
        .map(|v| v.map(|k| format!("{k}=never")).collect())
        .unwrap_or_default();
    rule.insert("kinds".into(), json!(kinds.join("\n")));
    if let Some(c) = m.try_get_one::<String>("criteria").ok().flatten() {
        rule.insert("criteria".into(), json!(c));
    }
    destination(m, &mut rule)?;
    // Nothing chosen here: the choice kept for this DAT (or the default
    // one), as the window brings it back when the DAT is picked.
    let chose = flag("one-game")
        || flag("outside-regions")
        || ["region", "only-region", "language", "leave-out", "criteria"]
            .iter()
            .any(|k| !lines(m, k).is_empty());
    if !chose
        && !flag("no-saved-choice")
        && let [one] = dats.as_slice()
        && let Some(d) = rom::inspect(&[PathBuf::from(one)])
            .into_iter()
            .find(|d| d.error.is_none())
    {
        romlib::put_choice(&mut rule, &romlib::recall_choice(&settings, &d));
    }
    Ok(rule)
}

/// Where the files go and what goes away, as asked here (on a rule of the
/// options or a collection's).
fn destination(m: &ArgMatches, rule: &mut serde_json::Map<String, Value>) -> Result<(), String> {
    let flag = |k: &str| {
        m.try_get_one::<bool>(k)
            .ok()
            .flatten()
            .copied()
            .unwrap_or(false)
    };
    if m.try_get_one::<PathBuf>("to").ok().flatten().is_some() {
        let folders = m
            .try_get_one::<String>("folders")
            .ok()
            .flatten()
            .cloned()
            .unwrap_or_default();
        if let Err(key) = rom::check_folders(&folders) {
            return Err(t(&key, &[("name", &folders)]));
        }
        rule.insert("folders".into(), json!(folders));
        rule.insert("byDat".into(), json!(flag("by-dat")));
    }
    if let Some(f) = m.try_get_one::<String>("pack").ok().flatten() {
        rule.insert("pack".into(), json!(true));
        let as_rule = match f.as_str() {
            "zip-zstd" => "zipZstd",
            "7z" => "sevenZ",
            "folders" => "folders",
            _ => "zip",
        };
        rule.insert("packAs".into(), json!(as_rule));
    }
    // What the rule takes away (copies, unknown files, versions outside the
    // selection, originals written again, old sheets): to this folder, or
    // to the trash.
    if let Some(q) = m.try_get_one::<PathBuf>("quarantine").ok().flatten() {
        rule.insert("quarantine".into(), json!(true));
        rule.insert("quarantineDir".into(), json!(q));
    }
    Ok(())
}

/// The saved collection `--collection` names, if any.
fn collection(m: &ArgMatches, settings: &Value) -> Result<Option<romlib::Collection>, String> {
    let Some(name) = m.try_get_one::<String>("collection").ok().flatten() else {
        return Ok(None);
    };
    romlib::collection_named(&romlib::collections(settings), name)
        .cloned()
        .map(Some)
        .ok_or_else(|| t("romNoCollection", &[("name", name)]))
}

/// The files and folders to examine: the ones given, else the folder of
/// the collection named.
fn roots(m: &ArgMatches, settings: &Value) -> Result<Vec<PathBuf>, String> {
    let given: Vec<PathBuf> = m
        .get_many::<PathBuf>("paths")
        .map(|v| v.cloned().collect())
        .unwrap_or_default();
    if !given.is_empty() {
        return Ok(given);
    }
    match collection(m, settings)? {
        Some(c) if !c.folder.is_empty() => Ok(vec![PathBuf::from(c.folder)]),
        _ => Err(t("romNeedDat", &[])),
    }
}

/// The DAT of the library that alone knows the files (as the window picks
/// it); otherwise why none was taken, with the ones to choose from.
fn from_library(settings: &Value, roots: &[PathBuf]) -> Result<String, String> {
    let dats: Vec<PathBuf> = romlib::library(settings)
        .into_iter()
        .filter(|d| d.error.is_none())
        .map(|d| PathBuf::from(d.path))
        .collect();
    if dats.is_empty() {
        return Err(t("romNeedDat", &[]));
    }
    let store = renome_services::rom_hashes();
    let Some(r) = rom::library::recognize(
        &dats,
        roots,
        &store,
        &mut |_, _| {},
        &crate::stop::requested,
    ) else {
        return Err(t("romStopped", &[]));
    };
    if let Some(one) = romlib::alone(&r) {
        out::note(&t(
            "romLibraryPicked",
            &[("path", &out::path(std::path::Path::new(one)))],
        ));
        return Ok(one.to_string());
    }
    let list = r
        .candidates
        .iter()
        .map(|c| format!("\n  {}", out::path(std::path::Path::new(c))))
        .collect::<String>();
    Err(match r.verdict {
        rom::library::Verdict::Choose => t("romLibraryChoose", &[("list", &list)]),
        rom::library::Verdict::Mixed => t("romLibraryMixed", &[("list", &list)]),
        _ => t("romLibraryNone", &[]),
    })
}

/// [`rule_json`] made whole (every option the card has, at its default
/// when not given) and read as the core's rule, with the program's own
/// sheet library when no sheets are named (as the window does).
fn rule_of(m: &ArgMatches) -> Result<renome_core::rules::Rule, String> {
    let full = renome_core::catalog::complete_rule(rule_json(m)?, crate::text::lang())
        .ok_or_else(|| t("romNoRule", &[]))?;
    let rule = serde_json::from_value(Value::Object(full)).map_err(|e| e.to_string())?;
    Ok(renome_services::romlib::with_library_sheets(rule))
}

/// Where `rom scan` shows the files going (`--to`), when asked.
fn dest_of(m: &ArgMatches) -> Option<Dest> {
    let dir = m.try_get_one::<PathBuf>("to").ok().flatten()?;
    let flag = |k: &str| {
        m.try_get_one::<bool>(k)
            .ok()
            .flatten()
            .copied()
            .unwrap_or(false)
    };
    Some(Dest {
        dir: dir.clone(),
        copy: flag("copy"),
        by_dat: flag("by-dat"),
        folders: m
            .try_get_one::<String>("folders")
            .ok()
            .flatten()
            .cloned()
            .unwrap_or_default(),
    })
}

fn load(m: &ArgMatches) -> Result<Vec<Dat>, String> {
    let paths: Vec<PathBuf> = m
        .get_many::<PathBuf>("dat")
        .map(|v| v.cloned().collect())
        .unwrap_or_default();
    if paths.is_empty() {
        return Err(t("romNeedDat", &[]));
    }
    let mut loaded = rom::load(&paths);
    let terms = many(m, "filter")
        .into_iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join("\n");
    let filter = rom::Filter::parse(&terms).map_err(|e| t(&e, &[]))?;
    for d in &mut loaded.dats {
        filter.apply(d);
    }
    for (path, why) in &loaded.errors {
        out::error(&format!("{}: {}", out::path(path), t(why, &[])));
    }
    if loaded.dats.is_empty() {
        return Err(t("romNoDatLoaded", &[]));
    }
    Ok(loaded.dats)
}

/// Runs the scan of the rule the options make ([`rule_of`]), with progress
/// on stderr when a person is watching: the rule and what it found.
fn run(m: &ArgMatches) -> Result<Option<(renome_core::rules::Rule, Report)>, String> {
    let rule = rule_of(m)?;
    let roots = roots(
        m,
        &renome_services::read_settings_file().unwrap_or(Value::Null),
    )?;
    let threads = m.get_one::<usize>("threads").copied().unwrap_or(0);
    let dest = dest_of(m);
    let store = renome_services::rom_hashes();
    let mut progress = |done: u64, total: u64| {
        if out::live() && total > 0 {
            eprint!("\r{}   ", t("romScanning", &[("p", &(done * 100 / total))]));
            if done == total {
                eprintln!();
            }
        }
    };
    let report = rom::scan_files_with(
        &rule,
        &roots,
        &|o| {
            o.threads = threads;
            o.dest = dest.clone();
        },
        &store,
        &mut progress,
        &crate::stop::requested,
    )
    .map_err(|e| t(&e, &[]))?;
    Ok(report.map(|r| (rule, r)))
}

/// An exam of a collection's own folder is kept with it, as the window
/// keeps it (`romlib::note_exam`).
fn note_collection(m: &ArgMatches, report: &Report) -> Result<(), String> {
    let mut settings = renome_services::read_settings_file().unwrap_or(Value::Null);
    let Some(c) = collection(m, &settings)? else {
        return Ok(());
    };
    let dats = c
        .step
        .pointer("/rule/dats")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let Some(d) = rom::inspect(&[PathBuf::from(dats.trim())])
        .into_iter()
        .find(|d| d.error.is_none())
    else {
        return Ok(());
    };
    let files: Vec<PathBuf> = rom::scan::walk(&roots(m, &settings)?)
        .into_iter()
        .map(|(p, _)| p)
        .collect();
    if romlib::note_exam(
        &mut settings,
        &c.id,
        c.step.clone(),
        &d,
        &files,
        &report.totals,
    ) {
        renome_services::write_settings_file(&settings)?;
    }
    Ok(())
}

/// Which verdicts `--show` asks for: (complete, partial, absent).
fn shown(m: &ArgMatches) -> Result<(bool, bool, bool), String> {
    let list = m
        .get_one::<String>("show")
        .map(String::as_str)
        .unwrap_or("partial");
    let mut s = (false, false, false);
    for w in list.split(',').map(str::trim).filter(|w| !w.is_empty()) {
        match w {
            "complete" => s.0 = true,
            "partial" => s.1 = true,
            "absent" => s.2 = true,
            "all" => s = (true, true, true),
            _ => return Err(t("romBadShow", &[("name", &w)])),
        }
    }
    Ok(s)
}

fn scan(m: &ArgMatches) -> Result<Exit, String> {
    let show = shown(m)?;
    let Some((_, report)) = run(m)? else {
        out::note(&t("romStopped", &[]));
        return Ok(Exit::Stopped);
    };
    note_collection(m, &report)?;
    if let Some(which) = m.get_one::<String>("list") {
        let d = m.get_flag("description");
        let mut bytes = Vec::new();
        report
            .write_list(which == "present", d, &mut bytes)
            .map_err(|e| e.to_string())?;
        let text = String::from_utf8_lossy(&bytes);
        if out::json() {
            let lines: Vec<&str> = text.lines().collect();
            println!("{}", json!(lines));
        } else {
            print!("{text}");
        }
        return Ok(Exit::Done);
    }
    // The report as the window's export writes it: games as blocks, the
    // files by folder (text), one row per file (CSV), or as it is (JSON).
    let format = match m.get_one::<String>("format") {
        Some(f) => Format::from_name(f).ok_or_else(|| t("romBadFormat", &[("name", f)]))?,
        None if out::json() => Format::Json,
        None => Format::Txt,
    };
    let label = |k: &str| t(k, &[]);
    let mut quiet = |_: usize, _: usize| {};
    match m.get_one::<PathBuf>("output") {
        // To a file, all of it, a DAT at a time.
        Some(path) => {
            let file =
                std::fs::File::create(path).map_err(|e| format!("{}: {e}", out::path(path)))?;
            let mut w = std::io::BufWriter::new(file);
            rom::export_to(&report, format, show, &label, &mut w, &mut quiet)
                .map_err(|e| format!("{}: {e}", out::path(path)))?;
            out::note(&t("romExported", &[]));
        }
        // On the screen, the first games: a collection can have hundreds
        // of thousands. JSON and CSV are for programs: all of it, as a
        // cut list would be taken for the whole.
        None => {
            let max = matches!(format, Format::Txt).then_some(SCREEN_GAMES);
            let mut cap = rom::Cap::of(max);
            let stdout = std::io::stdout();
            let mut w = std::io::BufWriter::new(stdout.lock());
            rom::export_capped(&report, format, show, &label, &mut w, &mut quiet, &mut cap)
                .map_err(|e| e.to_string())?;
            drop(w);
            if cap.omitted > 0 {
                out::note(&t(
                    "romCapped",
                    &[("shown", &SCREEN_GAMES), ("omitted", &cap.omitted)],
                ));
            }
        }
    }
    Ok(Exit::Done)
}

/// The most games the report writes on the screen (all go to a file).
const SCREEN_GAMES: usize = 500;

/// `rom rename`: the Game rule made of the options given, run by the same
/// flow as `apply` (and the window), so a rename here also strips the
/// headers, completes trimmed ROMs, rewrites the archives (names inside,
/// files no DAT knows) and packs, as the rule says.
fn rename(m: &ArgMatches) -> Result<Exit, String> {
    let rule = rule_json(m)?;
    let to = m.get_one::<PathBuf>("to");
    let steps = json!([{ "enabled": true, "rule": rule }]);
    // Handed over as a rules file, as `apply --rules` reads it.
    let file =
        std::env::temp_dir().join(format!("renome-cli-rom-rename-{}.json", std::process::id()));
    std::fs::write(&file, steps.to_string()).map_err(|e| format!("{}: {e}", out::path(&file)))?;
    let mut argv: Vec<std::ffi::OsString> = vec!["renome-cli".into(), "apply".into()];
    let settings = renome_services::read_settings_file().unwrap_or(Value::Null);
    argv.extend(
        roots(m, &settings)?
            .into_iter()
            .map(PathBuf::into_os_string),
    );
    argv.push("--rules".into());
    argv.push(file.clone().into_os_string());
    if let Some(dir) = to {
        argv.push("--to".into());
        argv.push(dir.clone().into_os_string());
        if m.get_flag("copy") {
            argv.push("--copy".into());
        }
    }
    if m.get_flag("yes") {
        argv.push("--yes".into());
    }
    let parsed = crate::cli().try_get_matches_from(&argv);
    let result = match parsed {
        Ok(all) => match all.subcommand() {
            Some(("apply", am)) => crate::run::preview_or_apply(
                am,
                renome_services::read_settings_file().as_ref(),
                true,
            ),
            _ => Err(t("romBatchNoAction", &[])),
        },
        Err(e) => Err(e.to_string()),
    };
    let _ = std::fs::remove_file(&file);
    result
}

/// `rom fixdat`: scans, then writes a DAT of what was not found for each
/// DAT that has something missing.
fn fixdat(m: &ArgMatches) -> Result<Exit, String> {
    let Some((rule, report)) = run(m)? else {
        out::note(&t("romStopped", &[]));
        return Ok(Exit::Stopped);
    };
    let fixes = rom::fixdats_for(&rule, &report).map_err(|e| t(&e, &[]))?;
    if fixes.is_empty() {
        if out::json() {
            println!("{}", json!({ "written": [] }));
        } else {
            out::note(&t("romFixdatNone", &[]));
        }
        return Ok(Exit::Done);
    }
    let dir = m
        .get_one::<PathBuf>("output")
        .cloned()
        .unwrap_or_else(|| std::path::absolute(".").unwrap_or_else(|_| PathBuf::from(".")));
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", out::path(&dir)))?;
    let mut written = Vec::new();
    for (path, games) in rom::write_fixdats(&fixes, &dir)? {
        if !out::json() {
            out::note(&t(
                "romFixdatWritten",
                &[("path", &out::path(&path)), ("games", &games)],
            ));
        }
        written.push(json!({ "path": path, "games": games }));
    }
    if out::json() {
        println!("{}", json!({ "written": written }));
    }
    Ok(Exit::Done)
}

/// `rom library`: the program's DAT library, as the window keeps it (the
/// same options file and folder).
fn library(m: &ArgMatches) -> Result<Exit, String> {
    let mut settings = renome_services::read_settings_file().unwrap_or(Value::Null);
    let given = |m: &ArgMatches| -> Vec<PathBuf> {
        m.get_many::<PathBuf>("paths")
            .map(|v| v.cloned().collect())
            .unwrap_or_default()
    };
    match m.subcommand() {
        Some(("add", a)) => {
            let r =
                romlib::add_to_library(&mut settings, &mut [], &given(a), a.get_flag("keep-all"));
            renome_services::write_settings_file(&settings)?;
            if out::json() {
                println!("{}", json!(r));
            } else {
                out::note(&t(
                    "romLibraryAdded",
                    &[
                        ("added", &r.added),
                        ("replaced", &r.replaced),
                        ("skipped", &r.skipped),
                        ("older", &r.older),
                    ],
                ));
            }
            Ok(Exit::Done)
        }
        Some(("remove", a)) => {
            let all = romlib::library(&settings);
            let mut code = Exit::Done;
            for p in given(a) {
                let path = p.to_string_lossy();
                match all.iter().find(|d| d.path == path) {
                    Some(d) => {
                        let now = romlib::library(&settings);
                        romlib::remove_from_library(&mut settings, d, &now);
                        out::note(&t("romLibraryRemoved", &[("path", &out::path(&p))]));
                    }
                    None => {
                        out::error(&t("romLibraryNotIn", &[("path", &out::path(&p))]));
                        code = Exit::Failed;
                    }
                }
            }
            renome_services::write_settings_file(&settings)?;
            Ok(code)
        }
        _ => {
            let all = romlib::library(&settings);
            if out::json() {
                println!("{}", json!(all));
            } else if all.is_empty() {
                out::note(&t("romLibraryEmpty", &[]));
            } else {
                for d in &all {
                    match &d.error {
                        Some(e) => println!(
                            "{}  ({})",
                            out::path(std::path::Path::new(&d.path)),
                            t(e, &[])
                        ),
                        None => println!(
                            "{} ({})  {}",
                            d.name,
                            d.games,
                            out::path(std::path::Path::new(&d.path))
                        ),
                    }
                }
            }
            Ok(Exit::Done)
        }
    }
}

/// `rom collections`: the collections saved in the window.
fn collections() -> Result<Exit, String> {
    let settings = renome_services::read_settings_file().unwrap_or(Value::Null);
    let all = romlib::collections(&settings);
    if out::json() {
        println!("{}", json!(all));
        return Ok(Exit::Done);
    }
    if all.is_empty() {
        out::note(&t("romCollectionsNone", &[]));
    }
    for c in &all {
        println!(
            "{}",
            t(
                "romCollectionLine",
                &[
                    ("name", &c.name),
                    ("dat", &c.dat_name),
                    ("folder", &c.folder)
                ]
            )
        );
        if let Some(e) = &c.exam {
            println!(
                "{}",
                t(
                    "romCollectionExam",
                    &[
                        ("date", &e.date.get(..10).unwrap_or(&e.date)),
                        ("complete", &e.complete),
                        ("games", &e.games),
                        ("partial", &e.partial),
                        ("unknown", &e.unknown),
                    ]
                )
            );
        }
    }
    Ok(Exit::Done)
}

/// `rom mkdat`: a DAT from a folder.
fn mkdat(m: &ArgMatches) -> Result<Exit, String> {
    let folder = m
        .get_one::<PathBuf>("folder")
        .ok_or_else(|| t("romNeedDat", &[]))?;
    let output = m
        .get_one::<PathBuf>("output")
        .ok_or_else(|| t("romNeedDat", &[]))?;
    let mode = match m.get_one::<String>("mode").map(String::as_str) {
        Some("folders") => rom::Mode::Folders,
        Some("whole") => rom::Mode::Whole,
        Some("auto") | None => rom::Mode::Auto,
        Some(other) => return Err(t("romBadMode", &[("name", &other)])),
    };
    let text = |k: &str| m.get_one::<String>(k).cloned().unwrap_or_default();
    let inherit = match m.get_one::<PathBuf>("inherit") {
        Some(p) => {
            Some(rom::dat::read(p).map_err(|e| format!("{}: {}", out::path(p), t(&e, &[])))?)
        }
        None => None,
    };
    let o = rom::FolderOptions {
        name: text("name"),
        description: text("description"),
        version: text("version"),
        author: text("author"),
        url: text("url"),
        mode,
        md5: !m.get_flag("no-md5"),
        sha1: !m.get_flag("no-sha1"),
        lowercase: m.get_flag("lowercase"),
        clones_from_folders: m.get_flag("clones"),
        ignore: many(m, "ignore").into_iter().cloned().collect(),
        threads: m.get_one::<usize>("threads").copied().unwrap_or(0),
        inherit,
    };
    let store = renome_services::rom_hashes();
    let mut progress = |done: u64, total: u64| {
        if out::live() && total > 0 {
            eprint!("\r{}   ", t("romScanning", &[("p", &(done * 100 / total))]));
            if done == total {
                eprintln!();
            }
        }
    };
    let Some(dat) = rom::from_folder(folder, &o, &store, &mut progress, &crate::stop::requested)
        .map_err(|e| t(&e, &[]))?
    else {
        out::note(&t("romStopped", &[]));
        return Ok(Exit::Stopped);
    };
    rom::datmake::write(&dat, output).map_err(|e| format!("{}: {e}", out::path(output)))?;
    let files: usize = dat.entries.iter().map(|e| e.items.len()).sum();
    if out::json() {
        println!(
            "{}",
            json!({ "path": output, "games": dat.entries.len(), "files": files })
        );
    } else {
        out::note(&t(
            "romDatWritten",
            &[
                ("path", &out::path(output)),
                ("games", &dat.entries.len()),
                ("files", &files),
            ],
        ));
    }
    Ok(Exit::Done)
}

/// `rom diff`: what changed between two versions of a DAT.
fn diff(m: &ArgMatches) -> Result<Exit, String> {
    let read = |k: &str| -> Result<Dat, String> {
        let p = m
            .get_one::<PathBuf>(k)
            .ok_or_else(|| t("romNeedDat", &[]))?;
        rom::dat::read(p).map_err(|e| format!("{}: {}", out::path(p), t(&e, &[])))
    };
    let d = rom::diff(&read("old")?, &read("new")?);
    if out::json() {
        println!("{}", serde_json::to_string(&d).map_err(|e| e.to_string())?);
    } else {
        print!("{}", d.to_text(&|k| t(k, &[])));
    }
    Ok(Exit::Done)
}

/// `rom rebuild`: the plan, then (after asking) the sets.
fn rebuild(m: &ArgMatches) -> Result<Exit, String> {
    use rom::rebuild::{self, Action, Mode, Output};
    let mode = match m.get_one::<String>("mode").map(String::as_str) {
        Some("merged") => Mode::Merged,
        Some("non-merged") => Mode::NonMerged,
        Some("standalone") => Mode::Standalone,
        Some("split") | None => Mode::Split,
        Some(other) => return Err(t("romRebuildBadMode", &[("name", &other)])),
    };
    let output = match m.get_one::<String>("format").map(String::as_str) {
        Some("folders") => Output::Folders,
        Some("loose") => Output::Loose,
        Some("7z") => Output::SevenZ,
        Some("zip-zstd") => Output::ZipZstd,
        _ => Output::Zip,
    };
    let o = rebuild::Options {
        dest: m.get_one::<PathBuf>("to").cloned().unwrap_or_default(),
        mode,
        output,
        by_dat: m.get_flag("by-dat"),
        partial: m.get_flag("partial"),
        quarantine: m.get_one::<PathBuf>("quarantine").cloned(),
        // The files moved to the quarantine keep the folders they were in
        // below the paths given.
        quarantine_roots: m
            .get_many::<PathBuf>("paths")
            .map(|v| v.cloned().collect())
            .unwrap_or_default(),
        link: match m.get_one::<String>("link").map(String::as_str) {
            Some("hard") => rebuild::Link::Hard,
            Some("soft") => rebuild::Link::Soft,
            _ => rebuild::Link::Copy,
        },
        replaced: m.get_one::<PathBuf>("replaced").cloned(),
        discard: false,
        ignore: many(m, "ignore").into_iter().cloned().collect(),
        extensions: many(m, "ext").into_iter().cloned().collect(),
        threads: m.get_one::<usize>("threads").copied().unwrap_or(0),
        fresh: m.get_flag("fresh"),
        gentle: m.get_flag("gentle"),
    };
    let dats = load(m)?;
    let roots: Vec<PathBuf> = m
        .get_many::<PathBuf>("paths")
        .map(|v| v.cloned().collect())
        .unwrap_or_default();
    let store = renome_services::rom_hashes();
    let mut progress = |done: u64, total: u64| {
        if out::live() && total > 0 {
            eprint!("\r{}   ", t("romScanning", &[("p", &(done * 100 / total))]));
            if done == total {
                eprintln!();
            }
        }
    };
    let Some(plan) = rebuild::plan(
        &dats,
        &roots,
        &o,
        &store,
        &mut progress,
        &crate::stop::requested,
    )
    .map_err(|e| t(&e, &[]))?
    else {
        out::note(&t("romStopped", &[]));
        return Ok(Exit::Stopped);
    };
    let todo = plan
        .games
        .iter()
        .filter(|g| g.action != Action::Same)
        .count();
    if !out::json() {
        for g in plan.games.iter().filter(|g| g.action != Action::Same) {
            let mark = if g.action == Action::Replace {
                "~"
            } else {
                "+"
            };
            let miss = if g.missing.is_empty() {
                String::new()
            } else {
                format!(" ({} ?)", g.missing.len())
            };
            println!("  {mark} {}{miss}", out::path(&g.target));
        }
        for c in &plan.conflicts {
            out::error(&format!("{} / {}: {} {}", c.dat, c.game, c.why, c.item));
        }
        out::note(&t(
            "romRebuildPlan",
            &[
                ("n", &todo),
                ("replaced", &plan.totals.replaced),
                ("same", &plan.totals.same),
                ("partial", &plan.totals.partial),
                ("absent", &plan.totals.absent),
                ("disks", &plan.totals.disks),
                ("conflicts", &plan.totals.conflicts),
            ],
        ));
    }
    if todo == 0 {
        if out::json() {
            println!("{}", json!({ "made": 0, "plan": plan }));
        } else {
            out::note(&t("romRebuildNothing", &[]));
        }
        return Ok(Exit::Done);
    }
    if !m.get_flag("yes") {
        if out::json() {
            println!("{}", json!({ "plan": plan }));
            return Ok(Exit::Done);
        }
        if !std::io::stdin().is_terminal() {
            return Err(t("needYes", &[]));
        }
        if !crate::run::ask(&format!("{} [s/N] ", t("romRebuildAsk", &[("n", &todo)]))) {
            return Ok(Exit::Done);
        }
    }
    let _lock = renome_services::RenameLock::take(|| out::note(&t("waitingWindow", &[])))?;
    let history = renome_core::History::new(renome_services::history_dir());
    let bytes = |done: u64, total: u64| {
        if out::live() && total > 0 {
            eprint!("\r{}%", done * 100 / total);
        }
    };
    let hooks = renome_core::apply::Hooks {
        progress: &bytes,
        stop: &crate::stop::requested,
    };
    let done = rebuild::run(&plan, &o, &history, &hooks, &crate::stop::requested);
    if out::json() {
        let errors: Vec<_> = done
            .errors
            .iter()
            .map(|(p, e)| json!({ "path": p, "error": e }))
            .collect();
        println!(
            "{}",
            json!({ "made": done.made, "replaced": done.replaced, "moved": done.moved, "historyId": done.history_id, "errors": errors })
        );
    } else {
        out::note(&out::green(&t(
            "romRebuildDone",
            &[
                ("made", &done.made),
                ("replaced", &done.replaced),
                ("moved", &done.moved),
            ],
        )));
        for (p, e) in &done.errors {
            out::error(&format!("{}: {}", out::path(p), t(e, &[])));
        }
    }
    if done.stopped || crate::stop::requested() {
        return Ok(Exit::Stopped);
    }
    Ok(if done.errors.is_empty() {
        Exit::Done
    } else {
        Exit::Failed
    })
}

/// `rom verify`: finds files that changed with no change of size or date.
/// The command line of one profile of a batch file: the action, the
/// options (the long names, without the dashes) and the positional paths.
fn profile_args(p: &serde_json::Map<String, serde_json::Value>) -> Result<Vec<String>, String> {
    use serde_json::Value;
    let bad = |k: &str| t("romBatchBadKey", &[("key", &k)]);
    let action = p
        .get("action")
        .and_then(Value::as_str)
        .filter(|a| {
            [
                "scan",
                "rename",
                "rebuild",
                "fixdat",
                "convert",
                "empty-quarantine",
            ]
            .contains(a)
        })
        .ok_or_else(|| t("romBatchNoAction", &[]))?;
    let text = |v: &Value, k: &str| match v {
        Value::String(s) => Ok(s.clone()),
        Value::Number(n) => Ok(n.to_string()),
        _ => Err(bad(k)),
    };
    let mut args = vec!["rom".to_string(), action.to_string()];
    let mut positional: Vec<String> = Vec::new();
    for (k, v) in p {
        if k == "action" || k == "name" {
            continue;
        }
        if k == "paths" || k == "dir" {
            match v {
                Value::Array(a) => {
                    for x in a {
                        positional.push(text(x, k)?);
                    }
                }
                x => positional.push(text(x, k)?),
            }
            continue;
        }
        let flag = format!("--{k}");
        match v {
            Value::Bool(true) => args.push(flag),
            Value::Bool(false) | Value::Null => {}
            Value::Array(a) => {
                for x in a {
                    args.push(flag.clone());
                    args.push(text(x, k)?);
                }
            }
            x => {
                args.push(flag);
                args.push(text(x, k)?);
            }
        }
    }
    // A value that starts with a dash is still a value.
    if !positional.is_empty() {
        args.push("--".to_string());
        args.extend(positional);
    }
    Ok(args)
}

/// Runs the profiles of a JSON file one after the other (each is what
/// one `rom` command would do; see the manual).
fn batch(m: &ArgMatches) -> Result<Exit, String> {
    let file = m.get_one::<PathBuf>("file").cloned().unwrap_or_default();
    let only: Vec<&String> = many(m, "only");
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", out::path(&file)))?;
    let list: Vec<serde_json::Value> =
        serde_json::from_str(&text).map_err(|_| t("romBatchBadFile", &[]))?;
    let mut worst = Exit::Done;
    let mut ran = 0usize;
    for (n, p) in list.iter().enumerate() {
        let Some(p) = p.as_object() else {
            return Err(t("romBatchBadFile", &[]));
        };
        let name = p
            .get("name")
            .and_then(|v| v.as_str())
            .map_or_else(|| (n + 1).to_string(), String::from);
        if !only.is_empty() && !only.iter().any(|o| **o == name) {
            continue;
        }
        let mut argv = vec!["renome-cli".to_string()];
        argv.extend(profile_args(p).map_err(|e| format!("{name}: {e}"))?);
        out::note(&t("romBatchRunning", &[("name", &name), ("n", &(n + 1))]));
        let matches = crate::cli()
            .try_get_matches_from(&argv)
            .map_err(|e| format!("{name}: {e}"))?;
        let Some(("rom", rm)) = matches.subcommand() else {
            return Err(t("romBatchNoAction", &[]));
        };
        ran += 1;
        match command(rm) {
            Ok(Exit::Done) => {}
            Ok(Exit::Stopped) => return Ok(Exit::Stopped),
            Ok(e) => {
                if matches!(worst, Exit::Done) {
                    worst = e;
                }
            }
            Err(e) => {
                out::error(&format!("{name}: {e}"));
                if matches!(worst, Exit::Done) {
                    worst = Exit::Failed;
                }
                if m.get_flag("stop-on-error") {
                    return Ok(worst);
                }
            }
        }
    }
    if ran == 0 {
        return Err(t("romBatchNone", &[]));
    }
    out::note(&t("romBatchDone", &[("n", &ran)]));
    Ok(worst)
}

/// `rom patch --patch FILES ROMS`: patched copies of ROMs (IPS, UPS, BPS, PPF, xdelta)
/// beside the originals, which are never touched (the work is
/// `renome_services::patch`).
fn patch(m: &ArgMatches) -> Result<Exit, String> {
    let roms: Vec<PathBuf> = m
        .get_many::<PathBuf>("paths")
        .map(|v| v.cloned().collect())
        .unwrap_or_default();
    let patches: Vec<PathBuf> = m
        .get_many::<PathBuf>("patch")
        .map(|v| v.cloned().collect())
        .unwrap_or_default();
    // One ROM: the patches go on it one after the other.
    let [rom] = roms.as_slice() else {
        return Err(t("patchOneRom", &[]));
    };
    let out_dir = m.get_one::<PathBuf>("out-dir").cloned();
    let _lock = renome_services::RenameLock::take(|| out::note(&t("waitingWindow", &[])))?;
    let history = renome_core::History::new(renome_services::history_dir());
    let fix = !m.get_flag("no-fix");
    let done = renome_services::patch::run(
        rom,
        &patches,
        out_dir.as_deref(),
        fix,
        m.get_one::<String>("inside").map(String::as_str),
        &history,
    );
    if out::json() {
        println!(
            "{}",
            serde_json::to_string(&done).map_err(|e| e.to_string())?
        );
    } else {
        for i in &done.items {
            if i.ok {
                println!("{}: {}", out::path(&i.path), t("patchMade", &[]));
                for f in &i.fixed {
                    println!("    {}: {f}", t("patchFixed", &[]));
                }
                for n in &i.notes {
                    match n.split_once(": ") {
                        Some((key, name)) => println!("    {name}: {}", t(key, &[])),
                        None => println!("    {}", t(n, &[])),
                    }
                }
            } else {
                let (key, detail) = i.text.split_once(": ").unwrap_or((&i.text, ""));
                let detail = if detail.is_empty() {
                    String::new()
                } else {
                    format!(": {detail}")
                };
                out::error(&format!("{}: {}{detail}", out::path(&i.path), t(key, &[])));
            }
        }
    }
    Ok(if done.items.iter().any(|i| !i.ok) {
        Exit::Failed
    } else {
        Exit::Done
    })
}

/// `rom adjust untrim|trim|n64|strip-header|add-header PATHS`: ROM files
/// changed one by one, the new files beside the originals (or in
/// `--out-dir`, or in their place with `--replace`); the work is
/// `renome_services::adjust`.
fn adjust(m: &ArgMatches) -> Result<Exit, String> {
    use rom::adjust::{Action, Header, Order};
    let Some((name, a)) = m.subcommand() else {
        return Ok(Exit::Usage);
    };
    let text = |k: &str| a.get_one::<String>(k).map(String::as_str);
    let action = match name {
        "untrim" => Action::Untrim {
            fill: match text("fill") {
                Some("00") => Some(0),
                Some("ff") => Some(0xFF),
                _ => None,
            },
        },
        "trim" => Action::Trim,
        "n64" => Action::N64 {
            to: match text("to") {
                Some("v64") => Order::V64,
                Some("n64") => Order::N64,
                _ => Order::Z64,
            },
        },
        "strip-header" => Action::Strip,
        "add-header" => Action::Insert {
            header: match (
                a.get_one::<PathBuf>("from"),
                a.get_one::<PathBuf>("nes-db"),
                text("kind"),
            ) {
                (Some(f), _, _) => Header::From(f.clone()),
                (None, Some(db), _) => Header::NesDb(db.clone()),
                (None, None, Some("lynx")) => Header::Lynx,
                (None, None, Some("fds")) => Header::Fds,
                _ => Header::Snes,
            },
        },
        _ => return Ok(Exit::Usage),
    };
    let inputs: Vec<PathBuf> = a
        .get_many::<PathBuf>("paths")
        .map(|v| v.cloned().collect())
        .unwrap_or_default();
    let out_dir = a.get_one::<PathBuf>("out-dir").cloned();
    let _lock = renome_services::RenameLock::take(|| out::note(&t("waitingWindow", &[])))?;
    let history = renome_core::History::new(renome_services::history_dir());
    let progress = |done: u64, total: u64| {
        if out::live() && total > 0 {
            eprint!("\r{}   ", t("romScanning", &[("p", &(done * 100 / total))]));
            if done == total {
                eprintln!();
            }
        }
    };
    let done = renome_services::adjust::run(
        &inputs,
        &action,
        out_dir.as_deref(),
        a.get_flag("replace"),
        &history,
        &progress,
        &crate::stop::requested,
    );
    if out::json() {
        println!(
            "{}",
            serde_json::to_string(&done).map_err(|e| e.to_string())?
        );
    } else {
        for i in &done.items {
            if i.ok {
                println!("{}: {}", out::path(&i.path), t("romAdjustMadeOne", &[]));
            } else {
                let (key, detail) = i.text.split_once(": ").unwrap_or((&i.text, ""));
                out::error(&format!("{}: {} {detail}", out::path(&i.from), t(key, &[])));
            }
        }
        out::note(&t("romAdjustDone", &[("n", &done.made)]));
        if done.replaced > 0 {
            out::note(&t("romAdjustReplacedN", &[("n", &done.replaced)]));
        }
    }
    Ok(if done.stopped {
        Exit::Stopped
    } else if done.items.iter().any(|i| !i.ok) {
        Exit::Failed
    } else {
        Exit::Done
    })
}

/// `rom playlist PATHS`: `.m3u` playlists for games with several discs
/// (the work is `renome_services::playlist`).
fn playlist(m: &ArgMatches) -> Result<Exit, String> {
    let inputs: Vec<PathBuf> = m
        .get_many::<PathBuf>("paths")
        .map(|v| v.cloned().collect())
        .unwrap_or_default();
    let _lock = renome_services::RenameLock::take(|| out::note(&t("waitingWindow", &[])))?;
    let history = renome_core::History::new(renome_services::history_dir());
    let done = renome_services::playlist::run(&inputs, &history);
    if out::json() {
        println!(
            "{}",
            serde_json::to_string(&done).map_err(|e| e.to_string())?
        );
    } else {
        for i in &done.items {
            match i.state {
                "made" => println!("{}: {}", out::path(&i.path), t("playlistMade", &[])),
                "same" => println!("{}: {}", out::path(&i.path), t("playlistSame", &[])),
                "differs" => println!("{}: {}", out::path(&i.path), t("playlistDiffers", &[])),
                _ => {
                    let (key, detail) = i.text.split_once(": ").unwrap_or((&i.text, ""));
                    out::error(&format!("{}: {} {detail}", out::path(&i.path), t(key, &[])))
                }
            }
        }
        if done.items.is_empty() {
            out::note(&t("playlistNone", &[]));
        }
    }
    Ok(if done.items.iter().any(|i| i.state == "error") {
        Exit::Failed
    } else {
        Exit::Done
    })
}

/// `rom chd create|verify|extract|info|recompress`: CHD disk images, with
/// the chdman the program carries (the work is `renome_services::chd`).
fn chd(m: &ArgMatches) -> Result<Exit, String> {
    use renome_services::chd as svc;
    let Some((name, a)) = m.subcommand() else {
        return Ok(Exit::Usage);
    };
    let Some(action) = svc::Action::parse(name) else {
        return Ok(Exit::Usage);
    };
    let req = svc::Request {
        action,
        inputs: a
            .get_many::<PathBuf>("paths")
            .map(|v| v.cloned().collect())
            .unwrap_or_default(),
        out_dir: a.try_get_one::<PathBuf>("out-dir").ok().flatten().cloned(),
        codecs: a.try_get_one::<String>("codecs").ok().flatten().cloned(),
        kind: a
            .try_get_one::<String>("kind")
            .ok()
            .flatten()
            .and_then(|k| rom::chdtool::Kind::from_name(k)),
        put_away: a
            .try_get_one::<bool>("put-away")
            .ok()
            .flatten()
            .copied()
            .unwrap_or(false),
    };
    let _lock = if action.writes() {
        Some(renome_services::RenameLock::take(|| {
            out::note(&t("waitingWindow", &[]))
        })?)
    } else {
        None
    };
    let history = renome_core::History::new(renome_services::history_dir());
    let mut progress = |done: u64, total: u64| {
        if out::live() && total > 0 {
            eprint!("\r{}%   ", done * 100 / total);
        }
    };
    let done =
        svc::run(&req, &history, &mut progress, &crate::stop::requested).map_err(|e| t(&e, &[]))?;
    if out::live() {
        eprintln!();
    }
    let mut failed = 0usize;
    for i in &done.items {
        if i.damaged {
            failed += 1;
            if !out::json() {
                println!(
                    "{}: {}",
                    out::path(&i.path),
                    out::red(&t("chdDamaged", &[]))
                );
            }
        } else if i.ok {
            if !out::json() {
                println!("{}: {}", out::path(&i.path), i.text);
            }
        } else {
            failed += 1;
            if !out::json() {
                let (key, detail) = i.text.split_once(": ").unwrap_or((&i.text, ""));
                let text = if detail.is_empty() {
                    t(key, &[])
                } else {
                    format!("{}: {detail}", t(key, &[]))
                };
                out::error(&format!("{}: {text}", out::path(&i.path)));
            }
        }
    }
    if out::json() {
        println!(
            "{}",
            serde_json::to_string(&done).map_err(|e| e.to_string())?
        );
    }
    if done.stopped {
        out::note(&t("romStopped", &[]));
        return Ok(Exit::Stopped);
    }
    Ok(if failed == 0 {
        Exit::Done
    } else {
        Exit::Failed
    })
}

/// Whether a file is an archive that can be written again.
fn is_archive(p: &std::path::Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("zip") || e.eq_ignore_ascii_case("7z"))
}

/// `rom rename-inside`: the files inside archives get the names of the DAT.
fn rename_inside(m: &ArgMatches) -> Result<Exit, String> {
    use rom::rebuild;
    let Some((_, report)) = run(m)? else {
        out::note(&t("romStopped", &[]));
        return Ok(Exit::Stopped);
    };
    let mut fixes: Vec<(PathBuf, Vec<(String, String)>)> = report
        .files
        .iter()
        .filter(|(p, r)| !r.inside.is_empty() || (!r.sheets.is_empty() && is_archive(p)))
        .map(|(p, r)| (p.clone(), r.inside.clone()))
        .collect();
    fixes.sort();
    // The sheets of the library an archive lacks go inside it too.
    let fills: std::collections::HashMap<PathBuf, Vec<rom::SheetFill>> = report
        .files
        .iter()
        .filter(|(p, r)| !r.sheets.is_empty() && is_archive(p))
        .map(|(p, r)| (p.clone(), r.sheets.clone()))
        .collect();
    let o = rom::convert::inside_options(&fixes, m.get_one::<PathBuf>("originals").cloned());
    let Some(plan) =
        rom::convert::plan_inside_with(&fixes, &fills, &mut |_, _| {}, &crate::stop::requested)
            .map_err(|e| t(&e, &[]))?
    else {
        return Ok(Exit::Stopped);
    };
    let todo = plan.games.len();
    if !out::json() {
        for (p, renames) in &fixes {
            println!("  {}", out::path(p));
            for (a, b) in renames {
                println!("      {a} -> {b}");
            }
        }
        for c in &plan.conflicts {
            out::error(&format!(
                "{}: {}",
                c.game,
                t(&format!("romConvert_{}", c.why), &[])
            ));
        }
        out::note(&t(
            "romInsidePlan",
            &[("n", &todo), ("conflicts", &plan.totals.conflicts)],
        ));
    }
    if todo == 0 {
        if out::json() {
            println!("{}", json!({ "made": 0, "plan": plan }));
        }
        return Ok(Exit::Done);
    }
    if !m.get_flag("yes") {
        if out::json() {
            println!("{}", json!({ "plan": plan }));
            return Ok(Exit::Done);
        }
        if !std::io::stdin().is_terminal() {
            return Err(t("needYes", &[]));
        }
        if !crate::run::ask(&format!("{} [s/N] ", t("romInsideAsk", &[("n", &todo)]))) {
            return Ok(Exit::Done);
        }
    }
    let _lock = renome_services::RenameLock::take(|| out::note(&t("waitingWindow", &[])))?;
    let history = renome_core::History::new(renome_services::history_dir());
    let bytes = |done: u64, total: u64| {
        if out::live() && total > 0 {
            eprint!("\r{}%", done * 100 / total);
        }
    };
    let hooks = renome_core::apply::Hooks {
        progress: &bytes,
        stop: &crate::stop::requested,
    };
    let done = rebuild::run(&plan, &o, &history, &hooks, &crate::stop::requested);
    if out::json() {
        let errors: Vec<_> = done
            .errors
            .iter()
            .map(|(p, e)| json!({ "path": p, "error": e }))
            .collect();
        println!(
            "{}",
            json!({ "made": done.made, "historyId": done.history_id, "errors": errors })
        );
    } else {
        out::note(&out::green(&t("romInsideDone", &[("made", &done.made)])));
        for (p, e) in &done.errors {
            out::error(&format!("{}: {}", out::path(p), t(e, &[])));
        }
    }
    Ok(if done.stopped {
        Exit::Stopped
    } else if done.errors.is_empty() {
        Exit::Done
    } else {
        Exit::Failed
    })
}

/// `rom convert`: the archives of a folder into another format, in place.
fn convert(m: &ArgMatches) -> Result<Exit, String> {
    use rom::rebuild::{self, Output};
    let dir = m.get_one::<PathBuf>("dir").cloned().unwrap_or_default();
    let output = match m.get_one::<String>("format").map(String::as_str) {
        Some("zip-zstd") => Output::ZipZstd,
        Some("7z") => Output::SevenZ,
        Some("folders") => Output::Folders,
        _ => Output::Zip,
    };
    let o = rom::convert::options(&dir, output, m.get_one::<PathBuf>("originals").cloned());
    let mut progress = |done: u64, total: u64| {
        if out::live() && total > 0 {
            eprint!("\r{}   ", t("romScanning", &[("p", &(done * 100 / total))]));
            if done == total {
                eprintln!();
            }
        }
    };
    let Some(plan) = rom::convert::plan(&dir, &o, &mut progress, &crate::stop::requested)
        .map_err(|e| t(&e, &[]))?
    else {
        out::note(&t("romStopped", &[]));
        return Ok(Exit::Stopped);
    };
    let todo = plan.games.len();
    if !out::json() {
        for g in &plan.games {
            let from = match g.items.first().map(|i| &i.from.path) {
                Some(p) => out::path(p),
                None => String::new(),
            };
            println!("  {from} -> {}", out::path(&g.target));
        }
        for c in &plan.conflicts {
            out::error(&format!(
                "{}: {}",
                c.game,
                t(&format!("romConvert_{}", c.why), &[])
            ));
        }
        out::note(&t(
            "romConvertPlan",
            &[
                ("n", &todo),
                ("same", &plan.totals.same),
                ("conflicts", &plan.totals.conflicts),
            ],
        ));
    }
    if todo == 0 {
        if out::json() {
            println!("{}", json!({ "made": 0, "plan": plan }));
        }
        return Ok(Exit::Done);
    }
    if !m.get_flag("yes") {
        if out::json() {
            println!("{}", json!({ "plan": plan }));
            return Ok(Exit::Done);
        }
        if !std::io::stdin().is_terminal() {
            return Err(t("needYes", &[]));
        }
        if !crate::run::ask(&format!("{} [s/N] ", t("romConvertAsk", &[("n", &todo)]))) {
            return Ok(Exit::Done);
        }
    }
    let _lock = renome_services::RenameLock::take(|| out::note(&t("waitingWindow", &[])))?;
    let history = renome_core::History::new(renome_services::history_dir());
    let bytes = |done: u64, total: u64| {
        if out::live() && total > 0 {
            eprint!("\r{}%", done * 100 / total);
        }
    };
    let hooks = renome_core::apply::Hooks {
        progress: &bytes,
        stop: &crate::stop::requested,
    };
    let done = rebuild::run(&plan, &o, &history, &hooks, &crate::stop::requested);
    if out::json() {
        let errors: Vec<_> = done
            .errors
            .iter()
            .map(|(p, e)| json!({ "path": p, "error": e }))
            .collect();
        println!(
            "{}",
            json!({ "made": done.made, "moved": done.moved, "historyId": done.history_id, "errors": errors })
        );
    } else {
        out::note(&out::green(&t(
            "romConvertDone",
            &[("made", &done.made), ("moved", &done.moved)],
        )));
        for (p, e) in &done.errors {
            out::error(&format!("{}: {}", out::path(p), t(e, &[])));
        }
    }
    Ok(if done.stopped {
        Exit::Stopped
    } else if done.errors.is_empty() {
        Exit::Done
    } else {
        Exit::Failed
    })
}

/// Sends what is in a quarantine folder to the Trash.
fn empty_quarantine(m: &ArgMatches) -> Result<Exit, String> {
    let dir = m.get_one::<PathBuf>("dir").cloned().unwrap_or_default();
    let dry = m.get_flag("dry-run");
    let days = m.get_one::<u64>("older-than").copied();
    let r = rom::quarantine::clean(&dir, days, dry).map_err(|e| t(&e, &[]))?;
    if out::json() {
        println!("{}", serde_json::to_string(&r).map_err(|e| e.to_string())?);
    } else {
        for (p, why) in &r.errors {
            out::error(&format!("{}: {}", out::path(p), t(why, &[])));
        }
        out::note(&t(
            if dry {
                "romQuarantineWould"
            } else {
                "romQuarantineDone"
            },
            &[("n", &r.files), ("size", &r.size), ("kept", &r.kept)],
        ));
    }
    Ok(if r.errors.is_empty() {
        Exit::Done
    } else {
        Exit::Failed
    })
}
