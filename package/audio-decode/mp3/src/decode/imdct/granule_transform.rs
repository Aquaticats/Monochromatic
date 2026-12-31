use super::cosine_and_window_tables::{
    IMDCT_N,
    kernels,
};
use super::long_block_dot_products::{
    imdct36_scalar,
    imdct36_simd,
};
#[cfg(target_arch = "x86_64")]
use super::long_subband_simd_kernels::long_subband_avx;
#[cfg(target_arch = "aarch64")]
use super::long_subband_simd_kernels::long_subband_neon;
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
use super::long_subband_simd_kernels::long_subband_wasm;
#[cfg(target_arch = "x86_64")]
use super::short_subband_avx_kernel::short_subband_avx;
use super::silent_subband::silent;
use crate::decode::isa;
use crate::frame::{
    BlockType,
    GRANULE_LINES,
    GranuleSideInfo,
    SUBBAND_LINES,
    SUBBANDS,
};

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
    let simd = isa::use_simd();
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

/// The subbands from `live` up,
/// whose lines are +0.0:
/// the last granule's tail plus
/// zero,
/// and a tail of zero for the next.
/// `hybrid_impl` says which zero: +0.0,
/// but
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
pub(super) fn hybrid_impl(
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
                    use super::long_subband_simd_kernels::long_subband_neon as long_subband;
                    #[cfg(target_arch = "wasm32")]
                    use super::long_subband_simd_kernels::long_subband_wasm as long_subband;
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
