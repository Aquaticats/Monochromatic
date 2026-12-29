//! Pictures packed the way graphics cards read them,
//! at a quarter of the size:
//! BC7,
//! in two of its
//! modes.
//! In mode 6,
//! four by four pixels share one line through colour and opacity,
//! and each of
//! them says in four bits how far along that line it lies.
//! In mode 5,
//! for outlines,
//! colour and
//! opacity have a line each,
//! with two bits a pixel.
use bevy::math::{Vec3, Vec4};

/// How far along the line each of the sixteen steps lies,
/// in 64ths.
const STEPS: [u32; 16] = [0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64];

const FEW: [u32; 4] = [0, 21, 43, 64];

/// Pack a square picture of four bytes a pixel.
/// Its side is a multiple of four.
pub fn squeeze(px: &[u8], w: usize) -> Vec<u8> {
    blocks(px, w, block)
}

/// Go through a picture four by four pixels at a time.
pub fn blocks(px: &[u8], w: usize, block: impl Fn(&[[u8; 4]; 16]) -> [u8; 16]) -> Vec<u8> {
    let mut out = Vec::with_capacity(px.len() / 4);
    let mut four = [[0u8; 4]; 16];
    for y in (0..px.len() / 4 / w).step_by(4) {
        for x in (0..w).step_by(4) {
            for (j, row) in four.chunks_exact_mut(4).enumerate() {
                let at = ((y + j) * w + x) * 4;
                for (p, q) in row.iter_mut().zip(px[at..at + 16].chunks_exact(4)) {
                    p.copy_from_slice(q);
                }
            }
            out.extend_from_slice(&block(&four));
        }
    }
    out
}

/// Pack some of the four bytes,
/// each on its own:
/// eight bytes for four by four pixels,
/// two ends and in three bits
/// how far between them each pixel lies.
/// One of them is BC4,
/// two are BC5.
/// Good for slopes.
pub fn parts(px: &[u8], w: usize, which: &[usize]) -> Vec<u8> {
    let mut out = Vec::with_capacity(px.len() / 8 * which.len());
    for y in (0..px.len() / 4 / w).step_by(4) {
        for x in (0..w).step_by(4) {
            for &k in which {
                let v: [u8; 16] = std::array::from_fn(|i| px[((y + i / 4) * w + x + i % 4) * 4 + k]);
                out.extend(slope(v));
            }
        }
    }
    out
}
fn slope(v: [u8; 16]) -> [u8; 8] {
    let (hi, lo) = (*v.iter().max().unwrap(), *v.iter().min().unwrap());
    let mut bits = hi as u64 | (lo as u64) << 8;
    if hi > lo {
        for (i, v) in v.into_iter().enumerate() {
            // Steps from the higher end: 0, then 2 to 7, then 1.
            let step = ((hi - v) as u32 * 14 + (hi - lo) as u32) / (2 * (hi - lo) as u32);
            let code = match step {
                0 => 0,
                7 => 1,
                s => s as u64 + 1,
            };
            bits |= code << (16 + i * 3);
        }
    }
    bits.to_le_bytes()
}

/// What nobody sees takes the colour of the rest,
/// so that it does not bend the line.
/// Gives how much each
/// pixel counts,
/// or nothing if none of them can be seen.
pub fn seen_only(p: &mut [Vec4; 16]) -> Option<[f32; 16]> {
    let seen: f32 = p.iter().map(|q| q.w).sum();
    if seen <= 0.0 {
        return None;
    }
    let mean = p.iter().map(|q| *q * q.w).sum::<Vec4>() / seen;
    let mut weight = [1.0f32; 16];
    for (q, w) in p.iter_mut().zip(&mut weight) {
        if q.w == 0.0 {
            *q = mean.truncate().extend(0.0);
        }
        *w = 0.15 + 0.85 * q.w / 255.0;
    }
    Some(weight)
}
/// The two ends of the line along which the pixels differ most.
pub fn line(p: &[Vec4; 16], weight: &[f32; 16]) -> (Vec4, Vec4) {
    let mid = p.iter().zip(weight).map(|(q, w)| *q * *w).sum::<Vec4>() / weight.iter().sum::<f32>();
    let mut m = [Vec4::ZERO; 4];
    for (q, w) in p.iter().zip(weight) {
        let d = *q - mid;
        for (k, row) in m.iter_mut().enumerate() {
            *row += d * d[k] * *w;
        }
    }
    let mut way = m.iter().copied().max_by(|a, b| a.length_squared().total_cmp(&b.length_squared())).unwrap().normalize_or(Vec4::X);
    for _ in 0..5 {
        way = (m[0] * way.x + m[1] * way.y + m[2] * way.z + m[3] * way.w).normalize_or(way);
    }
    let (lo, hi) = p.iter().zip(weight).filter(|(_, w)| **w > 0.03).map(|(q, _)| (*q - mid).dot(way)).fold((0.0f32, 0.0f32), |(a, b), t| (a.min(t), b.max(t)));
    (mid + way * lo, mid + way * hi)
}
/// With the step of each pixel known,
/// the best ends follow from them.
pub fn ends(p: &[Vec4; 16], weight: &[f32; 16], part: impl Fn(usize) -> f32) -> Option<(Vec4, Vec4)> {
    let (mut aa, mut ab, mut bb, mut pa, mut pb) = (0.0f32, 0.0f32, 0.0f32, Vec4::ZERO, Vec4::ZERO);
    for i in 0..16 {
        let (t, w) = (part(i), weight[i]);
        let s = 1.0 - t;
        (aa, ab, bb) = (aa + s * s * w, ab + s * t * w, bb + t * t * w);
        (pa, pb) = (pa + p[i] * s * w, pb + p[i] * t * w);
    }
    let det = aa * bb - ab * ab;
    (det >= 1e-4).then(|| ((pa * bb - pb * ab) / det, (pb * aa - pa * ab) / det))
}
/// How far a pixel is from what it was,
/// as far as it shows.
pub fn shows(was: Vec4, q: Vec4) -> f32 {
    let d = (q.truncate() * q.w - was.truncate() * was.w) / 255.0;
    d.length_squared() + (q.w - was.w).powi(2)
}

/// One end of the line as it is stored:
/// seven bits for each part and one more that they share.
#[derive(Clone, Copy)]
struct End {
    part: [u8; 4],
    more: u8,
}
impl End {
    /// The nearest one there is.
    fn near(v: Vec4) -> Self {
        let v = v.clamp(Vec4::ZERO, Vec4::splat(255.0));
        let one = |more: u8| {
            let q = ((v - more as f32) * 0.5 + 0.5).floor().clamp(Vec4::ZERO, Vec4::splat(127.0));
            let e = End { part: q.to_array().map(|v| v as u8), more };
            (e, e.value().distance_squared(v))
        };
        let (a, b) = (one(0), one(1));
        if a.1 <= b.1 { a.0 } else { b.0 }
    }
    fn bytes(self) -> [u32; 4] {
        self.part.map(|v| (v as u32) << 1 | self.more as u32)
    }
    fn value(self) -> Vec4 {
        Vec4::from_array(self.bytes().map(|v| v as f32))
    }
}

/// Which step each pixel takes between two ends,
/// and how far off they are together.
fn steps(p: &[Vec4; 16], weight: &[f32; 16], a: End, b: End) -> ([u8; 16], f32) {
    let (from, line) = (a.value(), b.value() - a.value());
    let scale = 15.0 / line.length_squared().max(1e-6);
    let (mut at, mut off) = ([0u8; 16], 0.0);
    for i in 0..16 {
        let k = ((p[i] - from).dot(line) * scale + 0.5).clamp(0.0, 15.0) as u8;
        at[i] = k;
        off += (from + line * (STEPS[k as usize] as f32 / 64.0)).distance_squared(p[i]) * weight[i];
    }
    (at, off)
}

fn block(four: &[[u8; 4]; 16]) -> [u8; 16] {
    let mut p = four.map(|q| Vec4::from_array(q.map(|v| v as f32)));
    if four.iter().all(|q| q == &four[0]) {
        let e = End::near(p[0]);
        return write(e, e, [0; 16]);
    }
    let Some(weight) = seen_only(&mut p) else {
        let e = End::near(p.iter().sum::<Vec4>() / 16.0);
        return write(e, e, [0; 16]);
    };
    let (a, b) = line(&p, &weight);
    let (mut a, mut b) = (End::near(a), End::near(b));
    let (mut at, mut off) = steps(&p, &weight, a, b);
    for _ in 0..2 {
        let Some((c, d)) = ends(&p, &weight, |i| STEPS[at[i] as usize] as f32 / 64.0) else { break };
        let (c, d) = (End::near(c), End::near(d));
        let (t, o) = steps(&p, &weight, c, d);
        if o >= off {
            break;
        }
        (a, b, at, off) = (c, d, t, o);
    }
    if off < 200.0 || four.iter().all(|q| q[3] == 255) {
        return write(a, b, at);
    }
    // An outline: does it look better with opacity on a line of its own?
    let (from, way) = (a.value(), b.value() - a.value());
    let first: f32 = (0..16).map(|i| shows(p[i], from + way * (STEPS[at[i] as usize] as f32 / 64.0))).sum();
    let two = Two::fit(&p);
    let second: f32 = (0..16).map(|i| shows(p[i], two.pixel(i))).sum();
    if second < first { two.write() } else { write(a, b, at) }
}

/// Mode 5:
/// a line through colour and one through opacity.
struct Two {
    col: [[u8; 3]; 2],
    see: [u8; 2],
    at: [u8; 16],
    lit: [u8; 16],
}
impl Two {
    fn fit(p: &[Vec4; 16]) -> Self {
        // Colour counts by how much of it shows.
        let all: f32 = p.iter().map(|q| q.w).sum();
        let mid = p.iter().map(|q| q.truncate() * q.w).sum::<Vec3>() / all;
        let mut m = [Vec3::ZERO; 3];
        for q in p {
            let d = q.truncate() - mid;
            for (k, row) in m.iter_mut().enumerate() {
                *row += d * d[k] * q.w;
            }
        }
        let mut way = m.iter().copied().max_by(|a, b| a.length_squared().total_cmp(&b.length_squared())).unwrap().normalize_or(Vec3::X);
        for _ in 0..5 {
            way = (m[0] * way.x + m[1] * way.y + m[2] * way.z).normalize_or(way);
        }
        let (lo, hi) = p.iter().filter(|q| q.w > 8.0).map(|q| (q.truncate() - mid).dot(way)).fold((0.0f32, 0.0f32), |(a, b), t| (a.min(t), b.max(t)));
        let end = |t: f32| ((mid + way * t) * (127.0 / 255.0) + 0.5).clamp(Vec3::ZERO, Vec3::splat(127.0)).to_array().map(|v| v as u8);
        let (a, b) = p.iter().fold((255.0f32, 0.0f32), |(a, b), q| (a.min(q.w), b.max(q.w)));
        let mut t = Two { col: [end(lo), end(hi)], see: [a as u8, b as u8], at: [0; 16], lit: [0; 16] };
        for (i, q) in p.iter().enumerate() {
            let near = |f: &dyn Fn(u8) -> f32| (0..4u8).min_by(|a, b| f(*a).total_cmp(&f(*b))).unwrap();
            t.at[i] = near(&|k| t.colour(k).distance_squared(q.truncate()));
            t.lit[i] = near(&|k| (t.opacity(k) - q.w).abs());
        }
        t
    }
    fn colour(&self, k: u8) -> Vec3 {
        // Seven bits, the highest of them once more at the end.
        let wide = |c: [u8; 3]| Vec3::from_array(c.map(|v| (v << 1 | v >> 6) as f32));
        wide(self.col[0]).lerp(wide(self.col[1]), FEW[k as usize] as f32 / 64.0)
    }
    fn opacity(&self, k: u8) -> f32 {
        let [a, b] = self.see.map(|v| v as f32);
        a + (b - a) * FEW[k as usize] as f32 / 64.0
    }
    fn pixel(&self, i: usize) -> Vec4 {
        self.colour(self.at[i]).extend(self.opacity(self.lit[i]))
    }
    fn write(mut self) -> [u8; 16] {
        // The first pixel has only one bit on each line.
        if self.at[0] > 1 {
            self.col.swap(0, 1);
            self.at = self.at.map(|k| 3 - k);
        }
        if self.lit[0] > 1 {
            self.see.swap(0, 1);
            self.lit = self.lit.map(|k| 3 - k);
        }
        let mut b = Bits(1 << 5, 8);
        for k in 0..3 {
            b.put(self.col[0][k], 7);
            b.put(self.col[1][k], 7);
        }
        b.put(self.see[0], 8);
        b.put(self.see[1], 8);
        for list in [self.at, self.lit] {
            for (i, k) in list.into_iter().enumerate() {
                b.put(k, if i == 0 { 1 } else { 2 });
            }
        }
        b.0.to_le_bytes()
    }
}

struct Bits(u128, u32);
impl Bits {
    fn put(&mut self, v: u8, len: u32) {
        self.0 |= (v as u128) << self.1;
        self.1 += len;
    }
}

fn write(mut a: End, mut b: End, mut at: [u8; 16]) -> [u8; 16] {
    // The first pixel has only three bits: it must lie in the near half.
    if at[0] > 7 {
        std::mem::swap(&mut a, &mut b);
        at = at.map(|k| 15 - k);
    }
    let mut bits = Bits(1 << 6, 7);
    for k in 0..4 {
        bits.put(a.part[k], 7);
        bits.put(b.part[k], 7);
    }
    bits.put(a.more, 1);
    bits.put(b.more, 1);
    for (i, k) in at.into_iter().enumerate() {
        bits.put(k, if i == 0 { 3 } else { 4 });
    }
    bits.0.to_le_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a graphics card makes of a block.
    fn open(b: &[u8]) -> [[u8; 4]; 16] {
        let bits = u128::from_le_bytes(b.try_into().unwrap());
        let outline = bits & 0x3f == 1 << 5;
        assert!(outline || bits & 0x7f == 1 << 6, "an unknown mode");
        let mut n = if outline { 8 } else { 7 };
        let mut take = |len: u32| {
            let v = (bits >> n) as u32 & ((1 << len) - 1);
            n += len;
            v
        };
        let mut ends = [[0u32; 4]; 2];
        let mix = |a: u32, b: u32, s: u32| (((64 - s) * a + s * b + 32) >> 6) as u8;
        if outline {
            for k in 0..3 {
                for e in &mut ends {
                    let v = take(7);
                    e[k] = v << 1 | v >> 6;
                }
            }
            for e in &mut ends {
                e[3] = take(8);
            }
            let [col, see]: [[u32; 16]; 2] = std::array::from_fn(|_| std::array::from_fn(|i| FEW[take(if i == 0 { 1 } else { 2 }) as usize]));
            return std::array::from_fn(|i| std::array::from_fn(|k| mix(ends[0][k], ends[1][k], if k == 3 { see[i] } else { col[i] })));
        }
        for k in 0..4 {
            for e in &mut ends {
                e[k] = take(7) << 1;
            }
        }
        for e in &mut ends {
            let more = take(1);
            e.iter_mut().for_each(|v| *v |= more);
        }
        std::array::from_fn(|i| {
            let s = STEPS[take(if i == 0 { 3 } else { 4 }) as usize];
            std::array::from_fn(|k| mix(ends[0][k], ends[1][k], s))
        })
    }

    #[test]
    fn flat_and_sloping_blocks_come_back() {
        for c in [[0, 0, 0, 0], [255, 255, 255, 255], [12, 200, 77, 255], [90, 90, 91, 128]] {
            for q in open(&block(&[c; 16])) {
                assert!(q.iter().zip(&c).all(|(a, b)| a.abs_diff(*b) <= 1), "{q:?} for {c:?}");
            }
        }
        // A slope from one colour to another, both ways round.
        for back in [false, true] {
            let p: [[u8; 4]; 16] = std::array::from_fn(|i| {
                let t = if back { 15 - i } else { i } as u8;
                [20 + t * 9, 200 - t * 7, 60 + t * 2, 255]
            });
            for (a, b) in open(&block(&p)).iter().zip(&p) {
                assert!(a.iter().zip(b).all(|(a, b)| a.abs_diff(*b) <= 3), "{a:?} for {b:?}");
            }
        }
    }

    #[test]
    fn slopes_come_back() {
        let v: [u8; 16] = std::array::from_fn(|i| (40 + i % 4 * 9 + i / 4 * 13) as u8);
        for v in [v, v.map(|v| 255 - v), [7; 16]] {
            let b = u64::from_le_bytes(slope(v));
            let (a, z) = ((b & 255) as f32, (b >> 8 & 255) as f32);
            for (i, was) in v.into_iter().enumerate() {
                let k = b >> (16 + i * 3) & 7;
                let back = match k {
                    0 => a,
                    1 => z,
                    k => ((8 - k) as f32 * a + (k - 1) as f32 * z) / 7.0,
                };
                assert!((back - was as f32).abs() <= (a - z) / 14.0 + 0.01, "{was} became {back}");
            }
        }
    }

    /// The real pictures lose next to nothing.
    /// What is see-through counts only as far as it shows.
    #[test]
    fn a_sheet_keeps_its_looks() {
        use bevy::image::*;
        let sheet = std::fs::read("assets/pictures/colour_0.webp").unwrap();
        let i = Image::from_buffer(&sheet, ImageType::Extension("webp"), CompressedImageFormats::NONE, true, ImageSampler::Default, Default::default()).unwrap();
        let (w, px) = (i.width() as usize, i.data.unwrap());
        let t = std::time::Instant::now();
        let packed = squeeze(&px, w);
        println!("{} blocks in {:.0} ms", packed.len() / 16, t.elapsed().as_secs_f32() * 1000.0);
        assert_eq!(packed.len(), px.len() / 4);
        let (mut sum, mut n) = (0.0f64, 0.0f64);
        for (k, b) in packed.chunks_exact(16).enumerate() {
            let (x, y) = (k % (w / 4) * 4, k / (w / 4) * 4);
            for (i, q) in open(b).iter().enumerate() {
                let at = ((y + i / 4) * w + x + i % 4) * 4;
                let was = &px[at..at + 4];
                let (a, b) = (was[3] as f64 / 255.0, q[3] as f64 / 255.0);
                if a > 0.0 || b > 0.0 {
                    sum += (0..3).map(|c| (was[c] as f64 * a - q[c] as f64 * b).powi(2)).sum::<f64>() / 3.0;
                    n += 1.0;
                }
            }
        }
        if let Ok(f) = std::env::var("OUT") {
            let mut all = vec![0u8; px.len()];
            for (k, b) in packed.chunks_exact(16).enumerate() {
                let (x, y) = (k % (w / 4) * 4, k / (w / 4) * 4);
                for (i, q) in open(b).iter().enumerate() {
                    let at = ((y + i / 4) * w + x + i % 4) * 4;
                    all[at..at + 4].copy_from_slice(q);
                }
            }
            std::fs::write(f, all).unwrap();
        }
        let db = 10.0 * (255.0f64 * 255.0 / (sum / n)).log10();
        println!("{db:.1} dB");
        assert!(db > 37.5, "only {db:.1} dB");
    }
}
