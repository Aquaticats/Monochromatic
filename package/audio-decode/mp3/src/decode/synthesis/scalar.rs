//! The plain arithmetic of the 32-band synthesis filter bank and its 512-tap window.
//!
//! These functions keep the order of floating-point operations the fast
//! twins are compared against bit for bit;
//! they are also the fallback on CPUs
//! without the vector instruction set.

use std::f64::consts::PI;
use std::mem::MaybeUninit;
use std::sync::OnceLock;

use crate::dmath::Det;
use crate::frame::SUBBANDS;
/// Matrixing coefficients `N[i][k] = cos((16+i)·(2k+1)·π/64)`,
/// 64×32.
/// The dense
/// reference — still the source of truth that [`matrixing_fast`] is gated against.
#[cfg(test)]
fn matrix() -> &'static [[f32; SUBBANDS]; 64] {
    static T: OnceLock<[[f32; SUBBANDS]; 64]> = OnceLock::new();
    return T.get_or_init(build_matrix);
}

#[cfg(test)]
fn build_matrix() -> [[f32; SUBBANDS]; 64] {
    let mut n = [[0f32; SUBBANDS]; 64];
    for (i, row) in n.iter_mut().enumerate() {
        for (k, c) in row.iter_mut().enumerate() {
            *c = (PI / 64.0 * (16 + i) as f64 * (2 * k + 1) as f64).dcos() as f32;
        }
    }
    return n;
}

/// Half-width DCT kernel `C[m][k] = cos(m·(2k+1)·π/64)`,
/// `m=0..31`,
/// `k=0..15` —
/// the 32 distinct matrixing values `G[m]` after both symmetries are folded out.
fn half_dct() -> &'static [[f32; 16]; 32] {
    static T: OnceLock<[[f32; 16]; 32]> = OnceLock::new();
    return T.get_or_init(build_half_dct);
}

fn build_half_dct() -> [[f32; 16]; 32] {
    let mut c = [[0f32; 16]; 32];
    for (m, row) in c.iter_mut().enumerate() {
        for (k, e) in row.iter_mut().enumerate() {
            *e = (PI / 64.0 * m as f64 * (2 * k + 1) as f64).dcos() as f32;
        }
    }
    return c;
}

/// **B3** — the 64 matrixing outputs `V[i] = Σ_k cos((16+i)(2k+1)π/64)·s[k]`,
/// computed via two exact cosine symmetries instead of a dense 64×32 product:
///
/// * within `k`:
///   `cos(m·(63−2k)π/64) = (−1)^m cos(m·(2k+1)π/64)` folds the 32
///   inputs into 16 sum/difference terms,
///   so each `G[m]` is 16 mults not 32;
/// * across `i`:
///   every `V[i]` is a signed copy of one of just 32 values
///   `G[m] = Σ_k cos(m(2k+1)π/64)·s[k]` (`m=0..31`) — `V[16]` is identically 0.
///
/// 512 mults vs 2048.
/// Equal to [`matrix`] up to float reassociation (the symmetry
/// is exact;
/// only ULP rounding differs) — pinned by `fast_matrixing_matches_dense`.
pub(super) fn matrixing_fast(s: &[f32; SUBBANDS]) -> [f32; 64] {
    // Fold k↔31−k: even-m terms use the sum, odd-m terms the difference.
    let mut plus = [0f32; 16];
    let mut minus = [0f32; 16];
    for k in 0..16 {
        plus[k] = s[k] + s[31 - k];
        minus[k] = s[k] - s[31 - k];
    }
    // The 32 distinct DCT outputs G[0..31], `k` outer: each `G[m]` still sums
    // its 16 terms in `k` order, so this is bit-identical to one dot product per
    // `m` (pinned by `matrixing_fast_matches_serial`), but the 32 accumulators
    // are independent. One `m` at a time was a chain of 16 dependent adds, and
    // this scalar twin is the whole matrixing on wasm32 without simd128.
    let ct = half_dct_t();
    let mut g = [0f32; 32];
    for k in 0..16 {
        let (p, q) = (plus[k], minus[k]);
        for m in (0..32).step_by(2) {
            g[m] += ct[k][m] * p;
            g[m + 1] += ct[k][m + 1] * q;
        }
    }
    // Map G → the 64 V outputs by sign/index (V[16] = 0).
    return expand_g(&g);
}

/// `half_dct` transposed to `[k][m]`,
/// so the 32 outputs `G[m]` are CONTIGUOUS
/// for a fixed `k`.
/// Built once.
///
/// This is what makes the matrixing vectorisable without reassociating anything:
/// the natural loop reduces over `k` (a horizontal sum,
/// which would need
/// reassociation and stop being bit-identical),
/// but with `m` as the lane,
/// each
/// `G[m]` accumulates over `k` in the ORIGINAL order,
/// independently.
pub(super) fn half_dct_t() -> &'static [[f32; 32]; 16] {
    static T: OnceLock<[[f32; 32]; 16]> = OnceLock::new();
    return T.get_or_init(build_half_dct_t);
}

fn build_half_dct_t() -> [[f32; 32]; 16] {
    let c = half_dct();
    let mut t = [[0f32; 32]; 16];
    for (m, row) in c.iter().enumerate() {
        for (k, v) in row.iter().enumerate() {
            t[k][m] = *v;
        }
    }
    return t;
}

/// Map the 32 distinct DCT outputs onto the 64 `V` values by sign and index
/// (`V[16]` is identically zero).
/// Shared by the scalar and AVX matrixing.
#[inline]
pub(super) fn expand_g(g: &[f32; 32]) -> [f32; 64] {
    let mut vv = [0f32; 64];
    for (i, vi) in vv.iter_mut().enumerate() {
        *vi = if i < 16 {
            g[16 + i]
        } else if i == 16 {
            0.0
        } else if i < 48 {
            -g[48 - i]
        } else {
            -g[i - 48]
        };
    }
    return vv;
}

/// [`window_scalar`] into storage that need not be initialised.
#[inline]
pub(super) fn window_scalar_into(
    fifo: &[f32; 1024],
    d: &[f32; 512],
    head: usize,
    out: &mut [MaybeUninit<f32>; 32],
) {
    let mut block = [0f32; 32];
    window_scalar(fifo, d, head, &mut block);
    for (o, x) in out.iter_mut().zip(block) {
        o.write(x);
    }
}

/// The scalar windowing sum — the oracle the SIMD twin is gated against,
/// and the
/// fallback on machines without AVX.
#[inline]
/// One 32-sample output block of the polyphase window.
///
/// `out` is a fixed-size block,
/// not a slice:
/// as `&mut [f32]` the compiler cannot
/// know it holds 32 elements,
/// so each of the two accumulations per tap carried a
/// bounds check -- 512 of them per call,
/// in the stage that is ~30% of decode.
///
/// REFUTED,
/// kept as a warning:
/// masking the FIFO offsets with 960 instead of 1023
/// looked equivalent -- `head` is 64-aligned,
/// so `head + i * 128` has its low six
/// bits clear -- and would have proven `a + 32 <= 1024`,
/// removing the span checks.
/// It is wrong for the SECOND offset:
/// `+ 96` is not 64-aligned (96 mod 64 = 32),
/// so
/// the narrower mask clears a bit that carries signal.
/// Caught immediately by the
/// decode hash and two reconstruction tests.
pub(super) fn window_scalar(
    fifo: &[f32; 1024],
    d: &[f32; 512],
    head: usize,
    out: &mut [f32; 32],
) {
    out.fill(0.0);
    for i in 0..8 {
        // `a` is masked with 960, `b` with 1023, and the asymmetry is the point.
        // `head` starts at 0 and advances by `(head + 1024 - 64) & 1023`, so it is
        // always 64-aligned and `head + i * 128` has its low six bits clear -- the
        // narrower mask is the identity for `a` AND proves `a <= 960`, hence
        // `a + 32 <= 1024`, removing the span's bounds check. It is NOT valid for
        // `b`: `+ 96` is not 64-aligned (96 mod 64 = 32), so masking bit 5 away
        // there destroys signal. Tried; it moved the decode hash and failed two
        // reconstruction tests.
        let a = (head + i * 128) & 0x3C0; // 960
        let b = (head + i * 128 + 96) & 1023;
        let (fa, fb) = (&fifo[a..a + 32], &fifo[b..b + 32]);
        let (da, db) = (&d[i * 64..i * 64 + 32], &d[i * 64 + 32..i * 64 + 64]);
        for j in 0..32 {
            out[j] += fa[j] * da[j];
            out[j] += fb[j] * db[j];
        }
    }
}

/// Tests of the scalar matrixing,
/// the dense cosine reference and the expansion to 64 `V` values.
#[cfg(test)]
#[path = "scalar_tests.rs"]
mod tests;
