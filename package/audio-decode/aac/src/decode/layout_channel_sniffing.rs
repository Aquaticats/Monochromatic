//! Sorting assigned channels into FFmpeg's output order.
//!
//! What:
//!     `sniff_channel_order` labels each element's channels with a speaker position
//!     from the channel mask (FL is bit 0,
//!     FR bit 1,
//!     FC bit 2,
//!     and so on).
//!     It walks up to three height layers (normal,
//!     top,
//!     bottom) and,
//!     within each layer,
//!     the front,
//!     side,
//!     back and LFE groups.
//!     It then puts the rows into the order FFmpeg outputs them,
//!     either by ascending mask bit or,
//!     for the 22.2 layout,
//!     by a fixed swap sequence.
//! Why:
//!     A choir recording in 5.1 and a concert recording in 22.2 need one agreed channel order
//!     so the player sends each decoded channel to the loudspeaker the encoder meant.
//!     FFmpeg is the reference this package compares against sample for sample,
//!     so this file reproduces its channel sniffing order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function sniffChannelOrder(map: Tag[]): bigint {
//! //   const e2c: E2c[] = [];
//! //   let layout = 0n;
//! //   for (let layer = 0; layer < 3; layer++) {
//! //     for (const pos of [FRONT, SIDE, BACK, LFE]) assignChannels(e2c, map, layout, layer, pos);
//! //   }
//! //   if (layout === LAYOUT_22POINT2) swapThe22Point2Slots(e2c);
//! //   else sortBy(layoutBit);
//! //   map.splice(0, map.length, ...e2c);
//! //   return layout;
//! // }
//! ```

/// What:
///     `Tag` is the one layout row this file rewrites,
///     and `POS_FRONT`,
///     `POS_SIDE`,
///     `POS_BACK` and `POS_LFE` name the four speaker groups it walks.
/// Why:
///     The sorter only needs the row's element type and tag to write it back,
///     and the four group constants to visit every group in FFmpeg's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { POS_BACK, POS_FRONT, POS_LFE, POS_SIDE, type Tag } from './layout.ts';
/// ```
use super::layout::{
    POS_BACK,
    POS_FRONT,
    POS_LFE,
    POS_SIDE,
    Tag,
};
/// What:
///     `E2C_ZERO` is a blank element-to-channel record that fills the sparse working list,
///     `LAYOUT_22POINT2` is the channel-mask value that selects the fixed 22.2 order,
///     and `assign_channels` is the step that labels the next rows of one speaker group.
/// Why:
///     `sniff_channel_order` builds the working list from blank records,
///     detects 22.2 by comparing its mask with `LAYOUT_22POINT2`,
///     and fills one group at a time through `assign_channels`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { E2C_ZERO, LAYOUT_22POINT2, assign_channels } from './layout_channel_assignments.ts';
/// ```
use super::layout_channel_assignments::{
    E2C_ZERO,
    LAYOUT_22POINT2,
    assign_channels,
};

/// What:
///     `sniff_channel_order` assigns speaker-mask bits to the rows of `map`
///     and reorders those rows into FFmpeg's output order.
///     It returns the channel mask,
///     such as `0x3F` for the six channels FL FR FC LFE BL BR,
///     or `0` when a group cannot be assigned and the caller must keep the program's own order.
/// Why:
///     `OutputConfig::configure` calls it once per layout
///     to tell output channel `i` which element and sub-channel feed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sniffChannelOrder(map: Tag[]): bigint {
///   const e2c = new Array(Math.max(map.length, 1) * 2 + 8).fill(E2C_ZERO);
///   let layout = 0n;
///   let nextRow = 0;
///   for (let layer = 0; layer < 3 && nextRow < map.length; layer++) {
///     for (const pos of [POS_FRONT, POS_SIDE, POS_BACK, POS_LFE]) {
///       if (!assignChannels(e2c, map, layout, layer, pos, nextRow)) return 0n;
///     }
///   }
///   const total = nextRow;
///   if (layout === LAYOUT_22POINT2) applyThe22Point2Swaps(e2c);
///   else sortAscendingByMaskBit(e2c, total);
///   for (let k = 0; k < total; k++) map[k] = toTag(e2c[k]);
///   return layout;
/// }
/// ```
pub(super) fn sniff_channel_order(map: &mut [Tag]) -> u64 {
    // What: `map.len()` (`tags`) is the number of element rows,
    // and `vec![E2C_ZERO; ...]` makes a heap list of blank records.
    // A CPE row turns into two channel records, and the extra eight leave room
    // for the look-ahead in `assign_channels`; `max(1)` keeps an empty map allocated.
    // Why: One record per channel is what the later sort moves around.
    let tags = map.len();
    // What: `e2c` maps each element channel to its speaker mask bit;
    // `layout` accumulates the mask of every position assigned so far.
    // Why: The mask tells the caller which speaker layout was sniffed,
    // and the 22.2 value switches the reordering path.
    let mut e2c = vec![E2C_ZERO; tags.max(1) * 2 + 8];
    let mut layout = 0u64;
    // What: `i` is the next row of `map` to assign, and `n` is the height layer
    // (0 normal, 1 top, 2 bottom).
    // Why: Each layer consumes a run of front rows, then side, back and LFE rows.
    let mut i = 0usize;
    let mut n = 0usize;
    // What: `while n < 3 && i < tags` visits the three height layers
    // until either all three are done or every row is consumed.
    // Why: AAC can stack a second or third group above the normal one;
    // an empty map or a finished map stops early.
    // In TS you'd write (pseudocode):
    // ```ts
    // while (layer < 3 && nextRow < map.length) { ... }
    // ```
    while n < 3 && i < tags {
        // What: `for pos in [POS_FRONT, POS_SIDE, POS_BACK, POS_LFE]` tries the four
        // speaker groups in this layer in that fixed order.
        // Why: `assign_channels` stops at the first row of another group and
        // expects the groups to arrive as one run per position.
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const pos of [POS_FRONT, POS_SIDE, POS_BACK, POS_LFE]) { ... }
        // ```
        for pos in [POS_FRONT, POS_SIDE, POS_BACK, POS_LFE] {
            // What: `assign_channels(...)` fills records for the contiguous rows
            // whose `pos` matches and advances `i`; `.is_err()` catches FFmpeg's
            // failed layout value.
            // Why: A layout that cannot be mapped to speaker bits must not be reordered,
            // so returning 0 tells `OutputConfig::configure` to keep the PCE order.
            // Gotcha: `&mut e2c`, `map`, `&mut layout` and `&mut i` are lent to the
            // callee so it can update all four without copying the buffers.
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!assignChannels(e2c, map, layout, layer, pos, nextRow)) return 0;
            // ```
            if assign_channels(&mut e2c, map, &mut layout, n, pos, &mut i).is_err() {
                // What: `return 0` is the early success return of `sniff_channel_order`
                // with mask zero, the caller's signal to keep the original order.
                // Why: Partial assignments would misplace some speakers and leave
                // the rest of `map` in their old order, so the whole sniff is abandoned.
                // In TS you'd write (pseudocode):
                // ```ts
                // return 0n;
                // ```
                return 0;
            }
        }
        // What: `n += 1` moves to the next height layer after one full pass
        // over front, side, back and LFE.
        // Why: The next pass labels top speakers (layer 1) or bottom speakers (layer 2).
        n += 1;
    }
    // What: `total` remembers how many input rows `assign_channels` consumed
    // (one row per element, not one per channel).
    // Why: Only those rows are rewritten into `map`; any rows beyond `total`
    // would mean the map had trailing positions that could not be parsed.
    let total = i;
    // What: `order_n` starts at `total`, the index one past the last record to sort,
    // and shrinks after each pass.
    // Why: The sort loop below only needs to scan up to the last swap.
    let mut order_n = i;
    // What: `if layout == LAYOUT_22POINT2` compares the accumulated mask
    // with the 22.2 mask built from all 24 speaker bits.
    // Why: 22.2 is the one layout whose WAV/FFmpeg order is not ascending bit order;
    // FFmpeg applies a fixed swap sequence to its 24 slots.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (layout === LAYOUT_22POINT2) { applyThe22Point2Swaps(e2c); } else { sort(); }
    // ```
    if layout == LAYOUT_22POINT2 {
        // What: `e2c.swap(a, b)` exchanges two records in the list.
        // Why: These nine swaps turn the layer-assigned order into FFmpeg's
        // 22.2 speaker order (front pair, centre, LFE, then the surrounding
        // and height pairs in its published sequence).
        // Gotcha: The indices are positions in the working list, not mask bits,
        // and each swap changes what later swaps see.
        // In TS you'd write (pseudocode):
        // ```ts
        // [e2c[2], e2c[0]] = [e2c[0], e2c[2]]; // and eight more swaps
        // ```
        e2c.swap(2, 0);
        e2c.swap(2, 1);
        e2c.swap(6, 2);
        e2c.swap(4, 3);
        e2c.swap(6, 4);
        e2c.swap(7, 6);
        e2c.swap(9, 8);
        e2c.swap(11, 10);
        e2c.swap(12, 11);
    } else {
        // What: `loop` runs the bubble-sort passes below until a pass makes no swap.
        // Why: Sorting by `av_position` puts FL before FR before FC, which is
        // the WAV mask order; a short list (at most 24 channels) makes this
        // in-place comparison loop cheaper than allocating a key vector.
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) { ... }
        // ```
        loop {
            // What: `next_n` records the highest index where this pass swapped
            // two neighbours, or zero when the pass found nothing out of order.
            // Why: All records after `next_n` are already in place, so the next
            // pass can stop there; zero ends the sort.
            let mut next_n = 0;
            // What: `for k in 1..order_n` compares each record with its left neighbour `k - 1`.
            // Why: One ascending pass bubbles the largest mask bit to the end of the
            // active prefix.
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let k = 1; k < orderN; k++) { ... }
            // ```
            for k in 1..order_n {
                // What: `e2c[k - 1].av_position > e2c[k].av_position` compares two
                // speaker masks as numbers; masks with FL (bit 0) are smaller than
                // masks with FC (bit 2), and a combined FL|FR mask is 3.
                // Why: Ascending mask order is FFmpeg's output order for every
                // non-22.2 layout; for example 5.1 masks 3, 4, 8 and 48 sort to
                // FL|FR, FC, LFE, BL|BR.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (e2c[k - 1].av_position > e2c[k].av_position) { ... }
                // ```
                if e2c[k - 1].av_position > e2c[k].av_position {
                    // What: `e2c.swap(k - 1, k)` exchanges the out-of-order neighbours.
                    // Why: Moving the smaller mask left is one bubble-sort step,
                    // and remembering `next_n = k` shrinks the next pass.
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // [e2c[k - 1], e2c[k]] = [e2c[k], e2c[k - 1]];
                    // ```
                    e2c.swap(k - 1, k);
                    // What: `next_n = k` saves this swap position as the new active end.
                    // Why: Entries at or after `k` after this pass cannot need another
                    // comparison in the next pass.
                    next_n = k;
                }
            }
            // What: `order_n = next_n` narrows the next pass to the prefix before
            // the last swap.
            // Why: When no swap happened `next_n` is zero, which ends the loop.
            order_n = next_n;
            // What: `if order_n == 0 { break; }` ends the sort once a pass is clean.
            // Why: No swap means the active prefix is already sorted.
            // In TS you'd write (pseudocode):
            // ```ts
            // if (orderN === 0) break;
            // ```
            if order_n == 0 {
                break;
            }
        }
    }
    // What: `for k in 0..total` walks each consumed input row.
    // Why: Each row must now be rewritten in the sorted order so the caller's
    // `map` holds the output channel order it will map to loudspeakers.
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let k = 0; k < total; k++) { map[k] = { syn_ele: e2c[k].syn_ele, id: e2c[k].elem_id, pos: e2c[k].aac_position }; }
    // ```
    for k in 0..total {
        // What: `map[k] = Tag { ... }` puts a new row at slot `k`,
        // taking the element type, element id and original speaker position
        // from record `e2c[k]`.
        // Why: `e2c` holds extra fields only for sniffing; `Tag` keeps the three
        // values the rest of the decoder routes by.
        // In TS you'd write (pseudocode):
        // ```ts
        // map[k] = { syn_ele: e2c[k].syn_ele, id: e2c[k].elem_id, pos: e2c[k].aac_position };
        // ```
        map[k] = Tag {
            syn_ele: e2c[k].syn_ele,
            id: e2c[k].elem_id,
            pos: e2c[k].aac_position,
        };
    }
    // What: `return layout;` hands the accumulated channel-mask bits back
    // to the caller explicitly, with a semicolon.
    // Why: `OutputConfig::configure` stores this mask in `oc.mask`;
    // zero above meant the sniff failed and the map stayed in program order.
    // In TS you'd write (pseudocode):
    // ```ts
    // return layout;
    // ```
    return layout;
}
