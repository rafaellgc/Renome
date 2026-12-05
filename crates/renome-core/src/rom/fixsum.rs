//! The checksums a ROM carries inside its own header (SNES, Mega Drive,
//! Game Boy, Game Boy Advance, DS, Nintendo 64), put right after a patch
//! changed the file: a patch that does not know of them leaves the console
//! or the emulator saying the ROM is damaged.
//!
//! Careful by rule: a field is only rewritten when it was **right in the
//! ROM before the patch** (so the system is recognised, and the sum is
//! computed the way the system does it). A ROM whose sums were already
//! wrong, or a system that is not recognised, is left as the patch made it.

/// One field put right.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fixed {
    pub system: &'static str,
    pub field: &'static str,
}

fn sum_bytes(b: &[u8]) -> u32 {
    b.iter().map(|x| *x as u32).sum()
}

/// Puts right the header sums of `after` that were right in `before`;
/// what it did, in order.
pub fn fix(before: &[u8], after: &mut [u8]) -> Vec<Fixed> {
    let mut done = Vec::new();
    snes(before, after, &mut done);
    mega_drive(before, after, &mut done);
    game_boy(before, after, &mut done);
    gba(before, after, &mut done);
    nds(before, after, &mut done);
    n64(before, after, &mut done);
    done
}

/// Writes `value` at `at` in `after` if it differs; true when it did.
fn put(after: &mut [u8], at: usize, value: &[u8]) -> bool {
    match after.get_mut(at..at + value.len()) {
        Some(slot) if slot != value => {
            slot.copy_from_slice(value);
            true
        }
        _ => false,
    }
}

// ---- Super Nintendo ----

/// The sum the SNES header holds: all bytes (the four of the sums counted
/// as the sums make them), a ROM that is not a power of two with its tail
/// repeated to fill the next one.
pub(crate) fn snes_sum(rom: &[u8], hdr: usize) -> u16 {
    let fields = hdr + 0x1C;
    let mut s: u32 = 0;
    let part = |from: usize, to: usize| {
        let mut v = 0u32;
        for (i, b) in rom[from..to].iter().enumerate() {
            if !(fields..fields + 4).contains(&(from + i)) {
                v += *b as u32;
            }
        }
        v
    };
    let n = rom.len();
    let p = if n.is_power_of_two() {
        n
    } else {
        n.next_power_of_two() / 2
    };
    s += part(0, p);
    if n > p {
        let rest = part(p, n);
        let rem = n - p;
        s = s.wrapping_add(if p % rem == 0 {
            rest.wrapping_mul((p / rem) as u32)
        } else {
            rest
        });
    }
    // The four bytes of the sums add up to 0x1FE whatever they say.
    (s.wrapping_add(0x1FE)) as u16
}

/// The SNES header of a ROM whose sums are right: the size of its copier
/// header (0 or 512) and where the internal header is after it. `None`
/// when no header with right sums is found (not a SNES ROM, or a damaged
/// or already patched one).
pub fn snes_header(rom: &[u8]) -> Option<(usize, usize)> {
    let copier = if rom.len() % 1024 == 512 { 512 } else { 0 };
    let body = rom.get(copier..)?;
    let h = [0x7FC0usize, 0xFFC0, 0x40FFC0].into_iter().find(|&h| {
        body.get(h + 0x1C..h + 0x20).is_some_and(|f| {
            let c = u16::from_le_bytes([f[0], f[1]]);
            let k = u16::from_le_bytes([f[2], f[3]]);
            c ^ k == 0xFFFF
        })
    })?;
    (snes_sum(body, h) == u16::from_le_bytes([body[h + 0x1E], body[h + 0x1F]]))
        .then_some((copier, h))
}

fn snes(before: &[u8], after: &mut [u8], done: &mut Vec<Fixed>) {
    let Some((copier, h)) = snes_header(before) else {
        return;
    };
    let Some(a) = after.get(copier..).filter(|a| a.len() >= h + 0x20) else {
        return;
    };
    let sum = snes_sum(a, h);
    let mut v = (sum ^ 0xFFFF).to_le_bytes().to_vec();
    v.extend_from_slice(&sum.to_le_bytes());
    if put(after, copier + h + 0x1C, &v) {
        done.push(Fixed {
            system: "snes",
            field: "checksum",
        });
    }
}

// ---- Mega Drive / Genesis / 32X ----

fn md_sum(rom: &[u8]) -> u16 {
    let mut s = 0u16;
    let mut i = 0x200;
    while i + 1 < rom.len() {
        s = s.wrapping_add(u16::from_be_bytes([rom[i], rom[i + 1]]));
        i += 2;
    }
    if i < rom.len() {
        s = s.wrapping_add((rom[i] as u16) << 8);
    }
    s
}

fn mega_drive(before: &[u8], after: &mut [u8], done: &mut Vec<Fixed>) {
    let is_md = |r: &[u8]| r.get(0x100..0x104) == Some(b"SEGA".as_slice()) && r.len() > 0x200;
    if !is_md(before) || !is_md(after) {
        return;
    }
    let held = u16::from_be_bytes([before[0x18E], before[0x18F]]);
    let now = md_sum(after).to_be_bytes();
    if md_sum(before) == held && put(after, 0x18E, &now) {
        done.push(Fixed {
            system: "megadrive",
            field: "checksum",
        });
    }
}

// ---- Game Boy / Game Boy Color ----

fn gb_header(rom: &[u8]) -> u8 {
    rom[0x134..=0x14C]
        .iter()
        .fold(0u8, |x, b| x.wrapping_sub(*b).wrapping_sub(1))
}

fn gb_global(rom: &[u8]) -> u16 {
    (sum_bytes(rom) - rom[0x14E] as u32 - rom[0x14F] as u32) as u16
}

fn game_boy(before: &[u8], after: &mut [u8], done: &mut Vec<Fixed>) {
    let is_gb = |r: &[u8]| r.len() >= 0x150 && r[0x104..0x108] == [0xCE, 0xED, 0x66, 0x66];
    if !is_gb(before) || !is_gb(after) {
        return;
    }
    let header_ok = gb_header(before) == before[0x14D];
    let global_ok = gb_global(before) == u16::from_be_bytes([before[0x14E], before[0x14F]]);
    let hdr = gb_header(after);
    if header_ok && put(after, 0x14D, &[hdr]) {
        done.push(Fixed {
            system: "gameboy",
            field: "header checksum",
        });
    }
    // The global sum counts the header sum: after it.
    let glob = gb_global(after).to_be_bytes();
    if global_ok && put(after, 0x14E, &glob) {
        done.push(Fixed {
            system: "gameboy",
            field: "global checksum",
        });
    }
}

// ---- Game Boy Advance ----

fn gba_complement(rom: &[u8]) -> u8 {
    let s: u32 = rom[0xA0..=0xBC].iter().map(|b| *b as u32).sum();
    0u8.wrapping_sub(0x19).wrapping_sub(s as u8)
}

fn gba(before: &[u8], after: &mut [u8], done: &mut Vec<Fixed>) {
    let is_gba = |r: &[u8]| r.len() >= 0xC0 && r[0xB2] == 0x96;
    if !is_gba(before) || !is_gba(after) {
        return;
    }
    let now = gba_complement(after);
    if gba_complement(before) == before[0xBD] && put(after, 0xBD, &[now]) {
        done.push(Fixed {
            system: "gba",
            field: "header complement",
        });
    }
}

// ---- Nintendo DS ----

fn crc16_modbus(b: &[u8]) -> u16 {
    let mut crc = 0xFFFFu16;
    for x in b {
        crc ^= *x as u16;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xA001
            } else {
                crc >> 1
            };
        }
    }
    crc
}

fn nds(before: &[u8], after: &mut [u8], done: &mut Vec<Fixed>) {
    // The logo's own CRC (0x15C) is the known one: it says it is a DS header.
    let is_nds = |r: &[u8]| r.len() >= 0x160 && u16::from_le_bytes([r[0x15C], r[0x15D]]) == 0xCF56;
    if !is_nds(before) || !is_nds(after) {
        return;
    }
    let held = u16::from_le_bytes([before[0x15E], before[0x15F]]);
    let now = crc16_modbus(&after[..0x15E]).to_le_bytes();
    if crc16_modbus(&before[..0x15E]) == held && put(after, 0x15E, &now) {
        done.push(Fixed {
            system: "nds",
            field: "header crc",
        });
    }
}

// ---- Nintendo 64 (big-endian .z64 only) ----

fn be32(b: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

/// The two CRCs the header holds, computed as the boot code of the cartridge
/// (the CIC chip, told by the boot code's own CRC) asks; `None` when the
/// boot code is not one of the known.
fn n64_crcs(rom: &[u8]) -> Option<(u32, u32)> {
    if rom.len() < 0x101000 {
        return None;
    }
    let (seed, kind) = match crc32fast::hash(&rom[0x40..0x1000]) {
        0x6170A4A1 => (0xF8CA4DDC_u32, 0), // 6101
        0x90BB6CB5 => (0xF8CA4DDC, 0),     // 6102 / 7101
        0x009E9EA3 => (0xF8CA4DDC, 0),     // 7102
        0x0B050EE0 => (0xA3886759, 1),     // 6103
        0x98BC2C86 => (0xDF26F436, 2),     // 6105
        0xACC8580A => (0x1FEA617A, 3),     // 6106
        _ => return None,
    };
    let (mut t1, mut t2, mut t3, mut t4, mut t5, mut t6) = (seed, seed, seed, seed, seed, seed);
    for i in (0x1000..0x101000).step_by(4) {
        let d = be32(rom, i);
        if t6.wrapping_add(d) < t6 {
            t4 = t4.wrapping_add(1);
        }
        t6 = t6.wrapping_add(d);
        t3 ^= d;
        let r = d.rotate_left(d & 0x1F);
        t5 = t5.wrapping_add(r);
        if t2 > d {
            t2 ^= r;
        } else {
            t2 ^= t6 ^ d;
        }
        if kind == 2 {
            t1 = t1.wrapping_add(be32(rom, 0x40 + 0x0710 + (i & 0xFF)) ^ d);
        } else {
            t1 = t1.wrapping_add(t5 ^ d);
        }
    }
    Some(match kind {
        1 => ((t6 ^ t4).wrapping_add(t3), (t5 ^ t2).wrapping_add(t1)),
        3 => (
            t6.wrapping_mul(t4).wrapping_add(t3),
            t5.wrapping_mul(t2).wrapping_add(t1),
        ),
        _ => (t6 ^ t4 ^ t3, t5 ^ t2 ^ t1),
    })
}

fn n64(before: &[u8], after: &mut [u8], done: &mut Vec<Fixed>) {
    let is_z64 = |r: &[u8]| r.get(..4) == Some([0x80, 0x37, 0x12, 0x40].as_slice());
    if !is_z64(before) || !is_z64(after) {
        return;
    }
    let (Some(b), Some(a)) = (n64_crcs(before), n64_crcs(after)) else {
        return;
    };
    if (be32(before, 0x10), be32(before, 0x14)) != b {
        return;
    }
    let mut v = a.0.to_be_bytes().to_vec();
    v.extend_from_slice(&a.1.to_be_bytes());
    if put(after, 0x10, &v) {
        done.push(Fixed {
            system: "n64",
            field: "crc",
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noise(seed: u8, n: usize) -> Vec<u8> {
        (0..n)
            .map(|i| (i as u8).wrapping_mul(37).wrapping_add(seed) ^ (i >> 8) as u8)
            .collect()
    }

    #[test]
    fn snes_sum_is_fixed_only_when_it_was_right() {
        let mut rom = noise(1, 0x10000);
        let h = 0x7FC0;
        let sum = snes_sum(&rom, h);
        rom[h + 0x1C..h + 0x1E].copy_from_slice(&(sum ^ 0xFFFF).to_le_bytes());
        rom[h + 0x1E..h + 0x20].copy_from_slice(&sum.to_le_bytes());
        assert_eq!(
            snes_sum(&rom, h),
            sum,
            "the sum does not count its own bytes"
        );
        let mut patched = rom.clone();
        patched[100] ^= 0xFF;
        let fixed = fix(&rom, &mut patched);
        assert_eq!(fixed.len(), 1);
        let again = snes_sum(&patched, h);
        assert_eq!(
            u16::from_le_bytes([patched[h + 0x1E], patched[h + 0x1F]]),
            again
        );
        assert_eq!(
            u16::from_le_bytes([patched[h + 0x1C], patched[h + 0x1D]]),
            again ^ 0xFFFF
        );
        // A ROM whose sum was wrong is left as the patch made it.
        let mut bad = rom.clone();
        bad[h + 0x1E] ^= 1;
        let mut p2 = bad.clone();
        p2[100] ^= 0xFF;
        let snapshot = p2.clone();
        assert!(fix(&bad, &mut p2).is_empty());
        assert_eq!(p2, snapshot);
    }

    #[test]
    fn snes_with_a_copier_header() {
        let mut body = noise(2, 0x10000);
        let h = 0x7FC0;
        let sum = snes_sum(&body, h);
        body[h + 0x1C..h + 0x1E].copy_from_slice(&(sum ^ 0xFFFF).to_le_bytes());
        body[h + 0x1E..h + 0x20].copy_from_slice(&sum.to_le_bytes());
        let mut rom = vec![0u8; 512];
        rom.extend_from_slice(&body);
        let mut patched = rom.clone();
        patched[512 + 9] ^= 1;
        assert_eq!(fix(&rom, &mut patched).len(), 1);
        let b = &patched[512..];
        assert_eq!(
            u16::from_le_bytes([b[h + 0x1E], b[h + 0x1F]]),
            snes_sum(b, h)
        );
    }

    #[test]
    fn mega_drive_game_boy_and_gba() {
        // Mega Drive.
        let mut md = noise(3, 0x1000);
        md[0x100..0x104].copy_from_slice(b"SEGA");
        let s = md_sum(&md);
        md[0x18E..0x190].copy_from_slice(&s.to_be_bytes());
        let mut p = md.clone();
        p[0x300] ^= 0x55;
        assert_eq!(fix(&md, &mut p).len(), 1);
        assert_eq!(u16::from_be_bytes([p[0x18E], p[0x18F]]), md_sum(&p));
        // Game Boy: both sums.
        let mut gb = noise(4, 0x8000);
        gb[0x104..0x108].copy_from_slice(&[0xCE, 0xED, 0x66, 0x66]);
        gb[0x14D] = gb_header(&gb);
        let g = gb_global(&gb);
        gb[0x14E..0x150].copy_from_slice(&g.to_be_bytes());
        let mut p = gb.clone();
        p[0x135] ^= 1; // inside the header's sum
        p[0x4000] ^= 1;
        let fixed = fix(&gb, &mut p);
        assert_eq!(fixed.len(), 2, "{fixed:?}");
        assert_eq!(gb_header(&p), p[0x14D]);
        assert_eq!(gb_global(&p), u16::from_be_bytes([p[0x14E], p[0x14F]]));
        // Game Boy Advance.
        let mut a = noise(5, 0x400);
        a[0xB2] = 0x96;
        a[0xBD] = gba_complement(&a);
        let mut p = a.clone();
        p[0xA5] ^= 7;
        assert_eq!(fix(&a, &mut p).len(), 1);
        assert_eq!(p[0xBD], gba_complement(&p));
    }

    #[test]
    fn nds_header_crc_and_a_file_that_is_nothing_known() {
        let mut n = noise(6, 0x400);
        n[0x15C..0x15E].copy_from_slice(&0xCF56u16.to_le_bytes());
        let c = crc16_modbus(&n[..0x15E]);
        n[0x15E..0x160].copy_from_slice(&c.to_le_bytes());
        let mut p = n.clone();
        p[0x20] ^= 1;
        assert_eq!(fix(&n, &mut p).len(), 1);
        assert_eq!(
            u16::from_le_bytes([p[0x15E], p[0x15F]]),
            crc16_modbus(&p[..0x15E])
        );
        let plain = noise(7, 5000);
        let mut p = plain.clone();
        p[10] ^= 1;
        let snapshot = p.clone();
        assert!(fix(&plain, &mut p).is_empty());
        assert_eq!(p, snapshot);
    }

    #[test]
    fn crc16_known_answer() {
        // CRC-16/MODBUS of "123456789".
        assert_eq!(crc16_modbus(b"123456789"), 0x4B37);
    }
}
