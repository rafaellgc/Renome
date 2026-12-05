//! DJW, the Huffman coder xdelta3 offers as a secondary compressor of the
//! sections of a VCDIFF window (`xdelta3 -S djw`, and what some patching
//! tools write): only the decoder. The output is cut in sectors, each coded
//! with one of up to 8 prefix codes; the code lengths are themselves coded
//! with a small prefix code over move-to-front values and runs written in
//! bijective base 2 (RUN_0, RUN_1). Bits are read from the low bit of each
//! byte up; a number of several bits comes high bit first. The format is
//! the one of xdelta3 (Apache-2.0, Joshua MacDonald; its license is in
//! `third-party/xdelta3`), whose decoder was read to write this.

fn broken() -> String {
    "patchBroken".into()
}

/// The longest code of a byte.
const MAX_CODELEN: usize = 20;
/// The code-length alphabet: run codes, then 0..=20 by move-to-front.
const TOTAL_CODES: usize = MAX_CODELEN + 2;
const MAX_CLCLEN: usize = 15;
const MAX_GBCLEN: usize = 7;
const MAX_GROUPS: usize = 8;
const SECTOR_MULT: usize = 5;
/// The code lengths most used, first, in the starting move-to-front list.
const START_MTF: [u8; TOTAL_CODES] = [
    0, 4, 5, 6, 7, 8, 9, 10, 3, 11, 2, 12, 13, 1, 14, 15, 16, 17, 18, 19, 20, 0,
];

struct Bits<'a> {
    b: &'a [u8],
    at: usize,
    cur: u8,
    mask: u16,
}

impl Bits<'_> {
    fn bit(&mut self) -> Result<bool, String> {
        if self.mask == 0x100 {
            self.cur = *self.b.get(self.at).ok_or_else(broken)?;
            self.at += 1;
            self.mask = 1;
        }
        let v = self.cur as u16 & self.mask != 0;
        self.mask <<= 1;
        Ok(v)
    }
    fn bits(&mut self, n: usize) -> Result<usize, String> {
        let mut v = 0;
        for _ in 0..n {
            v = v << 1 | self.bit()? as usize;
        }
        Ok(v)
    }
}

/// A canonical prefix code, from the length of each symbol's code.
struct Code {
    inorder: Vec<u8>,
    base: [i64; TOTAL_CODES + 1],
    limit: [i64; TOTAL_CODES + 1],
    min: usize,
    max: usize,
}

impl Code {
    fn new(lens: &[u8], abs_max: usize) -> Result<Code, String> {
        let mut count = [0i64; TOTAL_CODES + 1];
        for &l in lens {
            if l as usize > abs_max {
                return Err(broken());
            }
            count[l as usize] += 1;
        }
        let min = (1..=abs_max).find(|&i| count[i] > 0).unwrap_or(0);
        let max = (1..=abs_max).rev().find(|&i| count[i] > 0).unwrap_or(0);
        let mut c = Code {
            inorder: Vec::new(),
            base: [0; TOTAL_CODES + 1],
            limit: [-1; TOTAL_CODES + 1],
            min,
            max,
        };
        if max == 0 {
            // No symbol at all: any read of it is an error.
            return Ok(c);
        }
        let mut first = [0i64; TOTAL_CODES + 1];
        c.limit[min] = count[min] - 1;
        for i in min + 1..=max {
            let start = (c.limit[i - 1] + 1) << 1;
            first[i] = first[i - 1] + count[i - 1];
            c.limit[i] = start + count[i] - 1;
            c.base[i] = start - first[i];
        }
        c.inorder = vec![0; lens.iter().filter(|&&l| l != 0).count()];
        for (sym, &l) in lens.iter().enumerate() {
            if l != 0 {
                let slot = &mut first[l as usize];
                c.inorder[*slot as usize] = sym as u8;
                *slot += 1;
            }
        }
        Ok(c)
    }

    fn read(&self, bits: &mut Bits) -> Result<u8, String> {
        let (mut code, mut n) = (0i64, 0usize);
        loop {
            if n == self.max {
                return Err(broken());
            }
            n += 1;
            code = code << 1 | bits.bit()? as i64;
            if n >= self.min && code <= self.limit[n] {
                break;
            }
        }
        let at = code - self.base[n];
        if at < 0 {
            return Err(broken());
        }
        self.inorder.get(at as usize).copied().ok_or_else(broken)
    }
}

/// `n` values coded as move-to-front places with runs of the first one.
/// With `skip` (the code lengths of a group after the first), a value is 0
/// where the one `skip` places before is 0, and that one is not coded.
fn read_mtf(
    bits: &mut Bits,
    code: &Code,
    mtf: &mut [u8],
    n: usize,
    skip: usize,
) -> Result<Vec<u8>, String> {
    let mut out: Vec<u8> = Vec::with_capacity(n);
    let (mut rep, mut shift) = (0usize, 0u32);
    while out.len() < n {
        if skip != 0 && out.len() >= skip && out[out.len() - skip] == 0 {
            out.push(0);
            continue;
        }
        if rep != 0 {
            out.push(mtf[0]);
            rep -= 1;
            continue;
        }
        let sym = code.read(bits)? as usize;
        if sym <= 1 {
            // RUN_0 / RUN_1: one digit of the run length, low digit first.
            rep = (sym + 1).checked_shl(shift).ok_or_else(broken)?;
            shift += 1;
            if rep > n {
                return Err(broken());
            }
        } else {
            shift = 0;
            let at = sym - 1;
            if at >= mtf.len() {
                return Err(broken());
            }
            let v = mtf[at];
            mtf.copy_within(0..at, 1);
            mtf[0] = v;
            out.push(v);
        }
    }
    if rep != 0 {
        return Err(broken());
    }
    Ok(out)
}

/// The `size` bytes a DJW section holds.
pub fn decode(input: &[u8], size: usize) -> Result<Vec<u8>, String> {
    if size == 0 {
        return Err(broken());
    }
    let mut bits = Bits {
        b: input,
        at: 0,
        cur: 0,
        mask: 0x100,
    };
    let groups = bits.bits(3)? + 1;
    let sector = if groups > 1 {
        (bits.bits(5)? + 1) * SECTOR_MULT
    } else {
        size
    };
    let sectors = 1 + (size - 1) / sector;
    // The code that codes the code lengths.
    let n = bits.bits(4)? + 7;
    let mut cl_lens = [0u8; TOTAL_CODES];
    for l in cl_lens.iter_mut().take(n) {
        *l = bits.bits(4)? as u8;
    }
    let cl = Code::new(&cl_lens, MAX_CLCLEN)?;
    // The code lengths of each group, then their codes.
    let mut mtf = START_MTF;
    let lens = read_mtf(&mut bits, &cl, &mut mtf, 256 * groups, 256)?;
    let codes: Vec<Code> = lens
        .chunks(256)
        .map(|l| Code::new(l, MAX_CODELEN))
        .collect::<Result<_, _>>()?;
    // Which group codes each sector.
    let chosen = if groups > 1 {
        let mut sel_lens = [0u8; MAX_GROUPS + 1];
        let mut sel_mtf = [0u8; MAX_GROUPS + 1];
        for g in 0..=groups {
            sel_lens[g] = bits.bits(3)? as u8;
            sel_mtf[g] = g as u8;
        }
        let sel = Code::new(&sel_lens[..=groups], MAX_GBCLEN)?;
        read_mtf(&mut bits, &sel, &mut sel_mtf[..=groups], sectors, 0)?
    } else {
        vec![0; sectors]
    };
    let mut out = Vec::with_capacity(size);
    for g in chosen {
        let code = codes.get(g as usize).ok_or_else(broken)?;
        let n = sector.min(size - out.len());
        for _ in 0..n {
            out.push(code.read(&mut bits)?);
        }
    }
    Ok(out)
}
