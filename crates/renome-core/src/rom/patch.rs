//! Patches for ROMs and disc images (IPS, IPS32, UPS, BPS, PPF and xdelta): the patched
//! file is made new, beside the original, which is never touched. UPS and
//! BPS carry checksums of the file they are for, of the result and of
//! themselves: all are checked, so a patch for another file is refused
//! rather than writing garbage. IPS has none, so it is applied as asked.

/// The formats this reads, told from the first bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Ips,
    Ips32,
    Ups,
    Bps,
    /// PPF versions 1, 2 and 3 (the PlayStation image patches).
    Ppf,
    /// VCDIFF, the xdelta patches.
    Xdelta,
}

impl Format {
    pub fn of(patch: &[u8]) -> Option<Format> {
        if patch.starts_with(b"PATCH") {
            Some(Format::Ips)
        } else if patch.starts_with(b"IPS32") {
            Some(Format::Ips32)
        } else if patch.starts_with(b"UPS1") {
            Some(Format::Ups)
        } else if patch.starts_with(b"BPS1") {
            Some(Format::Bps)
        } else if patch.starts_with(b"PPF10")
            || patch.starts_with(b"PPF20")
            || patch.starts_with(b"PPF30")
        {
            Some(Format::Ppf)
        } else if super::vcdiff::is_vcdiff(patch) {
            Some(Format::Xdelta)
        } else {
            None
        }
    }
}

/// The extensions of the patches: for choosing files.
pub const EXTENSIONS: [&str; 8] = [
    "ips", "ups", "bps", "ips32", "ppf", "xdelta", "xdelta3", "vcdiff",
];

/// Text keys: `patchUnknown`, `patchBroken` (cut or inconsistent),
/// `patchSource` (it is for another file), `patchChecksum` (the patch is
/// damaged), `patchResult` (what it made is not what it says).
pub fn apply(rom: &[u8], patch: &[u8]) -> Result<Vec<u8>, String> {
    match Format::of(patch).ok_or("patchUnknown")? {
        Format::Ips => ips(rom, patch, false),
        Format::Ips32 => ips(rom, patch, true),
        Format::Ups => ups(rom, patch),
        Format::Bps => bps(rom, patch),
        Format::Ppf => ppf(rom, patch),
        Format::Xdelta => super::vcdiff::apply(rom, patch),
    }
}

/// What was done about the 512-byte copier header old SNES ROMs carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Copier {
    /// The patch was made for the ROM with the header and the ROM has
    /// none: it was applied over a blank header, taken away after.
    ForHeadered,
    /// The patch was made for the ROM without the header and the ROM has
    /// one: it was applied after the header, which was put back.
    ForHeaderless,
}

/// `apply`, for a SNES ROM (`snes`: the unpatched ROM was told SNES by its
/// header, `fixsum::snes_header`). A UPS or BPS for the ROM without the
/// copier header, given the ROM with it, is applied after the header (its
/// sum says so). An IPS does not say which ROM it is for,
/// and many were made for the ROM with a copier header: applied to the
/// other kind, every change lands 512 bytes off. When the result's size
/// shows it (a SNES ROM is a multiple of 1 KB, 512 more with the header,
/// and the patch moved it from one to the other), the patch is applied
/// again the right way, and the result keeps the form of the ROM given.
/// When the size does not move, the header's sums decide when the patch
/// writes them: a new pair right where the header is only the other way
/// (or sums right only the other way) means the other kind. Otherwise it
/// cannot be told, and the patch is applied as it is.
pub fn apply_snes(
    rom: &[u8],
    patch: &[u8],
    snes: bool,
) -> Result<(Vec<u8>, Option<Copier>), String> {
    let had = rom.len() % 1024 == 512;
    // A UPS or BPS made for the ROM without the header says so by its sum.
    if snes && had && fits(rom, patch) == Some(false) && fits(&rom[512..], patch) == Some(true) {
        let mut fixed = rom[..512].to_vec();
        fixed.extend_from_slice(&apply(&rom[512..], patch)?);
        return Ok((fixed, Some(Copier::ForHeaderless)));
    }
    let out = apply(rom, patch)?;
    if !snes || !matches!(Format::of(patch), Some(Format::Ips | Format::Ips32)) {
        return Ok((out, None));
    }
    // The patch applied the other way, kept in the form of the ROM given.
    let (other, kind) = if had {
        let mut o = rom[..512].to_vec();
        o.extend_from_slice(&apply(&rom[512..], patch)?);
        (o, Copier::ForHeaderless)
    } else {
        let mut with = vec![0u8; 512];
        with.extend_from_slice(rom);
        let made = apply(&with, patch)?;
        (
            made.get(512..).unwrap_or_default().to_vec(),
            Copier::ForHeadered,
        )
    };
    let form = |b: &[u8]| b.len() % 1024 == 512;
    // The size moved from one kind to the other: only the other way keeps it.
    if form(&out) != had {
        if form(&other) == had {
            return Ok((other, Some(kind)));
        }
        return Ok((out, None));
    }
    // The size does not tell. Many patches write the two sums of the
    // internal header (checksum and its complement) for the ROM they were
    // made for: a new pair of them right where the ROM's header is, only
    // the other way (or a ROM whose sums are right only the other way),
    // says the patch is for the other kind.
    if let Some((copier, h)) = super::fixsum::snes_header(rom) {
        let at = copier + h + 0x1C;
        let new_pair = |b: &[u8]| {
            b.get(at..at + 4).is_some_and(|f| {
                f != &rom[at..at + 4]
                    && u16::from_le_bytes([f[0], f[1]]) ^ u16::from_le_bytes([f[2], f[3]]) == 0xFFFF
            })
        };
        let right = |b: &[u8]| super::fixsum::snes_header(b).is_some();
        if (new_pair(&other) && !new_pair(&out)) || (right(&other) && !right(&out)) {
            return Ok((other, Some(kind)));
        }
    }
    Ok((out, None))
}

/// Whether the patch can say that `rom` is the file it is for: `Some(false)`
/// when it says it is not (UPS and BPS by the CRC of the source, PPF 2 and
/// 3 by the block of the image they keep); `None` when it cannot say (IPS,
/// xdelta).
pub fn fits(rom: &[u8], patch: &[u8]) -> Option<bool> {
    match Format::of(patch)? {
        Format::Ups | Format::Bps => source_crc(patch).map(|c| c == crc(rom)),
        Format::Ppf => {
            ppf_block(patch).map(|(at, block)| rom.get(at..at + block.len()) == Some(block))
        }
        _ => None,
    }
}

/// A fixed text of PPF: the description is 50 bytes after the five of the
/// magic and one of encoding.
const PPF_DESC: usize = 50;

/// The block of the source image a PPF 2 or 3 patch keeps (where it is in
/// the image, and its bytes).
fn ppf_block(p: &[u8]) -> Option<(usize, &[u8])> {
    match p.get(..5)? {
        b"PPF20" => p
            .get(6 + PPF_DESC + 4..6 + PPF_DESC + 4 + 1024)
            .map(|b| (0x9320, b)),
        b"PPF30" => {
            let kind = *p.get(6 + PPF_DESC)?;
            let check = *p.get(6 + PPF_DESC + 1)?;
            if check == 0 {
                return None;
            }
            let at = 6 + PPF_DESC + 4;
            p.get(at..at + 1024)
                .map(|b| (if kind == 0 { 0x9320 } else { 0x80A0 }, b))
        }
        _ => None,
    }
}

fn ppf(rom: &[u8], p: &[u8]) -> Result<Vec<u8>, String> {
    // Where the records start and how wide an offset is.
    let (start, wide, undo) = match p.get(..5).ok_or_else(broken)? {
        b"PPF10" => (6 + PPF_DESC, false, false),
        b"PPF20" => {
            let size = u32::from_le_bytes(
                p.get(6 + PPF_DESC..6 + PPF_DESC + 4)
                    .ok_or_else(broken)?
                    .try_into()
                    .map_err(|_| broken())?,
            ) as usize;
            if size != rom.len() {
                return Err("patchSource".into());
            }
            (6 + PPF_DESC + 4 + 1024, false, false)
        }
        _ => {
            let h = 6 + PPF_DESC;
            let (check, undo) = (
                *p.get(h + 1).ok_or_else(broken)?,
                *p.get(h + 2).ok_or_else(broken)? != 0,
            );
            (h + 4 + if check != 0 { 1024 } else { 0 }, true, undo)
        }
    };
    if fits(rom, p) == Some(false) {
        return Err("patchSource".into());
    }
    // The records end where the file id text begins, when there is one.
    let marker = b"@BEGIN_FILE_ID.DIZ";
    let end = p
        .windows(marker.len())
        .rposition(|w| w == marker)
        .filter(|i| *i >= start)
        .unwrap_or(p.len());
    let mut out = rom.to_vec();
    let mut at = start;
    let off_len = if wide { 8 } else { 4 };
    while at < end {
        let o = p.get(at..at + off_len).ok_or_else(broken)?;
        let offset = o.iter().rev().fold(0u64, |a, b| (a << 8) | *b as u64) as usize;
        let n = *p.get(at + off_len).ok_or_else(broken)? as usize;
        at += off_len + 1;
        let data = p.get(at..at + n).ok_or_else(broken)?;
        at += n + if undo { n } else { 0 };
        let stop = offset.checked_add(n).ok_or_else(broken)?;
        if stop > 1 << 30 {
            return Err(broken());
        }
        if out.len() < stop {
            out.resize(stop, 0);
        }
        out[offset..stop].copy_from_slice(data);
    }
    if at != end {
        return Err(broken());
    }
    Ok(out)
}

/// The checksum (CRC-32) patches use for files.
pub fn crc(bytes: &[u8]) -> u32 {
    crc32fast::hash(bytes)
}

/// The checksum a UPS or BPS patch says its source file has.
pub fn source_crc(patch: &[u8]) -> Option<u32> {
    match Format::of(patch)? {
        Format::Ups | Format::Bps if patch.len() >= 12 => Some(u32::from_le_bytes(
            patch[patch.len() - 12..patch.len() - 8].try_into().ok()?,
        )),
        _ => None,
    }
}

fn broken() -> String {
    "patchBroken".into()
}

fn ips(rom: &[u8], patch: &[u8], wide: bool) -> Result<Vec<u8>, String> {
    let (head, eof, off_len): (usize, &[u8], usize) = if wide {
        (5, b"EEOF", 4)
    } else {
        (5, b"EOF", 3)
    };
    let mut out = rom.to_vec();
    let mut at = head;
    loop {
        let rest = patch.get(at..).ok_or_else(broken)?;
        if rest.starts_with(eof) {
            // An optional length to cut the file to; other bytes after the
            // end mark are left over by old tools, and ignored.
            let after = &rest[eof.len()..];
            if after.len() == 3 {
                let n =
                    ((after[0] as usize) << 16) | ((after[1] as usize) << 8) | after[2] as usize;
                out.truncate(n);
            }
            return Ok(out);
        }
        if rest.len() < off_len + 2 {
            return Err(broken());
        }
        let offset = rest[..off_len]
            .iter()
            .fold(0usize, |a, b| (a << 8) | *b as usize);
        let size = ((rest[off_len] as usize) << 8) | rest[off_len + 1] as usize;
        at += off_len + 2;
        let (len, fill): (usize, Option<u8>) = if size == 0 {
            let r = patch.get(at..at + 3).ok_or_else(broken)?;
            at += 3;
            (((r[0] as usize) << 8) | r[1] as usize, Some(r[2]))
        } else {
            (size, None)
        };
        let end = offset.checked_add(len).ok_or_else(broken)?;
        if end > 1 << 30 {
            return Err(broken());
        }
        if out.len() < end {
            out.resize(end, 0);
        }
        match fill {
            Some(v) => out[offset..end].fill(v),
            None => {
                let data = patch.get(at..at + len).ok_or_else(broken)?;
                out[offset..end].copy_from_slice(data);
                at += len;
            }
        }
    }
}

/// A number as UPS and BPS write it: seven bits at a time, low first, the
/// last byte has the top bit set.
fn varint(buf: &[u8], at: &mut usize) -> Result<u64, String> {
    let (mut x, mut shift) = (0u64, 1u64);
    loop {
        let b = *buf.get(*at).ok_or_else(broken)?;
        *at += 1;
        x = x
            .checked_add(((b & 0x7f) as u64).checked_mul(shift).ok_or_else(broken)?)
            .ok_or_else(broken)?;
        if b & 0x80 != 0 {
            return Ok(x);
        }
        shift = shift.checked_shl(7).ok_or_else(broken)?;
        x = x.checked_add(shift).ok_or_else(broken)?;
    }
}

fn crc_at(patch: &[u8], from_end: usize) -> u32 {
    let i = patch.len() - from_end;
    u32::from_le_bytes([patch[i], patch[i + 1], patch[i + 2], patch[i + 3]])
}

/// The three checksums at the end of a UPS or BPS patch, checked: the
/// patch's own, and the source's. Returns (source, target).
fn footer(rom: &[u8], patch: &[u8]) -> Result<(u32, u32), String> {
    if patch.len() < 16 {
        return Err(broken());
    }
    if crc32fast::hash(&patch[..patch.len() - 4]) != crc_at(patch, 4) {
        return Err("patchChecksum".into());
    }
    let (src, dst) = (crc_at(patch, 12), crc_at(patch, 8));
    if crc32fast::hash(rom) != src {
        return Err("patchSource".into());
    }
    Ok((src, dst))
}

/// The target the patch says it makes must have the checksum it says.
fn check_target(out: &[u8], dst: u32) -> Result<Vec<u8>, String> {
    if crc32fast::hash(out) == dst {
        Ok(out.to_vec())
    } else {
        Err("patchResult".into())
    }
}

fn ups(rom: &[u8], patch: &[u8]) -> Result<Vec<u8>, String> {
    let (_, dst) = footer(rom, patch)?;
    let body = &patch[..patch.len() - 12];
    let mut at = 4;
    let in_size = varint(body, &mut at)? as usize;
    let out_size = varint(body, &mut at)? as usize;
    if in_size != rom.len() || out_size > 1 << 30 {
        return Err("patchSource".into());
    }
    let mut out = rom.to_vec();
    out.resize(out_size, 0);
    let mut pos = 0usize;
    while at < body.len() {
        pos = pos
            .checked_add(varint(body, &mut at)? as usize)
            .ok_or_else(broken)?;
        loop {
            let b = *body.get(at).ok_or_else(broken)?;
            at += 1;
            if b == 0 {
                pos += 1;
                break;
            }
            if pos >= out.len() {
                return Err(broken());
            }
            out[pos] ^= b;
            pos += 1;
        }
    }
    check_target(&out, dst)
}

fn bps(rom: &[u8], patch: &[u8]) -> Result<Vec<u8>, String> {
    let (_, dst) = footer(rom, patch)?;
    let body = &patch[..patch.len() - 12];
    let mut at = 4;
    let in_size = varint(body, &mut at)? as usize;
    let out_size = varint(body, &mut at)? as usize;
    let meta = varint(body, &mut at)? as usize;
    at = at.checked_add(meta).ok_or_else(broken)?;
    if in_size != rom.len() || out_size > 1 << 30 || at > body.len() {
        return Err("patchSource".into());
    }
    let mut out: Vec<u8> = Vec::with_capacity(out_size);
    let (mut src_rel, mut dst_rel) = (0i64, 0i64);
    while at < body.len() {
        let data = varint(body, &mut at)?;
        let len = (data >> 2) as usize + 1;
        if out.len() + len > out_size {
            return Err(broken());
        }
        match data & 3 {
            0 => {
                // The source's bytes at the same place.
                let from = out.len();
                let chunk = rom.get(from..from + len).ok_or_else(broken)?;
                out.extend_from_slice(chunk);
            }
            1 => {
                let chunk = body.get(at..at + len).ok_or_else(broken)?;
                out.extend_from_slice(chunk);
                at += len;
            }
            kind => {
                let d = varint(body, &mut at)?;
                let delta = (d >> 1) as i64 * if d & 1 != 0 { -1 } else { 1 };
                if kind == 2 {
                    src_rel += delta;
                    let from = usize::try_from(src_rel).map_err(|_| broken())?;
                    let chunk = rom.get(from..from + len).ok_or_else(broken)?;
                    out.extend_from_slice(chunk);
                    src_rel += len as i64;
                } else {
                    dst_rel += delta;
                    let from = usize::try_from(dst_rel).map_err(|_| broken())?;
                    // Byte by byte: the copy may run into what it writes.
                    for k in 0..len {
                        let b = *out.get(from + k).ok_or_else(broken)?;
                        out.push(b);
                    }
                    dst_rel += len as i64;
                }
            }
        }
    }
    if out.len() != out_size {
        return Err(broken());
    }
    check_target(&out, dst)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(seed: u8, n: usize) -> Vec<u8> {
        (0..n)
            .map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed))
            .collect()
    }

    fn put_varint(v: &mut Vec<u8>, mut x: u64) {
        loop {
            let b = (x & 0x7f) as u8;
            x >>= 7;
            if x == 0 {
                v.push(b | 0x80);
                return;
            }
            v.push(b);
            x -= 1;
        }
    }

    fn seal(mut p: Vec<u8>, src: &[u8], dst: &[u8]) -> Vec<u8> {
        p.extend_from_slice(&crc32fast::hash(src).to_le_bytes());
        p.extend_from_slice(&crc32fast::hash(dst).to_le_bytes());
        let c = crc32fast::hash(&p);
        p.extend_from_slice(&c.to_le_bytes());
        p
    }

    #[test]
    fn ips_changes_fills_grows_and_cuts() {
        let rom = bytes(1, 100);
        let mut p = b"PATCH".to_vec();
        p.extend_from_slice(&[0, 0, 10, 0, 3, 9, 8, 7]); // 3 bytes at 10
        p.extend_from_slice(&[0, 0, 20, 0, 0, 0, 4, 0xAA]); // 4 x AA at 20
        p.extend_from_slice(&[0, 0, 120, 0, 2, 1, 2]); // beyond the end
        p.extend_from_slice(b"EOF");
        let out = apply(&rom, &p).unwrap();
        assert_eq!(&out[10..13], &[9, 8, 7]);
        assert_eq!(&out[20..24], &[0xAA; 4]);
        assert_eq!(out.len(), 122);
        assert_eq!(&out[120..], &[1, 2]);
        assert_eq!(out[0], rom[0]);
        p.extend_from_slice(&[0, 0, 50]); // cut to 50
        assert_eq!(apply(&rom, &p).unwrap().len(), 50);
        assert_eq!(apply(&rom, b"PATCH\x00\x00").unwrap_err(), "patchBroken");
    }

    /// A SNES ROM of 64 KB with right sums, and an IPS record.
    fn snes_rom() -> Vec<u8> {
        let mut rom = bytes(3, 0x10000);
        let h = 0x7FC0;
        let sum = super::super::fixsum::snes_sum(&rom, h);
        rom[h + 0x1C..h + 0x1E].copy_from_slice(&(sum ^ 0xFFFF).to_le_bytes());
        rom[h + 0x1E..h + 0x20].copy_from_slice(&sum.to_le_bytes());
        rom
    }
    fn ips_of(records: &[(usize, Vec<u8>)]) -> Vec<u8> {
        let mut p = b"PATCH".to_vec();
        for (at, data) in records {
            p.extend_from_slice(&(*at as u32).to_be_bytes()[1..]);
            p.extend_from_slice(&(data.len() as u16).to_be_bytes());
            p.extend_from_slice(data);
        }
        p.extend_from_slice(b"EOF");
        p
    }

    #[test]
    fn an_ips_for_the_other_kind_of_snes_rom_is_applied_the_right_way() {
        let rom = snes_rom();
        assert!(super::super::fixsum::snes_header(&rom).is_some());
        let mut headered = vec![0u8; 512];
        headered.extend_from_slice(&rom);
        // Made for the ROM with the header: one change, and 32 KB more.
        let for_headered = ips_of(&[(512 + 0x100, vec![9]), (512 + 0x10000, vec![7; 0x8000])]);
        let (out, c) = apply_snes(&rom, &for_headered, true).unwrap();
        assert_eq!(c, Some(Copier::ForHeadered));
        assert_eq!((out.len(), out[0x100], out[0x10000]), (0x18000, 9, 7));
        // Given the ROM it was made for, nothing to say.
        let (out, c) = apply_snes(&headered, &for_headered, true).unwrap();
        assert_eq!((c, out.len()), (None, 0x18200));
        // Made for the ROM without it, given the ROM with it.
        let for_headerless = ips_of(&[(0x100, vec![9]), (0x10000, vec![7; 0x8000])]);
        let (out, c) = apply_snes(&headered, &for_headerless, true).unwrap();
        assert_eq!(c, Some(Copier::ForHeaderless));
        assert_eq!(out.len(), 0x18200);
        assert_eq!((&out[..512], out[512 + 0x100]), (&headered[..512], 9));
        // The size does not move, but the patch writes a new pair of sums
        // where the header is, for the ROM with the copier header.
        let pair = [0x34u8, 0x12, 0xCB, 0xED];
        let sums = ips_of(&[(512 + 0x100, vec![9]), (512 + 0x7FDC, pair.to_vec())]);
        let (out, c) = apply_snes(&rom, &sums, true).unwrap();
        assert_eq!(c, Some(Copier::ForHeadered));
        assert_eq!(
            (out.len(), out[0x100], &out[0x7FDC..0x7FE0]),
            (0x10000, 9, &pair[..])
        );
        assert_eq!(apply_snes(&headered, &sums, true).unwrap().1, None);
        // When nothing tells, or the ROM is not SNES, it is applied as it
        // is.
        let small = ips_of(&[(512 + 0x100, vec![9])]);
        assert_eq!(
            apply_snes(&rom, &small, true).unwrap(),
            (apply(&rom, &small).unwrap(), None)
        );
        assert_eq!(apply_snes(&rom, &for_headered, false).unwrap().1, None);
    }

    #[test]
    fn ips_bytes_left_after_the_end_mark_are_ignored() {
        let rom = bytes(1, 16);
        let mut p = b"PATCH".to_vec();
        p.extend_from_slice(&[0, 0, 2, 0, 1, 9]);
        p.extend_from_slice(b"EOF");
        p.push(1); // one stray byte, as some old tools leave
        let out = apply(&rom, &p).unwrap();
        assert_eq!(out.len(), 16);
        assert_eq!(out[2], 9);
    }

    #[test]
    fn ups_xors_and_checks_everything() {
        let rom = bytes(2, 64);
        let mut out = rom.clone();
        out[5] ^= 0x0F;
        out[6] ^= 0xF0;
        out[40] ^= 0x33;
        let mut p = b"UPS1".to_vec();
        put_varint(&mut p, 64);
        put_varint(&mut p, 64);
        put_varint(&mut p, 5);
        p.extend_from_slice(&[0x0F, 0xF0, 0]);
        put_varint(&mut p, 40 - 8); // from after the 0 that ended the first
        p.extend_from_slice(&[0x33, 0]);
        let patch = seal(p, &rom, &out);
        assert_eq!(apply(&rom, &patch).unwrap(), out);
        assert_eq!(source_crc(&patch), Some(crc32fast::hash(&rom)));
        // Another file: refused. A damaged patch: refused.
        assert_eq!(apply(&bytes(3, 64), &patch).unwrap_err(), "patchSource");
        let mut bad = patch.clone();
        bad[8] ^= 1;
        assert_eq!(apply(&rom, &bad).unwrap_err(), "patchChecksum");
    }

    #[test]
    fn bps_reads_copies_and_checks_everything() {
        let rom = bytes(4, 50);
        let mut out = rom[..20].to_vec();
        out.extend_from_slice(b"HELLO"); // target read
        out.extend_from_slice(&rom[30..40]); // source copy
        out.extend_from_within(20..25); // target copy (HELLO again)
        let mut p = b"BPS1".to_vec();
        put_varint(&mut p, 50);
        put_varint(&mut p, out.len() as u64);
        put_varint(&mut p, 0);
        put_varint(&mut p, ((20 - 1) << 2) as u64); // source read 20
        put_varint(&mut p, (((5 - 1) << 2) | 1) as u64); // target read 5
        p.extend_from_slice(b"HELLO");
        put_varint(&mut p, (((10 - 1) << 2) | 2) as u64); // source copy 10
        put_varint(&mut p, 30 << 1); // from +30
        put_varint(&mut p, (((5 - 1) << 2) | 3) as u64); // target copy 5
        put_varint(&mut p, 20 << 1); // from 20
        let patch = seal(p, &rom, &out);
        assert_eq!(apply(&rom, &patch).unwrap(), out);
        assert_eq!(apply(&bytes(9, 50), &patch).unwrap_err(), "patchSource");
    }

    #[test]
    fn unknown_formats_are_told() {
        assert_eq!(Format::of(b"nope"), None);
        assert_eq!(apply(b"x", b"nope").unwrap_err(), "patchUnknown");
    }

    #[test]
    fn ppf_versions_and_the_block_that_says_the_image_is_right() {
        let mut img = vec![0u8; 0x9320 + 2048];
        for (i, b) in img.iter_mut().enumerate() {
            *b = (i % 251) as u8;
        }
        // PPF 3 with a block check and undo data.
        let mut p = b"PPF30".to_vec();
        p.push(2);
        p.extend_from_slice(&[b' '; 50]);
        p.extend_from_slice(&[0, 1, 1, 0]);
        p.extend_from_slice(&img[0x9320..0x9320 + 1024]);
        p.extend_from_slice(&100u64.to_le_bytes());
        p.push(3);
        p.extend_from_slice(&[9, 9, 9]);
        p.extend_from_slice(&img[100..103]); // undo
        let out = apply(&img, &p).unwrap();
        assert_eq!(&out[100..103], &[9, 9, 9]);
        assert_eq!(fits(&img, &p), Some(true));
        let mut other = img.clone();
        other[0x9320 + 5] ^= 1;
        assert_eq!(fits(&other, &p), Some(false));
        assert_eq!(apply(&other, &p).unwrap_err(), "patchSource");
        // PPF 1: no block; the file id text at the end is not a record.
        let mut p1 = b"PPF10".to_vec();
        p1.push(0);
        p1.extend_from_slice(&[b' '; 50]);
        p1.extend_from_slice(&5u32.to_le_bytes());
        p1.push(2);
        p1.extend_from_slice(&[1, 2]);
        p1.extend_from_slice(b"@BEGIN_FILE_ID.DIZ hi @END_FILE_ID.DIZ");
        let out = apply(&img, &p1).unwrap();
        assert_eq!(&out[5..7], &[1, 2]);
        assert_eq!(fits(&img, &p1), None);
        // Cut: refused.
        assert!(apply(&img, &p1[..p1.len() - 40]).is_err());
    }
}
