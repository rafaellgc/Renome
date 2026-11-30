//! VCDIFF (RFC 3284), the format of the xdelta patches: the target is
//! made of windows of instructions (add, run, copy from the source or from
//! what was already made). The sections of a window may be compressed with
//! LZMA (what xdelta3 does by default); other compressors are not read.
//! xdelta3 puts an Adler-32 of each window's target in the patch: it is
//! checked, which is how a wrong source file shows.

use std::io::Read;

fn broken() -> String {
    "patchBroken".into()
}

fn adler32(b: &[u8]) -> u32 {
    let (mut a, mut s) = (1u32, 0u32);
    for chunk in b.chunks(5552) {
        for x in chunk {
            a += *x as u32;
            s += a;
        }
        a %= 65521;
        s %= 65521;
    }
    (s << 16) | a
}

struct Cur<'a> {
    b: &'a [u8],
    at: usize,
}

impl<'a> Cur<'a> {
    fn byte(&mut self) -> Result<u8, String> {
        let v = *self.b.get(self.at).ok_or_else(broken)?;
        self.at += 1;
        Ok(v)
    }
    /// A number of seven bits a byte, the high first; the top bit says more.
    fn int(&mut self) -> Result<usize, String> {
        let mut x = 0usize;
        loop {
            let b = self.byte()?;
            x = x
                .checked_mul(128)
                .and_then(|x| x.checked_add((b & 0x7f) as usize))
                .ok_or_else(broken)?;
            if b & 0x80 == 0 {
                return Ok(x);
            }
        }
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self.at.checked_add(n).ok_or_else(broken)?;
        let s = self.b.get(self.at..end).ok_or_else(broken)?;
        self.at = end;
        Ok(s)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Op {
    Noop,
    Run,
    Add,
    Copy,
}

#[derive(Clone, Copy)]
struct Half {
    op: Op,
    size: usize,
    mode: u8,
}

const NONE: Half = Half {
    op: Op::Noop,
    size: 0,
    mode: 0,
};

/// The default instruction code table of the RFC (section 5.6).
fn code_table() -> [[Half; 2]; 256] {
    let mut t = [[NONE; 2]; 256];
    t[0][0] = Half {
        op: Op::Run,
        size: 0,
        mode: 0,
    };
    for s in 0..=17 {
        t[1 + s][0] = Half {
            op: Op::Add,
            size: s,
            mode: 0,
        };
    }
    for mode in 0..=8u8 {
        let base = 19 + 16 * mode as usize;
        t[base][0] = Half {
            op: Op::Copy,
            size: 0,
            mode,
        };
        for k in 1..=15 {
            t[base + k][0] = Half {
                op: Op::Copy,
                size: 3 + k,
                mode,
            };
        }
    }
    let add = |s| Half {
        op: Op::Add,
        size: s,
        mode: 0,
    };
    let copy = |size, mode| Half {
        op: Op::Copy,
        size,
        mode,
    };
    let mut i = 163;
    for mode in 0..=5u8 {
        for size in 4..=6 {
            for a in 1..=4 {
                t[i] = [add(a), copy(size, mode)];
                i += 1;
            }
        }
    }
    for mode in 6..=8u8 {
        for a in 1..=4 {
            t[i] = [add(a), copy(4, mode)];
            i += 1;
        }
    }
    for mode in 0..=8u8 {
        t[i] = [copy(4, mode), add(1)];
        i += 1;
    }
    t
}

struct Cache {
    near: [usize; 4],
    next: usize,
    same: [usize; 768],
}

impl Cache {
    fn new() -> Cache {
        Cache {
            near: [0; 4],
            next: 0,
            same: [0; 768],
        }
    }
    fn update(&mut self, addr: usize) {
        self.near[self.next] = addr;
        self.next = (self.next + 1) % 4;
        self.same[addr % 768] = addr;
    }
    fn decode(&mut self, mode: u8, here: usize, addrs: &mut Cur) -> Result<usize, String> {
        let addr = match mode {
            0 => addrs.int()?,
            1 => here.checked_sub(addrs.int()?).ok_or_else(broken)?,
            2..=5 => self.near[(mode - 2) as usize]
                .checked_add(addrs.int()?)
                .ok_or_else(broken)?,
            _ => self.same[(mode - 6) as usize * 256 + addrs.byte()? as usize],
        };
        self.update(addr);
        Ok(addr)
    }
}

/// A section as it is in the window: plain, or compressed with LZMA (a
/// length of the plain text, then an xz stream).
fn section(raw: &[u8], compressed: bool, secondary: Option<u8>) -> Result<Vec<u8>, String> {
    if !compressed {
        return Ok(raw.to_vec());
    }
    if secondary != Some(2) {
        return Err("patchUnsupported".into());
    }
    let mut c = Cur { b: raw, at: 0 };
    let plain = c.int()?;
    if plain > 1 << 30 {
        return Err(broken());
    }
    let mut out = Vec::with_capacity(plain);
    lzma_rust2::XzReader::new(&raw[c.at..], true)
        .read_to_end(&mut out)
        .map_err(|_| broken())?;
    if out.len() != plain {
        return Err(broken());
    }
    Ok(out)
}

pub fn is_vcdiff(patch: &[u8]) -> bool {
    patch.starts_with(&[0xD6, 0xC3, 0xC4])
}

pub fn apply(source: &[u8], patch: &[u8]) -> Result<Vec<u8>, String> {
    let mut c = Cur { b: patch, at: 3 };
    let _version = c.byte()?;
    let indicator = c.byte()?;
    let mut secondary = None;
    if indicator & 1 != 0 {
        secondary = Some(c.byte()?);
    }
    if indicator & 2 != 0 {
        // A code table of its own: not read.
        return Err("patchUnsupported".into());
    }
    if indicator & 4 != 0 {
        let n = c.int()?;
        c.take(n)?;
    }
    let table = code_table();
    let mut out: Vec<u8> = Vec::new();
    while c.at < patch.len() {
        let win = c.byte()?;
        let (mut seg_from_source, mut seg_from_target) = (false, false);
        let (mut seg_len, mut seg_pos) = (0usize, 0usize);
        if win & 3 != 0 {
            seg_from_source = win & 1 != 0;
            seg_from_target = win & 2 != 0;
            if seg_from_source && seg_from_target {
                return Err(broken());
            }
            seg_len = c.int()?;
            seg_pos = c.int()?;
        }
        let delta_len = c.int()?;
        let delta = c.take(delta_len)?;
        let mut d = Cur { b: delta, at: 0 };
        let target_len = d.int()?;
        let dind = d.byte()?;
        let (n_data, n_inst, n_addr) = (d.int()?, d.int()?, d.int()?);
        let adler = if win & 4 != 0 {
            let s = d.take(4)?;
            Some(u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
        } else {
            None
        };
        let data = section(d.take(n_data)?, dind & 1 != 0, secondary)?;
        let inst = section(d.take(n_inst)?, dind & 2 != 0, secondary)?;
        let addr = section(d.take(n_addr)?, dind & 4 != 0, secondary)?;
        if target_len > 1 << 30 {
            return Err(broken());
        }
        // What copies may read: the source segment, then the window made.
        let segment: Vec<u8> = if seg_from_source {
            source
                .get(seg_pos..seg_pos.checked_add(seg_len).ok_or_else(broken)?)
                .ok_or_else(|| "patchSource".to_string())?
                .to_vec()
        } else if seg_from_target {
            out.get(seg_pos..seg_pos.checked_add(seg_len).ok_or_else(broken)?)
                .ok_or_else(broken)?
                .to_vec()
        } else {
            Vec::new()
        };
        let mut win_out: Vec<u8> = Vec::with_capacity(target_len);
        let (mut data_c, mut inst_c, mut addr_c) = (
            Cur { b: &data, at: 0 },
            Cur { b: &inst, at: 0 },
            Cur { b: &addr, at: 0 },
        );
        let mut cache = Cache::new();
        while inst_c.at < inst.len() {
            let code = inst_c.byte()? as usize;
            for h in table[code] {
                if h.op == Op::Noop {
                    continue;
                }
                let size = if h.size == 0 { inst_c.int()? } else { h.size };
                if win_out.len() + size > target_len {
                    return Err(broken());
                }
                match h.op {
                    Op::Add => win_out.extend_from_slice(data_c.take(size)?),
                    Op::Run => {
                        let b = data_c.byte()?;
                        win_out.resize(win_out.len() + size, b);
                    }
                    Op::Copy => {
                        let here = segment.len() + win_out.len();
                        let a = cache.decode(h.mode, here, &mut addr_c)?;
                        for k in 0..size {
                            let p = a + k;
                            let b = if p < segment.len() {
                                segment[p]
                            } else {
                                *win_out.get(p - segment.len()).ok_or_else(broken)?
                            };
                            win_out.push(b);
                        }
                    }
                    Op::Noop => {}
                }
            }
        }
        if win_out.len() != target_len {
            return Err(broken());
        }
        if adler.is_some_and(|a| a != adler32(&win_out)) {
            return Err("patchResult".into());
        }
        out.extend_from_slice(&win_out);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn int(v: &mut Vec<u8>, x: usize) {
        let mut parts = vec![(x & 0x7f) as u8];
        let mut x = x >> 7;
        while x > 0 {
            parts.push((x & 0x7f) as u8 | 0x80);
            x >>= 7;
        }
        parts.reverse();
        v.extend(parts);
    }

    /// A one-window patch with the sections given (plain).
    fn window(
        win: u8,
        source: Option<(usize, usize)>,
        target_len: usize,
        adler: Option<u32>,
        data: &[u8],
        inst: &[u8],
        addr: &[u8],
    ) -> Vec<u8> {
        let mut p = vec![0xD6, 0xC3, 0xC4, 0, 0];
        p.push(win | if adler.is_some() { 4 } else { 0 });
        if let Some((l, pos)) = source {
            int(&mut p, l);
            int(&mut p, pos);
        }
        let mut d = Vec::new();
        int(&mut d, target_len);
        d.push(0);
        int(&mut d, data.len());
        int(&mut d, inst.len());
        int(&mut d, addr.len());
        if let Some(a) = adler {
            d.extend_from_slice(&a.to_be_bytes());
        }
        d.extend_from_slice(data);
        d.extend_from_slice(inst);
        d.extend_from_slice(addr);
        int(&mut p, d.len());
        p.extend(d);
        p
    }

    #[test]
    fn adler32_known_answer() {
        assert_eq!(adler32(b"Wikipedia"), 0x11E60398);
    }

    #[test]
    fn the_default_table_has_the_places_the_rfc_gives() {
        let t = code_table();
        assert!(t[0][0].op == Op::Run && t[1][0].op == Op::Add && t[1][0].size == 0);
        assert!(t[2][0].op == Op::Add && t[2][0].size == 1 && t[18][0].size == 17);
        assert!(t[19][0].op == Op::Copy && t[19][0].size == 0 && t[20][0].size == 4);
        assert!(t[162][0].op == Op::Copy && t[162][0].size == 18 && t[162][0].mode == 8);
        assert!(t[163][0].op == Op::Add && t[163][1].op == Op::Copy && t[163][1].size == 4);
        assert!(t[246][1].mode == 8 && t[246][0].size == 4);
        assert!(t[247][0].op == Op::Copy && t[247][1].op == Op::Add && t[255][0].mode == 8);
    }

    #[test]
    fn add_run_and_copy_from_the_source_and_from_itself() {
        let src = b"0123456789abcdef".to_vec();
        // ADD 3 "XYZ" (code 4), COPY size 6 mode 0 from address 4 (code 19+16*0+..:
        // size 6 is code 19+3=22), RUN 5 of 'q' (code 0 + size 5), COPY 4 mode 1
        // (HERE) from 4 back (code 19+16+1=36).
        let mut inst = vec![4u8, 22];
        inst.push(0);
        int(&mut inst, 5);
        inst.push(36);
        let data = b"XYZq".to_vec();
        let mut addr = Vec::new();
        int(&mut addr, 4);
        int(&mut addr, 4);
        let mut expect = b"XYZ".to_vec();
        expect.extend_from_slice(&src[4..10]);
        expect.extend_from_slice(b"qqqqq");
        let here = src.len() + expect.len();
        let from = here - 4; // HERE: here - value (value 4)
        let tail: Vec<u8> = (0..4)
            .map(|k| {
                let p = from + k;
                if p < src.len() {
                    src[p]
                } else {
                    expect[p - src.len()]
                }
            })
            .collect();
        expect.extend(tail);
        let p = window(
            1,
            Some((src.len(), 0)),
            expect.len(),
            Some(adler32(&expect)),
            &data,
            &inst,
            &addr,
        );
        assert_eq!(apply(&src, &p).unwrap(), expect);
        // The window's Adler-32 shows a wrong source.
        let mut other = src.clone();
        other[5] ^= 1;
        assert_eq!(apply(&other, &p).unwrap_err(), "patchResult");
    }

    #[test]
    fn a_patch_with_no_source_and_the_unsupported_are_told() {
        let p = window(0, None, 3, None, b"abc", &[4], &[]);
        assert_eq!(apply(b"", &p).unwrap(), b"abc");
        let mut cut = p.clone();
        cut.truncate(cut.len() - 2);
        assert!(apply(b"", &cut).is_err());
        // A code table of its own.
        let mut own = vec![0xD6, 0xC3, 0xC4, 0, 2];
        own.push(0);
        assert_eq!(apply(b"", &own).unwrap_err(), "patchUnsupported");
    }
}
