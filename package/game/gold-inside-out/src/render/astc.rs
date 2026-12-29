//! Pictures packed the way phones read them,
//! at a quarter of the size:
//! ASTC,
//! four by four pixels at a
//! time.
//! A block that hides nothing has one line through its colours,
//! with sixteen steps along it.
//! One
//! that is see-through somewhere has twelve steps on a line through colour and opacity together,
//! or,
//! for outlines,
//! a line for each of them with four steps.
use super::squeeze::{ends, line, seen_only, shows};
use bevy::math::{Vec3, Vec4};
use std::sync::LazyLock;

/// Pack a square picture of four bytes a pixel.
/// Its side is a multiple of four.
pub fn pack(px: &[u8], w: usize) -> Vec<u8> {
    super::squeeze::blocks(px, w, block)
}

/// Numbers are stored as a few plain bits and,
/// in most sizes,
/// one digit of three values.
/// `T` packs five
/// of those digits into eight bits:
/// this finds the bits for them.
static TRITS: LazyLock<[u8; 243]> = LazyLock::new(|| {
    let mut all = [255u8; 243];
    for t in (0..=255u8).rev() {
        let bit = |k: u32| t >> k & 1;
        let (c, t3, t4) = if t >> 2 & 7 == 7 {
            ((t >> 5) << 2 | t & 3, 2, 2)
        } else if t >> 5 & 3 == 3 {
            (t & 31, bit(7), 2)
        } else {
            (t & 31, t >> 5 & 3, bit(7))
        };
        let b = |k: u32| c >> k & 1;
        let (t0, t1, t2) = if c & 3 == 3 {
            (b(3) << 1 | b(2) & !b(3) & 1, b(4), 2)
        } else if c >> 2 & 3 == 3 {
            (c & 3, 2, 2)
        } else {
            (b(1) << 1 | b(0) & !b(1) & 1, c >> 2 & 3, b(4))
        };
        let at = t0 as usize + 3 * (t1 as usize + 3 * (t2 as usize + 3 * (t3 as usize + 3 * t4 as usize)));
        // The smallest number that says it: what is cut off at the end of a list is then 0.
        all[at] = t;
    }
    all
});

/// The values from 0 to 255 that a colour can take with one digit and some bits,
/// and for each colour
/// the nearest of them:
/// how it is stored,
/// and what it is.
struct Shades {
    bits: u32,
    near: [(u8, u8); 256],
}
impl Shades {
    fn new(bits: u32) -> Self {
        let value = |code: u32| {
            let (low, d) = (code & ((1 << bits) - 1), code >> bits);
            let a = if low & 1 == 1 { 511 } else { 0 };
            let k = |n: u32| low >> n & 1;
            // Which of the bits stands where, and what the digit counts, as the format says.
            let (b, c) = match bits {
                4 => (k(3) << 8 | k(2) << 7 | k(1) << 6 | k(3) << 2 | k(2) << 1 | k(1), 22),
                5 => (k(4) << 8 | k(3) << 7 | k(2) << 6 | k(1) << 5 | k(4) << 1 | k(3), 11),
                _ => (k(5) << 8 | k(4) << 7 | k(3) << 6 | k(2) << 5 | k(1) << 4 | k(5), 5),
            };
            let t = (d * c + b) ^ a;
            a & 0x80 | t >> 2
        };
        let near = std::array::from_fn(|v| {
            let best = (0..3u32 << bits).min_by_key(|c| value(*c).abs_diff(v as u32)).unwrap();
            (best as u8, value(best) as u8)
        });
        Shades { bits, near }
    }
    fn value(&self, v: Vec4) -> Vec4 {
        Vec4::from_array(v.to_array().map(|v| self.near[v.round().clamp(0.0, 255.0) as usize].1 as f32))
    }
}
static CLEAR: LazyLock<Shades> = LazyLock::new(|| Shades::new(5));
static SOLID: LazyLock<Shades> = LazyLock::new(|| Shades::new(6));
static OUTLINE: LazyLock<Shades> = LazyLock::new(|| Shades::new(4));

/// How far along the line each step lies,
/// in 64ths,
/// and how that step is stored.
const SIXTEEN: [(u8, u8); 16] = [(0, 0), (4, 1), (8, 2), (12, 3), (17, 4), (21, 5), (25, 6), (29, 7), (35, 8), (39, 9), (43, 10), (47, 11), (52, 12), (56, 13), (60, 14), (64, 15)];
const TWELVE: [(u8, u8); 12] = [(0, 0), (5, 4), (11, 8), (17, 2), (23, 6), (28, 10), (36, 11), (41, 7), (47, 3), (53, 9), (59, 5), (64, 1)];
const FOUR: [(u8, u8); 4] = [(0, 0), (21, 1), (43, 2), (64, 3)];

/// Which step each pixel takes between two ends,
/// and how far off they are together.
fn steps(p: &[Vec4; 16], weight: &[f32; 16], a: Vec4, b: Vec4, to: &[(u8, u8)]) -> ([u8; 16], f32) {
    let line = b - a;
    let most = to.len() as f32 - 1.0;
    let scale = most / line.length_squared().max(1e-6);
    let (mut at, mut off) = ([0u8; 16], 0.0);
    for i in 0..16 {
        let k = ((p[i] - a).dot(line) * scale + 0.5).clamp(0.0, most) as u8;
        at[i] = k;
        off += (a + line * (to[k as usize].0 as f32 / 64.0)).distance_squared(p[i]) * weight[i];
    }
    (at, off)
}

fn block(four: &[[u8; 4]; 16]) -> [u8; 16] {
    let mut p = four.map(|q| Vec4::from_array(q.map(|v| v as f32)));
    if four.iter().all(|q| q == &four[0]) {
        return flat(four[0]);
    }
    let Some(weight) = seen_only(&mut p) else { return flat((p.iter().sum::<Vec4>() / 16.0).to_array().map(|v| v as u8)) };
    let solid = four.iter().all(|q| q[3] == 255);
    let (shades, to): (&Shades, &[(u8, u8)]) = if solid { (&SOLID, &SIXTEEN) } else { (&CLEAR, &TWELVE) };
    let (a, b) = line(&p, &weight);
    let (mut a, mut b) = (shades.value(a), shades.value(b));
    let (mut at, mut off) = steps(&p, &weight, a, b, to);
    for _ in 0..2 {
        let Some((c, d)) = ends(&p, &weight, |i| to[at[i] as usize].0 as f32 / 64.0) else { break };
        let (c, d) = (shades.value(c), shades.value(d));
        let (t, o) = steps(&p, &weight, c, d, to);
        if o >= off {
            break;
        }
        (a, b, at, off) = (c, d, t, o);
    }
    if off < 200.0 || solid {
        return write(a, b, at, None, solid);
    }
    // An outline: does it look better with opacity on a line of its own?
    let first: f32 = (0..16).map(|i| shows(p[i], a + (b - a) * (to[at[i] as usize].0 as f32 / 64.0))).sum();
    let (c, d, at2, lit) = apart(&p);
    let part = |k: u8| FOUR[k as usize].0 as f32 / 64.0;
    let second: f32 = (0..16).map(|i| shows(p[i], c.truncate().lerp(d.truncate(), part(at2[i])).extend(c.w + (d.w - c.w) * part(lit[i])))).sum();
    if second < first { write(c, d, at2, Some(lit), false) } else { write(a, b, at, None, false) }
}

/// A line through colour,
/// which counts by how much of it shows,
/// and one through opacity.
fn apart(p: &[Vec4; 16]) -> (Vec4, Vec4, [u8; 16], [u8; 16]) {
    let flat = p.map(|q| q.truncate().extend(0.0));
    let (a, b) = line(&flat, &p.map(|q| q.w));
    let (lo, hi) = p.iter().fold((255.0f32, 0.0f32), |(a, b), q| (a.min(q.w), b.max(q.w)));
    let (a, b) = (OUTLINE.value(a.truncate().extend(lo)), OUTLINE.value(b.truncate().extend(hi)));
    let pick = |from: f32, len: f32| ((from / len.max(1e-6)) * 3.0 + 0.5).clamp(0.0, 3.0) as u8;
    let way: Vec3 = b.truncate() - a.truncate();
    (a, b, p.map(|q| pick((q.truncate() - a.truncate()).dot(way), way.length_squared())), p.map(|q| pick(q.w - a.w, b.w - a.w)))
}

struct Bits(u128, u32);
impl Bits {
    fn put(&mut self, v: u32, len: u32) {
        self.0 |= (v as u128) << self.1;
        self.1 += len;
    }
    /// A list of numbers,
    /// each a digit of three values over some plain bits.
    fn list(&mut self, codes: &[u8], bits: u32) {
        for five in codes.chunks(5) {
            let digit = |i: usize| five.get(i).map_or(0, |c| (c >> bits) as usize);
            let t = TRITS[digit(0) + 3 * (digit(1) + 3 * (digit(2) + 3 * (digit(3) + 3 * digit(4))))] as u32;
            for (c, (from, len)) in five.iter().zip([(0, 2), (2, 2), (4, 1), (5, 2), (7, 1)]) {
                self.put(*c as u32 & ((1 << bits) - 1), bits);
                self.put(t >> from & ((1 << len) - 1), len);
            }
        }
    }
}

fn write(mut a: Vec4, mut b: Vec4, mut at: [u8; 16], lit: Option<[u8; 16]>, solid: bool) -> [u8; 16] {
    let (shades, steps): (&Shades, &[(u8, u8)]) = match (solid, lit) {
        (true, _) => (&SOLID, &SIXTEEN),
        (_, None) => (&CLEAR, &TWELVE),
        _ => (&OUTLINE, &FOUR),
    };
    let mut lit = lit;
    // The brighter end is always the second one. The other way round means something else.
    if b.truncate().element_sum() < a.truncate().element_sum() {
        std::mem::swap(&mut a, &mut b);
        let last = steps.len() as u8 - 1;
        at = at.map(|k| last - k);
        lit = lit.map(|l| l.map(|k| last - k));
    }
    // Four by four steps: how many there are, whether opacity has its own, and how the ends are given.
    let mut bits = Bits(0, 0);
    let (size, high, two) = match steps.len() {
        16 => (0b100u32, 1, 0),
        12 => (0b011, 1, 0),
        _ => (0b100, 0, 1),
    };
    bits.put(size >> 1, 2);
    bits.put(0, 2);
    bits.put(size & 1, 1);
    bits.put(0b10, 2);
    bits.put(0, 2);
    bits.put(high, 1);
    bits.put(two, 1);
    bits.put(0, 2);
    bits.put(if solid { 8 } else { 12 }, 4);
    let mut codes = [0u8; 8];
    for k in 0..4 {
        codes[k * 2] = shades.near[a[k] as usize].0;
        codes[k * 2 + 1] = shades.near[b[k] as usize].0;
    }
    bits.list(&codes[..if solid { 6 } else { 8 }], shades.bits);
    // The steps come from the other end, backwards.
    let mut back = Bits(0, 0);
    match (steps.len(), lit) {
        (12, _) => back.list(&at.map(|k| steps[k as usize].1), 2),
        (_, None) => at.iter().for_each(|k| back.put(*k as u32, 4)),
        (_, Some(lit)) => {
            for (c, o) in at.iter().zip(&lit) {
                back.put(*c as u32, 2);
                back.put(*o as u32, 2);
            }
            // The fourth part, opacity, is the one that goes by itself. Here two bits, last one first.
            back.put(3, 2);
        }
    }
    (bits.0 | back.0.reverse_bits()).to_le_bytes()
}

/// One colour all over.
fn flat(c: [u8; 4]) -> [u8; 16] {
    let mut b = [0xff; 16];
    (b[0], b[1]) = (0xfc, 0xfd);
    for (k, v) in c.into_iter().enumerate() {
        (b[8 + k * 2], b[9 + k * 2]) = (v, v);
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_block_says_what_it_should() {
        // Five digits of three values fit into eight bits, each set in its own way.
        let mut seen = TRITS.to_vec();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), 243);
        // The nearest shade is never far.
        for (s, most) in [(&*SOLID, 1), (&*CLEAR, 2), (&*OUTLINE, 3)] {
            assert!(s.near.iter().enumerate().all(|(v, n)| (v as i32 - n.1 as i32).abs() <= most));
        }
    }

    /// Packs a whole sheet;
    /// with OUT set it writes both pictures there,
    /// for another program to compare.
    #[test]
    fn a_sheet_packs_quickly() {
        use bevy::image::*;
        let sheet = std::fs::read("assets/pictures/colour_0.webp").unwrap();
        let i = Image::from_buffer(&sheet, ImageType::Extension("webp"), CompressedImageFormats::NONE, true, ImageSampler::Default, Default::default()).unwrap();
        let (w, px) = (i.width() as usize, i.data.unwrap());
        let time = |f: &dyn Fn() -> Vec<u8>| {
            let t = std::time::Instant::now();
            (f(), t.elapsed().as_secs_f32() * 1000.0)
        };
        let (packed, ms) = time(&|| pack(&px, w));
        let (_, other) = time(&|| super::super::squeeze::squeeze(&px, w));
        println!("{} blocks in {ms:.0} ms, for a computer in {other:.0} ms", packed.len() / 16);
        assert_eq!(packed.len(), px.len() / 4);
        if let Ok(f) = std::env::var("OUT") {
            std::fs::write(format!("{f}.raw"), &px).unwrap();
            std::fs::write(format!("{f}.astc"), &packed).unwrap();
        }
    }
}
