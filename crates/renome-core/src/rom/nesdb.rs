//! NES headers from a file the person downloads; nothing of it ships with
//! the program. Two kinds are read:
//!
//! - the community's XML of NES 2.0 headers (`nes20db.xml`): each `<game>`
//!   gives the SHA-1 of the ROM without its header (`<rom>`: trainer, PRG,
//!   CHR, other ROMs and any bytes after them, in the file's order) and the
//!   cartridge's facts (mapper, sizes, mirroring, memory, console, region,
//!   expansion device); the 16 header bytes are built from those facts as
//!   the NES 2.0 format lays them out;
//! - a DAT of headered NES ROMs whose `<rom>` lines carry the header itself
//!   (`header="4E 45 53 1A …"`, as the preservation group's headered DAT
//!   has it): the size, CRC-32 and SHA-1 there are of the whole file, so a
//!   ROM without its header is found by putting each candidate's header in
//!   front of it and checking those.
//!
//! The file is read once and kept while its size and date do not change.

use roxmltree::{Document, Node};
use sha1::{Digest, Sha1};
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

/// SHA-1 (upper-case hex) of the ROM without its header → its header.
pub type Table = HashMap<String, [u8; 16]>;

/// A header a DAT gives, with the CRC-32 and SHA-1 of the whole file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Headed {
    pub header: [u8; 16],
    pub crc32: u32,
    pub sha1: Option<[u8; 20]>,
}

/// Where headers come from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// The NES 2.0 database.
    Db(Table),
    /// A headered DAT, by the size of the ROM without its header.
    Dat(HashMap<u64, Vec<Headed>>),
}

/// A ROM bigger than this is not looked for in a DAT (no NES ROM is).
const MAX_ROM: u64 = 64 << 20;

impl Source {
    /// The header for the ROM at `path` (which has none), if the file
    /// knows it. Error key `romAdjustNesDbAmbiguous` when a DAT lists the
    /// same ROM under two different headers (versions of the same
    /// content, such as two regions): none is picked for the person.
    pub fn find(&self, path: &Path) -> Result<Option<[u8; 16]>, String> {
        let io = |e: std::io::Error| e.to_string();
        match self {
            Source::Db(t) => Ok(t.get(&file_sha1(path).map_err(io)?).copied()),
            Source::Dat(by_size) => {
                let size = std::fs::metadata(path).map_err(io)?.len();
                let Some(cands) = by_size.get(&size).filter(|_| size <= MAX_ROM) else {
                    return Ok(None);
                };
                let body = std::fs::read(path).map_err(io)?;
                let mut found: Option<[u8; 16]> = None;
                for c in cands {
                    let mut crc = crc32fast::Hasher::new();
                    crc.update(&c.header);
                    crc.update(&body);
                    if crc.finalize() != c.crc32 {
                        continue;
                    }
                    if let Some(want) = c.sha1 {
                        let mut sha = Sha1::new();
                        sha.update(c.header);
                        sha.update(&body);
                        if sha.finalize()[..] != want {
                            continue;
                        }
                    }
                    match found {
                        Some(h) if h != c.header => {
                            return Err("romAdjustNesDbAmbiguous".into());
                        }
                        _ => found = Some(c.header),
                    }
                }
                Ok(found)
            }
        }
    }
}

/// The file kept from the last time, with its size and date.
type Kept = Option<(PathBuf, u64, Option<SystemTime>, Arc<Source>)>;
static KEPT: Mutex<Kept> = Mutex::new(None);

/// The database or DAT at `path`, read (or the one kept from the last
/// time). Error key `romNesDbBad` when it is neither, or gives no header.
pub fn load(path: &Path) -> Result<Arc<Source>, String> {
    let meta = std::fs::metadata(path).map_err(|_| "romNesDbBad".to_string())?;
    let (size, date) = (meta.len(), meta.modified().ok());
    if let Ok(kept) = KEPT.lock()
        && let Some((p, s, d, t)) = kept.as_ref()
        && p == path
        && *s == size
        && *d == date
    {
        return Ok(t.clone());
    }
    let bytes = std::fs::read(path).map_err(|_| "romNesDbBad".to_string())?;
    let text = String::from_utf8_lossy(&bytes);
    let source = Arc::new(parse_source(text.trim_start_matches('\u{feff}'))?);
    if let Ok(mut kept) = KEPT.lock() {
        *kept = Some((path.to_path_buf(), size, date, source.clone()));
    }
    Ok(source)
}

/// Either kind of file, told by its root element.
pub fn parse_source(text: &str) -> Result<Source, String> {
    let opts = roxmltree::ParsingOptions {
        allow_dtd: true,
        ..Default::default()
    };
    let doc = Document::parse_with_options(text, opts).map_err(|_| "romNesDbBad".to_string())?;
    match doc.root_element().tag_name().name() {
        "nes20db" => table_of(&doc).map(Source::Db),
        "datafile" => dat_headers(&doc).map(Source::Dat),
        _ => Err("romNesDbBad".into()),
    }
}

/// The table of a NES 2.0 database's text.
pub fn parse(text: &str) -> Result<Table, String> {
    match parse_source(text)? {
        Source::Db(t) => Ok(t),
        Source::Dat(_) => Err("romNesDbBad".into()),
    }
}

fn table_of(doc: &Document) -> Result<Table, String> {
    let mut out = Table::new();
    for game in doc
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("game"))
    {
        let Some(sha1) = child(game, "rom").and_then(|r| r.attribute("sha1")) else {
            continue;
        };
        if let Some(h) = header_of(game) {
            out.insert(sha1.to_ascii_uppercase(), h);
        }
    }
    if out.is_empty() {
        return Err("romNesDbBad".into());
    }
    Ok(out)
}

/// Hex digits (spaces allowed between them) as bytes.
fn hex_bytes(s: &str) -> Option<Vec<u8>> {
    let digits: Vec<u8> = s.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if !digits.len().is_multiple_of(2) {
        return None;
    }
    digits
        .chunks(2)
        .map(|p| u8::from_str_radix(std::str::from_utf8(p).ok()?, 16).ok())
        .collect()
}

/// The `<rom>` lines of a DAT that carry a 16-byte NES header.
fn dat_headers(doc: &Document) -> Result<HashMap<u64, Vec<Headed>>, String> {
    let mut out: HashMap<u64, Vec<Headed>> = HashMap::new();
    for rom in doc.descendants().filter(|n| n.has_tag_name("rom")) {
        let Some(header) = rom
            .attribute("header")
            .and_then(hex_bytes)
            .and_then(|h| <[u8; 16]>::try_from(h).ok())
            .filter(|h| h.starts_with(b"NES\x1a"))
        else {
            continue;
        };
        let size: u64 = match rom.attribute("size").and_then(|v| v.trim().parse().ok()) {
            Some(s) if s > 16 => s,
            _ => continue,
        };
        let Some(crc32) = rom
            .attribute("crc")
            .and_then(|v| u32::from_str_radix(v.trim(), 16).ok())
        else {
            continue;
        };
        let sha1 = rom
            .attribute("sha1")
            .and_then(hex_bytes)
            .and_then(|b| <[u8; 20]>::try_from(b).ok());
        out.entry(size - 16).or_default().push(Headed {
            header,
            crc32,
            sha1,
        });
    }
    if out.is_empty() {
        return Err("romNesDbBad".into());
    }
    Ok(out)
}

fn child<'a, 'i>(n: Node<'a, 'i>, tag: &str) -> Option<Node<'a, 'i>> {
    n.children().find(|c| c.has_tag_name(tag))
}

fn num(n: Option<Node>, attr: &str) -> u64 {
    n.and_then(|n| n.attribute(attr))
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(0)
}

/// The 4-bit shift count of a RAM size (`64 << count` bytes; 0: none).
fn shift(size: u64) -> Option<u8> {
    if size == 0 {
        return Some(0);
    }
    (1..=15u8).find(|&c| 64u64 << c == size)
}

/// A ROM size as (low byte, high nibble), in `unit`s or, when that cannot
/// say it, in the exponent-multiplier form (`2^E × (2·MM+1)`, nibble F).
fn rom_size(size: u64, unit: u64) -> Option<(u8, u8)> {
    if size.is_multiple_of(unit) && size / unit < 0xF00 {
        let n = size / unit;
        return Some(((n & 0xFF) as u8, (n >> 8) as u8));
    }
    for mm in 0..4u64 {
        let m = mm * 2 + 1;
        if size.is_multiple_of(m) && (size / m).is_power_of_two() {
            let e = (size / m).trailing_zeros() as u64;
            if e < 64 {
                return Some((((e << 2) | mm) as u8, 0xF));
            }
        }
    }
    None
}

/// The NES 2.0 header of one `<game>`; `None` when a size cannot be told.
pub fn header_of(game: Node) -> Option<[u8; 16]> {
    let pcb = child(game, "pcb");
    let console = child(game, "console");
    let mapper = num(pcb, "mapper");
    let sub = num(pcb, "submapper");
    let (prg_lo, prg_hi) = rom_size(num(child(game, "prgrom"), "size"), 16 * 1024)?;
    let (chr_lo, chr_hi) = rom_size(num(child(game, "chrrom"), "size"), 8 * 1024)?;
    let mut h = [0u8; 16];
    h[..4].copy_from_slice(b"NES\x1a");
    h[4] = prg_lo;
    h[5] = chr_lo;
    // Flags 6: the hard-wired nametable layout (bit 0: vertical mirroring;
    // bit 3: the other layouts, four-screen or, for the boards that use it
    // so, one-screen), battery, trainer, the mapper's low nibble.
    let mut f6 = match pcb.and_then(|p| p.attribute("mirroring")).unwrap_or("H") {
        "V" => 0x01,
        // UNROM 512 tells four-screen with both bits; the Magic Floor
        // board's one-screen is the second (CIRAM A10 from PPU A13), as
        // headered sets have it.
        "4" if mapper == 30 => 0x09,
        "1" if mapper == 218 => 0x09,
        "4" | "1" => 0x08,
        _ => 0x00,
    };
    if num(pcb, "battery") != 0 {
        f6 |= 0x02;
    }
    if child(game, "trainer").is_some() {
        f6 |= 0x04;
    }
    h[6] = f6 | (((mapper & 0x0F) as u8) << 4);
    // Flags 7: console type, the NES 2.0 mark, the mapper's middle nibble.
    let kind = num(console, "type");
    let base_kind = if kind <= 2 { kind as u8 } else { 3 };
    h[7] = base_kind | 0x08 | ((mapper & 0xF0) as u8);
    h[8] = (((mapper >> 8) & 0x0F) as u8) | (((sub & 0x0F) as u8) << 4);
    h[9] = prg_hi | (chr_hi << 4);
    h[10] = shift(num(child(game, "prgram"), "size"))?
        | (shift(num(child(game, "prgnvram"), "size"))? << 4);
    h[11] = shift(num(child(game, "chrram"), "size"))?
        | (shift(num(child(game, "chrnvram"), "size"))? << 4);
    h[12] = (num(console, "region") & 0x03) as u8;
    h[13] = if base_kind == 1 {
        let vs = child(game, "vs");
        ((num(vs, "ppu") & 0x0F) as u8) | (((num(vs, "hardware") & 0x0F) as u8) << 4)
    } else if base_kind == 3 {
        (kind & 0x0F) as u8
    } else {
        0
    };
    h[14] = game
        .children()
        .filter(|c| c.has_tag_name("miscrom"))
        .map(|c| num(Some(c), "number"))
        .max()
        .unwrap_or(0)
        .min(3) as u8;
    h[15] = (num(child(game, "expansion"), "type") & 0x7F) as u8;
    Some(h)
}

/// The SHA-1 (upper-case hex) of a whole file.
pub fn file_sha1(path: &Path) -> std::io::Result<String> {
    let mut f = File::open(path)?;
    let mut sha = Sha1::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        sha.update(&buf[..n]);
    }
    Ok(sha.finalize().iter().map(|b| format!("{b:02X}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const DB: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<nes20db date="2000-01-01">
  <game><!-- Made Up\One.nes -->
    <prgrom size="32768" crc32="00000000" sha1="1111111111111111111111111111111111111111" />
    <chrrom size="8192" crc32="00000000" sha1="2222222222222222222222222222222222222222" />
    <rom size="40960" crc32="00000000" sha1="aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" />
    <pcb mapper="0" submapper="0" mirroring="V" battery="0" />
    <console type="0" region="0" />
    <expansion type="1" />
  </game>
  <game><!-- Made Up\Two.nes -->
    <trainer size="512" crc32="00000000" sha1="3333333333333333333333333333333333333333" />
    <prgrom size="262144" crc32="00000000" sha1="4444444444444444444444444444444444444444" />
    <rom size="262656" crc32="00000000" sha1="BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB" />
    <prgnvram size="8192" />
    <chrram size="8192" />
    <pcb mapper="301" submapper="2" mirroring="4" battery="1" />
    <console type="1" region="1" />
    <vs hardware="5" ppu="3" />
    <miscrom number="1" size="16" crc32="00000000" sha1="5555555555555555555555555555555555555555" />
    <expansion type="42" />
  </game>
  <game><!-- Made Up\Three.nes -->
    <prgrom size="24576" crc32="00000000" sha1="6666666666666666666666666666666666666666" />
    <rom size="24576" crc32="00000000" sha1="CCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCC" />
    <pcb mapper="30" submapper="0" mirroring="4" battery="0" />
    <console type="10" region="2" />
    <expansion type="0" />
  </game>
</nes20db>"#;

    #[test]
    fn headers_are_built_from_the_facts() {
        let t = parse(DB).unwrap();
        assert_eq!(t.len(), 3);
        // Two 16 KiB banks, one 8 KiB bank, vertical mirroring, NES 2.0.
        assert_eq!(
            t["AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"],
            [
                b'N', b'E', b'S', 0x1A, 2, 1, 0x01, 0x08, 0, 0, 0, 0, 0, 0, 0, 1
            ]
        );
        // Mapper 301 = 0x12D: 0xD in flags 6, 0x2 in flags 7, 0x1 in byte 8
        // with submapper 2; four-screen, battery, trainer; Vs. System.
        let two = t["BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB"];
        assert_eq!(two[4], 16);
        assert_eq!(two[5], 0);
        assert_eq!(two[6], 0xD0 | 0x08 | 0x02 | 0x04);
        assert_eq!(two[7], 0x20 | 0x08 | 0x01);
        assert_eq!(two[8], 0x21);
        assert_eq!(two[10], 7 << 4);
        assert_eq!(two[11], 7);
        assert_eq!(two[12], 1);
        assert_eq!(two[13], 0x53);
        assert_eq!(two[14], 1);
        assert_eq!(two[15], 42);
        // 24 KiB is not whole 16 KiB banks: exponent 13, multiplier 3.
        let three = t["CCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCC"];
        assert_eq!((three[4], three[9] & 0x0F), ((13 << 2) | 1, 0xF));
        assert_eq!(three[6], 0xE9);
        assert_eq!(three[7] & 0x03, 3);
        assert_eq!(three[13], 10);
        assert_eq!(three[12], 2);
    }

    #[test]
    fn a_headered_dat_gives_its_headers() {
        let d = tempfile::tempdir().unwrap();
        let body = vec![3u8; 24_576];
        let header = *b"NES\x1a\x01\x01\x01\x08\0\0\0\0\0\0\0\x01";
        let mut whole = header.to_vec();
        whole.extend_from_slice(&body);
        let sha: String = Sha1::digest(&whole)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let hex: Vec<String> = header.iter().map(|b| format!("{b:02X}")).collect();
        let dat = format!(
            r#"<?xml version="1.0"?><datafile><header><name>Made Up (Headered)</name></header>
            <game name="One"><rom name="One.nes" size="{}" crc="{:08x}" sha1="{sha}" header="{}"/></game>
            <game name="Decoy"><rom name="Decoy.nes" size="{}" crc="00000000" header="4E 45 53 1A 02 01 00 08 00 00 00 00 00 00 00 01"/></game>
            <game name="Other"><rom name="Other.md" size="100" crc="00000000" header="T-50086-00"/></game>
            </datafile>"#,
            whole.len(),
            crc32fast::hash(&whole),
            hex.join(" "),
            whole.len()
        );
        let src = parse_source(&dat).unwrap();
        let rom = d.path().join("one.nes");
        std::fs::write(&rom, &body).unwrap();
        assert_eq!(src.find(&rom).unwrap(), Some(header));
        let other = d.path().join("two.nes");
        std::fs::write(&other, vec![4u8; 24_576]).unwrap();
        assert_eq!(src.find(&other).unwrap(), None);
        // The same ROM under two headers: none is picked.
        let other_header = *b"NES\x1a\x01\x01\x01\x08\0\0\0\0\x01\0\0\x01";
        let mut other_whole = other_header.to_vec();
        other_whole.extend_from_slice(&body);
        let hex2: Vec<String> = other_header.iter().map(|b| format!("{b:02X}")).collect();
        let two = dat.replace(
            "</datafile>",
            &format!(
                r#"<game name="One (Europe)"><rom name="One (Europe).nes" size="{}" crc="{:08x}" header="{}"/></game></datafile>"#,
                other_whole.len(),
                crc32fast::hash(&other_whole),
                hex2.join(" ")
            ),
        );
        assert_eq!(
            parse_source(&two).unwrap().find(&rom),
            Err("romAdjustNesDbAmbiguous".into())
        );
        // A DAT without NES headers gives nothing to use.
        assert_eq!(
            parse_source(
                r#"<datafile><game name="x"><rom name="x" size="9" crc="0"/></game></datafile>"#
            ),
            Err("romNesDbBad".into())
        );
    }

    #[test]
    fn other_files_are_refused() {
        assert_eq!(parse("<datafile/>"), Err("romNesDbBad".into()));
        assert_eq!(parse("not xml"), Err("romNesDbBad".into()));
    }
}
