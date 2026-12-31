//! The NEON and WebAssembly `simd128` loop that runs several channels' 18 passes side by side.

use std::mem::MaybeUninit;

use crate::decode::synth_window::SYNTH_D;
use crate::frame::{
    GRANULE_LINES,
    SUBBAND_LINES,
};
/// [`polyphase_impl`]'s NEON and wasm `simd128` form for one channel:
/// the passes
/// of [`batched_passes`],
/// each windowed by [`window_neon`].
///
/// # Safety
/// The arch's SIMD must be available;
/// `head` must be a multiple of 64.
pub(super) unsafe fn polyphase_batched<const FACTORED: bool>(
    time: &[f32; GRANULE_LINES],
    fifo: &mut [f32; 1024],
    head: usize,
    pcm: &mut [MaybeUninit<f32>; GRANULE_LINES],
) {
    #[cfg(target_arch = "aarch64")]
    use super::aarch64::window_neon as window;
    #[cfg(target_arch = "wasm32")]
    use super::wasm32::window_wasm as window;
    let d = &SYNTH_D;
    let each = |[f]: [&[f32; 1024]; 1], ring_head: usize, v: usize| {
        let out: &mut [MaybeUninit<f32>; 32] = pcm[v * 32..]
            .first_chunk_mut()
            .expect("granule is 18 blocks of 32");
        // SAFETY: this fn's contract; `ring_head` is a multiple of 64.
        unsafe { window(f, d, ring_head, out) };
    };
    // SAFETY: this fn's contract.
    unsafe { batched_passes::<1, FACTORED>([time], [fifo], head, each) };
}

/// The 18 passes of [`polyphase_impl`] for `C` channels side by side,
/// on NEON or
/// wasm `simd128`:
/// the matrixing runs four passes at a time
/// ([`matrixing4_neon`]) for passes 0..16 and one at a time
/// ([`matrixing1_neon`]) for the last two,
/// then each pass advances `head`,
/// expands every channel's new slot and calls `window(fifo, head, pass)`.
/// A fifth four-pass group would compute four passes to keep two.
///
/// # Safety
/// The arch's SIMD must be available;
/// `head` must be a multiple of 64.
#[allow(clippy::inline_always)]
#[inline(always)]
unsafe fn batched_passes<const C: usize, const FACTORED: bool>(
    time: [&[f32; GRANULE_LINES]; C],
    mut fifo: [&mut [f32; 1024]; C],
    mut head: usize,
    mut window: impl FnMut([&[f32; 1024]; C], usize, usize),
) {
    #[cfg(target_arch = "aarch64")]
    use super::aarch64::{
        expand_g_neon as expand,
        matrixing1_neon as matrixing1,
        matrixing4_neon as matrixing4,
    };
    #[cfg(target_arch = "wasm32")]
    use super::wasm32::{
        expand_g_wasm as expand,
        matrixing1_wasm as matrixing1,
        matrixing4_wasm as matrixing4,
    };
    let mut step = |v: usize, g: [&[f32; 32]; C]| {
        head = (head + 1024 - 64) & 0x3C0;
        for (f, gc) in fifo.iter_mut().zip(g) {
            let slot: &mut [f32; 64] = (&mut f[head..head + 64])
                .try_into()
                .expect("head is a multiple of 64 below 1024");
            // SAFETY: this fn's contract.
            unsafe { expand(gc, slot) };
        }
        window(fifo.each_ref().map(|f| return &**f), head, v);
    };
    let mut g = [[[0f32; 32]; 4]; C];
    #[cfg(target_arch = "aarch64")]
    if FACTORED {
        // A final overlapping group supplies the last two time steps without
        // reading past the granule. Only its two new rows advance the FIFO.
        for from in (0..SUBBAND_LINES).step_by(4) {
            let offset = from.min(SUBBAND_LINES - 4);
            for (t, gc) in time.iter().zip(&mut g) {
                super::dct32::four::<std::arch::aarch64::float32x4_t>(t, offset, gc);
            }
            for row in from - offset..4 {
                step(offset + row, g.each_ref().map(|gc| return &gc[row]));
            }
        }
        return;
    }
    for from in (0..16).step_by(4) {
        for (t, gc) in time.iter().zip(&mut g) {
            // SAFETY: this fn's contract; `from + 4 <= 16`.
            unsafe { matrixing4(t, from, gc) };
        }
        for j in 0..4 {
            step(from + j, g.each_ref().map(|gc| return &gc[j]));
        }
    }
    for v in 16..SUBBAND_LINES {
        for (t, gc) in time.iter().zip(&mut g) {
            // SAFETY: this fn's contract; `v < 18`.
            unsafe { matrixing1(t, v, &mut gc[0]) };
        }
        step(v, g.each_ref().map(|gc| return &gc[0]));
    }
}

/// The NEON and wasm `simd128` body of [`polyphase_stereo`]:
/// the passes of
/// [`batched_passes`] for both channels,
/// windowed together in [`window2_neon`],
/// which loads each window row once for the two channels and writes the
/// interleaved PCM itself.
///
/// # Safety
/// The arch's SIMD must be available;
/// `head` must be a multiple of 64.
pub(super) unsafe fn polyphase_stereo_batched<const FACTORED: bool>(
    time: [&[f32; GRANULE_LINES]; 2],
    fifo: [&mut [f32; 1024]; 2],
    head: usize,
    out: &mut [MaybeUninit<f32>; 2 * GRANULE_LINES],
) {
    #[cfg(target_arch = "aarch64")]
    use super::aarch64::window2_neon as window2;
    #[cfg(target_arch = "wasm32")]
    use super::wasm32::window2_wasm as window2;
    let d = &SYNTH_D;
    let each = |[f0, f1]: [&[f32; 1024]; 2], ring_head: usize, v: usize| {
        let o: &mut [MaybeUninit<f32>; 64] = out[v * 64..]
            .first_chunk_mut()
            .expect("granule is 18 blocks of 64");
        // SAFETY: this fn's contract; `ring_head` is a multiple of 64.
        unsafe { window2(f0, f1, d, ring_head, o) };
    };
    // SAFETY: this fn's contract.
    unsafe { batched_passes::<2, FACTORED>(time, fifo, head, each) };
}

/// Tests of the NEON and `simd128` kernels against the scalar arithmetic they reproduce.
#[cfg(test)]
#[path = "batched_passes_tests.rs"]
mod tests;
