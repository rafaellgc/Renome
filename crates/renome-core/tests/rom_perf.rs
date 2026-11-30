#![allow(clippy::unwrap_used)] // a test that cannot set itself up should fail

//! The report of a scan against MANY DATs stays small and quick: the DATs
//! nothing was found for are only counted, and what the window asks for
//! (the overview, then a page of one DAT's games) costs little however
//! many games the DATs hold. Every name and number here is made up.

use std::path::Path;
use std::time::Instant;

use renome_core::rom::{self, HashStore, ListKind, Options, Report, Show, Verdict, dat};

/// Resident memory of this process, in megabytes (Linux; 0 elsewhere).
fn rss_mb() -> f64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmRSS:"))
                .and_then(|l| l.split_whitespace().nth(1)?.parse::<f64>().ok())
        })
        .map_or(0.0, |kb| kb / 1024.0)
}

/// `dats` DATs of `games` games each (two items each); the DATs in
/// `matched` have their first `files` games' first item as real files in
/// `root`.
fn make(root: &Path, dats: usize, games: usize, matched: usize, files: usize) -> Vec<dat::Dat> {
    std::fs::create_dir_all(root).unwrap();
    let mut out = Vec::new();
    for d in 0..dats {
        let mut xml =
            format!("<datafile><header><name>System {d:03}</name><version>1</version></header>");
        for g in 0..games {
            let mut items = String::new();
            for n in 0..2 {
                let data = format!("rom {d} {g} {n}").into_bytes();
                let real = d < matched && g < files && n == 0;
                if real {
                    std::fs::write(root.join(format!("f-{d}-{g}.bin")), &data).unwrap();
                }
                let sha1 = if real {
                    String::new()
                } else {
                    format!(r#" sha1="{:040x}""#, (d * 1_000_003 + g * 31 + n) as u128)
                };
                items.push_str(&format!(
                    r#"<rom name="Made Up Game Number {g:05} ({d}) part {n}.bin" size="{}" crc="{:08x}"{sha1}/>"#,
                    data.len(),
                    crc32fast::hash(&data),
                ));
            }
            xml.push_str(&format!(
                r#"<game name="Made Up Game Number {g:05} ({d})"><description>Made up game {g} of system {d}</description>{items}</game>"#
            ));
        }
        xml.push_str("</datafile>");
        out.push(dat::parse(&xml).unwrap());
    }
    out
}

fn scan(dats: &[dat::Dat], root: &Path) -> Report {
    rom::scan(
        dats,
        &[root.to_path_buf()],
        &Options {
            threads: 4,
            ..Options::default()
        },
        &HashStore::memory(),
        &mut |_, _| {},
        &|| false,
    )
    .unwrap()
    .unwrap()
}

fn export(r: &Report, format: rom::Format, show: (bool, bool, bool)) -> Vec<u8> {
    let mut out = Vec::new();
    let mut last = (0, 0);
    rom::export_to(
        r,
        format,
        show,
        &|k| k.to_string(),
        &mut out,
        &mut |n, t| last = (n, t),
    )
    .unwrap();
    assert_eq!(last.1, r.dats.len(), "progress said how many DATs");
    out
}

/// A DAT nothing was found for is not listed; the report's answers hold
/// a page, not the DATs; the exports are whole and well formed.
#[test]
fn dats_nothing_was_found_for_are_only_counted_and_pages_are_small() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("roms");
    let (n_dats, games, files) = (60, 400, 120);
    let dats = make(&root, n_dats, games, 1, files);
    let t = Instant::now();
    let r = scan(&dats, &root);
    drop(dats);
    let spent = t.elapsed();
    assert_eq!(r.totals.complete, 0, "only the first item of each is there");
    assert_eq!(r.totals.partial, files);
    assert_eq!(
        (r.totals.idle_dats, r.totals.idle_games),
        (n_dats - 1, (n_dats - 1) * games)
    );
    // Only the DAT with files has games in the report, and they are the
    // only ones counted.
    assert_eq!(r.totals.games, games);
    assert!(
        r.dats
            .iter()
            .skip(1)
            .all(|d| d.idle && d.entries.is_empty() && d.games == games)
    );

    let o = r.overview();
    assert_eq!(o.dats.len(), 1);
    assert_eq!(
        (o.dats[0].partial, o.dats[0].absent),
        (files, games - files)
    );

    // A page is cut, whatever is asked.
    let all = Show {
        complete: true,
        partial: true,
        absent: true,
    };
    let page = r.games_page(0, all, "", 0, 100_000);
    assert_eq!(page.total, games);
    assert_eq!(page.entries.len(), rom::PAGE_MAX);
    assert!(
        page.entries
            .iter()
            .any(|e| e.items.iter().any(|i| i.expect.is_some())),
        "the files missing say what to look for them by"
    );
    // The second page goes on where the first stopped; a search narrows.
    let next = r.games_page(0, all, "", rom::PAGE_MAX, rom::PAGE_MAX);
    assert_ne!(page.entries[0].name, next.entries[0].name);
    let one = r.games_page(0, all, "number 00007 (0)", 0, 50);
    assert_eq!(one.total, 1, "{:?}", one.entries.first().map(|e| &e.name));
    // Only partial games: the default of the window.
    let shown = r.games_page(0, Show::default(), "", 0, 50);
    assert_eq!(shown.total, files);
    assert!(shown.entries.iter().all(|e| e.verdict == Verdict::Partial));
    // A DAT that is idle has no page.
    assert!(r.games_page(1, all, "", 0, 50).entries.is_empty());
    assert_eq!(r.list_page(ListKind::Unknown, 0, 10).total, r.unknown.len());

    // The JSON of a page is small and its size does not follow the DATs.
    let json = serde_json::to_vec(&(&o, &page)).unwrap();
    assert!(json.len() < 400 * 1024, "{} bytes", json.len());

    // The exports: whole, and the JSON parses.
    let txt = export(&r, rom::Format::Txt, all.tuple());
    assert!(
        String::from_utf8(txt)
            .unwrap()
            .contains("romExpIdleDats: 59")
    );
    let csv = String::from_utf8(export(&r, rom::Format::Csv, all.tuple())).unwrap();
    assert!(csv.lines().count() > games);
    let json: serde_json::Value =
        serde_json::from_slice(&export(&r, rom::Format::Json, all.tuple())).unwrap();
    assert_eq!(json["dats"].as_array().unwrap().len(), n_dats);
    assert_eq!(json["dats"][0]["entries"].as_array().unwrap().len(), games);
    assert_eq!(json["totals"]["idleDats"], n_dats - 1);
    // Without the absent ones, fewer games are written.
    let part: serde_json::Value =
        serde_json::from_slice(&export(&r, rom::Format::Json, Show::default().tuple())).unwrap();
    assert_eq!(part["dats"][0]["entries"].as_array().unwrap().len(), files);
    // Whatever this machine, it is not slow.
    assert!(spent.as_secs() < 120, "{spent:?}");
}

/// Measures the path the window takes at the sizes that froze it. Run by
/// hand: `cargo test --release -p renome-core --test rom_perf -- --ignored --nocapture`
#[test]
#[ignore = "a measurement, not a check"]
fn scale_measured() {
    for (label, n_dats, games, matched, files) in [
        (
            "258 DATs of 800 games, 458 files in one",
            258usize,
            800usize,
            1usize,
            458usize,
        ),
        (
            "150 DATs of 3000 games, 10 files in each",
            150,
            3000,
            150,
            10,
        ),
    ] {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("roms");
        let t = Instant::now();
        let dats = make(&root, n_dats, games, matched, files);
        println!(
            "[{label}] made in {:?}, rss {:.0} MB",
            t.elapsed(),
            rss_mb()
        );
        let t = Instant::now();
        let r = scan(&dats, &root);
        drop(dats);
        println!("[{label}] rss before giving memory back {:.0} MB", rss_mb());
        rom::trim_memory();
        println!(
            "[{label}] scan {:?}, rss with the report kept {:.0} MB; games {}, complete {}, partial {}, absent {}, idle DATs {} ({} games)",
            t.elapsed(),
            rss_mb(),
            r.totals.games,
            r.totals.complete,
            r.totals.partial,
            r.totals.absent,
            r.totals.idle_dats,
            r.totals.idle_games
        );
        let show = Show {
            complete: true,
            partial: true,
            absent: true,
        };
        let t = Instant::now();
        let o = r.overview();
        let page = r.games_page(0, show, "", 0, 100);
        let bytes = serde_json::to_vec(&(&o, &page)).unwrap();
        println!(
            "[{label}] overview + page: {:?}, {} KB of JSON, {} DAT rows",
            t.elapsed(),
            bytes.len() / 1024,
            o.dats.len()
        );
        for f in [rom::Format::Txt, rom::Format::Csv, rom::Format::Json] {
            let t = Instant::now();
            let mut sink = std::io::sink();
            let n = rom::export_to(
                &r,
                f,
                show.tuple(),
                &|k| k.to_string(),
                &mut sink,
                &mut |_, _| {},
            )
            .unwrap();
            println!(
                "[{label}] export {}: {:?}, {} KB, rss {:.0} MB",
                f.ext(),
                t.elapsed(),
                n / 1024,
                rss_mb()
            );
        }
    }
}
