//! What:
//!     Tests for the hybrid IMDCT tables,
//!     dot-product kernels and granule transform:
//!     the scalar reference bodies kept as oracles,
//!     the bitwise comparisons between the shipping fast paths and those oracles,
//!     the two exact symmetries that let the transform compute half the outputs,
//!     the sign rule for zero products,
//!     and the impulse and frequency-inversion results checked against the formulas.
//! Why:
//!     Every SIMD twin and whole-subband kernel promises the same bits as the scalar definition,
//!     because the player compares decoded samples bit for bit.
//!     These tests hold the shipping path to that promise across all block types,
//!     mixed flags,
//!     signed zeros,
//!     denormals,
//!     infinities and NaNs.
//!     For example,
//!     the one-line impulse test expects output sample 0 to be `cos(19 * pi/72) * sin(pi/72)`,
//!     about `0.0295`,
//!     and its saved overlap sample 0 to be `cos(55 * pi/72) * sin(37 * pi/72)`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import './imdct_tests.ts'; // only in the test runner
//! ```

use std::f64::consts::PI;

use super::super::test_inputs::{
    hostile,
    negative_zero_times,
    same,
};
use super::cosine_and_window_tables::{
    IMDCT_N,
    IMDCT_N_AVX,
    kernels,
};
use super::granule_transform::{
    Above,
    hybrid,
    hybrid_impl,
};
use super::long_block_dot_products::{
    imdct36_scalar,
    imdct36_simd,
};
use super::silent_subband::silent;
use crate::frame::{
    BlockType,
    GRANULE_LINES,
    GranuleSideInfo,
    SUBBAND_LINES,
    SUBBANDS,
};

/// What:
///     `have_simd` returns whether the raw CPU supports this target's SIMD twin,
///     ignoring the test-only `MP3_ISA` override so the oracle tests still run the kernel.
/// Why:
///     The comparisons against the scalar oracle must exercise both the SIMD and scalar arms even
///     in a build whose environment forces the shipping path to scalar;
///     the shipping path asks `use_simd` instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function haveSimd(): boolean { return simdAvailable(); }
/// ```
fn have_simd() -> bool {
    return crate::decode::isa::simd_available();
}

/// What:
///     `silent_sees_one_nonzero_line_in_every_lane` checks the silent-subband predicate:
///     all positive zeros and all negative zeros are silent,
///     while a nonzero value at any single line makes it not silent,
///     and a negative zero at any single line is still silent.
/// Why:
///     The **D21** long-block shortcut skips dot products only when every line is zero;
///     a missed lane would replace real sound with silence.
///     The loud list covers the smallest denormal,
///     one,
///     infinity,
///     and NaN so the predicate cannot mistake a non-finite or tiny value for zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('silent sees one nonzero line in every lane', () => {
///   expect(silent(new Float32Array(18).fill(0))).toBe(true);
///   expect(silent(new Float32Array(18).fill(-0))).toBe(true);
///   for (const v of loud) { const l = zero18(); l[at] = v; expect(silent(l)).toBe(false); }
/// });
/// ```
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
/// on the scalar kernel (scalar mirror,
/// window and overlap-add).
/// The oracle `hybrid` is gated against BIT-wise,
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
            // The **D3** rule says half the dot products are free. The kernel has two exact
            // symmetries, and they hold BIT-EXACTLY in the stored f32 tables
            // (pinned by `imdct_kernel_symmetries_are_bit_exact`):
            //
            //   cos36[17−n][k] == −cos36[n][k]   (first half, antisymmetric)
            //   cos36[53−n][k] == +cos36[n][k]   (second half, symmetric)
            //
            // Because IEEE multiplication and round-to-nearest-even are both
            // sign-symmetric, `Σ lines[k]·(−c[k])` is EXACTLY `−Σ lines[k]·c[k]`.
            // So the mirrored output is bit-identical to computing its own dot
            // product, not an approximation of it: 36×18 MACs become 18×18.
            //
            // The **D6** rule says those 18 dot products now run 8-wide with the OUTPUT index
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
/// zeros, both arms (SIMD and scalar), and 48 granules in sequence so the overlap carries.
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

/// The long-block arms against the verbatim pre-D15 body on lines and overlaps a hostile stream can produce:
/// signed zeros,
/// denormals,
/// the edges of the finite range,
/// infinities and NaN.
/// Bit for bit,
/// except that two NaNs match whatever their payloads.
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

/// The long-block arms on lines where every product of one output's dot product is `-0.0`,
/// for each output:
/// denormal lines whose products underflow,
/// or signed zeros where they would not,
/// so the subband is not silent.
/// Over a `-0.0` overlap the sum's sign reaches `out`,
/// and the new overlap carries it directly;
/// both match the reference only because the accumulators start at `+0.0`.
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
/// every one of the 36 (or 3x12) outputs computed as its own full dot product.
/// Kept as the oracle the half-work form is gated against.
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

/// What:
///     The **D3** corpus-gap closer.
/// The 15-stream decode corpus covers long and short blocks (15-37% short) but shows MIXED blocks at 0.0% on every
/// stream,
///     LAME simply never emits them,
/// so no LAME-sourced corpus can reach that path.
/// Rather than claim coverage we do not have,
/// the mixed case (and every other block type) is gated directly against the dense oracle here,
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

/// What:
///     The **D6** gate.
///     The AVX IMDCT must be bit-identical to the scalar twin.
///     The whole point of transposing the kernel is that the reduction over `k` is never reassociated,
///     so this is `assert_eq!`,
///     not a tolerance.
/// Why:
///     The SIMD lanes must own outputs,
///     not partial sums,
///     or float addition order would change the last bit.
///     This test runs 128 random line vectors through both kernels and compares output 0..18.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('SIMD IMDCT matches scalar', () => {
///   for (let trial = 0; trial < 128; trial++) {
///     const lines = random18();
///     const a = imdct36Scalar(lines), b = imdct36Simd(lines);
///     expect(b.slice(0, 18)).toEqual(a.slice(0, 18));
///   }
/// });
/// ```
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
/// and the two must agree bit for bit,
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

/// What:
///     The **D3** gate.
/// The half-work IMDCT is bit-identical ONLY because these four
/// symmetries hold exactly in the stored f32 tables,
///     not merely to within a tolerance.
/// If the table generation is ever changed (different argument form,
/// f32 math instead of f64,
/// a fast-cos),
/// this fires here rather than letting the decoder drift off FFmpeg conformance silently.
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

/// What:
///     `long_imdct_impulse_matches_formula` puts a single `1.0` at frequency line 0 of subband 0
///     with zero overlap and checks the first output sample and saved overlap sample against the
///     closed-form cosine-window products.
/// Why:
///     This is the smallest audible unit of the long IMDCT:
///     sample 0 should be `cos(19 * pi/72) * sin(pi/72)`,
///     about `0.0295`,
///     and the second half's first sample should be `cos(55 * pi/72) * sin(37 * pi/72)`.
///     Reading the formula beside the code catches a wrong table angle or window row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('long IMDCT impulse matches formula', () => {
///   const lines = zero576(); lines[0] = 1;
///   const out = hybrid(defaultSideInfo(), lines, zero576());
///   expect(Math.abs(out[0] - Math.cos(Math.PI / 72 * 19) * Math.sin(Math.PI / 36 * 0.5))).toBeLessThan(1e-5);
/// });
/// ```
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

/// What:
///     `odd_subband_frequency_inversion` puts `1.0` at line 0 of subband 1,
///     runs the long transform,
///     and checks that odd output sample 1 of that odd subband is the negation of the raw cosine-window product.
/// Why:
///     Frequency inversion on odd subbands flips every odd time sample so the synthesis filterbank
///     aligns the upper side of the band;
///     a missing or even-sample-only negation would leave a mirror artifact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('odd subband frequency inversion', () => {
///   const lines = zero576(); lines[18] = 1;
///   const out = hybrid(defaultSideInfo(), lines, zero576());
///   const raw1 = Math.cos(Math.PI / 72 * 21) * Math.sin(Math.PI / 36 * 1.5);
///   expect(Math.abs(out[19] + raw1)).toBeLessThan(1e-5);
/// });
/// ```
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
