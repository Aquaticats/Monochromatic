//! Alias reduction.
//!
//! The hybrid filterbank introduces aliasing between adjacent subbands.
//! Eight
//! butterflies per subband boundary cancel it,
//! each an orthogonal rotation by
//! `(cs, ca)` derived from the eight `ci` coefficients (ISO Table B.9).
//! Applied
//! to long blocks and the long part of mixed blocks;
//! pure short blocks skip it.

use std::sync::OnceLock;

use crate::frame::{
    BlockType,
    GRANULE_LINES,
    GranuleSideInfo,
    SUBBAND_LINES,
    SUBBANDS,
};
use crate::lanes::{
    Here,
    Lanes,
};

/// The eight alias-reduction `ci` coefficients (ISO 11172-3 Table B.9).
const CI: [f32; 8] = [
    -0.6, -0.535, -0.33, -0.185, -0.095, -0.041, -0.0142, -0.0037,
];

/// `(cs, ca)` butterfly weights:
/// `cs = 1/√(1+ci²)`,
/// `ca = ci/√(1+ci²)`.
fn weights() -> &'static ([f32; 8], [f32; 8]) {
    static T: OnceLock<([f32; 8], [f32; 8])> = OnceLock::new();
    return T.get_or_init(|| {
        let mut cs = [0f32; 8];
        let mut ca = [0f32; 8];
        for i in 0..8 {
            let d = (1.0 + CI[i] * CI[i]).sqrt();
            cs[i] = 1.0 / d;
            ca[i] = CI[i] / d;
        }
        return (cs, ca);
    });
}

/// Apply the cross-subband alias-cancellation butterflies in place.
pub fn reduce(
    gi: &GranuleSideInfo,
    lines: &mut [f32; GRANULE_LINES],
) {
    reduce_live(gi, lines, SUBBANDS);
}

/// [`reduce`] for a spectrum that is +0.0 from subband `live` up;
/// gives the subband
/// it is +0.0 from afterwards.
/// Edges between two such subbands are left alone:
/// the
/// butterflies turn +0.0 into +0.0,
/// `0 * cs - 0 * ca` and `0 * cs + 0 * ca` being
/// `0 - (-0)` and `0 + (-0)` with `ca < 0 < cs`.
pub(super) fn reduce_live(
    gi: &GranuleSideInfo,
    lines: &mut [f32; GRANULE_LINES],
    live: usize,
) -> usize {
    let is_short = gi.window_switching && gi.block_type == BlockType::Short;
    // Subband boundaries to butterfly: none for pure short, 1 for the long part
    // of a mixed block, all 31 for long blocks.
    let wanted = if is_short {
        usize::from(gi.mixed_block)
    } else {
        31
    };
    let boundaries = wanted.min(live);
    butterflies(lines, boundaries);
    // The edge above the last live subband carries values across it.
    if boundaries > 0 {
        return live.max(boundaries + 1).min(SUBBANDS);
    }
    return live;
}

/// The butterflies at the first `boundaries` subband edges,
/// by this CPU's kernel.
fn butterflies(
    lines: &mut [f32; GRANULE_LINES],
    boundaries: usize,
) {
    #[cfg(target_arch = "x86_64")]
    if super::isa::use_simd() {
        // SAFETY: `use_simd()` means AVX here.
        return unsafe { butterflies_avx(lines, boundaries) };
    }
    butterflies_on::<Here>(lines, boundaries);
}

/// [`butterflies_on`] in AVX registers.
///
/// # Safety
/// The CPU must have AVX.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn butterflies_avx(
    lines: &mut [f32; GRANULE_LINES],
    boundaries: usize,
) {
    butterflies_on::<crate::lanes::Avx>(lines, boundaries);
}

#[allow(clippy::inline_always)] // compiled for its caller's lanes
#[inline(always)]
fn butterflies_on<L: Lanes>(
    lines: &mut [f32; GRANULE_LINES],
    boundaries: usize,
) {
    let (cs_weights, ca_weights) = weights();
    let cs = L::load(cs_weights);
    let ca = L::load(ca_weights);
    for edge in lines[10..].chunks_mut(SUBBAND_LINES).take(boundaries) {
        // The eight lines below the edge, nearest first, and the eight above.
        let Some((below, rest)) = edge.split_first_chunk_mut::<8>() else {
            return;
        };
        let Some(above) = rest.first_chunk_mut::<8>() else {
            return;
        };
        let (a, b) = (L::load(below).reversed(), L::load(above));
        a.mul(cs).sub(b.mul(ca)).reversed().store(below);
        b.mul(cs).add(a.mul(ca)).store(above);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn butterfly_preserves_energy_long_block() {
        let mut lines = [0f32; GRANULE_LINES];
        for (i, line) in lines.iter_mut().enumerate().take(26).skip(10) {
            *line = i as f32 * 0.1; // energy straddling the first boundary (18)
        }
        let before: f32 = lines.iter().map(|v| return v * v).sum();
        reduce(&GranuleSideInfo::default(), &mut lines); // long block
        let after: f32 = lines.iter().map(|v| return v * v).sum();
        // Orthogonal rotations conserve energy.
        assert!(
            (before - after).abs() < 1e-2,
            "before {before} after {after}"
        );
    }

    #[test]
    fn short_block_is_skipped() {
        let mut lines = [0f32; GRANULE_LINES];
        lines[17] = 1.0;
        lines[18] = 2.0;
        let snapshot = lines;
        let gi = GranuleSideInfo {
            window_switching: true,
            block_type: BlockType::Short,
            mixed_block: false,
            ..Default::default()
        };
        reduce(&gi, &mut lines);
        assert_eq!(
            lines, snapshot,
            "pure short blocks must not be alias-reduced"
        );
    }
}
