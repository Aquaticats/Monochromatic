//! The SBR complex QMF banks (ISO/IEC 14496-3 §4.6.18.4):
//! 32-band analysis,
//! 64-band synthesis and the 32-band downsampled synthesis.
//!
//! The analysis modulation is a 64-point DFT once the half-band phase offsets
//! are pulled out as pre/post twiddles:
//! `e^{iπ(k+½)(2n−½)/64} = e^{i2πkn/64} · e^{−iπk/128} · e^{iπ(2n−½)/128}`.
//! The synthesis matrixing is a pair of 64-point DCT-IVs (see [`qmf_synthesis`]);
//! the downsampled synthesis kernel `(2n−127.5)/64` is the 64-band kernel at
//! half rate.
//!
//! The direct definitions are kept as the test oracle.

use super::tables::QMF_WINDOW;
use crate::dsp::{
    Pow2Dct4,
    Radix2Fft,
    pow2_dct4,
};
use std::f64::consts::PI;
use std::sync::OnceLock;

mod aarch64;
mod scalar;
mod x86_64;

type Cpx = [f32; 2];

struct Plans {
    /// Unscaled inverse FFT (positive exponent) for the analysis.
    fft64: Radix2Fft,
    /// 64-point DCT-IV for the synthesis.
    dct64: &'static Pow2Dct4,
    /// Analysis pre-twiddle e^{iπ(2n−½)/128},
    /// n < 64.
    ana_pre: Vec<Cpx>,
    /// Analysis post-twiddle 2·e^{−iπk/128},
    /// k < 32.
    ana_post: Vec<Cpx>,
    /// The analysis window c(2m),
    /// time-reversed:
    /// `ana_win[q] = c(2·(319−q))`.
    ana_win: Vec<f32>,
    /// The decimated window c(2m) for the downsampled synthesis.
    ds_win: Vec<f32>,
    /// AVX detected once,
    /// for the synthesis window's 8-wide twin.
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    avx: bool,
}

fn plans() -> &'static Plans {
    static P: OnceLock<Plans> = OnceLock::new();
    return P.get_or_init(|| {
        let tw = |a: f64, scale: f64| return [(a.cos() * scale) as f32, (a.sin() * scale) as f32];
        return Plans {
            fft64: Radix2Fft::new(64, 1.0),
            dct64: pow2_dct4(64).expect("64 is a power of two"),
            ana_pre: (0..64)
                .map(|n| return tw(PI * (2.0 * f64::from(n) - 0.5) / 128.0, 1.0))
                .collect(),
            ana_post: (0..32)
                .map(|k| return tw(-PI * f64::from(k) / 128.0, 2.0))
                .collect(),
            ana_win: (0..320).map(|q| return QMF_WINDOW[2 * (319 - q)]).collect(),
            ds_win: (0..320).map(|m| return QMF_WINDOW[2 * m]).collect(),
            #[cfg(all(feature = "simd", target_arch = "x86_64"))]
            avx: std::is_x86_feature_detected!("avx"),
        };
    });
}

#[inline]
fn cmul(
    a: Cpx,
    b: Cpx,
) -> Cpx {
    return [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]];
}

/// QMF analysis of `2·nts` slots of 32 samples;
/// the core output is lifted to
/// ±32768 scale.
/// `buf` (`288 + 1024` samples,
/// kept by the caller across
/// frames) holds the last 288 input samples at its front,
/// in time order:
/// the
/// new samples land right after them,
/// and one shift carries the history to
/// the next call — no zeroed stack buffer,
/// no history copy in and out.
pub(super) fn qmf_analysis(
    input: &[f32],
    buf: &mut [f32],
    w: &mut [[Cpx; 32]; 32],
    nts: usize,
) {
    let p = plans();
    let ns = 64 * nts;
    let buf_slice = &mut buf[..288 + ns];
    for (b, &s) in buf_slice[288..].iter_mut().zip(&input[..ns]) {
        *b = s * 32768.0;
    }
    let mut a = [[0f32; 2]; 64];
    for (l, slot) in w.iter_mut().enumerate().take(2 * nts) {
        ana_fold(p, &buf_slice[32 * l..32 * l + 320], &mut a);
        p.fft64.run_bitrev(&mut a);
        ana_post(p, &a, slot);
    }
    buf_slice.copy_within(ns..ns + 288, 0);
}

/// The analysis post-twiddle,
/// `out[k] = a[k]·ana_post[k]` for the 32 bands.
#[inline]
fn ana_post(
    p: &Plans,
    a: &[Cpx; 64],
    out: &mut [Cpx; 32],
) {
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if p.avx {
        // SAFETY: AVX detected in `plans()`; `a` holds 64 entries, `out` 32 and
        // `ana_post` 32 (built in `plans()`), the lengths `ana_post_avx` reads.
        unsafe { x86_64::ana_post_avx(p, a, out) };
        return;
    }
    scalar::ana_post_scalar(p, a, out);
}

/// The analysis front end for one slot:
/// window the 320-sample segment,
/// fold it
/// to 64 and apply the pre-twiddle,
/// `a[rev(n)] = u(n)·ana_pre[n]` — written in
/// the FFT's bit-reversed order,
/// so `run_bitrev` needs no permutation pass.
#[inline]
fn ana_fold(
    p: &Plans,
    seg: &[f32],
    a: &mut [Cpx; 64],
) {
    let seg_slice = &seg[..320];
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if p.avx {
        // SAFETY: AVX detected in `plans()`; `seg_slice`, `ana_win` (320) and
        // `ana_pre` (64) are exactly the lengths `ana_fold_avx` reads.
        unsafe { x86_64::ana_fold_avx(p, seg_slice, a) };
        return;
    }
    scalar::ana_fold_scalar(p, seg_slice, a);
}

/// Split a synthesis slot into `xr[k] = Re X[k]` and `xi[k] = (−1)^k·Im X[k]`
/// for `k < slot.len()`;
/// the rest of `xr`/`xi` is left as is.
#[inline]
fn split_slot(
    p: &Plans,
    slot: &[Cpx],
    xr: &mut [f32; 64],
    xi: &mut [f32; 64],
) {
    let bands = slot.len().min(64);
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if p.avx && bands % 8 == 0 {
        // SAFETY: AVX detected in `plans()`; `bands <= 64` complex values are
        // read and `bands` floats written to each 64-float output.
        unsafe { x86_64::split_slot_avx(&slot[..bands], xr, xi) };
        return;
    }
    let _ = p;
    scalar::split_slot_scalar(&slot[..bands], xr, xi);
}

/// The synthesis butterfly:
/// `v[i] = (s1[63−i] − s0[i])/64` and
/// `v[127−i] = (s1[63−i] + s0[i])/64`.
#[inline]
fn dct_post(
    p: &Plans,
    s0: &[f32; 64],
    s1: &[f32; 64],
    v: &mut [f32; 128],
) {
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if p.avx {
        // SAFETY: AVX detected in `plans()`; fixed-size arrays.
        unsafe { x86_64::dct_post_avx(s0, s1, v) };
        return;
    }
    let _ = p;
    scalar::dct_post_scalar(s0, s1, v);
}

/// 64-band (or downsampled 32-band) QMF synthesis of `2·nts` slots.
/// `v` is a
/// FIFO of 20 blocks of `vlen` samples (newest first) with a moving offset,
/// so a slot costs no shift:
/// the window reads ten blocks from `off`.
///
/// The 64-band matrixing is two 64-point DCT-IVs:
/// with `s0 = DCT-IV(Re X)` and
/// `s1 = DCT-IV((−1)^k·Im X)`,
/// `v[i] = (s1[63−i] − s0[i])/64` and
/// `v[127−i] = (s1[63−i] + s0[i])/64`.
/// The downsampled bank is the same kernel
/// at half rate with the upper 32 bands empty:
/// its `v` is every other sample.
pub(super) fn qmf_synthesis(
    out: &mut [f32],
    xs: &[[Cpx; 64]],
    v: &mut QmfSynthState,
    nts: usize,
    ds: bool,
) {
    let p = plans();
    let bands = if ds { 32 } else { 64 };
    let vlen = 2 * bands;
    let span = 10 * vlen;
    let win: &[f32] = if ds { &p.ds_win } else { &QMF_WINDOW };
    let (mut xr, mut xi) = ([0f32; 64], [0f32; 64]);
    let (mut s0, mut s1) = ([0f32; 64], [0f32; 64]);
    let mut v64 = [0f32; 128];
    let mut scratch = [[0f32; 2]; 32];
    for (l, slot) in xs.iter().enumerate().take(2 * nts) {
        if v.off < vlen {
            // Wrap: keep the newest span − vlen samples at the far end.
            let keep = span - vlen;
            let len = v.buf.len();
            v.buf.copy_within(v.off..v.off + keep, len - keep);
            v.off = len - keep;
        }
        v.off -= vlen;
        let off = v.off;
        split_slot(p, &slot[..bands], &mut xr, &mut xi);
        p.dct64.dct4(&xr, &mut s0, &mut scratch);
        p.dct64.dct4(&xi, &mut s1, &mut scratch);
        dct_post(p, &s0, &s1, &mut v64);
        let dst = &mut v.buf[off..off + vlen];
        if ds {
            for (n, d) in dst.iter_mut().enumerate() {
                *d = v64[2 * n];
            }
        } else {
            dst.copy_from_slice(&v64);
        }
        // g[2b·i + j] = v[2·vlen·i + j], g[2b·i + b + j] = v[2·vlen·i + 3b + j];
        // out[j] = Σ g·c over the ten blocks.
        qmf_window(
            p,
            &mut out[l * bands..(l + 1) * bands],
            &v.buf[off..off + span],
            &win[..10 * bands],
        );
    }
}

/// The synthesis window:
/// `o[j] = (Σ_i va_i[j]·wa_i[j] + vb_i[j]·wb_i[j])/32768`
/// over the five block pairs of `vb` (`o.len()` bands,
/// `vb.len() == 20·bands`,
/// `win.len() == 10·bands`),
/// summed in that order from 0.
#[inline]
fn qmf_window(
    p: &Plans,
    o: &mut [f32],
    vb: &[f32],
    win: &[f32],
) {
    let bands = o.len();
    let (vb_slice, win_slice) = (&vb[..20 * bands], &win[..10 * bands]);
    // A running `o[j] +=` reloads and re-stores every column for each of the
    // ten terms; the twins hold eight columns in two registers across all of
    // them, same products and same add order per column, so bit-identical
    // (`qmf_window_matches_scalar`).
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if bands % 8 == 0 && p.avx {
        crate::prof::count(crate::prof::Kernel::QmfWindow, true, bands);
        // SAFETY: AVX detected in `plans()`; bounds as for the SSE twin below.
        unsafe { x86_64::qmf_window_avx(o, vb_slice, win_slice) };
        return;
    }
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if bands % 8 == 0 {
        crate::prof::count(crate::prof::Kernel::QmfWindow, true, bands);
        // SAFETY: SSE is baseline on x86-64; `vb_slice`/`win_slice` are
        // re-bounded above to the 20·bands / 10·bands that `qmf_window_sse`
        // reads.
        unsafe { x86_64::qmf_window_sse(o, vb_slice, win_slice) };
        return;
    }
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    if bands % 8 == 0 {
        crate::prof::count(crate::prof::Kernel::QmfWindow, true, bands);
        // SAFETY: NEON is baseline on aarch64; bounds as above.
        unsafe { aarch64::qmf_window_neon(o, vb_slice, win_slice) };
        return;
    }
    let _ = p; // only the x86-64 twins consult the detected ISA
    crate::prof::count(crate::prof::Kernel::QmfWindow, false, bands);
    scalar::qmf_window_scalar(o, vb_slice, win_slice);
}

/// Synthesis FIFO:
/// room for several slots so the shift happens rarely.
#[derive(Clone)]
pub(super) struct QmfSynthState {
    buf: Vec<f32>,
    off: usize,
}

impl QmfSynthState {
    pub(super) fn new() -> Self {
        let len = 1280 + 32 * 128;
        return Self {
            buf: vec![0.0; len],
            off: len - 1280,
        };
    }
}

/// What:
///     `tests` is the sidecar test module `qmf_tests.rs` beside this file.
///     It checks each SIMD twin against its scalar oracle and the fast banks against the
///     direct definitions from the standard.
/// Why:
///     The tests stay out of this module so the filterbank code reads without test fixtures,
///     and the sidecar rule of the repository requires them in a separate file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './qmf/../qmf_tests.ts'; // only in the test runner
/// ```
#[cfg(test)]
#[path = "qmf_tests.rs"]
mod tests;
