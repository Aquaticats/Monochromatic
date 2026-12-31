//! What:
//!     Reads the side information and the 12 time slots of samples of one Layer I frame
//!     into the Layer I sample buffer,
//!     following ISO/IEC 11172-3 sections 2.4.1.5 and 2.4.3.2.
//!     The frame carries,
//!     in order:
//!     a 4-bit bit allocation per subband (per channel below the joint-stereo bound,
//!     one shared field above it),
//!     a 6-bit scalefactor for each allocated subband and channel,
//!     and then 12 time slots of samples,
//!     subband by subband,
//!     each sample read in `allocation + 1` bits and requantized by `l1_unscale`.
//!     Above the bound in joint stereo (intensity stereo),
//!     one sample codeword is applied to both
//!     channels,
//!     each with its own scalefactor.
//! Why:
//!     Layer I's bit layout differs from Layer II (no scalefactor selection bits,
//!     12 slots instead of three parts of 12),
//!     so it needs its own reader beside the Layer II one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readLayer1(br: BitReader, header: Layer12Header, sb: SbSamples): boolean {
//!   /* allocation, scalefactors, 12 slots x subbands x channels */
//! }
//! ```

/// What:
///     `BitReader` is the MSB-first cursor over the frame payload that supplies the allocation,
///     scalefactor and sample fields in bitstream order.
///     It is imported because this reader and the Layer II reader share one cursor type and one
///     payload slice.
/// Why:
///     `read_layer1` reads a variable mixture of 4-,
///     6- and up-to-16-bit fields;
///     one borrowed reader threaded through the loops keeps the bit position exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { BitReader } from '../bitio.ts';
/// ```
use crate::bitio::BitReader;

/// What:
///     `SUBBANDS` is 32,
///     the number of subbands in one Layer I frame:
///     32 allocation fields,
///     32 scalefactors per channel and 32 samples per time slot.
///     Its sibling `SUBBAND_LINES` (18) is the Layer II granule line count,
///     not used by Layer I.
/// Why:
///     The allocation and scalefactor arrays are indexed 0..32,
///     and the loops over them need the
///     named constant so they cannot drift from the sample buffer's shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { SUBBANDS } from '../frame.ts'; const SUBBANDS = 32;
/// ```
use crate::frame::SUBBANDS;

/// What:
///     `Layer12Header` is the parsed four-byte frame header:
///     `channels()` and `bound()` tell this reader how many channel fields to read and where the
///     shared intensity region starts.
///     It is borrowed (`&Layer12Header`) because the reader only reads header facts and does not own it.
/// Why:
///     The bit layout of the allocation,
///     scalefactors and samples depends on the channel count and
///     the joint-stereo bound,
///     both from the header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Layer12Header } from './frame_header.ts';
/// ```
use super::frame_header::Layer12Header;

/// What:
///     `FRAC_SCALE` is `2^-23`,
///     the exact `f32` factor that turns a Q23 integer sample into the
///     synthesis filterbank's input scale.
///     Its sibling is `requantize`,
///     which does the same scale inside the Layer II path.
/// Why:
///     `l1_unscale` returns an `i32` Q23 integer;
///     multiplying by `FRAC_SCALE` after the `as f32` cast gives the same `f32` value the Layer II
///     path produces,
///     so both layers can feed the same filterbank.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { FRAC_SCALE } from './requantization_tables.ts';
/// ```
use super::requantization_tables::FRAC_SCALE;

/// What:
///     `SbSamples` is the Layer I destination buffer type `[channel][time_slot][subband]`.
///     It is borrowed mutably (`&mut SbSamples`) by `read_layer1` because the reader fills it in place.
/// Why:
///     Naming the alias keeps the reader's signature readable and ties it to the buffer the decoder
///     passes to the Layer I synthesis block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { SbSamples } from './sample_buffers.ts';
/// ```
use super::sample_buffers::SbSamples;

/// What:
///     `l1_unscale` is the integer Q23 requantization function for one ungrouped Layer I sample:
///     it subtracts the zero-level offset,
///     multiplies by the bit-width and scalefactor multiplier
///     and shifts right with rounding.
/// Why:
///     `layer1_frame_reader.rs::read_layer1` calls this for every allocated Layer I sample;
///     the float `requantize` path is for Layer II fields,
///     while Layer I calls the integer form directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { l1Unscale } from './subband_sample_requantization.ts';
/// ```
use super::subband_sample_requantization::l1_unscale;

/// What:
///     `read_layer1` reads one Layer I frame's allocation,
///     scalefactors and 12 time slots of samples
///     into `sb` (`try_decode_frame` has already cleared it to zeros) and returns `false` when the frame
///     carries the forbidden allocation value 15,
///     or `true` after a successful read.
///     `br` is the frame payload cursor after the header and optional CRC,
///     `header` supplies channel count and joint-stereo bound,
///     and `sb` is the `[channel][slot][subband]` destination.
/// Why:
///     `read_layer1` is the single place the Layer I bit layout is parsed,
///     and `frame_decoder.rs::try_decode_frame` calls it;
///     returning `false` for allocation 15 lets `try_decode_frame` refuse a damaged frame and reset its
///     filterbank memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readLayer1(br: BitReader, header: Layer12Header, sb: SbSamples): boolean
/// ```
pub(super) fn read_layer1(
    br: &mut BitReader<'_>,
    header: &Layer12Header,
    sb: &mut SbSamples,
) -> bool {
    // What: `header.channels()` returns 1 for mono and 2 otherwise;
    // `header.bound().min(SUBBANDS)` is the first shared intensity subband, clamped to 32.
    // Why: Below `bound` each channel has its own allocation/sample fields;
    // from `bound` up joint stereo shares them. A non-joint mode returns 32 so nothing is shared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const channels = header.channels();
    // const bound = Math.min(header.bound(), SUBBANDS);
    // ```
    let channels = header.channels();
    let bound = header.bound().min(SUBBANDS);
    // What: `alloc` is the two-by-two array of 4-bit allocation values: `alloc[channel][subband]`.
    // `scale` holds the 6-bit scalefactor index per channel and subband.
    // Both start zero-filled so unused entities (the second row in mono, allocated subbands above
    // the header's limit) read as zero.
    // Why: Layer I sends no allocation or scalefactor for a silent subband,
    // so zero means "silent" and the arrays need a defined value there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const alloc = [[0, 0, ...], [0, 0, ...]];
    // const scale = [[0, 0, ...], [0, 0, ...]];
    // ```
    let mut alloc = [[0u8; SUBBANDS]; 2];
    let mut scale = [[0u8; SUBBANDS]; 2];
    // What: `for i in 0..SUBBANDS` reads the allocation of every subband in ascending order.
    // For `i < bound` it reads one 4-bit field per channel into `a[i]` (via `alloc.iter_mut().take(channels)`),
    // and for `i >= bound` it reads one 4-bit field `v` and copies it into both channel rows.
    // `br.read_u8(4)` masks the value to four bits before narrowing it to `u8`.
    // Why: This is the exact bitstream order; above the bound the single shared allocation value
    // applies to both channels.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < SUBBANDS; i++) {
    //   if (i < bound) for (let ch = 0; ch < channels; ch++) alloc[ch][i] = br.read(4);
    //   else { const v = br.read(4); alloc[0][i] = alloc[1][i] = v; }
    // }
    // ```
    for i in 0..SUBBANDS {
        if i < bound {
            // What: `for a in alloc.iter_mut().take(channels)` borrows the first `channels` rows
            // (one row in mono, both in stereo) and reads this subband's 4-bit allocation into `a[i]`.
            // Why: Each channel below the intensity bound has its own allocation field.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const row of alloc.slice(0, channels)) row[i] = br.read(4);
            // ```
            for a in alloc.iter_mut().take(channels) {
                a[i] = br.read_u8(4);
            }
        } else {
            // What: Above the bound one 4-bit value `v` is read and copied into both channel rows.
            // Why: Joint-stereo intensity subbands send one allocation for the shared samples.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const v = br.read(4); alloc[0][i] = v; alloc[1][i] = v;
            // ```
            let v = br.read_u8(4);
            alloc[0][i] = v;
            alloc[1][i] = v;
        }
    }
    // What: `alloc[0].contains(&15) || alloc[1].contains(&15)` checks whether any allocation value is 15,
    // the forbidden all-ones pattern, in either channel row.
    // Why: ISO/IEC 11172-3 2.4.2.5 forbids allocation 15; a valid encoder never writes it,
    // so seeing it means damaged input, and returning `false` makes `try_decode_frame` refuse the frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (alloc[0].includes(15) || alloc[1].includes(15)) return false;
    // ```
    // "1111" is forbidden (2.4.2.5): no encoder writes it, damage does.
    if alloc[0].contains(&15) || alloc[1].contains(&15) {
        return false;
    }
    // What: `active` is a 32-entry array of subband indices, `used` the count filled.
    // The loop below records every subband with a nonzero allocation in either channel
    // and simultaneously reads the 6-bit scalefactor of each allocated channel.
    // Why: Layer I sends no code at all for a silent subband, so the 12-slot sample loop later
    // only visits these `used` subbands instead of walking all 32 each time.
    // `try_decode_frame` cleared `sb` before entry, so unvisited subbands are already zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const active: number[] = []; // filled with allocated subband indices
    // ```
    // Layer I sends no code at all for a silent subband. Collect the
    // occupied indices while reading scalefactors, then consult only those
    // twelve times. `try_decode_frame` cleared the entire destination before entry.
    let mut active = [0usize; SUBBANDS];
    let mut used = 0;
    // What: `for i in 0..SUBBANDS` visits subbands in bitstream order to record active ones and read
    // each channel's 6-bit scalefactor when `alloc[ch][i] != 0`.
    // `active[used] = i; used += 1` stores the active index in the compact list;
    // the inner `for ch in 0..channels` reads one scalefactor per allocated channel.
    // Why: Scalefactors are sent in subband order with a field only for allocated subbands;
    // collecting the active list here avoids a second scan.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < SUBBANDS; i++) {
    //   if (alloc[0][i] !== 0 || alloc[1][i] !== 0) active[used++] = i;
    //   for (let ch = 0; ch < channels; ch++) if (alloc[ch][i] !== 0) scale[ch][i] = br.read(6);
    // }
    // ```
    for i in 0..SUBBANDS {
        if alloc[0][i] != 0 || alloc[1][i] != 0 {
            active[used] = i;
            used += 1;
        }
        for ch in 0..channels {
            if alloc[ch][i] != 0 {
                scale[ch][i] = br.read_u8(6);
            }
        }
    }
    // What: `for j in 0..12` walks the twelve time slots of the frame;
    // `for &i in &active[..used]` visits only the allocated subbands in ascending order.
    // For `i < bound` each channel reads its own `alloc + 1`-bit sample codeword and requantizes it;
    // if its allocation is zero it writes 0.0.
    // For `i >= bound` one `alloc + 1`-bit codeword is read and applied to both channels with their
    // own scalefactors (intensity stereo).
    // Why: This is the frame's sample order: slot outer, subband next, channel inner,
    // with shared intensity samples read once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let j = 0; j < 12; j++) for (const i of active.slice(0, used)) {
    //   if (i < bound) for (let ch = 0; ch < channels; ch++)
    //     sb[ch][j][i] = alloc[ch][i] === 0 ? 0 : l1Unscale(alloc[ch][i], br.read(alloc[ch][i] + 1), scale[ch][i]) * FRAC_SCALE;
    //   else { const n = alloc[0][i]; if (n === 0) { sb[0][j][i] = sb[1][j][i] = 0; }
    //     else { const mant = br.read(n + 1); sb[0][j][i] = l1Unscale(n, mant, scale[0][i]) * FRAC_SCALE;
    //       sb[1][j][i] = l1Unscale(n, mant, scale[1][i]) * FRAC_SCALE; } }
    // }
    // ```
    for j in 0..12 {
        for &i in &active[..used] {
            if i < bound {
                // What: `for ch in 0..channels` handles each channel of this subband independently:
                // `n = u32::from(alloc[ch][i])` is the allocation value (bits minus one),
                // and the `if n == 0` expression writes 0.0 for a silent channel or reads `n + 1` bits
                // and computes `l1_unscale(n, mant, scale[ch][i]) as f32 * FRAC_SCALE`.
                // Why: An allocated channel carries `n + 1` bits per sample and scales it by its
                // own 6-bit scalefactor; an unallocated channel is silent.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let ch = 0; ch < channels; ch++) {
                //   const n = alloc[ch][i];
                //   sb[ch][j][i] = n === 0 ? 0 : l1Unscale(n, br.read(n + 1), scale[ch][i]) * FRAC_SCALE;
                // }
                // ```
                for ch in 0..channels {
                    let n = u32::from(alloc[ch][i]);
                    sb[ch][j][i] = if n == 0 {
                        0.0
                    } else {
                        // What: `mant = br.read(n + 1)` reads the sample codeword;
                        // `l1_unscale(n, mant, scale[ch][i]) as f32 * FRAC_SCALE` requantizes it to Q23
                        // and scales it to the filterbank's float range.
                        // Why: The allocation value is one less than the bit width, and the integer
                        // unscale result must be converted to `f32` before multiplying by `2^-23`.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const mant = br.read(n + 1);
                        // sb[ch][j][i] = l1Unscale(n, mant, scale[ch][i]) * FRAC_SCALE;
                        // ```
                        let mant = br.read(n + 1);
                        l1_unscale(n, mant, scale[ch][i]) as f32 * FRAC_SCALE
                    };
                }
            } else {
                // What: This is the intensity-stereo region: one codeword `mant` of `n + 1` bits
                // is read once, then `l1_unscale` is called with `scale[0][i]` for channel 0 and
                // `scale[1][i]` for channel 1. When `n == 0` both channels get 0.0.
                // Why: Above the bound joint stereo sends one sample for both channels and each channel
                // scales it with its own scalefactor, so the two channels can still differ in loudness.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const n = alloc[0][i];
                // if (n === 0) { sb[0][j][i] = sb[1][j][i] = 0; }
                // else { const mant = br.read(n + 1);
                //   sb[0][j][i] = l1Unscale(n, mant, scale[0][i]) * FRAC_SCALE;
                //   sb[1][j][i] = l1Unscale(n, mant, scale[1][i]) * FRAC_SCALE; }
                // ```
                // Intensity region: one sample, each channel's own scalefactor.
                let n = u32::from(alloc[0][i]);
                if n == 0 {
                    sb[0][j][i] = 0.0;
                    sb[1][j][i] = 0.0;
                } else {
                    let mant = br.read(n + 1);
                    sb[0][j][i] = l1_unscale(n, mant, scale[0][i]) as f32 * FRAC_SCALE;
                    sb[1][j][i] = l1_unscale(n, mant, scale[1][i]) as f32 * FRAC_SCALE;
                }
            }
        }
    }
    // What: `return true` reports that the frame was read with no forbidden allocation.
    // Why: `try_decode_frame` uses the boolean to accept the frame or refuse and reset the filterbank.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return true;
    // ```
    return true;
}
