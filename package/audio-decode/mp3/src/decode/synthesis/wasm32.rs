//! The WebAssembly `simd128` twins of the synthesis filter bank's matrixing and window sums.

use std::mem::MaybeUninit;

use crate::frame::{
    GRANULE_LINES,
    SUBBAND_LINES,
};

use super::scalar::half_dct_t;
/// wasm `simd128` twin of [`matrixing1_neon`].
///
/// # Safety
/// `simd128` is a compile-time feature here.
/// `v < SUBBAND_LINES`,
/// checked.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub(super) unsafe fn matrixing1_wasm(
    time: &[f32; GRANULE_LINES],
    v: usize,
    g: &mut [f32; 32],
) {
    use std::arch::wasm32::*;
    assert!(v < SUBBAND_LINES);
    let ct = half_dct_t();
    let mut acc = [f32x4_splat(0.0); 8];
    for k in 0..16 {
        let (a, b) = (
            time[k * SUBBAND_LINES + v],
            time[(31 - k) * SUBBAND_LINES + v],
        );
        let src = f32x4(a + b, a - b, a + b, a - b);
        for (q, accq) in acc.iter_mut().enumerate() {
            // SAFETY: `ct[k]` is 32 floats and `q * 4 + 4 <= 32`.
            let c = unsafe { v128_load(ct[k].as_ptr().add(q * 4).cast()) };
            *accq = f32x4_add(*accq, f32x4_mul(c, src));
        }
    }
    for (q, accq) in acc.iter().enumerate() {
        // SAFETY: `q * 4 + 4 <= 32`.
        unsafe { v128_store(g.as_mut_ptr().add(q * 4).cast(), *accq) };
    }
}

/// wasm `simd128` twin of [`matrixing4_neon`]:
/// the pass is the lane,
/// each `G[m]`
/// sums its 16 terms in `k` order with separate `f32x4_mul` and `f32x4_add`.
/// The sixteen accumulators are named locals,
/// even `m` on `plus` and odd on
/// `minus`:
/// as an array indexed in a loop,
/// LLVM kept them in linear memory (a
/// load and a store per multiply-add) and chose the source with a select.
///
/// # Safety
/// `simd128` is a compile-time feature here.
/// `v + 4 <= SUBBAND_LINES`,
/// checked.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub(super) unsafe fn matrixing4_wasm(
    time: &[f32; GRANULE_LINES],
    v: usize,
    g: &mut [[f32; 32]; 4],
) {
    use std::arch::wasm32::*;
    assert!(v + 4 <= SUBBAND_LINES);
    let ct = half_dct_t();
    for half in 0..2 {
        let z = f32x4_splat(0.0);
        let (mut e0, mut e1, mut e2, mut e3, mut e4, mut e5, mut e6, mut e7) =
            (z, z, z, z, z, z, z, z);
        let (mut o0, mut o1, mut o2, mut o3, mut o4, mut o5, mut o6, mut o7) =
            (z, z, z, z, z, z, z, z);
        for k in 0..16 {
            // SAFETY: `k * 18 + v + 4 <= 31 * 18 + 18 = 576` by the assert above.
            let (a, b) = unsafe {
                (
                    v128_load(time.as_ptr().add(k * SUBBAND_LINES + v).cast()),
                    v128_load(time.as_ptr().add((31 - k) * SUBBAND_LINES + v).cast()),
                )
            };
            let (plus, minus) = (f32x4_add(a, b), f32x4_sub(a, b));
            let r = ct[k][half * 16..].first_chunk::<16>().expect("half of 32");
            e0 = f32x4_add(e0, f32x4_mul(plus, f32x4_splat(r[0])));
            o0 = f32x4_add(o0, f32x4_mul(minus, f32x4_splat(r[1])));
            e1 = f32x4_add(e1, f32x4_mul(plus, f32x4_splat(r[2])));
            o1 = f32x4_add(o1, f32x4_mul(minus, f32x4_splat(r[3])));
            e2 = f32x4_add(e2, f32x4_mul(plus, f32x4_splat(r[4])));
            o2 = f32x4_add(o2, f32x4_mul(minus, f32x4_splat(r[5])));
            e3 = f32x4_add(e3, f32x4_mul(plus, f32x4_splat(r[6])));
            o3 = f32x4_add(o3, f32x4_mul(minus, f32x4_splat(r[7])));
            e4 = f32x4_add(e4, f32x4_mul(plus, f32x4_splat(r[8])));
            o4 = f32x4_add(o4, f32x4_mul(minus, f32x4_splat(r[9])));
            e5 = f32x4_add(e5, f32x4_mul(plus, f32x4_splat(r[10])));
            o5 = f32x4_add(o5, f32x4_mul(minus, f32x4_splat(r[11])));
            e6 = f32x4_add(e6, f32x4_mul(plus, f32x4_splat(r[12])));
            o6 = f32x4_add(o6, f32x4_mul(minus, f32x4_splat(r[13])));
            e7 = f32x4_add(e7, f32x4_mul(plus, f32x4_splat(r[14])));
            o7 = f32x4_add(o7, f32x4_mul(minus, f32x4_splat(r[15])));
        }
        let acc = [
            e0, o0, e1, o1, e2, o2, e3, o3, e4, o4, e5, o5, e6, o6, e7, o7,
        ];
        for q in 0..4 {
            let [a, b, c, d] = [acc[q * 4], acc[q * 4 + 1], acc[q * 4 + 2], acc[q * 4 + 3]];
            let (t0, t1) = (
                i32x4_shuffle::<0, 4, 1, 5>(a, b),
                i32x4_shuffle::<2, 6, 3, 7>(a, b),
            );
            let (t2, t3) = (
                i32x4_shuffle::<0, 4, 1, 5>(c, d),
                i32x4_shuffle::<2, 6, 3, 7>(c, d),
            );
            let rows = [
                i32x4_shuffle::<0, 1, 4, 5>(t0, t2),
                i32x4_shuffle::<2, 3, 6, 7>(t0, t2),
                i32x4_shuffle::<0, 1, 4, 5>(t1, t3),
                i32x4_shuffle::<2, 3, 6, 7>(t1, t3),
            ];
            for (row, r) in g.iter_mut().zip(rows) {
                // SAFETY: `half * 16 + q * 4 + 4 <= 32`.
                unsafe { v128_store(row.as_mut_ptr().add(half * 16 + q * 4).cast(), r) };
            }
        }
    }
}

/// wasm `simd128` twin of [`expand_g_neon`].
///
/// # Safety
/// `simd128` is a compile-time feature here;
/// all accesses are into fixed-size arrays.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub(super) unsafe fn expand_g_wasm(
    g: &[f32; 32],
    slot: &mut [f32; 64],
) {
    use std::arch::wasm32::*;
    // SAFETY: every offset below is a four-float run inside `g` (32) or `slot` (64).
    unsafe {
        let (gp, sp) = (g.as_ptr(), slot.as_mut_ptr());
        for t in 0..4 {
            v128_store(sp.add(t * 4).cast(), v128_load(gp.add(16 + t * 4).cast()));
            v128_store(
                sp.add(48 + t * 4).cast(),
                f32x4_neg(v128_load(gp.add(t * 4).cast())),
            );
        }
        let mut before = f32x4_splat(0.0);
        for t in 0..8 {
            let x = v128_load(gp.add(28 - 4 * t).cast());
            let now = i32x4_shuffle::<3, 2, 1, 0>(x, x);
            let mut v = f32x4_neg(i32x4_shuffle::<3, 4, 5, 6>(before, now));
            if t == 0 {
                v = f32x4_replace_lane::<0>(v, 0.0);
            }
            v128_store(sp.add(16 + 4 * t).cast(), v);
            before = now;
        }
    }
}

/// wasm `simd128` twin of [`window_neon`]:
/// the same lanes,
/// the same order.
///
/// # Safety
/// `simd128` is a compile-time feature here;
/// `head` is masked inside.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub(super) unsafe fn window_wasm(
    fifo: &[f32; 1024],
    d: &[f32; 512],
    start: usize,
    out: &mut [MaybeUninit<f32>; 32],
) {
    use std::arch::wasm32::*;
    let head = start & !63;
    let mut acc = [f32x4_splat(0.0); 8];
    for i in 0..8 {
        let a = (head + i * 128) & 0x3C0;
        let b = (head + i * 128 + 96) & 1023;
        for (v, accv) in acc.iter_mut().enumerate() {
            // SAFETY: as in `window_neon`: `a <= 960`, `b <= 992`, `d` offsets end by 512.
            unsafe {
                let fa = v128_load(fifo.as_ptr().add(a + v * 4).cast());
                let da = v128_load(d.as_ptr().add(i * 64 + v * 4).cast());
                *accv = f32x4_add(*accv, f32x4_mul(fa, da));
                let fb = v128_load(fifo.as_ptr().add(b + v * 4).cast());
                let db = v128_load(d.as_ptr().add(i * 64 + 32 + v * 4).cast());
                *accv = f32x4_add(*accv, f32x4_mul(fb, db));
            }
        }
    }
    for (v, accv) in acc.iter().enumerate() {
        // SAFETY: `out` holds 32 f32 slots; `v * 4 + 4 <= 32` for `v < 8`.
        unsafe { v128_store(out.as_mut_ptr().cast::<f32>().add(v * 4).cast(), *accv) };
    }
}

/// [`window_wasm`] for two channels at once,
/// into interleaved PCM
/// (`out[2 * j + ch]`).
/// Each output sums the same products in the same order as
/// [`window_wasm`];
/// the window rows are loaded once for both channels,
/// and the
/// 32 outputs run as two halves of four vectors per channel,
/// eight accumulators
/// live.
///
/// # Safety
/// `simd128` is a compile-time feature here;
/// `head` is masked inside.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub(super) unsafe fn window2_wasm(
    f0: &[f32; 1024],
    f1: &[f32; 1024],
    d: &[f32; 512],
    start: usize,
    out: &mut [MaybeUninit<f32>; 64],
) {
    use std::arch::wasm32::*;
    let head = start & !63;
    for half in 0..2 {
        let z = f32x4_splat(0.0);
        let (mut l, mut r) = ([z; 4], [z; 4]);
        for i in 0..8 {
            let a = (head + i * 128) & 0x3C0;
            let b = (head + i * 128 + 96) & 1023;
            for q in 0..4 {
                let v = half * 16 + q * 4;
                // SAFETY: as in `window_wasm`: `a <= 960` and `b <= 992` with
                // `v + 4 <= 32`, and the `d` offsets end by 512.
                unsafe {
                    let da = v128_load(d.as_ptr().add(i * 64 + v).cast());
                    let db = v128_load(d.as_ptr().add(i * 64 + 32 + v).cast());
                    let la = v128_load(f0.as_ptr().add(a + v).cast());
                    let ra = v128_load(f1.as_ptr().add(a + v).cast());
                    l[q] = f32x4_add(l[q], f32x4_mul(la, da));
                    r[q] = f32x4_add(r[q], f32x4_mul(ra, da));
                    let lb = v128_load(f0.as_ptr().add(b + v).cast());
                    let rb = v128_load(f1.as_ptr().add(b + v).cast());
                    l[q] = f32x4_add(l[q], f32x4_mul(lb, db));
                    r[q] = f32x4_add(r[q], f32x4_mul(rb, db));
                }
            }
        }
        for q in 0..4 {
            let at = 2 * (half * 16 + q * 4);
            // SAFETY: `at + 8 <= 64`.
            unsafe {
                let o = out.as_mut_ptr().cast::<f32>().add(at);
                v128_store(o.cast(), i32x4_shuffle::<0, 4, 1, 5>(l[q], r[q]));
                v128_store(o.add(4).cast(), i32x4_shuffle::<2, 6, 3, 7>(l[q], r[q]));
            }
        }
    }
}
