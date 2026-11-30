//! Patches for ROMs and disc images (IPS, IPS32, UPS and BPS): the patched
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
        } else {
            None
        }
    }

    /// Whether the format carries the checksum of the file it is for.
    pub fn checks_source(self) -> bool {
        matches!(self, Format::Ups | Format::Bps)
    }
}

/// The extensions of the patches: for choosing files.
pub const EXTENSIONS: [&str; 4] = ["ips", "ups", "bps", "ips32"];

/// Text keys: `patchUnknown`, `patchBroken` (cut or inconsistent),
/// `patchSource` (it is for another file), `patchChecksum` (the patch is
/// damaged), `patchResult` (what it made is not what it says).
pub fn apply(rom: &[u8], patch: &[u8]) -> Result<Vec<u8>, String> {
    match Format::of(patch).ok_or("patchUnknown")? {
        Format::Ips => ips(rom, patch, false),
        Format::Ips32 => ips(rom, patch, true),
        Format::Ups => ups(rom, patch),
        Format::Bps => bps(rom, patch),
    }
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
            // An optional length to cut the file to.
            let after = &rest[eof.len()..];
            if after.len() == 3 {
                let n =
                    ((after[0] as usize) << 16) | ((after[1] as usize) << 8) | after[2] as usize;
                out.truncate(n);
            } else if !after.is_empty() {
                return Err(broken());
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
}
