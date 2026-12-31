//! Hybrid synthesis stage 2:
//! the 32-band polyphase synthesis filterbank.
//!
//! Each of the 18 passes takes 32 subband samples and produces 32 PCM samples.
//! A 32→64 cosine matrixing feeds the 1024-sample FIFO `V[]`;
//! a windowing step
//! gathers `U[]` from `V[]`,
//! multiplies by the 512-tap `D[]` window,
//! and sums to
//! 32 outputs.
//! The matrixing is computed here;
//! `D[]` is tabulated in [`tables`](crate::tables).

use std::mem::MaybeUninit;

use crate::decode::synth_window::SYNTH_D;
use crate::frame::{
    GRANULE_LINES,
    SUBBAND_LINES,
    SUBBANDS,
};

// Monochromatic: factor the Layer III transform on AArch64. The upstream
// dot product remains the bitwise control for its direct-kernel tests.
#[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
mod dct32;

/// The AArch64 NEON kernels of the filter bank.
#[cfg(target_arch = "aarch64")]
mod aarch64;
/// The NEON and wasm `simd128` driver that runs several channels' passes together.
#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
mod batched_passes;
/// Layer I's twelve-block synthesis.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
mod layer_one;
/// The plain scalar arithmetic every fast twin is compared against bit for bit.
mod scalar;
/// The WebAssembly `simd128` kernels of the filter bank.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
mod wasm32;
/// The x86-64 AVX kernels of the filter bank.
#[cfg(target_arch = "x86_64")]
mod x86_64;

#[cfg(target_arch = "aarch64")]
use self::aarch64::window_neon;
#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
use self::batched_passes::{
    polyphase_batched,
    polyphase_stereo_batched,
};
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) use self::layer_one::layer1_blocks;
use self::scalar::{
    matrixing_fast,
    window_scalar,
    window_scalar_into,
};
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
use self::wasm32::window_wasm;
#[cfg(target_arch = "x86_64")]
use self::x86_64::{
    matrixing_avx,
    polyphase_avx,
    polyphase_stereo_avx,
    window_avx,
};

/// This arch's SIMD matrixing,
/// one pass at a time:
/// AVX on x86_64.
/// NEON and wasm
/// `simd128` matrix four passes at once in [`polyphase_batched`] and never come
/// here,
/// so elsewhere this is [`matrixing_fast`].
///
/// # Safety
/// Caller must have checked [`super::isa::simd_available`].
#[inline]
unsafe fn matrixing_simd(
    s: &[f32; SUBBANDS],
    dst: &mut [f32; 64],
) {
    #[cfg(target_arch = "x86_64")]
    // SAFETY: forwards this fn's contract (the caller checked `simd_available()`).
    unsafe {
        matrixing_avx(s, dst);
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        *dst = matrixing_fast(s);
    }
}

/// This arch's SIMD windowing (AVX / NEON / wasm `simd128` / scalar).
///
/// # Safety
/// Caller must have checked [`super::isa::simd_available`],
/// and `head` must be a
/// multiple of 64.
#[inline]
unsafe fn window_simd(
    fifo: &[f32; 1024],
    d: &[f32; 512],
    head: usize,
    out: &mut [MaybeUninit<f32>; 32],
) {
    #[cfg(target_arch = "x86_64")]
    // SAFETY: forwards this fn's contract (the caller checked `simd_available()`).
    unsafe {
        window_avx(fifo, d, head, out);
    }
    #[cfg(target_arch = "aarch64")]
    // SAFETY: forwards this fn's contract (the caller checked `simd_available()`).
    unsafe {
        window_neon(fifo, d, head, out)
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    // SAFETY: forwards this fn's contract (`simd128` is enabled).
    unsafe {
        window_wasm(fifo, d, head, out);
    }
    #[cfg(not(any(
        target_arch = "x86_64",
        target_arch = "aarch64",
        all(target_arch = "wasm32", target_feature = "simd128")
    )))]
    window_scalar_into(fifo, d, head, out)
}

/// Raw SIMD availability,
/// for the oracle tests (they must run the kernel whatever
/// `MP3_ISA` says).
/// The shipping path asks [`super::isa::use_simd`],
/// resolved
/// once per call rather than per pass.
#[cfg(test)]
fn have_simd() -> bool {
    return super::isa::simd_available();
}

/// Run the synthesis filterbank for one channel's granule (subband-major `time`),
/// returning 576 PCM samples.
/// `fifo` is the persistent `V[]` state.
pub fn polyphase(
    time: &[f32; GRANULE_LINES],
    fifo: &mut [f32; 1024],
) -> [f32; GRANULE_LINES] {
    let mut pcm = [0f32; GRANULE_LINES];
    polyphase_into::<false>(time, fifo, 0, as_uninit(&mut pcm));
    // Callers of this form hold `V[]` with its newest slot first.
    fifo.rotate_left(head_after(0));
    return pcm;
}

/// Where a granule's 18 passes,
/// of 64 slots each,
/// leave a ring that began at
/// `head`.
/// The decoder keeps this between granules;
/// rotating the ring back to 0
/// after each one moved 1,024 floats per channel.
#[inline]
pub(crate) fn head_after(head: usize) -> usize {
    return (head + 1024 * 2 - 64 * SUBBAND_LINES) & 1023;
}

/// [`polyphase`] on a ring whose newest slot is at `head` (a multiple of 64),
/// into
/// storage that need not be initialised;
/// every one of the 576 samples is written.
/// The ring's newest slot is at `head_after(head)` afterwards.
pub(crate) fn polyphase_into<const FACTORED: bool>(
    time: &[f32; GRANULE_LINES],
    fifo: &mut [f32; 1024],
    head: usize,
    out: &mut [MaybeUninit<f32>; GRANULE_LINES],
) {
    // Resolved once per call, not per pass (codec-measurement: the A/B switch
    // itself is measurement overhead if it sits in the hot loop).
    let simd = super::isa::use_simd();
    // One `#[target_feature]` boundary per granule rather than two per pass: the
    // AVX entry compiles the whole body with AVX, so `matrixing_avx` and
    // `window_avx` inline instead of being called 36 times (see `imdct::hybrid`).
    #[cfg(target_arch = "x86_64")]
    if simd {
        // SAFETY: on x86_64 `use_simd()` is true only when AVX was detected.
        unsafe { polyphase_avx(time, fifo, head, out) };
        return;
    }
    #[cfg(any(
        target_arch = "aarch64",
        all(target_arch = "wasm32", target_feature = "simd128")
    ))]
    if simd {
        // SAFETY: `use_simd()` means NEON or simd128 here; `head` is a multiple of 64.
        unsafe { polyphase_batched::<FACTORED>(time, fifo, head, out) };
        return;
    }
    polyphase_impl(time, fifo, head, out, simd);
}

/// The synthesis body;
/// `simd` selects the kernel twins.
// Load-bearing: the body must inline INTO the `#[target_feature]` entry so the
// kernels inline with it (docs/plans/mp3-kernel-ledger.md, brick 4).
#[allow(clippy::inline_always)]
#[inline(always)]
fn polyphase_impl(
    time: &[f32; GRANULE_LINES],
    fifo: &mut [f32; 1024],
    mut head: usize,
    pcm: &mut [MaybeUninit<f32>; GRANULE_LINES],
    simd: bool,
) {
    let d = &SYNTH_D;

    // **D2** — the V FIFO is addressed circularly rather than shifted. Logical
    // index `L` (0 = newest) lives at physical `(head + L) & 1023`, so advancing
    // the FIFO by 64 is a subtraction on `head` instead of a 960-float memmove.
    //
    // The old form moved 960 floats on every one of the 18 passes — 17,280 float
    // moves per granule per channel, ~17.5 GB across a 7-minute track. Here
    // nothing moves: the caller carries `head` from granule to granule.
    //
    // Every span stays contiguous, so nothing is given up in exchange: `head` is
    // always a multiple of 64, `i*128` a multiple of 128, and 1024 a multiple of
    // 32 — so each 32-long run sits inside one 32-aligned block and never wraps
    // mid-run.
    for v in 0..SUBBAND_LINES {
        // Gather this pass's 32 subband samples.
        let mut s = [0f32; SUBBANDS];
        for (k, sv) in s.iter_mut().enumerate() {
            *sv = time[k * SUBBAND_LINES + v];
        }
        // Advance V by 64 and matrix the new 64 values into the front.
        head = (head + 1024 - 64) & 0x3C0;
        let slot: &mut [f32; 64] = (&mut fifo[head..head + 64])
            .try_into()
            .expect("head is a multiple of 64 below 1024");
        if simd {
            // SAFETY: `simd` came from `use_simd()` above.
            unsafe { matrixing_simd(&s, slot) };
        } else {
            *slot = matrixing_fast(&s);
        }
        // Build U from V, window with D, sum 16 taps → one PCM sample per j.
        //
        // `i` outer, `j` inner: each of the four operands is then a CONTIGUOUS
        // 32-float run, which auto-vectorizes. The old `j`-outer form walked the
        // FIFO with a stride of 128 floats in its inner loop, which cannot
        // vectorize, and it recomputed the two circular indices 32 times over.
        //
        // Each `out[j]` still accumulates its 16 taps in the original order
        // (i ascending, the `a` term before the `b` term), so this is
        // bit-identical, not merely close.
        let out: &mut [MaybeUninit<f32>; 32] = pcm[v * 32..]
            .first_chunk_mut()
            .expect("granule is 18 blocks of 32");
        if simd {
            // SAFETY: `simd` was resolved from `use_simd()` before the loop;
            // `head` is a multiple of 64 so both spans leave 32 floats in bounds.
            unsafe { window_simd(fifo, d, head, out) };
        } else {
            window_scalar_into(fifo, d, head, out);
        }
    }
}

/// The synthesis filterbank over any number of passes,
/// for one channel:
/// each
/// block of 32 subband samples becomes 32 PCM samples,
/// written to
/// `pcm[(block * 32 + j) * stride]` (`stride` 2 interleaves a stereo frame when
/// `pcm` starts at the channel's first slot).
/// `fifo` is the persistent `V[]`.
///
/// Layers I and II deliver 12 and 36 blocks a frame rather than Layer III's 18,
/// so they cannot use [`polyphase`]'s granule shape.
/// This runs the same
/// matrixing and windowing sums ([`matrixing_fast`],
/// [`window_scalar`]) in the
/// same order,
/// and the SIMD twins are bit-identical to those,
/// so the output is
/// exactly what [`polyphase`] produces for the same passes on either ISA arm
/// (pinned by `polyphase_blocks_matches_polyphase`).
/// It stays on the scalar
/// twins so it adds no `unsafe`;
/// the Layer II decoder feeds whole 18-pass
/// granules to [`polyphase`] / [`polyphase_stereo`] and only Layer I's 12-pass
/// frames come here.
/// Samples that would land past the end of `pcm` are dropped.
///
/// # Panics
/// Never:
/// the one `expect` takes a 64-float run of the 1024-float FIFO at a
/// `head` that is always a multiple of 64.
pub fn polyphase_blocks(
    blocks: &[[f32; SUBBANDS]],
    fifo: &mut [f32; 1024],
    pcm: &mut [f32],
    stride_in: usize,
) {
    let d = &SYNTH_D;
    let stride = stride_in.max(1);
    // See `polyphase_impl` (D2): circular FIFO, rotated back once at the end.
    let mut head = 0usize;
    let mut out = [0f32; 32];
    for (v, s) in blocks.iter().enumerate() {
        head = (head + 1024 - 64) & 1023;
        let slot: &mut [f32; 64] = (&mut fifo[head..head + 64])
            .try_into()
            .expect("head is a multiple of 64 below 1024");
        *slot = matrixing_fast(s);
        window_scalar(fifo, d, head, &mut out);
        for (j, &x) in out.iter().enumerate() {
            if let Some(p) = pcm.get_mut((v * 32 + j) * stride) {
                *p = x;
            }
        }
    }
    fifo.rotate_left(head);
}

/// **D12** — the synthesis filterbank for BOTH channels of a stereo granule at
/// once,
/// writing interleaved PCM (`out[2 * n + ch]`).
///
/// Per channel this is exactly [`polyphase`]:
/// the same passes,
/// the same
/// matrixing and windowing sums in the same order.
/// What changes is that the
/// two channels' passes run side by side in one AVX kernel,
/// so each step keeps
/// eight independent accumulators live instead of four (the 16-deep add chains
/// were the bound),
/// the shared cosine and window rows are loaded once for both
/// channels,
/// and the interleave is two register shuffles per eight samples
/// instead of a separate pass over the granule.
/// Pinned by
/// `polyphase_stereo_matches_two_mono_passes`.
pub fn polyphase_stereo(
    time: [&[f32; GRANULE_LINES]; 2],
    fifo: [&mut [f32; 1024]; 2],
    out: &mut [f32; 2 * GRANULE_LINES],
) {
    let [f0, f1] = fifo;
    polyphase_stereo_into::<false>(time, [&mut *f0, &mut *f1], 0, as_uninit(out));
    // As in `polyphase`: this form's rings start at 0.
    f0.rotate_left(head_after(0));
    f1.rotate_left(head_after(0));
}

/// `x` as output storage.
/// Callers only ever write samples through the result,
/// so
/// `x` stays initialised.
pub(crate) fn as_uninit<const N: usize>(x: &mut [f32; N]) -> &mut [MaybeUninit<f32>; N] {
    // SAFETY: `MaybeUninit<f32>` has the layout of `f32`, and the borrow is the
    // caller's. The kernels below write `f32`s through it and nothing else, so no
    // element of `x` is ever left uninitialised.
    unsafe { return &mut *std::ptr::from_mut(x).cast() }
}

/// [`polyphase_stereo`] on rings whose newest slots are both at `head` (a multiple
/// of 64;
/// [`head_after`] it afterwards),
/// into storage that need not be
/// initialised;
/// every one of the 1,152 samples is written.
/// The decoder appends to
/// its PCM with this,
/// where zeroing the granule first cost 4,600 bytes of stores
/// that nothing read.
pub(crate) fn polyphase_stereo_into<const FACTORED: bool>(
    time: [&[f32; GRANULE_LINES]; 2],
    fifo: [&mut [f32; 1024]; 2],
    head: usize,
    out: &mut [MaybeUninit<f32>; 2 * GRANULE_LINES],
) {
    let simd = super::isa::use_simd();
    #[cfg(target_arch = "x86_64")]
    if simd {
        // SAFETY: on x86_64 `use_simd()` is true only when AVX was detected.
        unsafe { polyphase_stereo_avx(time, fifo, head, out) };
        return;
    }
    #[cfg(any(
        target_arch = "aarch64",
        all(target_arch = "wasm32", target_feature = "simd128")
    ))]
    if simd {
        // SAFETY: `use_simd()` means NEON or simd128 here; `head` is a multiple of 64.
        unsafe { polyphase_stereo_batched::<FACTORED>(time, fifo, head, out) };
        return;
    }
    // Elsewhere: two mono passes and an interleave.
    let [f0, f1] = fifo;
    let (mut a, mut b) = ([0f32; GRANULE_LINES], [0f32; GRANULE_LINES]);
    polyphase_into::<false>(time[0], f0, head, as_uninit(&mut a));
    polyphase_into::<false>(time[1], f1, head, as_uninit(&mut b));
    for ((o, &l), &r) in out.as_chunks_mut::<2>().0.iter_mut().zip(&a).zip(&b) {
        o[0].write(l);
        o[1].write(r);
    }
}

/// Tests of the filter bank's entry points,
/// ring head and kernel dispatch.
#[cfg(test)]
#[path = "synthesis_tests.rs"]
mod tests;
