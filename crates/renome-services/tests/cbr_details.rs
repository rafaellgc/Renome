//! A CBR takes the comic rule's details through the user's RAR program,
//! and undo in the History gives back the file it was, byte for byte. Skipped where there is
//! no RAR program.
#![allow(clippy::unwrap_used)]

use renome_core::History;
use renome_core::comics::ComicMatch;
use renome_services::after::{InsideJob, inside};

fn job(path: &std::path::Path, comic: Option<ComicMatch>) -> InsideJob {
    serde_json::from_value(serde_json::json!({
        "path": path,
        "comic": comic,
    }))
    .unwrap()
}

#[tokio::test]
async fn a_cbr_gets_its_details_and_undo_gives_them_back() {
    let Some(exe) = renome_core::rartool::program() else {
        return;
    };
    let d = tempfile::tempdir().unwrap();
    let cbr = d.path().join("Capitão Aurora 001.cbr");
    let old = "<ComicInfo><Series>Velha</Series></ComicInfo>";
    renome_core::rartool::write(
        &exe,
        &cbr,
        &[("001.jpg", b"page"), ("ComicInfo.xml", old.as_bytes())],
    )
    .unwrap();
    let was = std::fs::read(&cbr).unwrap();
    let history = History::new(d.path().join("hist"));
    let m = ComicMatch {
        series: "Capitão Aurora".into(),
        number: "1".into(),
        ..Default::default()
    };
    let out = inside(
        &renome_services::Quiet,
        &history,
        None,
        vec![job(&cbr, Some(m))],
    )
    .await
    .unwrap();
    assert!(out.report.errors.is_empty(), "{:?}", out.report.errors);
    let entries = renome_core::rartool::entries(&cbr).unwrap();
    let info = entries
        .iter()
        .find(|(n, _)| n == "ComicInfo.xml")
        .and_then(|(_, d)| d.clone())
        .unwrap();
    assert!(String::from_utf8(info).unwrap().contains("Capitão Aurora"));
    assert!(entries.contains(&("001.jpg".into(), Some(b"page".to_vec()))));
    let id = history.list()[0].id.clone();
    history.undo(&id).unwrap();
    let back = renome_core::rartool::entries(&cbr).unwrap();
    assert!(back.contains(&("ComicInfo.xml".into(), Some(old.as_bytes().to_vec()))));
    // The very same file, byte for byte.
    assert_eq!(std::fs::read(&cbr).unwrap(), was);
}
