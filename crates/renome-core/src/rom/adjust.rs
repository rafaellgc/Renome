//! Changes to a ROM file the person asks for, file by file, with no DAT:
//! a trimmed ROM given back its end, a ROM trimmed, a Nintendo 64 image
//! put in another order of bytes, a header taken off or put in.
//!
//! What each does comes from the public descriptions of the formats: the
//! Game Boy Advance header's fixed byte, the Nintendo DS header's chip
//! capacity and used size, the Nintendo 3DS NCSD header's image size and
//! partitions, the iNES/FDS/Atari 7800/Lynx signatures and the copiers'
//! 512-byte block ([`super::headers`]). The file is never changed: a new
//! one is written ([`write()`]) and checked by its size; the services decide
//! where it goes and what becomes of the original.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::headers::{Swap, header_len};

/// The order of bytes of a Nintendo 64 image.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Order {
    /// Big-endian, the DATs' (`.z64`).
    Z64,
    /// Pairs of bytes swapped (`.v64`).
    V64,
    /// Each word reversed, little-endian (`.n64`).
    N64,
}

impl Order {
    fn swap(self) -> Option<Swap> {
        match self {
            Order::Z64 => None,
            Order::V64 => Some(Swap::Pairs),
            Order::N64 => Some(Swap::Words),
        }
    }

    fn of(head: &[u8]) -> Option<Order> {
        match head.get(..4)? {
            [0x80, 0x37, 0x12, 0x40] => Some(Order::Z64),
            _ => match Swap::of(head)? {
                Swap::Pairs => Some(Order::V64),
                Swap::Words => Some(Order::N64),
            },
        }
    }

    fn extension(self) -> &'static str {
        match self {
            Order::Z64 => "z64",
            Order::V64 => "v64",
            Order::N64 => "n64",
        }
    }
}

/// The header put in front of a ROM that has none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "file")]
pub enum Header {
    /// The 512-byte block of the Super Nintendo copiers (its size in
    /// 8 KiB units, the rest zeros).
    Snes,
    /// The 64-byte Atari Lynx header (`LYNX`, the banks' page sizes, the
    /// file's name).
    Lynx,
    /// The 16-byte Famicom Disk System header (`FDS`, the number of disk
    /// sides, told by the size: 65,500 bytes a side).
    Fds,
    /// The NES header the downloaded file at this path gives the ROM: the
    /// NES 2.0 database (`nes20db.xml`) or a headered NES DAT (see
    /// [`super::nesdb`]).
    NesDb(PathBuf),
    /// The header of another file: a ROM that has one (only its header is
    /// taken) or a file that is only a header (16, 64, 128 or 512 bytes).
    /// For the Atari 7800, and NES ROMs the database does not have, whose
    /// header says how the cartridge works and cannot be made up.
    From(PathBuf),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Action {
    /// A trimmed Game Boy Advance, Nintendo DS or 3DS ROM filled up to its
    /// chip's size, with `fill` (none: the usual byte of the console).
    Untrim { fill: Option<u8> },
    /// The empty end of a Game Boy Advance, Nintendo DS or 3DS ROM cut
    /// off (never below what the header says is used, and a GBA ROM never
    /// to half its size or less, so restoring it gives the same file).
    Trim,
    /// A Nintendo 64 image put in this order.
    N64 { to: Order },
    /// The header the file starts with taken off.
    Strip,
    /// A header put in.
    Insert { header: Header },
}

impl Action {
    /// A word for the new file's name when it would take the original's
    /// (English, as file names are kept).
    pub fn tag(&self) -> &'static str {
        match self {
            Action::Untrim { .. } => "untrimmed",
            Action::Trim => "trimmed",
            Action::N64 { .. } => "reordered",
            Action::Strip => "headerless",
            Action::Insert { .. } => "headered",
        }
    }

    /// The extensions of the files of a folder this is done to.
    pub fn extensions(&self) -> &'static [&'static str] {
        match self {
            Action::Untrim { .. } | Action::Trim => &["gba", "nds", "dsi", "srl", "3ds", "cci"],
            Action::N64 { .. } => &["z64", "v64", "n64"],
            Action::Strip => &["nes", "fds", "a78", "lnx", "smc", "swc", "fig", "pce"],
            Action::Insert { header } => match header {
                Header::Snes => &["sfc"],
                Header::Lynx => &["lyx"],
                Header::Fds => &["fds"],
                Header::NesDb(_) => &["nes"],
                Header::From(_) => &["nes", "fds", "a78"],
            },
        }
    }
}

/// What is written: `prefix`, then `take` bytes of the file from `skip`
/// (each word put from the order `from` to `to`), then `fill` up to a
/// size; and the extension the new file has (none: the file's).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Step {
    pub prefix: Vec<u8>,
    pub skip: u64,
    pub take: u64,
    pub reorder: Option<(Option<Swap>, Option<Swap>)>,
    pub fill: Option<(u8, u64)>,
    pub ext: Option<&'static str>,
}

impl Step {
    /// The size of what is written.
    pub fn size(&self) -> u64 {
        let body = self.prefix.len() as u64 + self.take;
        self.fill.map_or(body, |(_, to)| to.max(body))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cart {
    Gba,
    Nds,
    Ctr,
}

const HEAD: usize = 0x200;

/// The size of one side of a Famicom disk image.
const FDS_SIDE: u64 = 65_500;

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// Which handheld's cartridge image a file is, from its header.
fn cart(head: &[u8]) -> Option<Cart> {
    if head.get(0x100..0x104) == Some(b"NCSD") {
        return Some(Cart::Ctr);
    }
    // The checksum of the logo every DS cartridge carries.
    if u16_at(head, 0x15C) == Some(0xCF56) {
        return Some(Cart::Nds);
    }
    // The fixed byte of the GBA header, and its entry jump.
    if head.get(0xB2) == Some(&0x96) && head.get(3) == Some(&0xEA) {
        return Some(Cart::Gba);
    }
    None
}

/// The size of the chip a trimmed image was dumped from.
fn chip_size(c: Cart, head: &[u8], size: u64) -> Option<u64> {
    match c {
        Cart::Nds => {
            let n = *head.get(0x14)?;
            (n < 16).then(|| 0x20000u64 << n)
        }
        Cart::Ctr => u32_at(head, 0x104).map(|m| u64::from(m) * 0x200),
        Cart::Gba => Some(size.next_power_of_two()),
    }
}

/// What the header says is used: below this nothing is cut.
fn used_size(c: Cart, head: &[u8], size: u64) -> u64 {
    match c {
        Cart::Nds => u64::from(u32_at(head, 0x80).unwrap_or(0)),
        Cart::Ctr => (0..8)
            .filter_map(|p| {
                let off = u64::from(u32_at(head, 0x120 + p * 8)?);
                let len = u64::from(u32_at(head, 0x124 + p * 8)?);
                Some((off + len) * 0x200)
            })
            .max()
            .unwrap_or(0),
        // Restored to the next power of two: more than half stays.
        Cart::Gba if size.is_power_of_two() => size / 2 + 1,
        Cart::Gba => 0,
    }
}

/// Where the data ends: the size without the run of `pad` at the end.
fn data_end(f: &mut File, size: u64, pad: u8) -> std::io::Result<u64> {
    let mut end = size;
    let mut buf = vec![0u8; 1 << 20];
    while end > 0 {
        let n = (buf.len() as u64).min(end) as usize;
        f.seek(SeekFrom::Start(end - n as u64))?;
        f.read_exact(&mut buf[..n])?;
        match buf[..n].iter().rposition(|&b| b != pad) {
            Some(i) => return Ok(end - n as u64 + i as u64 + 1),
            None => end -= n as u64,
        }
    }
    Ok(0)
}

/// The extension a file gets without its header (the formats that name
/// the two apart).
fn bare_extension(ext: &str) -> Option<&'static str> {
    match ext {
        "lnx" => Some("lyx"),
        "smc" | "swc" | "fig" => Some("sfc"),
        _ => None,
    }
}

/// The extension a file gets with the header `h`.
fn headed_extension(h: &[u8], ext: &str) -> Option<&'static str> {
    if h.starts_with(b"NES\x1a") {
        Some("nes")
    } else if h.starts_with(b"FDS\x1a") {
        Some("fds")
    } else if h.starts_with(b"LYNX") {
        Some("lnx")
    } else if h.get(1..10) == Some(b"ATARI7800")
        || h.get(100..128) == Some(b"ACTUAL CART DATA STARTS HERE")
    {
        Some("a78")
    } else if h.len() == 512 && ext == "sfc" {
        Some("smc")
    } else {
        None
    }
}

fn lynx_header(size: u64, stem: &str) -> Result<Vec<u8>, String> {
    if size == 0 || !size.is_multiple_of(256) || size > 1 << 20 {
        return Err("romAdjustBadSize".into());
    }
    let bank0 = size.min(512 * 1024);
    let bank1 = size - bank0;
    let mut h = vec![0u8; 64];
    h[..4].copy_from_slice(b"LYNX");
    h[4..6].copy_from_slice(&((bank0 / 256) as u16).to_le_bytes());
    h[6..8].copy_from_slice(&((bank1 / 256) as u16).to_le_bytes());
    h[8..10].copy_from_slice(&1u16.to_le_bytes());
    for (i, c) in stem.chars().take(31).enumerate() {
        h[10 + i] = if c.is_ascii() && !c.is_ascii_control() {
            c as u8
        } else {
            b'?'
        };
    }
    Ok(h)
}

/// A header taken from another file.
fn header_of(file: &Path) -> Result<Vec<u8>, String> {
    let size = std::fs::metadata(file)
        .map_err(|_| "romAdjustRefNoHeader".to_string())?
        .len();
    let mut head = vec![0u8; super::headers::PEEK.max(512)];
    let mut f = File::open(file).map_err(|_| "romAdjustRefNoHeader".to_string())?;
    let n = read_full(&mut f, &mut head).map_err(|e| e.to_string())?;
    head.truncate(n);
    // A file that is only a header.
    if matches!(size, 16 | 64 | 128 | 512) {
        return Ok(head);
    }
    match header_len(&head, size) {
        Some(len) if len <= head.len() => Ok(head[..len].to_vec()),
        _ => Err("romAdjustRefNoHeader".into()),
    }
}

/// Works out what `action` writes for the file `path`. Error keys:
/// `romAdjustNotCart` (not a GBA/DS/3DS image), `romAdjustNotTrimmed`,
/// `romAdjustNothingToCut`, `romAdjustNotN64`, `romAdjustAlready`,
/// `romAdjustNoHeader`, `romAdjustHasHeader`, `romAdjustBadSize`,
/// `romAdjustRefNoHeader`, `romAdjustNotInNesDb`, `romAdjustNesDbAmbiguous`,
/// `romNesDbBad`.
pub fn prepare(path: &Path, action: &Action) -> Result<Step, String> {
    let mut f = File::open(path).map_err(|e| e.to_string())?;
    let size = f.metadata().map_err(|e| e.to_string())?.len();
    let mut head = vec![0u8; HEAD];
    let n = read_full(&mut f, &mut head).map_err(|e| e.to_string())?;
    head.truncate(n);
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let whole = Step {
        take: size,
        ..Step::default()
    };
    match action {
        Action::Untrim { fill } => {
            let c = cart(&head).ok_or("romAdjustNotCart")?;
            let to = chip_size(c, &head, size).ok_or("romAdjustNotCart")?;
            if to <= size {
                return Err("romAdjustNotTrimmed".into());
            }
            // Measured on whole dumps: DS and 3DS cartridges are almost all
            // padded with FF; GBA ones about half FF, half 00.
            let byte = fill.unwrap_or(if c == Cart::Gba { 0x00 } else { 0xFF });
            Ok(Step {
                fill: Some((byte, to)),
                ..whole
            })
        }
        Action::Trim => {
            let c = cart(&head).ok_or("romAdjustNotCart")?;
            let mut last = [0u8; 1];
            if size == 0 {
                return Err("romAdjustNothingToCut".into());
            }
            f.seek(SeekFrom::Start(size - 1))
                .and_then(|_| f.read_exact(&mut last))
                .map_err(|e| e.to_string())?;
            let pad = last[0];
            if pad != 0x00 && pad != 0xFF {
                return Err("romAdjustNothingToCut".into());
            }
            let end = data_end(&mut f, size, pad).map_err(|e| e.to_string())?;
            let keep = end.max(used_size(c, &head, size)).min(size);
            if keep >= size {
                return Err("romAdjustNothingToCut".into());
            }
            Ok(Step {
                take: keep,
                ..whole
            })
        }
        Action::N64 { to } => {
            let from = Order::of(&head).ok_or("romAdjustNotN64")?;
            if from == *to {
                return Err("romAdjustAlready".into());
            }
            Ok(Step {
                reorder: Some((from.swap(), to.swap())),
                ext: Some(to.extension()),
                ..whole
            })
        }
        Action::Strip => {
            let len = header_len(&head, size).ok_or("romAdjustNoHeader")? as u64;
            Ok(Step {
                skip: len,
                take: size - len,
                ext: bare_extension(&ext),
                ..whole
            })
        }
        Action::Insert { header } => {
            if header_len(&head, size).is_some() {
                return Err("romAdjustHasHeader".into());
            }
            let prefix = match header {
                Header::Snes => {
                    if size == 0 || !size.is_multiple_of(1024) {
                        return Err("romAdjustBadSize".into());
                    }
                    let mut h = vec![0u8; 512];
                    h[..2].copy_from_slice(&((size / 8192) as u16).to_le_bytes());
                    h
                }
                Header::Lynx => {
                    let stem = path
                        .file_stem()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    lynx_header(size, &stem)?
                }
                Header::Fds => {
                    if size == 0 || !size.is_multiple_of(FDS_SIDE) || size / FDS_SIDE > 255 {
                        return Err("romAdjustBadSize".into());
                    }
                    let mut h = vec![0u8; 16];
                    h[..4].copy_from_slice(b"FDS\x1a");
                    h[4] = (size / FDS_SIDE) as u8;
                    h
                }
                Header::NesDb(db) => {
                    let source = super::nesdb::load(db)?;
                    source.find(path)?.ok_or("romAdjustNotInNesDb")?.to_vec()
                }
                Header::From(file) => header_of(file)?,
            };
            let ext = headed_extension(&prefix, &ext);
            Ok(Step {
                prefix,
                ext,
                ..whole
            })
        }
    }
}

/// Fills `buf` as far as the file goes.
fn read_full(r: &mut dyn Read, buf: &mut [u8]) -> std::io::Result<usize> {
    let mut have = 0;
    while have < buf.len() {
        let n = r.read(&mut buf[have..])?;
        if n == 0 {
            break;
        }
        have += n;
    }
    Ok(have)
}

/// Writes what `step` says of `from` into `to` (made new; synced), and
/// checks its size. `Ok(false)` when `cancelled` said to stop (nothing is
/// left).
pub fn write(
    from: &Path,
    step: &Step,
    to: &Path,
    cancelled: &dyn Fn() -> bool,
) -> Result<bool, String> {
    let run = || -> Result<bool, String> {
        let mut f = File::open(from).map_err(|e| e.to_string())?;
        f.seek(SeekFrom::Start(step.skip))
            .map_err(|e| e.to_string())?;
        let mut src = f.take(step.take);
        let mut o = File::create_new(to).map_err(|e| e.to_string())?;
        o.write_all(&step.prefix).map_err(|e| e.to_string())?;
        let mut written = step.prefix.len() as u64;
        let mut buf = vec![0u8; 1 << 20];
        loop {
            if cancelled() {
                return Ok(false);
            }
            let n = read_full(&mut src, &mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            if let Some((a, b)) = step.reorder {
                // To the DATs' order, then to the one asked (each its own
                // inverse).
                if let Some(s) = a {
                    s.apply(&mut buf[..n]);
                }
                if let Some(s) = b {
                    s.apply(&mut buf[..n]);
                }
            }
            o.write_all(&buf[..n]).map_err(|e| e.to_string())?;
            written += n as u64;
        }
        if let Some((byte, total)) = step.fill {
            buf.fill(byte);
            while written < total {
                if cancelled() {
                    return Ok(false);
                }
                let n = (total - written).min(buf.len() as u64) as usize;
                o.write_all(&buf[..n]).map_err(|e| e.to_string())?;
                written += n as u64;
            }
        }
        o.sync_all().map_err(|e| e.to_string())?;
        if o.metadata().map_err(|e| e.to_string())?.len() != step.size() {
            return Err("romPackVerify".into());
        }
        Ok(true)
    };
    let r = run();
    if !matches!(r, Ok(true)) {
        let _ = std::fs::remove_file(to);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gba(len: usize, data: usize, pad: u8) -> Vec<u8> {
        let mut v = vec![pad; len];
        for (i, b) in v.iter_mut().enumerate().take(data) {
            *b = (i % 251) as u8 | 1;
        }
        v[3] = 0xEA;
        v[0xB2] = 0x96;
        v
    }

    fn run(dir: &Path, name: &str, bytes: &[u8], action: &Action) -> Result<Vec<u8>, String> {
        let p = dir.join(name);
        std::fs::write(&p, bytes).unwrap();
        let step = prepare(&p, action)?;
        let out = dir.join(format!("{name}.out"));
        let _ = std::fs::remove_file(&out);
        assert!(write(&p, &step, &out, &|| false)?);
        Ok(std::fs::read(out).unwrap())
    }

    #[test]
    fn a_gba_rom_trimmed_and_restored_is_the_same_file() {
        let d = tempfile::tempdir().unwrap();
        let rom = gba(1 << 16, 40_000, 0x00);
        let cut = run(d.path(), "a.gba", &rom, &Action::Trim).unwrap();
        assert_eq!(cut.len(), 40_000);
        let back = run(d.path(), "b.gba", &cut, &Action::Untrim { fill: None }).unwrap();
        assert_eq!(back, rom);
        // More than half empty: half and one byte stay, so it comes back.
        let small = gba(1 << 16, 1000, 0xFF);
        let cut = run(d.path(), "c.gba", &small, &Action::Trim).unwrap();
        assert_eq!(cut.len(), (1 << 15) + 1);
        let back = run(
            d.path(),
            "d.gba",
            &cut,
            &Action::Untrim { fill: Some(0xFF) },
        )
        .unwrap();
        assert_eq!(back, small);
        assert_eq!(
            run(d.path(), "e.gba", &rom, &Action::Untrim { fill: None }),
            Err("romAdjustNotTrimmed".into())
        );
        assert_eq!(
            run(d.path(), "f.bin", &[1u8; 300], &Action::Trim),
            Err("romAdjustNotCart".into())
        );
    }

    #[test]
    fn a_ds_rom_goes_by_its_header() {
        let d = tempfile::tempdir().unwrap();
        let mut rom = vec![0xFFu8; 0x20000 << 1];
        rom[0x14] = 1;
        rom[0x15C..0x15E].copy_from_slice(&0xCF56u16.to_le_bytes());
        rom[0x80..0x84].copy_from_slice(&0x30000u32.to_le_bytes());
        for b in &mut rom[0x200..0x1000] {
            *b = 7;
        }
        // Not below the size the header says is used.
        let cut = run(d.path(), "a.nds", &rom, &Action::Trim).unwrap();
        assert_eq!(cut.len(), 0x30000);
        let back = run(
            d.path(),
            "b.nds",
            &cut,
            &Action::Untrim { fill: Some(0xFF) },
        )
        .unwrap();
        assert_eq!(back, rom);
    }

    #[test]
    fn n64_images_go_to_any_order_and_back() {
        let d = tempfile::tempdir().unwrap();
        let z: Vec<u8> = [0x80, 0x37, 0x12, 0x40, 1, 2, 3, 4].to_vec();
        let v = run(d.path(), "a.z64", &z, &Action::N64 { to: Order::V64 }).unwrap();
        assert_eq!(v, [0x37, 0x80, 0x40, 0x12, 2, 1, 4, 3]);
        let n = run(d.path(), "b.v64", &v, &Action::N64 { to: Order::N64 }).unwrap();
        assert_eq!(n, [0x40, 0x12, 0x37, 0x80, 4, 3, 2, 1]);
        let back = run(d.path(), "c.n64", &n, &Action::N64 { to: Order::Z64 }).unwrap();
        assert_eq!(back, z);
        assert_eq!(
            prepare(&d.path().join("a.z64"), &Action::N64 { to: Order::Z64 }),
            Err("romAdjustAlready".into())
        );
        let s = prepare(&d.path().join("a.z64"), &Action::N64 { to: Order::N64 }).unwrap();
        assert_eq!(s.ext, Some("n64"));
    }

    #[test]
    fn headers_come_off_and_go_back_on() {
        let d = tempfile::tempdir().unwrap();
        let mut nes = b"NES\x1a\x02\x01\0\0\0\0\0\0\0\0\0\0".to_vec();
        nes.extend(vec![5u8; 40_960]);
        let bare = run(d.path(), "a.nes", &nes, &Action::Strip).unwrap();
        assert_eq!(bare, nes[16..]);
        // Back from the original's header.
        let header = Header::From(d.path().join("a.nes"));
        let again = run(d.path(), "b.nes", &bare, &Action::Insert { header }).unwrap();
        assert_eq!(again, nes);
        assert_eq!(
            run(d.path(), "c.nes", &nes, &Action::Strip).map(|_| ()),
            Ok(())
        );
        assert_eq!(
            prepare(
                &d.path().join("a.nes"),
                &Action::Insert {
                    header: Header::Snes
                }
            ),
            Err("romAdjustHasHeader".into())
        );
        // A Super Nintendo copier's block, and the extension it brings.
        let sfc = vec![1u8; 1 << 19];
        std::fs::write(d.path().join("g.sfc"), &sfc).unwrap();
        let s = prepare(
            &d.path().join("g.sfc"),
            &Action::Insert {
                header: Header::Snes,
            },
        )
        .unwrap();
        assert_eq!((s.prefix.len(), s.prefix[0], s.ext), (512, 64, Some("smc")));
        let smc = run(
            d.path(),
            "h.sfc",
            &sfc,
            &Action::Insert {
                header: Header::Snes,
            },
        )
        .unwrap();
        let p = d.path().join("i.smc");
        std::fs::write(&p, &smc).unwrap();
        let s = prepare(&p, &Action::Strip).unwrap();
        assert_eq!((s.skip, s.ext), (512, Some("sfc")));
        // A Lynx header made from the size.
        let lyx = vec![3u8; 1 << 18];
        let lnx = run(
            d.path(),
            "j.lyx",
            &lyx,
            &Action::Insert {
                header: Header::Lynx,
            },
        )
        .unwrap();
        assert_eq!(&lnx[..4], b"LYNX");
        assert_eq!(u16::from_le_bytes([lnx[4], lnx[5]]), 1024);
        assert_eq!(lnx.len(), 64 + (1 << 18));
    }

    #[test]
    fn disk_and_database_headers_are_made() {
        let d = tempfile::tempdir().unwrap();
        // Two disk sides: FDS, 2, then zeros.
        let fds = run(
            d.path(),
            "a.fds",
            &vec![7u8; 131_000],
            &Action::Insert {
                header: Header::Fds,
            },
        )
        .unwrap();
        assert_eq!(&fds[..5], b"FDS\x1a\x02");
        assert!(fds[5..16].iter().all(|&b| b == 0));
        assert_eq!(
            run(
                d.path(),
                "b.fds",
                &[7u8; 1000],
                &Action::Insert {
                    header: Header::Fds
                }
            ),
            Err("romAdjustBadSize".into())
        );
        // A ROM the database has, found by its SHA-1; one it has not.
        let rom = vec![9u8; 24_576];
        std::fs::write(d.path().join("c.nes"), &rom).unwrap();
        let sha = crate::rom::nesdb::file_sha1(&d.path().join("c.nes")).unwrap();
        let db = d.path().join("db.xml");
        std::fs::write(
            &db,
            format!(
                r#"<nes20db><game><prgrom size="16384"/><chrrom size="8192"/><rom size="24576" sha1="{sha}"/><pcb mapper="1" submapper="0" mirroring="H" battery="1"/><console type="0" region="0"/><expansion type="1"/></game></nes20db>"#
            ),
        )
        .unwrap();
        let header = Header::NesDb(db.clone());
        let out = run(d.path(), "d.nes", &rom, &Action::Insert { header }).unwrap();
        assert_eq!(&out[..16], b"NES\x1a\x01\x01\x12\x08\0\0\0\0\0\0\0\x01");
        assert_eq!(out[16..], rom);
        let header = Header::NesDb(db);
        assert_eq!(
            run(d.path(), "e.nes", &[1u8; 100], &Action::Insert { header }),
            Err("romAdjustNotInNesDb".into())
        );
    }
}
