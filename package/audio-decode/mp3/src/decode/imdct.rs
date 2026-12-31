// Monochromatic: build the x86-64 short-block tables only where used.
//! Hybrid synthesis stage 1:
//! the inverse MDCT with windowing and overlap-add.
//!
//! Per subband (32),
//! the 18 frequency lines run through an IMDCT — one 36-point
//! transform for long/start/stop blocks,
//! or three 12-point transforms for short
//! blocks — then the matching window (Long/Start/Short/Stop).
//! The first 18
//! samples overlap-add the previous granule's stored tail;
//! the second 18 become
//! the next overlap.
//! Odd subbands then get frequency inversion (every odd time
//! sample negated) to align with the synthesis filterbank.

use std::f64::consts::PI;
use std::sync::OnceLock;

use crate::dmath::Det;
use crate::frame::{
    BlockType,
    GRANULE_LINES,
    GranuleSideInfo,
    SUBBAND_LINES,
    SUBBANDS,
};

struct Kernels {
    cos36: [[f32; 18]; 36],
    cos12: [[f32; 6]; 12],
    /// Long(0),
    /// Start(1),
    /// Stop(3) windows;
    /// index 2 unused (short handled apart).
    win: [[f32; 36]; 4],
    win_short: [f32; 12],
    /// [`Self::cos12`] by line,
    /// for the outputs 0,
    /// 1,
    /// 2,
    /// 2,
    /// 6,
    /// 7,
    /// 8,
    /// 8,
    /// and the
    /// halves of [`Self::win_short`] with the mirrored outputs' minus in them:
    /// what
    /// `short_subband_avx` reads.
    #[cfg(target_arch = "x86_64")]
    cos12_t: [[f32; 8]; 6],
    #[cfg(target_arch = "x86_64")]
    win_short_t: [[f32; 8]; 2],
}

fn kernels() -> &'static Kernels {
    static T: OnceLock<Kernels> = OnceLock::new();
    return T.get_or_init(|| {
        let mut cos36 = [[0f32; 18]; 36];
        for (n, row) in cos36.iter_mut().enumerate() {
            for (k, c) in row.iter_mut().enumerate() {
                *c = (PI / 72.0 * (2 * n + 1 + 18) as f64 * (2 * k + 1) as f64).dcos() as f32;
            }
        }
        let mut cos12 = [[0f32; 6]; 12];
        for (n, row) in cos12.iter_mut().enumerate() {
            for (k, c) in row.iter_mut().enumerate() {
                *c = (PI / 24.0 * (2 * n + 1 + 6) as f64 * (2 * k + 1) as f64).dcos() as f32;
            }
        }
        let sin = |x: f64| return x.dsin() as f32;
        let mut win = [[0f32; 36]; 4];
        for (n, slot) in win[0].iter_mut().enumerate() {
            *slot = sin(PI / 36.0 * (n as f64 + 0.5)); // Long
        }
        for (n, slot) in win[1].iter_mut().enumerate().take(18) {
            *slot = sin(PI / 36.0 * (n as f64 + 0.5)); // Start
        }
        for slot in win[1].iter_mut().take(24).skip(18) {
            *slot = 1.0;
        }
        for (n, slot) in win[1].iter_mut().enumerate().take(30).skip(24) {
            *slot = sin(PI / 12.0 * ((n - 18) as f64 + 0.5));
        }
        for (n, slot) in win[3].iter_mut().enumerate().take(12).skip(6) {
            *slot = sin(PI / 12.0 * ((n - 6) as f64 + 0.5)); // Stop
        }
        for slot in win[3].iter_mut().take(18).skip(12) {
            *slot = 1.0;
        }
        for (n, slot) in win[3].iter_mut().enumerate().skip(18) {
            *slot = sin(PI / 36.0 * (n as f64 + 0.5));
        }
        let mut win_short = [0f32; 12];
        for (n, w) in win_short.iter_mut().enumerate() {
            *w = sin(PI / 12.0 * (n as f64 + 0.5));
        }
        #[cfg(target_arch = "x86_64")]
        let cos12_t = std::array::from_fn(|k| {
            return [0, 1, 2, 2, 6, 7, 8, 8].map(|n: usize| return cos12[n][k]);
        });
        #[cfg(target_arch = "x86_64")]
        let w = &win_short;
        #[cfg(target_arch = "x86_64")]
        let win_short_t = [
            [w[0], w[1], w[2], -w[3], -w[4], -w[5], 0.0, 0.0],
            [w[6], w[7], w[8], w[9], w[10], w[11], 0.0, 0.0],
        ];
        return Kernels {
            cos36,
            cos12,
            win,
            win_short,
            #[cfg(target_arch = "x86_64")]
            cos12_t,
            #[cfg(target_arch = "x86_64")]
            win_short_t,
        };
    });
}

/// The 18 of the 36 long-block outputs that are actually computed;
/// the other 18
/// are exact mirrors of these (see the symmetries in `hybrid`).
const IMDCT_N: [usize; 18] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 18, 19, 20, 21, 22, 23, 24, 25, 26,
];

/// `cos36` transposed and compacted to `[k][j]`,
/// `j` indexing [`IMDCT_N`],
/// padded
/// from 18 to 24 columns so it covers exactly three 8-wide lanes.
///
/// Transposing is what lets the transform vectorise WITHOUT reassociating
/// anything:
/// the natural loop reduces over `k` (a horizontal sum),
/// but with the
/// OUTPUT index as the lane each `out[j]` still accumulates over `k` in the
/// original order.
/// The padding lanes compute garbage that is never read.
fn cos36_t() -> &'static [[f32; 24]; 18] {
    static T: OnceLock<[[f32; 24]; 18]> = OnceLock::new();
    return T.get_or_init(|| {
        let c = &kernels().cos36;
        let mut t = [[0f32; 24]; 18];
        for (j, &n) in IMDCT_N.iter().enumerate() {
            for k in 0..18 {
                t[k][j] = c[n][k];
            }
        }
        return t;
    });
}

/// **D6** — AVX twin of the 18 long-block dot products,
/// 8 outputs per lane.
///
/// Bit-identical to the scalar form:
/// `out[j]` owns a lane and accumulates its 18
/// terms in the original `k` order,
/// with separate mul+add rather than FMA.
/// Float multiply is commutative and exact,
/// so `c*x` here equals the scalar's
/// `x*c`.
/// Pinned by `imdct_simd_matches_scalar`.
///
/// # Safety
/// Caller must have verified AVX is available.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn imdct36_avx(
    lines: &[f32],
    out: &mut [f32; 24],
) {
    use std::arch::x86_64::*;
    // Same fix as the scalar twin: an unsized slice cannot carry its length, so
    // each of the eighteen broadcasts paid a bounds check.
    let Some(lines_rows) = lines.first_chunk::<18>() else {
        return;
    };
    let ct = cos36_t();
    // SAFETY: a register constant -- no memory access; the ISA is this fn's contract. Redundant from Rust 1.86 (safe target-feature calls), required at the crate's MSRV (1.85).
    #[allow(unused_unsafe)]
    let mut acc = [unsafe { _mm256_setzero_ps() }; 3];
    for (k, row) in ct.iter().enumerate() {
        // SAFETY: `row` is `[f32; 24]` (`cos36_t`); `v * 8 + 8 <= 24` for `v < 3`. AVX per this fn's contract.
        unsafe {
            let x = _mm256_set1_ps(lines_rows[k]);
            for (v, accv) in acc.iter_mut().enumerate() {
                let c = _mm256_loadu_ps(row.as_ptr().add(v * 8));
                *accv = _mm256_add_ps(*accv, _mm256_mul_ps(c, x));
            }
        }
    }
    for (v, accv) in acc.iter().enumerate() {
        // SAFETY: `out` is `[f32; 24]`; `v * 8 + 8 <= 24` for `v < 3`.
        unsafe { _mm256_storeu_ps(out.as_mut_ptr().add(v * 8), *accv) };
    }
}

/// NEON twin of [`imdct36_avx`]:
/// 4 outputs per lane,
/// 6 accumulators.
/// Bit-identical
/// for the same reason -- each output owns a lane and accumulates its 18 terms in
/// the original `k` order with SEPARATE `vmulq` + `vaddq` (never `vfmaq`,
/// which
/// rounds once where the scalar rounds twice).
/// Pinned by `imdct_simd_matches_scalar`,
/// which runs under qemu-aarch64 (`tools/bench/arm_qemu_test.sh`).
///
/// # Safety
/// NEON is baseline on AArch64;
/// the only obligation is the caller's slice length,
/// checked here by `first_chunk`.
#[cfg(target_arch = "aarch64")]
unsafe fn imdct36_neon(
    lines: &[f32],
    out: &mut [f32; 24],
) {
    use std::arch::aarch64::*;
    let Some(lines) = lines.first_chunk::<18>() else {
        return;
    };
    let ct = cos36_t();
    // SAFETY: a register constant -- no memory access; the ISA is this fn's contract. Redundant from Rust 1.86 (safe target-feature calls), required at the crate's MSRV (1.85).
    #[allow(unused_unsafe)]
    let mut acc = [unsafe { vdupq_n_f32(0.0) }; 6];
    for (k, row) in ct.iter().enumerate() {
        // SAFETY: `row` is `[f32; 24]` (`cos36_t`); `v * 4 + 4 <= 24` for `v < 6`.
        unsafe {
            let x = vdupq_n_f32(lines[k]);
            for (v, accv) in acc.iter_mut().enumerate() {
                let c = vld1q_f32(row.as_ptr().add(v * 4));
                *accv = vaddq_f32(*accv, vmulq_f32(c, x));
            }
        }
    }
    for (v, accv) in acc.iter().enumerate() {
        // SAFETY: `out` is `[f32; 24]`; `v * 4 + 4 <= 24` for `v < 6`.
        unsafe { vst1q_f32(out.as_mut_ptr().add(v * 4), *accv) };
    }
}

/// wasm `simd128` twin of [`imdct36_neon`]:
/// the same lanes and order,
/// separate
/// `f32x4_mul` + `f32x4_add`.
///
/// # Safety
/// `simd128` is a compile-time feature here;
/// the slice length is checked by
/// `first_chunk`.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
unsafe fn imdct36_wasm(
    lines: &[f32],
    out: &mut [f32; 24],
) {
    use std::arch::wasm32::*;
    let Some(lines) = lines.first_chunk::<18>() else {
        return;
    };
    let ct = cos36_t();
    let mut acc = [f32x4_splat(0.0); 6];
    for (k, row) in ct.iter().enumerate() {
        let x = f32x4_splat(lines[k]);
        for (v, accv) in acc.iter_mut().enumerate() {
            // SAFETY: `row` is `[f32; 24]`; `v * 4 + 4 <= 24` for `v < 6`.
            let c = unsafe { v128_load(row.as_ptr().add(v * 4).cast()) };
            *accv = f32x4_add(*accv, f32x4_mul(c, x));
        }
    }
    for (v, accv) in acc.iter().enumerate() {
        // SAFETY: `out` is `[f32; 24]`; `v * 4 + 4 <= 24` for `v < 6`.
        unsafe { v128_store(out.as_mut_ptr().add(v * 4).cast(), *accv) };
    }
}

/// This arch's SIMD twin (AVX on x86_64,
/// NEON on aarch64,
/// simd128 on
/// wasm32,
/// scalar elsewhere).
///
/// No shipping path reaches these twins:
/// on every arch that has one,
/// a long
/// subband runs end to end in a whole-subband kernel ([`long_subband_avx`],
/// [`long_subband_neon`],
/// [`long_subband_wasm`]),
/// and the other arches have no
/// SIMD path.
/// They stay as the dot-product oracle (`imdct_simd_matches_scalar`)
/// in the lane order the whole-subband kernels reorder,
/// as `imdct36_avx` has
/// since [`long_subband_avx`] replaced it.
///
/// # Safety
/// The caller must have checked [`super::isa::simd_available`] (the shipping path
/// asks `use_simd`,
/// which implies it):
/// on x86_64 this executes AVX instructions.
#[inline]
unsafe fn imdct36_simd(
    lines: &[f32],
    out: &mut [f32; 24],
) {
    #[cfg(target_arch = "x86_64")]
    // SAFETY: forwards this fn's contract (the caller checked `simd_available()`).
    unsafe {
        imdct36_avx(lines, out);
    }
    #[cfg(target_arch = "aarch64")]
    // SAFETY: forwards this fn's contract (the caller checked `simd_available()`).
    unsafe {
        imdct36_neon(lines, out)
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    // SAFETY: forwards this fn's contract (`simd128` is enabled).
    unsafe {
        imdct36_wasm(lines, out);
    }
    #[cfg(not(any(
        target_arch = "x86_64",
        target_arch = "aarch64",
        all(target_arch = "wasm32", target_feature = "simd128")
    )))]
    imdct36_scalar(lines, out)
}

/// The scalar twin — oracle and non-SIMD fallback.
#[inline]
fn imdct36_scalar(
    lines: &[f32],
    out: &mut [f32; 24],
) {
    // Convert to a fixed-size reference ONCE. As a `&[f32]` the compiler cannot
    // know the length, so each of the eighteen reads in the inner loop carried its
    // own bounds check; every caller passes exactly eighteen lines.
    let Some(lines_rows) = lines.first_chunk::<18>() else {
        return;
    };
    // `k` outer over the transposed kernel: each output still sums its 18 terms
    // in `k` order (bit-identical, pinned by `imdct36_scalar_matches_serial`),
    // but the 24 accumulators are independent instead of one chain of 18
    // dependent adds per output. This is the kernel on wasm32 without simd128.
    let ct = cos36_t();
    out.fill(0.0);
    for (k, row) in ct.iter().enumerate() {
        let x = lines_rows[k];
        for (o, &c) in out.iter_mut().zip(row) {
            *o += x * c;
        }
    }
}

/// **D15** lane order for the AVX long-block path:
/// vector A = outputs
/// `n = 0..8`,
/// vector B = `n = 18..26`,
/// vector C = `[n = 8, n = 26]` (the rest
/// padding).
/// With the mirrored halves of the 36-point output being `n` reversed
/// (`17 - n`,
/// `53 - n`),
/// this order lets the mirror be a register reverse.
const IMDCT_N_AVX: [usize; 18] = [
    0, 1, 2, 3, 4, 5, 6, 7, 18, 19, 20, 21, 22, 23, 24, 25, 8, 26,
];

/// `cos36` transposed to `[k][lane]` in [`IMDCT_N_AVX`] order,
/// padded to 24.
fn cos36_t_avx() -> &'static [[f32; 24]; 18] {
    static T: OnceLock<[[f32; 24]; 18]> = OnceLock::new();
    return T.get_or_init(|| {
        let c = &kernels().cos36;
        let mut t = [[0f32; 24]; 18];
        for (j, &n) in IMDCT_N_AVX.iter().enumerate() {
            for k in 0..18 {
                t[k][j] = c[n][k];
            }
        }
        return t;
    });
}

/// **D15** — one long subband,
/// end to end in AVX registers:
/// the 18 dot
/// products ([`imdct36_avx`]'s sums,
/// lane-reordered),
/// the window and its two
/// mirrors,
/// the overlap-add,
/// the new overlap and the frequency inversion.
///
/// Every value is produced by the operations the scalar body uses,
/// in the same
/// order:
/// `samp[n] = acc * w[n]`,
/// `samp[17 - n] = (-acc) * w[17 - n]` (the
/// negation is a sign-bit XOR,
/// then the same multiply),
/// `samp[53 - n] =
/// acc * w[53 - n]`,
/// `out = samp + overlap`,
/// and `-out` on odd samples of odd
/// subbands.
/// The scalar form wrote `samp` one float at a time and then read it
/// back in vector-sized loads (the overlap-add vectorises),
/// which the core
/// cannot forward from single-float stores;
/// a ceiling probe with the mirror and
/// window stubbed out read 1.17x of the whole decode.
/// Pinned by
/// `hybrid_matches_reference_bitwise`.
///
/// # Safety
/// Caller must have verified AVX is available.
/// `base + 18 <= 576`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn long_subband_avx(
    lines: &[f32; 18],
    win: &[f32; 36],
    overlap: &mut [f32; 18],
    out: &mut [f32; 18],
    odd: bool,
) {
    use std::arch::x86_64::*;
    let ct = cos36_t_avx();
    // SAFETY: AVX per this fn's contract; every load/store below is inside a
    // fixed-size array (`ct` rows are 24, `win` 36, `overlap`/`out` 18: the
    // 8-float spans start at 0 or 10, and 10 + 8 = 18).
    unsafe {
        let mut acc = [_mm256_setzero_ps(); 3];
        for (k, row) in ct.iter().enumerate() {
            let x = _mm256_set1_ps(lines[k]);
            for (v, accv) in acc.iter_mut().enumerate() {
                let c = _mm256_loadu_ps(row.as_ptr().add(v * 8));
                *accv = _mm256_add_ps(*accv, _mm256_mul_ps(c, x));
            }
        }
        let [a, b, c] = acc;
        let sign = _mm256_set1_ps(-0.0);
        let rev = |x: __m256| {
            let r = _mm256_permute_ps(x, 0x1B);
            return _mm256_permute2f128_ps(r, r, 0x01);
        };
        let w = win.as_ptr();
        let mut cc = [0f32; 8];
        _mm256_storeu_ps(cc.as_mut_ptr(), c);
        let (acc8, acc26) = (cc[0], cc[1]);
        // First half: samp[0..8] = A * w, samp[8] = acc8 * w8,
        // samp[9] = (-acc8) * w9, samp[10..18] = (-rev A) * w[10..18].
        let s_lo = _mm256_mul_ps(a, _mm256_loadu_ps(w));
        let s_hi = _mm256_mul_ps(_mm256_xor_ps(rev(a), sign), _mm256_loadu_ps(w.add(10)));
        let s8 = acc8 * win[8];
        let s9 = -acc8 * win[9];
        // Second half (the next overlap): samp[18..26] = B * w, samp[26] =
        // acc26 * w26, samp[27] = acc26 * w27, samp[28..36] = rev B * w.
        let t_lo = _mm256_mul_ps(b, _mm256_loadu_ps(w.add(18)));
        let t_hi = _mm256_mul_ps(rev(b), _mm256_loadu_ps(w.add(28)));
        let t8 = acc26 * win[26];
        let t9 = acc26 * win[27];
        // Overlap-add, then the inversion of odd samples on odd subbands.
        let ov = overlap.as_mut_ptr();
        let o = out.as_mut_ptr();
        let mut o_lo = _mm256_add_ps(s_lo, _mm256_loadu_ps(ov));
        let mut o_hi = _mm256_add_ps(s_hi, _mm256_loadu_ps(ov.add(10)));
        let o8 = s8 + overlap[8];
        let mut o9 = s9 + overlap[9];
        if odd {
            // Lanes 1, 3, 5, 7: samples 1..7 and (from 10) 11..17.
            let odd_sign = _mm256_setr_ps(0.0, -0.0, 0.0, -0.0, 0.0, -0.0, 0.0, -0.0);
            o_lo = _mm256_xor_ps(o_lo, odd_sign);
            o_hi = _mm256_xor_ps(o_hi, odd_sign);
            o9 = -o9;
        }
        _mm256_storeu_ps(o, o_lo);
        _mm256_storeu_ps(o.add(10), o_hi);
        out[8] = o8;
        out[9] = o9;
        _mm256_storeu_ps(ov, t_lo);
        _mm256_storeu_ps(ov.add(10), t_hi);
        overlap[8] = t8;
        overlap[9] = t9;
    }
}

/// One short subband:
/// three 12-point transforms,
/// windowed,
/// overlapped and added to the
/// last granule's tail,
/// as the scalar arm of `hybrid_impl` does it.
///
/// The six outputs a transform needs are one register that sums over the lines in the
/// scalar order; the other six are the same sums mirrored, `(-x) * w` being
/// `x * (-w)`. The scalar arm sums into zeroed samples, and `0 + x` makes a -0.0 a
/// +0.0, so the same zero is added here. Pinned by `hybrid_matches_reference_bitwise`
/// and `hybrid_matches_reference_hostile`.
///
/// # Safety
/// Caller must have verified AVX is available.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn short_subband_avx(
    lines: &[f32; 18],
    t: &Kernels,
    overlap: &mut [f32; 18],
    out: &mut [f32; 18],
    odd: bool,
) {
    use std::arch::x86_64::*;
    // SAFETY: AVX per this fn's contract. The tables' rows are 8 floats; `overlap` and
    // `out` are 18, and are read and written 8 at 0 and 6, then 4 at 12 and 2 at 16.
    unsafe {
        let zero = _mm256_setzero_ps();
        let [w0_row, w1_row] = &t.win_short_t;
        let (w0, w1) = (
            _mm256_loadu_ps(w0_row.as_ptr()),
            _mm256_loadu_ps(w1_row.as_ptr()),
        );
        let mirror = _mm256_setr_epi32(0, 1, 2, 2, 1, 0, 0, 0);
        // The two halves of each window's twelve samples, six lanes each.
        let mut halves = [[zero; 2]; 3];
        for (w, half) in halves.iter_mut().enumerate() {
            let mut acc = zero;
            for (k, row) in t.cos12_t.iter().enumerate() {
                let x = _mm256_set1_ps(lines[w + 3 * k]);
                acc = _mm256_add_ps(acc, _mm256_mul_ps(x, _mm256_loadu_ps(row.as_ptr())));
            }
            let first = _mm256_permutevar_ps(_mm256_permute2f128_ps(acc, acc, 0x00), mirror);
            let second = _mm256_permutevar_ps(_mm256_permute2f128_ps(acc, acc, 0x11), mirror);
            *half = [_mm256_mul_ps(first, w0), _mm256_mul_ps(second, w1)];
        }
        let [[a0, a1], [b0, b1], [c0, c1]] = halves;
        let s6 = _mm256_add_ps(zero, a0);
        let s12 = _mm256_add_ps(_mm256_add_ps(zero, a1), b0);
        let s18 = _mm256_add_ps(_mm256_add_ps(zero, b1), c0);
        let s24 = _mm256_add_ps(zero, c1);

        let flip = if odd {
            _mm256_setr_ps(0.0, -0.0, 0.0, -0.0, 0.0, -0.0, 0.0, -0.0)
        } else {
            zero
        };
        let ov = overlap.as_mut_ptr();
        let o0 = _mm256_add_ps(zero, _mm256_loadu_ps(ov));
        let o6 = _mm256_add_ps(s6, _mm256_loadu_ps(ov.add(6)));
        let o12 = _mm_add_ps(_mm256_castps256_ps128(s12), _mm_loadu_ps(ov.add(12)));
        let last = _mm_castpd_ps(_mm_load_sd(ov.add(16).cast()));
        let o16 = _mm_add_ps(_mm256_extractf128_ps(s12, 1), last);
        // Each store's two spare lanes are overwritten by the next.
        let o = out.as_mut_ptr();
        let half = _mm256_castps256_ps128(flip);
        _mm256_storeu_ps(o, _mm256_xor_ps(o0, flip));
        _mm256_storeu_ps(o.add(6), _mm256_xor_ps(o6, flip));
        _mm_storeu_ps(o.add(12), _mm_xor_ps(o12, half));
        _mm_store_sd(o.add(16).cast(), _mm_castps_pd(_mm_xor_ps(o16, half)));
        _mm256_storeu_ps(ov, s18);
        _mm256_storeu_ps(ov.add(6), s24);
        _mm_storeu_ps(ov.add(12), _mm_setzero_ps());
        _mm_store_sd(ov.add(16).cast(), _mm_setzero_pd());
    }
}

/// wasm `simd128` twin of [`long_subband_avx`]:
/// the same lane order
/// ([`IMDCT_N_AVX`]),
/// the same operations in the same order,
/// four lanes wide.
/// Five accumulators cover the 18 outputs (the AVX order packs `n = 8` and
/// `n = 26` into the fifth),
/// where [`imdct36_wasm`] runs six over the padded 24.
/// The scalar mirror,
/// window and overlap-add tail it replaces cost more on wasm
/// than the dot products.
/// Pinned by `hybrid_matches_reference_bitwise`,
/// `hybrid_matches_reference_hostile` and `long_subband_starts_from_positive_zero`.
///
/// # Safety
/// `simd128` is a compile-time feature here;
/// every access is inside a
/// fixed-size array.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
unsafe fn long_subband_wasm(
    lines: &[f32; 18],
    win: &[f32; 36],
    overlap: &mut [f32; 18],
    out: &mut [f32; 18],
    odd: bool,
) {
    use std::arch::wasm32::*;
    let ct = cos36_t_avx();
    // SAFETY: `ct` rows are 24 floats and the loads read lanes 0..20; `win` is
    // 36 and the loads start at 0, 4, 10, 14, 18, 22, 28 and 32; `overlap` and
    // `out` are 18 and the four-float spans start at 0, 4, 10 and 14.
    unsafe {
        let z = f32x4_splat(0.0);
        let (mut a0, mut a1, mut b0, mut b1, mut c) = (z, z, z, z, z);
        for (k, row) in ct.iter().enumerate() {
            let x = f32x4_splat(lines[k]);
            let r = row.as_ptr();
            a0 = f32x4_add(a0, f32x4_mul(v128_load(r.cast()), x));
            a1 = f32x4_add(a1, f32x4_mul(v128_load(r.add(4).cast()), x));
            b0 = f32x4_add(b0, f32x4_mul(v128_load(r.add(8).cast()), x));
            b1 = f32x4_add(b1, f32x4_mul(v128_load(r.add(12).cast()), x));
            c = f32x4_add(c, f32x4_mul(v128_load(r.add(16).cast()), x));
        }
        let acc8 = f32x4_extract_lane::<0>(c);
        let acc26 = f32x4_extract_lane::<1>(c);
        let rev = |x: v128| i32x4_shuffle::<3, 2, 1, 0>(x, x);
        let w = win.as_ptr();
        let ld = |p: *const f32| v128_load(p.cast());
        let s0 = f32x4_mul(a0, ld(w));
        let s1 = f32x4_mul(a1, ld(w.add(4)));
        let s2 = f32x4_mul(f32x4_neg(rev(a1)), ld(w.add(10)));
        let s3 = f32x4_mul(f32x4_neg(rev(a0)), ld(w.add(14)));
        let s8 = acc8 * win[8];
        let s9 = -acc8 * win[9];
        let t0 = f32x4_mul(b0, ld(w.add(18)));
        let t1 = f32x4_mul(b1, ld(w.add(22)));
        let t2 = f32x4_mul(rev(b1), ld(w.add(28)));
        let t3 = f32x4_mul(rev(b0), ld(w.add(32)));
        let t8 = acc26 * win[26];
        let t9 = acc26 * win[27];
        let ov = overlap.as_mut_ptr();
        let o = out.as_mut_ptr();
        let mut q0 = f32x4_add(s0, ld(ov));
        let mut q1 = f32x4_add(s1, ld(ov.add(4)));
        let mut q2 = f32x4_add(s2, ld(ov.add(10)));
        let mut q3 = f32x4_add(s3, ld(ov.add(14)));
        let o8 = s8 + overlap[8];
        let mut o9 = s9 + overlap[9];
        if odd {
            let m = f32x4(0.0, -0.0, 0.0, -0.0);
            q0 = v128_xor(q0, m);
            q1 = v128_xor(q1, m);
            q2 = v128_xor(q2, m);
            q3 = v128_xor(q3, m);
            o9 = -o9;
        }
        v128_store(o.cast(), q0);
        v128_store(o.add(4).cast(), q1);
        v128_store(o.add(10).cast(), q2);
        v128_store(o.add(14).cast(), q3);
        out[8] = o8;
        out[9] = o9;
        v128_store(ov.cast(), t0);
        v128_store(ov.add(4).cast(), t1);
        v128_store(ov.add(10).cast(), t2);
        v128_store(ov.add(14).cast(), t3);
        overlap[8] = t8;
        overlap[9] = t9;
    }
}

/// NEON twin of [`long_subband_wasm`]:
/// the same lanes,
/// the same operations in
/// the same order.
/// Pinned by `hybrid_matches_reference_bitwise`,
/// `hybrid_matches_reference_hostile` and `long_subband_starts_from_positive_zero`.
///
/// # Safety
/// NEON is baseline on AArch64;
/// every access is inside a fixed-size array.
#[cfg(target_arch = "aarch64")]
unsafe fn long_subband_neon(
    lines: &[f32; 18],
    win: &[f32; 36],
    overlap: &mut [f32; 18],
    out: &mut [f32; 18],
    odd: bool,
) {
    use std::arch::aarch64::*;
    let ct = cos36_t_avx();
    // SAFETY: as in `long_subband_wasm`: `ct` rows are 24 floats and the loads
    // read lanes 0..20; `win` is 36 and the loads start at 0, 4, 10, 14, 18, 22,
    // 28 and 32; `overlap` and `out` are 18 and the spans start at 0, 4, 10, 14.
    unsafe {
        let z = vdupq_n_f32(0.0);
        let (mut a0, mut a1, mut b0, mut b1, mut c) = (z, z, z, z, z);
        for (k, row) in ct.iter().enumerate() {
            let x = vdupq_n_f32(lines[k]);
            let r = row.as_ptr();
            a0 = vaddq_f32(a0, vmulq_f32(vld1q_f32(r), x));
            a1 = vaddq_f32(a1, vmulq_f32(vld1q_f32(r.add(4)), x));
            b0 = vaddq_f32(b0, vmulq_f32(vld1q_f32(r.add(8)), x));
            b1 = vaddq_f32(b1, vmulq_f32(vld1q_f32(r.add(12)), x));
            c = vaddq_f32(c, vmulq_f32(vld1q_f32(r.add(16)), x));
        }
        let acc8 = vgetq_lane_f32::<0>(c);
        let acc26 = vgetq_lane_f32::<1>(c);
        let rev = |x: float32x4_t| {
            let r = vrev64q_f32(x);
            vextq_f32::<2>(r, r)
        };
        let w = win.as_ptr();
        let s0 = vmulq_f32(a0, vld1q_f32(w));
        let s1 = vmulq_f32(a1, vld1q_f32(w.add(4)));
        let s2 = vmulq_f32(vnegq_f32(rev(a1)), vld1q_f32(w.add(10)));
        let s3 = vmulq_f32(vnegq_f32(rev(a0)), vld1q_f32(w.add(14)));
        let s8 = acc8 * win[8];
        let s9 = -acc8 * win[9];
        let t0 = vmulq_f32(b0, vld1q_f32(w.add(18)));
        let t1 = vmulq_f32(b1, vld1q_f32(w.add(22)));
        let t2 = vmulq_f32(rev(b1), vld1q_f32(w.add(28)));
        let t3 = vmulq_f32(rev(b0), vld1q_f32(w.add(32)));
        let t8 = acc26 * win[26];
        let t9 = acc26 * win[27];
        let ov = overlap.as_mut_ptr();
        let o = out.as_mut_ptr();
        let mut q0 = vaddq_f32(s0, vld1q_f32(ov));
        let mut q1 = vaddq_f32(s1, vld1q_f32(ov.add(4)));
        let mut q2 = vaddq_f32(s2, vld1q_f32(ov.add(10)));
        let mut q3 = vaddq_f32(s3, vld1q_f32(ov.add(14)));
        let o8 = s8 + overlap[8];
        let mut o9 = s9 + overlap[9];
        if odd {
            let m = vreinterpretq_u32_f32(vld1q_f32([0.0, -0.0, 0.0, -0.0].as_ptr()));
            let flip =
                |x: float32x4_t| vreinterpretq_f32_u32(veorq_u32(vreinterpretq_u32_f32(x), m));
            q0 = flip(q0);
            q1 = flip(q1);
            q2 = flip(q2);
            q3 = flip(q3);
            o9 = -o9;
        }
        vst1q_f32(o, q0);
        vst1q_f32(o.add(4), q1);
        vst1q_f32(o.add(10), q2);
        vst1q_f32(o.add(14), q3);
        out[8] = o8;
        out[9] = o9;
        vst1q_f32(ov, t0);
        vst1q_f32(ov.add(4), t1);
        vst1q_f32(ov.add(10), t2);
        vst1q_f32(ov.add(14), t3);
        overlap[8] = t8;
        overlap[9] = t9;
    }
}

/// Whether every line of a subband is `±0.0`.
#[inline]
fn silent(l: &[f32; SUBBAND_LINES]) -> bool {
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    {
        use std::arch::wasm32::*;
        let z = f32x4_splat(0.0);
        // SAFETY: four-float loads at 0, 4, 8 and 12 inside the 18.
        let ne = |at: usize| f32x4_ne(unsafe { v128_load(l.as_ptr().add(at).cast()) }, z);
        let any = v128_or(v128_or(ne(0), ne(4)), v128_or(ne(8), ne(12)));
        !v128_any_true(any) && l[16] == 0.0 && l[17] == 0.0
    }
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    return l.iter().all(|&x| return x == 0.0);
}

/// Raw SIMD availability,
/// for the oracle tests (they must run the kernel whatever
/// `MP3_ISA` says).
/// The shipping path asks [`super::isa::use_simd`].
#[cfg(test)]
fn have_simd() -> bool {
    return super::isa::simd_available();
}

/// Run the hybrid IMDCT for one channel's granule.
/// `overlap` holds the previous
/// granule's tail on entry and is updated with this granule's tail on exit.
/// Returns 576 time-domain values (subband-major) for the synthesis stage.
pub fn hybrid(
    gi: &GranuleSideInfo,
    lines: &[f32; GRANULE_LINES],
    overlap: &mut [f32; GRANULE_LINES],
) -> [f32; GRANULE_LINES] {
    let mut out = [0f32; GRANULE_LINES];
    hybrid_into(
        gi,
        lines,
        SUBBANDS,
        overlap,
        &mut out,
        &mut Above::default(),
    );
    return out;
}

/// What one channel's last granule left in the subbands above its spectrum,
/// so the
/// next need not write it again.
#[derive(Clone, Copy, Default)]
pub(crate) struct Above {
    /// `overlap` is +0.0 from this subband up.
    tail: usize,
    /// The highest subbands of `out`,
    /// this many,
    /// hold what silence after silence
    /// gives: +0.0,
    /// but -0.0 in the odd samples of the odd subbands.
    still: usize,
}

/// [`hybrid`] into a caller-owned buffer,
/// for lines that are +0.0 from subband
/// `live` up.
///
/// Every one of the 576 outputs is defined afterwards,
/// whatever `out` held:
/// it is
/// written here,
/// or `above` says that the last call left the same value there.
/// So
/// `out`,
/// `overlap` and `above` belong together,
/// and the decoder reuses all three
/// from granule to granule.
pub(crate) fn hybrid_into(
    gi: &GranuleSideInfo,
    lines: &[f32; GRANULE_LINES],
    live: usize,
    overlap: &mut [f32; GRANULE_LINES],
    out: &mut [f32; GRANULE_LINES],
    above: &mut Above,
) {
    // Resolved once per granule, not per subband.
    let simd = super::isa::use_simd();
    let is_short = gi.window_switching && gi.block_type == BlockType::Short;
    // Census: how many subbands of this granule take the 36-point (kernel) path.
    let long_subbands = match (is_short, gi.mixed_block) {
        (false, _) => SUBBANDS as u64,
        (true, true) => 2,
        (true, false) => 0,
    };
    super::prof::kernel_tally(
        if simd {
            &super::prof::K_IMDCT_SIMD
        } else {
            &super::prof::K_IMDCT_SCALAR
        },
        long_subbands,
    );
    // The `#[target_feature]` boundary sits HERE, once per granule, not inside the
    // subband loop: a target-feature function cannot inline into a caller that
    // lacks the feature, so calling `imdct36_avx` from the plain body paid a real
    // call per long subband (32 per granule). Entering an AVX-compiled copy of the
    // whole body lets the kernel inline (codec-vectorize-kernel: put the LOOP
    // inside the `#[target_feature]` function). NEON is baseline, so aarch64 never
    // had the boundary.
    #[cfg(target_arch = "x86_64")]
    if simd {
        // SAFETY: on x86_64 `use_simd()` is true only when AVX was detected.
        return unsafe { hybrid_avx(gi, lines, live, overlap, out, above) };
    }
    hybrid_impl(gi, lines, live, overlap, out, above, simd);
}

/// [`hybrid_impl`] compiled with AVX enabled,
/// so the kernel calls inside inline.
///
/// # Safety
/// AVX must be available.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn hybrid_avx(
    gi: &GranuleSideInfo,
    lines: &[f32; GRANULE_LINES],
    live: usize,
    overlap: &mut [f32; GRANULE_LINES],
    out: &mut [f32; GRANULE_LINES],
    above: &mut Above,
) {
    hybrid_impl(gi, lines, live, overlap, out, above, true);
}

/// The subbands from `live` up, whose lines are +0.0: the last granule's tail plus
/// zero, and a tail of zero for the next. `hybrid_impl` says which zero: +0.0, but
/// -0.0 in the second half of a long block, where only the sign of a zero in the tail
/// can show it.
#[allow(clippy::inline_always)] // compiled for its caller's lanes
#[inline(always)]
fn quiet(
    gi: &GranuleSideInfo,
    live: usize,
    overlap: &mut [f32; GRANULE_LINES],
    out: &mut [f32; GRANULE_LINES],
    above: &mut Above,
) {
    const LONG: [f32; SUBBAND_LINES] = {
        let mut z = [0.0; SUBBAND_LINES];
        let mut n = 9;
        while n < SUBBAND_LINES {
            z[n] = -0.0;
            n += 1;
        }
        z
    };
    const FLIP: [[u32; SUBBAND_LINES]; 2] = {
        let mut f = [[0; SUBBAND_LINES]; 2];
        let mut n = 1;
        while n < SUBBAND_LINES {
            f[1][n] = 1 << 31;
            n += 2;
        }
        f
    };
    let short = gi.window_switching && gi.block_type == BlockType::Short;
    let first_short = if gi.mixed_block { 2 } else { 0 };
    let written = above.tail.max(SUBBANDS - above.still);
    let (tail_blocks, _) = overlap.as_chunks_mut::<SUBBAND_LINES>();
    let (out_blocks, _) = out.as_chunks_mut::<SUBBAND_LINES>();
    for (sb, (tail_block, out_block)) in tail_blocks
        .iter_mut()
        .zip(out_blocks)
        .enumerate()
        .take(written)
        .skip(live)
    {
        let flip = &FLIP[sb & 1];
        let zero = if short && sb >= first_short {
            &[0.0; SUBBAND_LINES]
        } else {
            &LONG
        };
        for n in 0..SUBBAND_LINES {
            out_block[n] = f32::from_bits((zero[n] + tail_block[n]).to_bits() ^ flip[n]);
        }
        tail_block.fill(0.0);
    }
    above.still = SUBBANDS - above.tail.max(live).min(SUBBANDS);
    above.tail = live;
}

/// The hybrid IMDCT body;
/// `simd` selects the kernel twin (callers pass a value
/// from `use_simd()`,
/// and on x86_64 only `hybrid_avx` passes `true`).
// Load-bearing: the body must inline INTO the `#[target_feature]` entry so the
// kernels inline with it (docs/plans/mp3-kernel-ledger.md, brick 4).
#[allow(clippy::inline_always)]
#[inline(always)]
fn hybrid_impl(
    gi: &GranuleSideInfo,
    lines: &[f32; GRANULE_LINES],
    live: usize,
    overlap: &mut [f32; GRANULE_LINES],
    out: &mut [f32; GRANULE_LINES],
    above: &mut Above,
    simd: bool,
) {
    let t = kernels();
    let is_short = gi.window_switching && gi.block_type == BlockType::Short;

    quiet(gi, live, overlap, out, above);
    for sb in 0..live.min(SUBBANDS) {
        let base = sb * SUBBAND_LINES;
        // Mixed blocks keep the lowest two subbands long.
        let mut samp: [f32; 36];
        let short_here = is_short && !(gi.mixed_block && sb < 2);

        if short_here {
            #[cfg(target_arch = "x86_64")]
            if simd {
                let l: &[f32; 18] = lines[base..base + 18].try_into().expect("18 lines");
                let ov: &mut [f32; 18] = (&mut overlap[base..base + 18])
                    .try_into()
                    .expect("18 lines");
                let o: &mut [f32; 18] = (&mut out[base..base + 18]).try_into().expect("18 lines");
                // SAFETY: `simd` came from `use_simd()`, which on x86_64 means AVX.
                unsafe { short_subband_avx(l, t, ov, o, sb & 1 == 1) };
                continue;
            }
            samp = [0f32; 36];
            for w in 0..3 {
                let mut y = [0f32; 12];
                // The 12-point kernel carries the same two exact symmetries:
                // cos12[5−n][k] == −cos12[n][k] and cos12[17−n][k] == +cos12[n][k].
                for n in 0..3 {
                    let mut acc = 0f32;
                    for k in 0..6 {
                        acc += lines[base + w + 3 * k] * t.cos12[n][k];
                    }
                    y[n] = acc * t.win_short[n];
                    y[5 - n] = -acc * t.win_short[5 - n];
                }
                for n in 6..9 {
                    let mut acc = 0f32;
                    for k in 0..6 {
                        acc += lines[base + w + 3 * k] * t.cos12[n][k];
                    }
                    y[n] = acc * t.win_short[n];
                    y[17 - n] = acc * t.win_short[17 - n];
                }
                for n in 0..12 {
                    samp[6 + w * 6 + n] += y[n];
                }
            }
        } else {
            // The mixed flag is not exclusive to short blocks: on ANY
            // window-switching block its two lowest subbands use the NORMAL window
            // (ISO 11172-3 2.4.2.7; FFmpeg `win_idx = switch_point && j < 2 ? 0 :
            // block_type`). A Start/Stop block with the flag set put its start/stop
            // window on subbands 0..1 -- ISO l3-si_block, all error in subband 0-1.
            let wt = if gi.mixed_block && sb < 2 {
                0
            } else {
                match gi.block_type {
                    BlockType::Start => 1,
                    BlockType::Stop => 3,
                    _ => 0,
                }
            };
            // **D21** — a silent subband costs no dot products. Lines that are all
            // ±0.0 give every accumulator exactly +0.0 (`+0 + ±0 == +0` under
            // round-to-nearest), so the windowed samples are +0.0 except the negated
            // mirror `17 - n` (n < 9), which is -0.0; the tail becomes +0.0. Writing
            // that pattern is bit-identical to computing it, on every kernel twin
            // (pinned by `hybrid_matches_reference_bitwise`, whose granules carry
            // silent subbands of both zero signs). Encoders low-pass, so the top
            // subbands are silent in nearly every long granule.
            if silent(lines[base..base + 18].try_into().expect("18 lines")) {
                samp = [0f32; 36];
                samp[9..18].fill(-0.0);
            } else {
                // **D3** — half the dot products are free. The kernel has two exact
                // symmetries, and they hold BIT-EXACTLY in the stored f32 tables
                // (pinned by `imdct_kernel_symmetries_are_bit_exact`):
                //
                //   cos36[17−n][k] == −cos36[n][k]   (first half, antisymmetric)
                //   cos36[53−n][k] == +cos36[n][k]   (second half, symmetric)
                //
                // Because IEEE multiplication and round-to-nearest-even are both
                // sign-symmetric, `Σ lines[k]·(−c[k])` is EXACTLY `−Σ lines[k]·c[k]`.
                // So the mirrored output is bit-identical to computing its own dot
                // product, not an approximation of it — 36×18 MACs become 18×18.
                //
                // **D6** — those 18 dot products now run 8-wide with the OUTPUT index
                // as the lane, so each still accumulates over `k` in the original
                // order and the result is bit-identical (not merely close).
                #[cfg(target_arch = "x86_64")]
                if simd {
                    let l: &[f32; 18] = lines[base..base + 18].try_into().expect("18 lines");
                    let ov: &mut [f32; 18] = (&mut overlap[base..base + 18])
                        .try_into()
                        .expect("18 lines");
                    let o: &mut [f32; 18] =
                        (&mut out[base..base + 18]).try_into().expect("18 lines");
                    // SAFETY: `simd` came from `use_simd()`, which on x86_64 means AVX.
                    unsafe { long_subband_avx(l, &t.win[wt], ov, o, sb & 1 == 1) };
                    continue;
                }
                #[cfg(any(
                    target_arch = "aarch64",
                    all(target_arch = "wasm32", target_feature = "simd128")
                ))]
                if simd {
                    #[cfg(target_arch = "aarch64")]
                    use self::long_subband_neon as long_subband;
                    #[cfg(target_arch = "wasm32")]
                    use self::long_subband_wasm as long_subband;
                    let l: &[f32; 18] = lines[base..base + 18].try_into().expect("18 lines");
                    let ov: &mut [f32; 18] = (&mut overlap[base..base + 18])
                        .try_into()
                        .expect("18 lines");
                    let o: &mut [f32; 18] =
                        (&mut out[base..base + 18]).try_into().expect("18 lines");
                    // SAFETY: NEON is baseline on AArch64 and `simd128` a compile-time
                    // feature on wasm32.
                    unsafe { long_subband(l, &t.win[wt], ov, o, sb & 1 == 1) };
                    continue;
                }
                samp = [0f32; 36];
                let mut dp = [0f32; 24];
                if simd {
                    // SAFETY: `simd` came from `use_simd()` before the loop.
                    unsafe { imdct36_simd(&lines[base..base + 18], &mut dp) };
                } else {
                    imdct36_scalar(&lines[base..base + 18], &mut dp);
                }
                for (j, &n) in IMDCT_N.iter().enumerate() {
                    let acc = dp[j];
                    if n < 9 {
                        samp[n] = acc * t.win[wt][n];
                        samp[17 - n] = -acc * t.win[wt][17 - n];
                    } else {
                        samp[n] = acc * t.win[wt][n];
                        samp[53 - n] = acc * t.win[wt][53 - n];
                    }
                }
            }
        }

        // Overlap-add: first half with the saved tail, second half becomes tail.
        for n in 0..18 {
            out[base + n] = samp[n] + overlap[base + n];
            overlap[base + n] = samp[n + 18];
        }
        // Frequency inversion: negate odd samples of odd subbands.
        if sb & 1 == 1 {
            let mut i = 1;
            while i < 18 {
                out[base + i] = -out[base + i];
                i += 2;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_inputs::{
        hostile,
        negative_zero_times,
        same,
    };
    use super::*;

    #[test]
    fn silent_sees_one_nonzero_line_in_every_lane() {
        assert!(silent(&[0.0; SUBBAND_LINES]));
        assert!(silent(&[-0.0; SUBBAND_LINES]));
        let loud = [
            f32::from_bits(1),
            -f32::from_bits(1),
            f32::MIN_POSITIVE,
            1.0,
            -1e-30,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NAN,
        ];
        for at in 0..SUBBAND_LINES {
            for &v in &loud {
                let mut l = [0.0; SUBBAND_LINES];
                l[at] = v;
                assert!(!silent(&l), "line {at} = {v:e} read as silent");
            }
            let mut l = [0.0; SUBBAND_LINES];
            l[at] = -0.0;
            assert!(silent(&l), "line {at} = -0 read as loud");
        }
    }

    /// The pre-D15 hybrid IMDCT body,
    /// verbatim,
    /// on the scalar kernel (scalar
    /// mirror,
    /// window and overlap-add).
    /// The oracle `hybrid` is gated against
    /// BIT-wise,
    /// signed zeros included.
    #[allow(clippy::needless_range_loop)]
    fn hybrid_reference(
        gi: &GranuleSideInfo,
        lines: &[f32; GRANULE_LINES],
        overlap: &mut [f32; GRANULE_LINES],
    ) -> [f32; GRANULE_LINES] {
        let simd = false;
        let t = kernels();
        let mut out = [0f32; GRANULE_LINES];
        let is_short = gi.window_switching && gi.block_type == BlockType::Short;

        for sb in 0..SUBBANDS {
            let base = sb * SUBBAND_LINES;
            let mut samp = [0f32; 36];
            // Mixed blocks keep the lowest two subbands long.
            let short_here = is_short && !(gi.mixed_block && sb < 2);

            if short_here {
                for w in 0..3 {
                    let mut y = [0f32; 12];
                    // The 12-point kernel carries the same two exact symmetries:
                    // cos12[5−n][k] == −cos12[n][k] and cos12[17−n][k] == +cos12[n][k].
                    for n in 0..3 {
                        let mut acc = 0f32;
                        for k in 0..6 {
                            acc += lines[base + w + 3 * k] * t.cos12[n][k];
                        }
                        y[n] = acc * t.win_short[n];
                        y[5 - n] = -acc * t.win_short[5 - n];
                    }
                    for n in 6..9 {
                        let mut acc = 0f32;
                        for k in 0..6 {
                            acc += lines[base + w + 3 * k] * t.cos12[n][k];
                        }
                        y[n] = acc * t.win_short[n];
                        y[17 - n] = acc * t.win_short[17 - n];
                    }
                    for n in 0..12 {
                        samp[6 + w * 6 + n] += y[n];
                    }
                }
            } else {
                // The mixed flag is not exclusive to short blocks: on ANY
                // window-switching block its two lowest subbands use the NORMAL window
                // (ISO 11172-3 2.4.2.7; FFmpeg `win_idx = switch_point && j < 2 ? 0 :
                // block_type`). A Start/Stop block with the flag set put its start/stop
                // window on subbands 0..1 -- ISO l3-si_block, all error in subband 0-1.
                let wt = if gi.mixed_block && sb < 2 {
                    0
                } else {
                    match gi.block_type {
                        BlockType::Start => 1,
                        BlockType::Stop => 3,
                        _ => 0,
                    }
                };
                // **D3** — half the dot products are free. The kernel has two exact
                // symmetries, and they hold BIT-EXACTLY in the stored f32 tables
                // (pinned by `imdct_kernel_symmetries_are_bit_exact`):
                //
                //   cos36[17−n][k] == −cos36[n][k]   (first half, antisymmetric)
                //   cos36[53−n][k] == +cos36[n][k]   (second half, symmetric)
                //
                // Because IEEE multiplication and round-to-nearest-even are both
                // sign-symmetric, `Σ lines[k]·(−c[k])` is EXACTLY `−Σ lines[k]·c[k]`.
                // So the mirrored output is bit-identical to computing its own dot
                // product, not an approximation of it — 36×18 MACs become 18×18.
                //
                // **D6** — those 18 dot products now run 8-wide with the OUTPUT index
                // as the lane, so each still accumulates over `k` in the original
                // order and the result is bit-identical (not merely close).
                let mut dp = [0f32; 24];
                if simd {
                    // SAFETY: `simd` came from `use_simd()` before the loop.
                    unsafe { imdct36_simd(&lines[base..base + 18], &mut dp) };
                } else {
                    imdct36_scalar(&lines[base..base + 18], &mut dp);
                }
                for (j, &n) in IMDCT_N.iter().enumerate() {
                    let acc = dp[j];
                    if n < 9 {
                        samp[n] = acc * t.win[wt][n];
                        samp[17 - n] = -acc * t.win[wt][17 - n];
                    } else {
                        samp[n] = acc * t.win[wt][n];
                        samp[53 - n] = acc * t.win[wt][53 - n];
                    }
                }
            }

            // Overlap-add: first half with the saved tail, second half becomes tail.
            for n in 0..18 {
                out[base + n] = samp[n] + overlap[base + n];
                overlap[base + n] = samp[n + 18];
            }
            // Frequency inversion: negate odd samples of odd subbands.
            if sb & 1 == 1 {
                let mut i = 1;
                while i < 18 {
                    out[base + i] = -out[base + i];
                    i += 2;
                }
            }
        }
        return out;
    }

    /// D15 gate: the shipping hybrid IMDCT against the verbatim pre-D15 body,
    /// as BIT patterns -- `assert_eq!` on floats would accept a -0.0 for a
    /// +0.0. Every block type (mixed flags included), silent subbands, signed
    /// zeros, both arms (SIMD and scalar), and 48 granules in sequence so the
    /// overlap carries.
    #[test]
    fn hybrid_matches_reference_bitwise() {
        let mut st = 0x7F4A_7C15u32;
        let mut next = move || {
            st ^= st << 13;
            st ^= st >> 17;
            st ^= st << 5;
            return st;
        };
        let cases = [
            (BlockType::Long, false),
            (BlockType::Start, false),
            (BlockType::Stop, false),
            (BlockType::Short, false),
            (BlockType::Short, true),
            (BlockType::Start, true),
            (BlockType::Stop, true),
        ];
        for simd in [true, false] {
            if simd && !have_simd() {
                continue;
            }
            for &(bt, mixed) in &cases {
                let gi = GranuleSideInfo {
                    window_switching: bt != BlockType::Long,
                    block_type: bt,
                    mixed_block: mixed,
                    ..Default::default()
                };
                let (mut ov_a, mut ov_b) = ([0f32; GRANULE_LINES], [0f32; GRANULE_LINES]);
                for g in 0..48 {
                    let top = (next() % 33) as usize;
                    let mut lines = [0f32; GRANULE_LINES];
                    for (i, l) in lines.iter_mut().enumerate() {
                        let r = next();
                        let sb = i / SUBBAND_LINES;
                        *l = if sb >= top || (sb * 7 + g) % 5 == 0 {
                            if r & 1 == 0 { 0.0 } else { -0.0 }
                        } else if r % 9 == 0 {
                            -0.0
                        } else {
                            (r >> 8) as f32 / (1u32 << 24) as f32 - 0.5
                        };
                    }
                    for lone in [f32::from_bits(1), -1e-30, 0.25] {
                        let sb = next() as usize % SUBBANDS;
                        let band = &mut lines[sb * SUBBAND_LINES..(sb + 1) * SUBBAND_LINES];
                        if band.iter().all(|&x| return x == 0.0) {
                            band[next() as usize % SUBBAND_LINES] = lone;
                        }
                    }
                    // NaN-filled: `hybrid_into` relies on writing every line, so
                    // a line it skipped would surface here as a NaN mismatch.
                    let mut a = [f32::NAN; GRANULE_LINES];
                    hybrid_impl(
                        &gi,
                        &lines,
                        SUBBANDS,
                        &mut ov_a,
                        &mut a,
                        &mut Above::default(),
                        simd,
                    );
                    let b = hybrid_reference(&gi, &lines, &mut ov_b);
                    for i in 0..GRANULE_LINES {
                        assert_eq!(
                            a[i].to_bits(),
                            b[i].to_bits(),
                            "out[{i}] simd={simd} {bt:?} mixed={mixed} granule {g}"
                        );
                        assert_eq!(
                            ov_a[i].to_bits(),
                            ov_b[i].to_bits(),
                            "overlap[{i}] simd={simd} {bt:?} mixed={mixed} granule {g}"
                        );
                    }
                }
            }
        }
    }

    /// The long-block arms against the verbatim pre-D15 body on lines and
    /// overlaps a hostile stream can produce:
    /// signed zeros,
    /// denormals,
    /// the edges
    /// of the finite range,
    /// infinities and NaN.
    /// Bit for bit,
    /// except that two
    /// NaNs match whatever their payloads.
    #[test]
    fn hybrid_matches_reference_hostile() {
        for simd in [true, false] {
            if simd && !have_simd() {
                continue;
            }
            for (bt, mixed) in [
                (BlockType::Long, false),
                (BlockType::Start, false),
                (BlockType::Stop, false),
                (BlockType::Start, true),
                (BlockType::Short, false),
                (BlockType::Short, true),
            ] {
                let gi = GranuleSideInfo {
                    window_switching: bt != BlockType::Long,
                    block_type: bt,
                    mixed_block: mixed,
                    ..Default::default()
                };
                for g in 0..64 {
                    let mut ov_a: [f32; GRANULE_LINES] =
                        std::array::from_fn(|i| return hostile(g + 67, i));
                    let mut ov_b = ov_a;
                    let lines: [f32; GRANULE_LINES] = std::array::from_fn(|i| return hostile(g, i));
                    let mut a = [f32::NAN; GRANULE_LINES];
                    hybrid_impl(
                        &gi,
                        &lines,
                        SUBBANDS,
                        &mut ov_a,
                        &mut a,
                        &mut Above::default(),
                        simd,
                    );
                    let b = hybrid_reference(&gi, &lines, &mut ov_b);
                    for i in 0..GRANULE_LINES {
                        assert!(same(a[i], b[i]), "out[{i}] simd={simd} {bt:?} granule {g}");
                        assert!(
                            same(ov_a[i], ov_b[i]),
                            "overlap[{i}] simd={simd} {bt:?} granule {g}"
                        );
                    }
                }
            }
        }
    }

    /// The long-block arms on lines where every product of one output's dot
    /// product is `-0.0`,
    /// for each output:
    /// denormal lines whose products
    /// underflow,
    /// or signed zeros where they would not,
    /// so the subband is not
    /// silent.
    /// Over a `-0.0` overlap the sum's sign reaches `out`,
    /// and the new
    /// overlap carries it directly;
    /// both match the reference only because the
    /// accumulators start at `+0.0`.
    #[test]
    fn long_subband_starts_from_positive_zero() {
        let cos36 = &kernels().cos36;
        for simd in [true, false] {
            if simd && !have_simd() {
                continue;
            }
            for &n in &IMDCT_N_AVX {
                let sub: [f32; SUBBAND_LINES] = std::array::from_fn(|k| {
                    let c = cos36[n][k];
                    let tiny = f32::from_bits(1);
                    if tiny * c == 0.0 {
                        return tiny.copysign(negative_zero_times(c));
                    } else {
                        return negative_zero_times(c);
                    }
                });
                assert!(!silent(&sub), "output {n}");
                let lines: [f32; GRANULE_LINES] =
                    std::array::from_fn(|i| return sub[i % SUBBAND_LINES]);
                for bt in [BlockType::Long, BlockType::Start, BlockType::Stop] {
                    let gi = GranuleSideInfo {
                        window_switching: bt != BlockType::Long,
                        block_type: bt,
                        ..Default::default()
                    };
                    let mut ov_a = [-0.0; GRANULE_LINES];
                    let mut ov_b = ov_a;
                    let mut a = [f32::NAN; GRANULE_LINES];
                    hybrid_impl(
                        &gi,
                        &lines,
                        SUBBANDS,
                        &mut ov_a,
                        &mut a,
                        &mut Above::default(),
                        simd,
                    );
                    let b = hybrid_reference(&gi, &lines, &mut ov_b);
                    for i in 0..GRANULE_LINES {
                        assert!(same(a[i], b[i]), "out[{i}] simd={simd} {bt:?} n={n}");
                        assert!(
                            same(ov_a[i], ov_b[i]),
                            "overlap[{i}] simd={simd} {bt:?} n={n}"
                        );
                    }
                }
            }
        }
    }

    /// The pre-D3 dense IMDCT,
    /// verbatim:
    /// every one of the 36 (or 3x12) outputs
    /// computed as its own full dot product.
    /// Kept as the oracle the half-work
    /// form is gated against.
    fn hybrid_dense(
        gi: &GranuleSideInfo,
        lines: &[f32; GRANULE_LINES],
        overlap: &mut [f32; GRANULE_LINES],
    ) -> [f32; GRANULE_LINES] {
        let t = kernels();
        let mut out = [0f32; GRANULE_LINES];
        let is_short = gi.window_switching && gi.block_type == BlockType::Short;
        for sb in 0..SUBBANDS {
            let base = sb * SUBBAND_LINES;
            let mut samp = [0f32; 36];
            let short_here = is_short && !(gi.mixed_block && sb < 2);
            if short_here {
                for w in 0..3 {
                    let mut y = [0f32; 12];
                    for n in 0..12 {
                        let mut acc = 0f32;
                        for k in 0..6 {
                            acc += lines[base + w + 3 * k] * t.cos12[n][k];
                        }
                        y[n] = acc * t.win_short[n];
                    }
                    for n in 0..12 {
                        samp[6 + w * 6 + n] += y[n];
                    }
                }
            } else {
                let wt = if gi.mixed_block && sb < 2 {
                    0
                } else {
                    match gi.block_type {
                        BlockType::Start => 1,
                        BlockType::Stop => 3,
                        _ => 0,
                    }
                };
                for n in 0..36 {
                    let mut acc = 0f32;
                    for k in 0..18 {
                        acc += lines[base + k] * t.cos36[n][k];
                    }
                    samp[n] = acc * t.win[wt][n];
                }
            }
            for n in 0..18 {
                out[base + n] = samp[n] + overlap[base + n];
                overlap[base + n] = samp[n + 18];
            }
            if sb & 1 == 1 {
                let mut i = 1;
                while i < 18 {
                    out[base + i] = -out[base + i];
                    i += 2;
                }
            }
        }
        return out;
    }

    /// **D3 corpus-gap closer.**
    /// The 15-stream decode corpus covers long and
    /// short blocks (15-37% short) but shows MIXED blocks at 0.0% on every
    /// stream — LAME simply never emits them,
    /// so no LAME-sourced corpus can
    /// reach that path.
    /// Rather than claim coverage we do not have,
    /// the mixed
    /// case (and every other block type) is gated directly against the dense
    /// oracle here,
    /// asserting BIT-identity,
    /// not a tolerance.
    #[test]
    fn half_work_imdct_matches_dense_for_every_block_type() {
        let mut s = 0x9E37_79B9u32;
        let mut rng = || {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            return (s >> 8) as f32 / (1u32 << 24) as f32 - 0.5;
        };
        for &(bt, mixed) in &[
            (BlockType::Long, false),
            (BlockType::Start, false),
            (BlockType::Stop, false),
            (BlockType::Short, false),
            (BlockType::Short, true), // the population the corpus cannot reach
            // The mixed flag on a Start/Stop block (ISO l3-si_block carries both).
            (BlockType::Start, true),
            (BlockType::Stop, true),
        ] {
            let gi = GranuleSideInfo {
                window_switching: bt != BlockType::Long,
                block_type: bt,
                mixed_block: mixed,
                ..Default::default()
            };
            // Several granules in sequence, so the overlap state carries across
            // exactly as it does in a real stream.
            let (mut ov_a, mut ov_b) = ([0f32; GRANULE_LINES], [0f32; GRANULE_LINES]);
            for g in 0..4 {
                let mut lines = [0f32; GRANULE_LINES];
                for l in &mut lines {
                    *l = rng();
                }
                let fast = hybrid(&gi, &lines, &mut ov_a);
                let dense = hybrid_dense(&gi, &lines, &mut ov_b);
                assert_eq!(
                    fast, dense,
                    "block_type={bt:?} mixed={mixed} granule={g}: half-work IMDCT diverged from dense"
                );
                assert_eq!(
                    ov_a, ov_b,
                    "overlap diverged: block_type={bt:?} mixed={mixed}"
                );
            }
        }
    }

    /// **D6 gate.**
    /// The AVX IMDCT must be BIT-identical to the scalar twin — the
    /// whole point of transposing the kernel is that the reduction over `k` is
    /// never reassociated,
    /// so this is `assert_eq!`,
    /// not a tolerance.
    #[test]
    fn imdct_simd_matches_scalar() {
        if !have_simd() {
            eprintln!("no SIMD twin on this host - scalar path only, gate skipped");
            return;
        }
        let mut st = 0x1F35_3D9Bu32;
        let mut rng = || {
            st = st.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            return (st >> 8) as f32 / (1u32 << 24) as f32 - 0.5;
        };
        for trial in 0..128 {
            let lines: Vec<f32> = (0..18).map(|_| return rng()).collect();
            let (mut a, mut b) = ([0f32; 24], [0f32; 24]);
            imdct36_scalar(&lines, &mut a);
            // SAFETY: gated on `have_simd()` above.
            unsafe { imdct36_simd(&lines, &mut b) };
            // Only the 18 real outputs; columns 18..24 are padding.
            assert_eq!(
                a[..18],
                b[..18],
                "IMDCT SIMD/scalar mismatch on trial {trial}"
            );
        }
    }

    /// The scalar 36-point kernel runs `k` outer for independent accumulators;
    /// this is the one-dot-product-per-output form it replaced,
    /// and the two must
    /// agree bit for bit,
    /// signed zeros included.
    #[test]
    fn imdct36_scalar_matches_serial() {
        let cos36 = &kernels().cos36;
        let mut st = 0xBB67_AE85u32;
        for trial in 0..512 {
            let lines: [f32; 18] = std::array::from_fn(|k| {
                st = st.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                match (st >> 28, k + trial) {
                    (0, _) => return 0.0,
                    (1, _) => return -0.0,
                    (_, x) if x % 5 == 0 => return 0.0,
                    _ => return (st >> 8) as f32 / (1u32 << 24) as f32 - 0.5,
                }
            });
            let mut a = [f32::NAN; 24];
            imdct36_scalar(&lines, &mut a);
            for (j, &n) in IMDCT_N.iter().enumerate() {
                let mut acc = 0f32;
                for k in 0..18 {
                    acc += lines[k] * cos36[n][k];
                }
                assert_eq!(a[j].to_bits(), acc.to_bits(), "out[{j}] trial {trial}");
            }
        }
    }

    /// **D3 gate.**
    /// The half-work IMDCT is bit-identical ONLY because these four
    /// symmetries hold exactly in the stored f32 tables — not merely to within a
    /// tolerance.
    /// If the table generation is ever changed (different argument
    /// form,
    /// f32 math instead of f64,
    /// a fast-cos),
    /// this fires here rather than
    /// letting the decoder drift off FFmpeg conformance silently.
    #[test]
    fn imdct_kernel_symmetries_are_bit_exact() {
        let t = kernels();
        for n in 0..9 {
            for k in 0..18 {
                assert_eq!(
                    t.cos36[17 - n][k],
                    -t.cos36[n][k],
                    "cos36 antisym n={n} k={k}"
                );
            }
        }
        for n in 18..27 {
            for k in 0..18 {
                assert_eq!(t.cos36[53 - n][k], t.cos36[n][k], "cos36 sym n={n} k={k}");
            }
        }
        for n in 0..3 {
            for k in 0..6 {
                assert_eq!(
                    t.cos12[5 - n][k],
                    -t.cos12[n][k],
                    "cos12 antisym n={n} k={k}"
                );
            }
        }
        for n in 6..9 {
            for k in 0..6 {
                assert_eq!(t.cos12[17 - n][k], t.cos12[n][k], "cos12 sym n={n} k={k}");
            }
        }
    }

    #[test]
    fn long_imdct_impulse_matches_formula() {
        // A single coefficient in subband 0 → out[n] = cos36[n][0]·win_long[n]
        // (overlap starts at zero).
        let mut lines = [0f32; GRANULE_LINES];
        lines[0] = 1.0;
        let mut overlap = [0f32; GRANULE_LINES];
        let out = hybrid(&GranuleSideInfo::default(), &lines, &mut overlap);
        let expected = (PI / 72.0 * 19.0).cos() as f32 * (PI / 36.0 * 0.5).sin() as f32;
        assert!(
            (out[0] - expected).abs() < 1e-5,
            "out[0]={} expected={}",
            out[0],
            expected
        );
        // The second half of the 36-sample frame is saved as the next overlap.
        let expect_ov = (PI / 72.0 * 55.0).cos() as f32 * (PI / 36.0 * 18.5).sin() as f32;
        assert!((overlap[0] - expect_ov).abs() < 1e-5);
    }

    #[test]
    fn odd_subband_frequency_inversion() {
        // Subband 1 (odd): odd-indexed output samples are negated vs the raw IMDCT.
        let mut lines = [0f32; GRANULE_LINES];
        lines[SUBBAND_LINES] = 1.0; // subband 1, coefficient 0
        let mut overlap = [0f32; GRANULE_LINES];
        let out = hybrid(&GranuleSideInfo::default(), &lines, &mut overlap);
        let raw1 = (PI / 72.0 * (2.0 + 1.0 + 18.0)).cos() as f32 * (PI / 36.0 * 1.5).sin() as f32;
        assert!(
            (out[SUBBAND_LINES + 1] + raw1).abs() < 1e-5,
            "odd sample must be negated"
        );
    }
}
