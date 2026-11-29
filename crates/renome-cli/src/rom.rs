//! `rom scan` and `rom rename`: the ROM and disc image module (SPEC §2.7)
//! as the window's dialog runs it, with the same code.

use std::io::IsTerminal;
use std::path::PathBuf;

use clap::ArgMatches;
use renome_core::rom::{
    self, Checks, Dat, Dest, Hint, Mode, Options, Place, Report, State, Verdict,
};
use serde_json::json;

use crate::Exit;
use crate::out;
use crate::text::t;

pub fn command(m: &ArgMatches) -> Result<Exit, String> {
    match m.subcommand() {
        Some(("scan", m)) => scan(m),
        Some(("rename", m)) => rename(m),
        _ => Ok(Exit::Usage),
    }
}

fn many<'a>(m: &'a ArgMatches, name: &str) -> Vec<&'a String> {
    m.get_many::<String>(name)
        .map(|v| v.collect())
        .unwrap_or_default()
}

/// `NAME=MODE` for each `--check`.
fn checks(m: &ArgMatches, fixing: bool) -> Result<Checks, String> {
    let mut c = if fixing {
        Checks::fixing()
    } else {
        Checks::default()
    };
    for spec in many(m, "check") {
        let bad = || t("romBadCheck", &[("name", spec)]);
        let (name, mode) = spec.split_once('=').ok_or_else(bad)?;
        let mode = match mode {
            "off" => Mode::Off,
            "verify" => Mode::Verify,
            "fix" => Mode::Fix,
            _ => return Err(bad()),
        };
        match name {
            "missing" => c.missing = mode,
            "name" => c.name = mode,
            "case" => c.case = mode,
            "size" => c.size = mode,
            "hash" => c.hash = mode,
            "unneeded" => c.unneeded = mode,
            _ => return Err(bad()),
        }
    }
    Ok(c)
}

fn options(m: &ArgMatches, fixing: bool) -> Result<Options, String> {
    let mut o = Options {
        checks: checks(m, fixing)?,
        system: m.get_one::<String>("system").cloned().unwrap_or_default(),
        ignore: many(m, "ignore").into_iter().cloned().collect(),
        extensions: many(m, "ext").into_iter().cloned().collect(),
        threads: m.get_one::<usize>("threads").copied().unwrap_or(0),
        fresh: m.get_flag("fresh"),
        show_nodump: !m.get_flag("no-nodump"),
        ..Options::default()
    };
    if let Some(n) = m.get_one::<String>("name") {
        o.loose_name = n.clone();
    }
    if let Some(n) = m.get_one::<String>("archive-name") {
        o.archive_name = n.clone();
    }
    if let Some(dir) = m.try_get_one::<PathBuf>("to").ok().flatten() {
        o.dest = Some(Dest {
            dir: dir.clone(),
            copy: m.get_flag("copy"),
            by_dat: m.get_flag("by-dat"),
        });
    }
    Ok(o)
}

fn load(m: &ArgMatches) -> Result<Vec<Dat>, String> {
    let paths: Vec<PathBuf> = m
        .get_many::<PathBuf>("dat")
        .map(|v| v.cloned().collect())
        .unwrap_or_default();
    if paths.is_empty() {
        return Err(t("romNeedDat", &[]));
    }
    let loaded = rom::load(&paths);
    for (path, why) in &loaded.errors {
        out::error(&format!("{}: {}", out::path(path), t(why, &[])));
    }
    if loaded.dats.is_empty() {
        return Err(t("romNoDatLoaded", &[]));
    }
    Ok(loaded.dats)
}

/// Runs the scan, with progress on stderr when a person is watching.
fn run(m: &ArgMatches, fixing: bool) -> Result<Option<Report>, String> {
    let opts = options(m, fixing)?;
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
    rom::scan(
        &dats,
        &roots,
        &opts,
        &store,
        &mut progress,
        &crate::stop::requested,
    )
    .map_err(|e| t(&e, &[]))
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
    let Some(mut report) = run(m, false)? else {
        out::note(&t("romStopped", &[]));
        return Ok(Exit::Stopped);
    };
    if let Some(which) = m.get_one::<String>("list") {
        let d = m.get_flag("description");
        let lines = if which == "present" {
            report.present_list(d)
        } else {
            report.missing_list(d)
        };
        if out::json() {
            println!("{}", json!(lines));
        } else {
            for l in lines {
                println!("{l}");
            }
        }
        return Ok(Exit::Done);
    }
    report.only(show.0, show.1, show.2);
    if out::json() {
        println!(
            "{}",
            serde_json::to_string_pretty(&report).unwrap_or_default()
        );
    } else {
        print_text(&report);
    }
    Ok(Exit::Done)
}

fn where_of(p: &Place) -> String {
    match &p.inner {
        Some(i) => format!("{} → {i}", out::path(&p.path)),
        None => out::path(&p.path),
    }
}

fn verdict(v: Verdict) -> String {
    match v {
        Verdict::Complete => out::green(&t("romVerdictComplete", &[])),
        Verdict::Partial => out::yellow(&t("romVerdictPartial", &[])),
        Verdict::Absent => out::dim(&t("romVerdictAbsent", &[])),
        Verdict::Empty => out::dim(&t("romVerdictEmpty", &[])),
    }
}

fn state(s: State) -> String {
    t(
        match s {
            State::Ok => "romStateOk",
            State::WrongName => "romStateWrongName",
            State::CaseOnly => "romStateCaseOnly",
            State::BadDump => "romStateBadDump",
            State::Missing => "romStateMissing",
            State::NoDump => "romStateNoDump",
        },
        &[],
    )
}

fn print_totals(r: &Report) {
    let n = &r.totals;
    let mut lines = vec![
        t("romCountFiles", &[("n", &n.files)]),
        t("romCountIdentified", &[("n", &n.identified)]),
        t("romCountUnknown", &[("n", &n.unknown)]),
        t("romCountComplete", &[("n", &n.complete)]),
        t("romCountPartial", &[("n", &n.partial)]),
        t("romCountAbsent", &[("n", &n.absent)]),
        t("romCountMissing", &[("n", &n.missing)]),
    ];
    if n.nodump > 0 {
        lines.push(t("romCountNodump", &[("n", &n.nodump)]));
    }
    for (count, key) in [
        (n.bad_dumps, "romCountBad"),
        (n.repeated, "romCountRepeated"),
        (n.ignored, "romCountIgnored"),
        (n.unreadable, "romCountUnreadable"),
        (r.ambiguous.len(), "romCountAmbiguous"),
        (n.renames, "romCountRenames"),
        (n.not_renamed, "romCountLeft"),
    ] {
        if count > 0 {
            lines.push(t(key, &[("n", &count)]));
        }
    }
    println!("{}", out::bold(&lines.join(" · ")));
}

fn print_text(r: &Report) {
    print_totals(r);
    for d in &r.dats {
        if d.entries.is_empty() {
            continue;
        }
        println!(
            "{}",
            out::bold(&t(
                "romSection",
                &[("name", &d.name), ("n", &d.entries.len())]
            ))
        );
        for e in &d.entries {
            println!("  {} {}", verdict(e.verdict), e.name);
            if e.verdict == Verdict::Absent {
                continue;
            }
            for i in e.items.iter().filter(|i| i.state != State::Ok) {
                println!("      {}: {}", i.name, state(i.state));
            }
        }
    }
    section(
        &t("romTabUnknown", &[]),
        r.unknown.iter().map(|u| {
            let hint = match u.hint {
                Hint::OtherSize => format!(" — {}", t("romHintOtherSize", &[])),
                Hint::OtherContent => format!(" — {}", t("romHintOtherContent", &[])),
                Hint::None => String::new(),
            };
            format!("{}{}", where_of(&u.place), out::dim(&hint))
        }),
    );
    section(
        &t("romTabRepeated", &[]),
        r.repeated.iter().map(|g| {
            g.iter()
                .map(where_of)
                .collect::<Vec<_>>()
                .join(&out::dim("  =  "))
        }),
    );
    section(&t("romAmbiguous", &[]), r.ambiguous.iter().map(where_of));
    section(
        &t("romUnreadable", &[]),
        r.unreadable.iter().map(|p| out::path(p)),
    );
}

fn section(title: &str, lines: impl Iterator<Item = String>) {
    let lines: Vec<String> = lines.collect();
    if lines.is_empty() {
        return;
    }
    println!("{}", out::bold(&format!("{title} ({})", lines.len())));
    for l in lines {
        println!("  {l}");
    }
}

fn rename(m: &ArgMatches) -> Result<Exit, String> {
    let yes = m.get_flag("yes");
    let Some(report) = run(m, true)? else {
        out::note(&t("romStopped", &[]));
        return Ok(Exit::Stopped);
    };
    if out::json() && report.operations.is_empty() {
        println!("{}", json!({ "renamed": 0, "left": report.left }));
        return Ok(Exit::Done);
    }
    if !out::json() {
        print_totals(&report);
        for o in &report.operations {
            println!("  {} → {}", out::path(&o.from), out::path(&o.to));
        }
        if !report.left.is_empty() {
            println!("{}", out::bold(&t("romLeftHeading", &[])));
            for l in &report.left {
                let why = match l.why.as_str() {
                    "exists" => t("romLeftExists", &[]),
                    _ => t("romLeftRepeated", &[]),
                };
                println!(
                    "  {} → {} {}",
                    out::path(&l.from),
                    out::path(&l.to),
                    out::dim(&format!("({why})"))
                );
            }
        }
    }
    if report.operations.is_empty() {
        out::note(&t("romPlanNone", &[]));
        return Ok(Exit::Done);
    }
    if !yes {
        if !std::io::stdin().is_terminal() {
            return Err(t("needYes", &[]));
        }
        if !crate::run::ask(&format!(
            "{} [s/N] ",
            t("romAsk", &[("n", &report.operations.len())])
        )) {
            return Ok(Exit::Done);
        }
    }
    let _lock = renome_services::RenameLock::take(|| out::note(&t("waitingWindow", &[])))?;
    let history = renome_core::History::new(renome_services::history_dir());
    let progress = |done: u64, total: u64| {
        if out::live() && total > 0 {
            eprint!("\r{}%", done * 100 / total);
        }
    };
    let hooks = renome_core::apply::Hooks {
        progress: &progress,
        stop: &crate::stop::requested,
    };
    let done = history.apply_with(&report.operations, &hooks);
    // The next scan finds what was read under the new names.
    let store = renome_services::rom_hashes();
    store.follow(&done.done);
    store.save();
    if out::json() {
        let failed: Vec<_> = done
            .errors
            .iter()
            .map(|e| json!({ "path": e.from, "to": e.to, "error": e.detail }))
            .collect();
        println!(
            "{}",
            json!({ "renamed": done.done.len(), "historyId": done.history_id, "failed": failed, "left": report.left })
        );
    } else {
        out::note(&out::green(&t("romApplied", &[("n", &done.done.len())])));
        let failed: Vec<_> = done
            .errors
            .iter()
            .map(renome_services::flow::said::failed)
            .collect();
        for line in crate::lookup::said(&failed) {
            out::error(&line);
        }
    }
    if crate::stop::requested() {
        return Ok(Exit::Stopped);
    }
    Ok(if done.errors.is_empty() {
        Exit::Done
    } else {
        Exit::Failed
    })
}
