#![allow(clippy::unwrap_used)] // a test that cannot set itself up should fail

//! The bundled chdman: images made, checked, taken apart and recompressed,
//! and found again by the program's own CHD reader (made-up data only).

use renome_core::chdman;
use renome_core::rom::chd;
use renome_core::rom::chdtool::{self, Kind};

fn bytes(seed: u8, len: usize) -> Vec<u8> {
    let mut x = u32::from(seed).wrapping_mul(2654435761).wrapping_add(12345);
    (0..len)
        .map(|_| {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            (x >> 24) as u8
        })
        .collect()
}

#[test]
fn a_cd_and_a_disk_are_made_checked_taken_apart_and_recompressed() {
    if !chdman::available() {
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let exe = chdman::extract(&d.path().join("tool")).unwrap();
    let src = d.path().join("src");
    std::fs::create_dir_all(&src).unwrap();
    let raw = bytes(1, 2352 * 300);
    std::fs::write(src.join("game.bin"), &raw).unwrap();
    std::fs::write(
        src.join("game.cue"),
        "FILE \"game.bin\" BINARY\n  TRACK 01 MODE1/2352\n    INDEX 01 00:00:00\n",
    )
    .unwrap();
    let out = d.path().join("out");
    std::fs::create_dir_all(&out).unwrap();
    let seen = std::cell::Cell::new(0f32);
    let mut progress = |p: f32| seen.set(p.max(seen.get()));
    let no = || false;

    assert_eq!(chdtool::kind_of(&src.join("game.cue")), Some(Kind::Cd));
    chdtool::create(
        &exe,
        &src.join("game.cue"),
        &out.join("game.chd"),
        Kind::Cd,
        None,
        &mut progress,
        &no,
    )
    .unwrap();
    assert!(out.join("game.chd").exists());
    assert!(!out.join("game.chd.renome-new").exists());
    // Not over what is there.
    assert_eq!(
        chdtool::create(
            &exe,
            &src.join("game.cue"),
            &out.join("game.chd"),
            Kind::Cd,
            None,
            &mut progress,
            &no
        ),
        Err("chdExists".to_string())
    );
    let info = chdtool::info(&exe, &out.join("game.chd")).unwrap();
    assert_eq!(info.kind, Some(Kind::Cd));
    assert_eq!(info.version, 5);
    // The program's own reader says the same hash as chdman's.
    let own = chd::read(&out.join("game.chd")).unwrap();
    assert_eq!(renome_core::rom::dat::hex(&own.sha1), info.sha1);
    assert!(chdtool::verify(&exe, &out.join("game.chd"), &mut progress, &no).unwrap());

    // Taken apart: the same bytes.
    let files = chdtool::extract(
        &exe,
        &out.join("game.chd"),
        &d.path().join("back"),
        &mut progress,
        &no,
    )
    .unwrap();
    assert_eq!(files.len(), 2);
    assert_eq!(std::fs::read(d.path().join("back/game.bin")).unwrap(), raw);

    // Recompressed, then the same data (the data hash does not change).
    chdtool::recompress(
        &exe,
        &out.join("game.chd"),
        &out.join("again.chd"),
        Some("cdzl"),
        &mut progress,
        &no,
    )
    .unwrap();
    let again = chdtool::info(&exe, &out.join("again.chd")).unwrap();
    assert_eq!(again.data_sha1, info.data_sha1);
    assert!(again.compression.contains("cdzl"), "{}", again.compression);

    // A hard disk image.
    std::fs::write(src.join("disk.img"), bytes(2, 512 * 400)).unwrap();
    assert_eq!(chdtool::kind_of(&src.join("disk.img")), Some(Kind::Hd));
    chdtool::create(
        &exe,
        &src.join("disk.img"),
        &out.join("disk.chd"),
        Kind::Hd,
        None,
        &mut progress,
        &no,
    )
    .unwrap();
    assert_eq!(
        chdtool::info(&exe, &out.join("disk.chd")).unwrap().kind,
        Some(Kind::Hd)
    );

    // A damaged image is not sound.
    let mut dmg = std::fs::read(out.join("game.chd")).unwrap();
    let n = dmg.len();
    dmg[n - 200] ^= 0xff;
    std::fs::write(out.join("bad.chd"), &dmg).unwrap();
    // (chdman loops on some damaged CD images: the silence is the verdict.)
    chdtool::set_stall_secs(5);
    let v = chdtool::verify(&exe, &out.join("bad.chd"), &mut progress, &no);
    assert!(matches!(v, Ok(false) | Err(_)), "{v:?}");
    chdtool::set_stall_secs(60);
    // A wrong input leaves nothing behind.
    std::fs::write(src.join("odd.img"), bytes(3, 1000)).unwrap();
    let e = chdtool::create(
        &exe,
        &src.join("odd.img"),
        &out.join("odd.chd"),
        Kind::Hd,
        None,
        &mut progress,
        &no,
    )
    .unwrap_err();
    assert!(e.starts_with("chdFailed"), "{e}");
    assert!(!out.join("odd.chd").exists() && !out.join("odd.chd.renome-new").exists());
    // Stopped: nothing is left either.
    let stop = || true;
    assert_eq!(
        chdtool::create(
            &exe,
            &src.join("disk.img"),
            &out.join("stop.chd"),
            Kind::Hd,
            None,
            &mut progress,
            &stop
        ),
        Err("chdStopped".to_string())
    );
    assert!(!out.join("stop.chd").exists() && !out.join("stop.chd.renome-new").exists());
}
