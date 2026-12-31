//! What:
//!     The line indices where the three big-value pair regions start and end for one granule and channel.
//!     A long block sends `region0_count` and `region1_count` in the side information;
//!     those counts choose scalefactor-band boundaries in the long-band offset table.
//!     A window-switched block sends no counts:
//!     its two regions are implied by block type.
//!     A pure short block puts region 0 after the first three short scalefactor bands,
//!     which is line 36 at 44.1 kHz and line 72 at 8 kHz because short bands are wider there.
//!     Start and stop blocks use the eighth long band boundary as region 0
//!     (line 36 at 44.1 kHz but different at LSF rates).
//!     Region 1 spans the rest and region 2 is empty.
//! Why:
//!     Each region selects its own pair codebook;
//!     a wrong boundary decodes the rest of the granule with the wrong table and produces noise.
//!     Keeping the rules in one place lets both fast and reference decoders cut the same regions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function regionBounds(gi: GranuleSideInfo, sfbLong: Uint16Array, bv2: number, rate: number): [number, number];
//! ```

/// What:
///     `BlockType` names the four window shapes:
///     long and start and short and stop.
/// Why:
///     A window-switched block's implied region boundary depends on whether it is pure short or one of the long-window shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { BlockType } from '../frame.ts';
/// ```
/// What:
///     `GranuleSideInfo` carries the block type and the region counts read from the frame header.
/// Why:
///     `region_bounds` reads those fields without owning the side information.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GranuleSideInfo } from '../frame.ts';
/// ```
use crate::frame::{
    BlockType,
    GranuleSideInfo,
};

/// What:
///     `tables` holds the sample-rate-dependent scalefactor band offset tables.
/// Why:
///     A region boundary is one entry in the short-band or long-band offset table for the stream's sample rate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as tables from '../tables.ts';
/// ```
use crate::tables;

/// What:
///     `region_bounds(&gi, sfb_long, bv2, sample_rate)` returns `(r1, r2)`:
///     the line index where region 1 starts and where region 2 starts.
///     `bv2` is the end of the whole big-value region (`2 * big_values`).
///     `sfb_long` is the long-band offset table for this sample rate.
///     `gi: &GranuleSideInfo` borrows the side information read-only;
///     `sfb_long: &[u16; 23]` borrows the 23 fixed long-band offsets.
/// Why:
///     The pair decoder walks up to three regions with tables 0 and 1 and 2;
///     it needs both boundaries clipped to the big-value end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function regionBounds(gi: GranuleSideInfo, sfbLong: Uint16Array, bv2: number, rate: number): [number, number] {
///   if (gi.windowSwitching && gi.blockType !== BlockType.Long) {
///     const r0 = gi.blockType === BlockType.Short && !gi.mixedBlock
///       ? 3 * sfbShortOffsets(rate)[3]
///       : sfbLong[8];
///     return [Math.min(r0, bv2), bv2];
///   }
///   const i1 = Math.min(gi.region0Count + 1, 22);
///   const i2 = Math.min(gi.region0Count + gi.region1Count + 2, 22);
///   const r1 = Math.min(sfbLong[i1], bv2);
///   const r2 = Math.max(Math.min(sfbLong[i2], bv2), r1);
///   return [r1, r2];
/// }
/// ```
pub(super) fn region_bounds(
    gi: &GranuleSideInfo,
    sfb_long: &[u16; 23],
    bv2: usize,
    sample_rate: u32,
) -> (usize, usize) {
    // What:
    //     `gi.window_switching && gi.block_type != BlockType::Long` tests for a switched block that is not a plain long block.
    //     `&` borrows the caller's side information and `&&` is short-circuit boolean AND.
    // Why:
    //     Those blocks have no coded region counts;
    //     the boundary follows from the block type instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (gi.windowSwitching && gi.blockType !== BlockType.Long) { ... }
    // ```
    if gi.window_switching && gi.block_type != BlockType::Long {
        // What:
        //     `r0` is the implied end of region 0:
        //     for a pure short block it is three times the fourth short-band offset;
        //     for start and stop and mixed blocks it is the eighth long-band offset.
        //     `tables::sfb_short_offsets(sample_rate)[3] as usize` widens the chosen offset to a line index.
        // Why:
        //     The standard leaves those two rules implicit;
        //     both decoders read the same one here so their regions match.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const r0 = gi.blockType === BlockType.Short && !gi.mixedBlock
        //   ? 3 * tables.sfbShortOffsets(rate)[3]
        //   : sfbLong[8];
        // ```
        let r0 = if gi.block_type == BlockType::Short && !gi.mixed_block {
            // What:
            //     `3 * tables::sfb_short_offsets(sample_rate)[3] as usize` multiplies the fourth short-band offset by three.
            // Why:
            //     A short block has three windows and each of the first three bands occupies that many coded lines.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // 3 * tables.sfbShortOffsets(rate)[3];
            // ```
            3 * tables::sfb_short_offsets(sample_rate)[3] as usize
        } else {
            // What:
            //     `sfb_long[8] as usize` widens the eighth long-band boundary for start and stop and mixed blocks.
            // Why:
            //     Those shapes still begin with long windows covering eight scalefactor bands.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // sfbLong[8];
            // ```
            sfb_long[8] as usize
        };
        // What:
        //     `return (r0.min(bv2), bv2);` returns region 1 as the implied boundary clipped to the big-value end,
        //     and region 2 as the big-value end so it is empty.
        //     `.min` keeps the boundary from passing `bv2`.
        // Why:
        //     A short block has no third region;
        //     clipping also handles streams whose `big_values` ends before the implied boundary.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [Math.min(r0, bv2), bv2];
        // ```
        return (r0.min(bv2), bv2);
    } else {
        // What:
        //     `i1` and `i2` turn the two coded counts into scalefactor band indices 1 through 22;
        //     the `+ 1` and `+ 2` account for the first band and the two region boundaries.
        //     `.min(22)` keeps the index inside the 23-entry offset table.
        // Why:
        //     The stream's counts are band counts rather than line numbers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const i1 = Math.min(gi.region0Count + 1, 22);
        // const i2 = Math.min(gi.region0Count + gi.region1Count + 2, 22);
        // ```
        let i1 = (gi.region0_count as usize + 1).min(22);
        let i2 = (gi.region0_count as usize + gi.region1_count as usize + 2).min(22);
        // What:
        //     `r1` and `r2` look those band indices up in `sfb_long`,
        //     clip both to `bv2`,
        //     and `max(r1)` keeps region 2 from starting before region 1.
        // Why:
        //     Every region boundary must stay ordered and inside the big-value lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const r1 = Math.min(sfbLong[i1], bv2);
        // const r2 = Math.max(Math.min(sfbLong[i2], bv2), r1);
        // ```
        let r1 = (sfb_long[i1] as usize).min(bv2);
        let r2 = (sfb_long[i2] as usize).min(bv2).max(r1);
        // What:
        //     `return (r1, r2);` hands both boundaries back to the pair decoder.
        // Why:
        //     The decoder walks pairs from line 0 to `r1` with one table and from `r1` to `r2` with another.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [r1, r2];
        // ```
        return (r1, r2);
    }
}
