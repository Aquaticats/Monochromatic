use super::layer2_allocation_tables::{
    QUANT_BITS,
    QUANT_STEPS,
};
use super::requantization_tables::{
    FRAC_SCALE,
    L1_MULT,
    L2_MULT,
};
use crate::bitio::BitReader;
use crate::frame::GRANULE_LINES;

/// Requantize an ungrouped sample:
/// `mant` read in `n + 1` bits,
/// scalefactor
/// index `scale` (0..=63).
/// FFmpeg's `l1_unscale`,
/// in Q23.
#[inline]
pub(super) fn l1_unscale(
    n: u32,
    mant: u32,
    scale: u8,
) -> i32 {
    let shift = u32::from(scale / 3) + n; // 1..=36: `n` is 1..=15, `scale / 3` 0..=21
    let mult = L1_MULT[(n as usize).saturating_sub(1).min(14)][usize::from(scale % 3)];
    let val = (i64::from(mant) - (1i64 << n) + 1) * mult;
    let shifted = (val + (1i64 << (shift - 1))) >> shift;
    // |val| < 2^16 * 2^25, and the shift is at least `n`, so |r| < 2^26.
    #[allow(clippy::cast_possible_truncation)]
    let result = shifted as i32;
    return result;
}

/// Requantize one sample of a grouped triple:
/// `mant` in `0..steps` (a little
/// above for an out-of-range codeword,
/// as FFmpeg tolerates),
/// `steps` 3,
/// 5 or 9.
/// FFmpeg's `l2_unscale_group`,
/// in Q23.
#[cfg(test)]
pub(super) fn l2_unscale_group(
    steps: u32,
    mant: u32,
    scale: u8,
) -> i32 {
    let shift = u32::from(scale / 3); // 0..=21
    // `mant` < 16 and `steps / 2` <= 4: the difference fits easily.
    #[allow(clippy::cast_possible_wrap)]
    let level = mant as i32 - (steps >> 1) as i32;
    let val = level * L2_MULT[(steps >> 2) as usize][usize::from(scale % 3)];
    if shift > 0 {
        return (val + (1 << (shift - 1))) >> shift;
    } else {
        return val;
    }
}

/// How one subband's codewords are read and scaled for a third of a frame.
#[derive(Clone, Copy, Default)]
pub(super) struct Field {
    /// Where its samples begin in a half's lines.
    at: usize,
    /// The first channel it is for,
    /// and whether the second shares it.
    ch: usize,
    shared: bool,
    /// Bits of three samples:
    /// one codeword if `levels` is not empty,
    /// or three.
    width: u32,
    /// Of a grouped codeword,
    /// the three levels for each value.
    levels: &'static [[i8; 4]],
    /// Of an ungrouped one,
    /// the bits of a sample,
    /// and the value that is level 0.
    bits: u32,
    zero: i32,
    /// The same for a register:
    /// how far down each sample is,
    /// the mask of one,
    /// and
    /// 2^52 above the zero.
    #[cfg(target_arch = "x86_64")]
    down: [i64; 4],
    #[cfg(target_arch = "x86_64")]
    mask: i64,
    #[cfg(target_arch = "x86_64")]
    above: f64,
    /// What a level counts for,
    /// per channel:
    /// see [`requantize`].
    scale: [f64; 2],
}

/// The Q23 value of `level` at `scale`,
/// as `l1_unscale` and `l2_unscale_group` give it.
///
/// They form `(level * mult + 2^(shift - 1)) >> shift`,
/// which is the floor of
/// `level * (mult / 2^shift) + 1/2`.
/// Every step of that is exact in `f64`:
/// `level` has
/// at most 16 bits and `mult` 26,
/// and the lowest bit is `2^-36`.
/// Where `shift` is 0 the
/// product is whole and the half falls away.
#[allow(clippy::cast_possible_truncation)] // |the value| < 2^26
#[allow(clippy::inline_always)]
#[inline(always)]
fn requantize(
    level: i32,
    scale: f64,
) -> f32 {
    let x = f64::from(level) * scale + 0.5;
    let cut = x as i32; // towards zero: one too high below it, unless whole
    return (cut - i32::from(f64::from(cut) > x)) as f32 * FRAC_SCALE;
}

/// `mult / 2^shift` for [`requantize`].
#[allow(clippy::cast_precision_loss)] // `mult` < 2^26
fn per_level(
    mult: i64,
    shift: u32,
) -> f64 {
    return mult as f64 / (1u64 << shift) as f64;
}

/// The levels of every grouped codeword of `BITS` bits:
/// three base-`steps` digits,
/// least significant first,
/// about the middle one.
/// An out-of-range codeword leaves a top
/// digit >= steps,
/// which is requantized as is (FFmpeg's division tables do the same).
#[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)] // digits below 16
const fn grouped<const N: usize>(steps: usize) -> [[i8; 4]; N] {
    let mut t = [[0; 4]; N];
    let half = (steps / 2) as i8;
    let mut v = 0;
    while v < N {
        t[v] = [
            (v % steps) as i8 - half,
            (v / steps % steps) as i8 - half,
            (v / steps / steps) as i8 - half,
            0,
        ];
        v += 1;
    }
    return t;
}

static GROUPED_3: [[i8; 4]; 32] = grouped(3);
static GROUPED_5: [[i8; 4]; 128] = grouped(5);
static GROUPED_9: [[i8; 4]; 1024] = grouped(9);

fn per_level_scale(
    q: usize,
    bits: u32,
    grouped: bool,
    scale: u8,
) -> f64 {
    let (oct, third) = (u32::from(scale / 3), usize::from(scale % 3));
    if grouped {
        return per_level(
            i64::from(L2_MULT[(QUANT_STEPS[q] >> 2) as usize][third]),
            oct,
        );
    }
    return per_level(L1_MULT[bits as usize - 2][third], oct + bits - 1);
}

fn level_byte(level: i8) -> u8 {
    return level.to_le_bytes()[0];
}

impl Field {
    /// For qindex `q`,
    /// the scalefactors in `scales` and the samples at `at`.
    pub(super) fn new(
        q: usize,
        scales: [u8; 2],
        at: usize,
        ch: usize,
        shared: bool,
    ) -> Self {
        let bits = u32::from(QUANT_BITS[q].unsigned_abs());
        let levels: &[[i8; 4]] = match (QUANT_BITS[q] < 0, QUANT_STEPS[q]) {
            (false, _) => &[],
            (_, 3) => &GROUPED_3,
            (_, 5) => &GROUPED_5,
            _ => &GROUPED_9,
        };
        let grouped = !levels.is_empty();
        let scale = [
            per_level_scale(q, bits, grouped, scales[0]),
            per_level_scale(q, bits, grouped, scales[1]),
        ];
        return Self {
            at,
            ch,
            shared,
            width: if grouped { bits } else { 3 * bits },
            levels,
            bits,
            zero: (1 << (bits - 1)) - 1,
            #[cfg(target_arch = "x86_64")]
            down: [2 * i64::from(bits), i64::from(bits), 0, 0],
            #[cfg(target_arch = "x86_64")]
            mask: (1 << bits) - 1,
            #[cfg(target_arch = "x86_64")]
            above: 4_503_599_627_370_496.0 + f64::from((1 << (bits - 1)) - 1),
            scale,
        };
    }

    /// The three levels in the bits at the top of `word`.
    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)] // 16 bits at most
    #[allow(clippy::inline_always)]
    #[inline(always)]
    fn read(
        &self,
        word: u64,
    ) -> [i32; 3] {
        let v = word >> (64 - self.width);
        if let Some(&[a, b, c, _]) = self.levels.get(v as usize) {
            return [i32::from(a), i32::from(b), i32::from(c)];
        }
        let mask = (1 << self.bits) - 1;
        let first = ((v >> (2 * self.bits)) & mask) as i32 - self.zero;
        let second = ((v >> self.bits) & mask) as i32 - self.zero;
        let third = (v & mask) as i32 - self.zero;
        return [first, second, third];
    }
}

/// Three samples of every field.
fn read_twelfth_plain(
    br: &mut BitReader<'_>,
    fields: &[Field],
    half: &mut [[f32; GRANULE_LINES]; 2],
    v: usize,
) {
    for f in fields {
        let levels = f.read(br.window());
        br.skip(f.width);
        for ch in f.ch..=f.ch + usize::from(f.shared) {
            let Some(out) = half[ch & 1]
                .get_mut(f.at + v..)
                .and_then(<[f32]>::first_chunk_mut::<3>)
            else {
                return;
            };
            for (o, level) in out.iter_mut().zip(levels) {
                *o = requantize(level, f.scale[ch & 1]);
            }
        }
    }
}

/// [`read_twelfth_plain`],
/// by this CPU's kernel.
pub(super) fn read_twelfth(
    br: &mut BitReader<'_>,
    fields: &[Field],
    half: &mut [[f32; GRANULE_LINES]; 2],
    v: usize,
) {
    #[cfg(target_arch = "x86_64")]
    if crate::decode::isa::use_avx2() {
        // SAFETY: `use_avx2()` means the CPU has AVX2.
        return unsafe { read_twelfth_avx2(br, fields, half, v) };
    }
    read_twelfth_plain(br, fields, half, v);
}

/// [`read_twelfth_plain`] with a triple in one register:
/// the same exact `f64`
/// products,
/// and a floor for [`requantize`]'s cut and correction.
///
/// # Safety
/// The CPU must have AVX2.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)] // bit patterns, and `v` < 1024
unsafe fn read_twelfth_avx2(
    br: &mut BitReader<'_>,
    fields: &[Field],
    half: &mut [[f32; GRANULE_LINES]; 2],
    v: usize,
) {
    use std::arch::x86_64::*;
    /// 2^52:
    /// a whole number below it added to its bits is that number plus it.
    const BIG: f64 = 4_503_599_627_370_496.0;
    // SAFETY: AVX2 per this fn's contract. Nothing here touches memory but the load of
    // four `i8`s from an `[i8; 4]` and the stores of two floats and one into `out`, an
    // `[f32; 3]`.
    unsafe {
        let (big, near) = (_mm256_set1_pd(BIG), _mm256_set1_pd(0.5));
        let unit = _mm_set1_ps(FRAC_SCALE);
        for f in fields {
            let word = br.window() >> (64 - f.width);
            br.skip(f.width);
            let levels = if let Some(levels) = f.levels.get(word as usize) {
                _mm256_cvtepi32_pd(_mm_cvtepi8_epi32(_mm_cvtsi32_si128(i32::from_le_bytes(
                    levels.map(level_byte),
                ))))
            } else {
                let all = _mm256_set1_epi64x(word as i64);
                let extracted = _mm256_and_si256(
                    _mm256_srlv_epi64(all, _mm256_loadu_si256(f.down.as_ptr().cast())),
                    _mm256_set1_epi64x(f.mask),
                );
                let biased = _mm256_or_pd(_mm256_castsi256_pd(extracted), big);
                _mm256_sub_pd(biased, _mm256_set1_pd(f.above))
            };
            for ch in f.ch..=f.ch + usize::from(f.shared) {
                let destination = half[ch & 1].get_mut(f.at + v..);
                let Some(out_slot) = destination.and_then(<[f32]>::first_chunk_mut::<3>) else {
                    return;
                };
                let scaled = _mm256_mul_pd(levels, _mm256_set1_pd(f.scale[ch & 1]));
                let rounded = _mm256_cvtpd_ps(_mm256_floor_pd(_mm256_add_pd(scaled, near)));
                let quantized = _mm_mul_ps(rounded, unit);
                _mm_storel_epi64(out_slot.as_mut_ptr().cast(), _mm_castps_si128(quantized));
                _mm_store_ss(
                    out_slot.as_mut_ptr().add(2),
                    _mm_movehl_ps(quantized, quantized),
                );
            }
        }
    }
}

#[cfg(test)]
#[path = "subband_sample_requantization_tests.rs"]
mod tests;
