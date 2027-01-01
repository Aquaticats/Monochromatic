//! Counting paired channels and assigning speaker mask bits per height layer.
//!
//! What:
//!     `CHANNEL_MAP` is a lookup table that orders the loudspeakers of each height layer
//!     (normal,
//!     top,
//!     bottom) and speaker group (front,
//!     side,
//!     back,
//!     LFE).
//!     `count_paired_channels` counts the channels in the next contiguous run of one group
//!     and rejects a run whose single channels cannot be paired into speakers.
//!     `assign_channels` walks that run and writes one `E2c` record per channel,
//!     filling in the speaker-mask bit from `CHANNEL_MAP`.
//!     `assign_pair` handles the common case of a CPE row or two SCE rows that share a pair of speakers,
//!     and `bit` turns a speaker index into its mask bit.
//! Why:
//!     A decoder has to know which physical loudspeaker each decoded channel drives.
//!     AAC numbers channels by element and only gives a speaker group,
//!     so this file applies FFmpeg's fixed assignment order to turn that group,
//!     the element order in the frame and the height layer into speaker bits such as FL and FR (bits 0 and 1).
//!     Keeping the same order as FFmpeg lets multichannel output match it sample for sample.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const CHANNEL_MAP: number[][][] = [/* layers × positions × slots */];
//! // function assignChannels(e2c, map, layout, layer, pos, current): void | "error"
//! // function countPairedChannels(map, pos, current): number
//! ```

/// What:
///     `BC`,
///     `BFC`,
///     `BFL`,
///     `BFR` and the other names imported here are speaker indices:
///     small numbers that name one loudspeaker,
///     used as bit positions in a channel mask.
///     `NONE` (-1) and `UNUSED` (0x400) are two different "no speaker" markers:
///     `NONE` means this position cannot supply a speaker,
///     while `UNUSED` means this slot in the table is skipped for this group.
///     `TYPE_CPE` and `TYPE_SCE` name a channel-pair element and a single-channel element,
///     and `Tag` is one row of the layout being assigned.
/// Why:
///     The assignment table is written with speaker names rather than raw bit numbers,
///     so a row like `[FC, FLC, FRC, FL, FR, NONE]` reads as speaker order.
///     `Tag` is the input row this module consumes one after another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { BC, BFC, BFL, BFR, BL, BR, FC, FL, FLC, FR, FRC, LFE, LFE2, NONE, POS_FRONT, POS_LFE, POS_SIDE, SL, SR, TBC, TBL, TBR, TC, TFC, TFL, TFR, TSL, TSR, TYPE_CPE, TYPE_SCE, Tag, UNUSED } from './layout.ts';
/// ```
use super::layout::{
    BC,
    BFC,
    BFL,
    BFR,
    BL,
    BR,
    FC,
    FL,
    FLC,
    FR,
    FRC,
    LFE,
    LFE2,
    NONE,
    POS_FRONT,
    POS_LFE,
    POS_SIDE,
    SL,
    SR,
    TBC,
    TBL,
    TBR,
    TC,
    TFC,
    TFL,
    TFR,
    TSL,
    TSR,
    TYPE_CPE,
    TYPE_SCE,
    Tag,
    UNUSED,
};

/// What:
///     `CHANNEL_MAP` is a three-layer,
///     four-position,
///     six-slot table of speaker indices.
///     The first index is the height layer (0 normal,
///     1 top,
///     2 bottom).
///     The second is the speaker group in the order `assign_channels` walks it
///     (0 front,
///     1 side,
///     2 back,
///     3 LFE).
///     Each six-entry row lists the speakers for that group in the order slots are used,
///     starting with a possible centre speaker,
///     then wide pair,
///     then main pair,
///     then surround/back pair,
///     and a trailing single speaker slot.
/// Why:
///     FFmpeg assigns a group's channels by this exact order;
///     for example the normal front row `[FC, FLC, FRC, FL, FR, NONE]` gives three front channels the order FC,
///     FL,
///     FR,
///     and four front channels the order FLC,
///     FRC,
///     FL,
///     FR.
///     The top and bottom rows use the same layout with `T`/`B` speaker names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const CHANNEL_MAP: readonly number[][][] = [
/// //   [[FC,FLC,FRC,FL,FR,NONE], [UNUSED,SL,SR,NONE,NONE,NONE], [UNUSED,SL,SR,BL,BR,BC], [LFE,LFE2,NONE,NONE,NONE,NONE]],
/// //   [[TFC,NONE,NONE,TFL,TFR,NONE], [UNUSED,TSL,TSR,NONE,NONE,TC], [UNUSED,NONE,NONE,TBL,TBR,TBC], [NONE,NONE,NONE,NONE,NONE,NONE]],
/// //   [[BFC,NONE,NONE,BFL,BFR,NONE], [NONE,NONE,NONE,NONE,NONE,NONE], [NONE,NONE,NONE,NONE,NONE,NONE], [NONE,NONE,NONE,NONE,NONE,NONE]],
/// // ];
/// ```
const CHANNEL_MAP: [[[i16; 6]; 4]; 3] = [
    [
        [FC, FLC, FRC, FL, FR, NONE],
        [UNUSED, SL, SR, NONE, NONE, NONE],
        [UNUSED, SL, SR, BL, BR, BC],
        [LFE, LFE2, NONE, NONE, NONE, NONE],
    ],
    [
        [TFC, NONE, NONE, TFL, TFR, NONE],
        [UNUSED, TSL, TSR, NONE, NONE, TC],
        [UNUSED, NONE, NONE, TBL, TBR, TBC],
        [NONE, NONE, NONE, NONE, NONE, NONE],
    ],
    [
        [BFC, NONE, NONE, BFL, BFR, NONE],
        [NONE, NONE, NONE, NONE, NONE, NONE],
        [NONE, NONE, NONE, NONE, NONE, NONE],
        [NONE, NONE, NONE, NONE, NONE, NONE],
    ],
];

/// What:
///     `LAYOUT_22POINT2` is the channel mask of the 22.2 speaker layout:
///     all 24 speaker bits (FL,
///     FR,
///     FC,
///     LFE,
///     BL,
///     BR,
///     FLC,
///     FRC,
///     BC,
///     SL,
///     SR,
///     TC,
///     TFL,
///     TFC,
///     TFR,
///     TBL,
///     TBC,
///     TBR,
///     LFE2,
///     TSL,
///     TSR,
///     BFC,
///     BFL,
///     BFR) set in a `u64`.
/// Why:
///     `sniff_channel_order` compares the accumulated mask with this exact value
///     to pick its fixed 22.2 reordering instead of ascending mask-bit sort.
///     `u64` holds bit positions up to 40 (BFR) without overflowing;
///     a `u32` would only reach bit 31 and `u16` much less.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const LAYOUT_22POINT2 = (1n << 0n) | (1n << 1n) | ... | (1n << 40n);
/// ```
pub(super) const LAYOUT_22POINT2: u64 = (1 << FL)
    | (1 << FR)
    | (1 << FC)
    | (1 << LFE)
    | (1 << BL)
    | (1 << BR)
    | (1 << FLC)
    | (1 << FRC)
    | (1 << BC)
    | (1 << SL)
    | (1 << SR)
    | (1 << TC)
    | (1 << TFL)
    | (1 << TFC)
    | (1 << TFR)
    | (1 << TBL)
    | (1 << TBC)
    | (1 << TBR)
    | (1u64 << LFE2)
    | (1u64 << TSL)
    | (1u64 << TSR)
    | (1u64 << BFC)
    | (1u64 << BFL)
    | (1u64 << BFR);

/// What:
///     `E2c` is one channel's assignment record:
///     `av_position` is the speaker-mask bit or pair of bits for this channel,
///     `syn_ele` is the element type (SCE,
///     CPE or LFE),
///     `elem_id` is the element's 4-bit tag from the stream,
///     and `aac_position` is the speaker group code (front,
///     side,
///     back or LFE) it came from.
/// Why:
///     `sniff_channel_order` keeps these records while it sorts channels into output order,
///     and `sniff_channel_order` copies the three tag fields back into `Tag` rows at the end.
///     `u64` for the mask holds any speaker bit up to BFR (bit 40);
///     the smaller `u32`/`u16` siblings would truncate high speaker bits,
///     and `i64` would be signed unnecessarily.
///     `u8` for the three element fields matches the bit widths AAC uses for type,
///     tag and position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type E2c = { av_position: bigint; syn_ele: number; elem_id: number; aac_position: number };
/// ```
#[derive(Clone, Copy)]
pub(super) struct E2c {
    /// What:
    ///     `av_position: u64` is a bit mask naming the speaker(s) this record drives:
    ///     one bit for an SCE or LFE channel and two bits (left OR right) for a CPE.
    ///     `u64` is needed because AAC 22.2 speakers reach bit 40 (BFR);
    ///     its siblings `u32` and `u16` are too narrow,
    ///     and `i64` would be signed for a bit mask.
    /// Why:
    ///     The sorter orders channels by this value,
    ///     so each record knows where it belongs.
    pub(super) av_position: u64,
    /// What:
    ///     `syn_ele: u8` is the syntax element type (SCE,
    ///     CPE,
    ///     CCE or LFE) that owns this channel.
    ///     Its siblings are `u16`/`u32`/`usize`,
    ///     but the wire field and table codes fit in `u8`.
    /// Why:
    ///     The final `Tag` row must say which element type the output channel came from.
    pub(super) syn_ele: u8,
    /// What:
    ///     `elem_id: u8` is the element's 4-bit tag from the bitstream (0 to 15).
    ///     The wider `u16`/`u32` siblings are unnecessary for a 4-bit field.
    /// Why:
    ///     Two elements of the same type (for example two CPEs in 5.1) are told apart by tag.
    pub(super) elem_id: u8,
    /// What:
    ///     `aac_position: u8` is the speaker-group code this row came from
    ///     (`POS_FRONT`,
    ///     `POS_SIDE`,
    ///     `POS_BACK` or `POS_LFE`).
    ///     A wider integer is unneeded for a value in the single digits.
    /// Why:
    ///     The original `Tag.pos` must be restored after sorting so later code knows the group.
    pub(super) aac_position: u8,
}

/// What:
///     `E2C_ZERO` is an all-zero `E2c` record used to pre-fill the working array.
/// Why:
///     `vec![E2C_ZERO; ...]` needs one cheap `Copy` value to repeat,
///     and slots beyond the channels actually assigned are never read after sorting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const E2C_ZERO: E2c = { av_position: 0n, syn_ele: 0, elem_id: 0, aac_position: 0 };
/// ```
pub(super) const E2C_ZERO: E2c = E2c {
    av_position: 0,
    syn_ele: 0,
    elem_id: 0,
    aac_position: 0,
};

/// What:
///     `bit(ch)` turns one speaker index into its single-bit mask in a `u64`,
///     for example `bit(FL)` is 1,
///     `bit(FR)` is 2 and `bit(FC)` is 4.
///     A negative index (the `NONE` sentinel -1) returns `u64::MAX`,
///     all bits set.
/// Why:
///     Every mask built here needs the speaker bit,
///     and the sentinel result lets callers skip OR-ing "no speaker" into the layout mask (`if mask != u64::MAX`).
///     `u64` matches `E2c.av_position` and holds bit 40 of 22.2.
///     The sibling `u32` would truncate high bits;
///     `i64` is signed and not needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // function bit(ch: number): bigint { return ch < 0 ? 0xFFFFFFFFFFFFFFFFn : 1n << BigInt(ch); }
/// ```
fn bit(ch: i16) -> u64 {
    // What: `if ch < 0` tests the negative sentinel `NONE` (-1).
    // Why: A missing speaker has no bit position; returning the all-ones mask marks it clearly.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ch < 0) return 0xFFFFFFFFFFFFFFFFn;
    // ```
    if ch < 0 {
        // What: `return u64::MAX` is the all-ones `u64` sentinel.
        // Why: Callers compare against it before merging a bit into the layout.
        // In TS you'd write (pseudocode):
        // ```ts
        // return 0xFFFFFFFFFFFFFFFFn;
        // ```
        return u64::MAX;
    } else {
        // What: `1u64 << ch` shifts the number 1 left by the speaker index,
        // giving the speaker's mask bit (FL=0 -> 1, FR=1 -> 2, FC=2 -> 4).
        // Why: Channel masks are bit sets, and OR-ing bits of all channels gives the layout mask.
        // Gotcha: `ch` is an `i16` and Rust accepts the shift because the value is non-negative here;
        // a negative value would not compile into a valid shift, which is why the branch above exists.
        // In TS you'd write (pseudocode):
        // ```ts
        // return 1n << BigInt(ch);
        // ```
        return 1u64 << ch;
    }
}

/// What:
///     `count_paired_channels(map, pos, current)` scans rows of `map` starting at `current`
///     while their `pos` equals the given group,
///     and counts the channels in that run:
///     two per CPE row and one per SCE or LFE row.
///     It returns the count,
///     or -1 when the single channels and pairs cannot be arranged into stereo pairs for this group.
/// Why:
///     `assign_channels` needs the channel count before it can hand out speaker slots,
///     and an unpaired run (for example one SCE followed by a CPE in the back group)
///     must abandon the whole sniff rather than guess a speaker.
///     The `i32` return can hold the -1 sentinel as well as counts up to 6;
///     its `usize` sibling could not represent -1 without a separate Result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // function countPairedChannels(map: Tag[], pos: number, current: number): number {
/// //   let n = 0, firstCpe = false, sceParity = false;
/// //   for (const row of map.slice(current)) {
/// //     if (row.pos !== pos) break;
/// //     if (row.syn_ele === TYPE_CPE) {
/// //       if (sceParity) { if (pos === POS_FRONT && !firstCpe) sceParity = false; else return -1; }
/// //       n += 2; firstCpe = true;
/// //     } else { n += 1; sceParity = pos !== POS_LFE ? !sceParity : sceParity; }
/// //   }
/// //   return sceParity && pos === POS_FRONT && firstCpe ? -1 : n;
/// // }
/// ```
fn count_paired_channels(
    map: &[Tag],
    pos: u8,
    current: usize,
) -> i32 {
    // What: `n` counts channels in the run; `first_cpe` records whether a CPE has been
    // seen yet; `sce_parity` flips each time an SCE appears in a non-LFE group,
    // so an unpaired SCE shows as true.
    // Why: These three pieces of state are what decide whether the run can become stereo pairs.
    // Gotcha: The tuple `(0i32, false, false)` is a destructuring `let` binding three fresh `mut` variables.
    // In TS you'd write (pseudocode):
    // ```ts
    // let n = 0; let firstCpe = false; let sceParity = false;
    // ```
    let (mut n, mut first_cpe, mut sce_parity) = (0i32, false, false);
    // What: `for row in &map[current..]` walks the layout rows from `current` onward
    // without copying; `&map[current..]` borrows a slice of the list.
    // Why: The run belonging to `pos` is contiguous, and the first row of another group ends it.
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const row of map.slice(current)) { ... }
    // ```
    for row in &map[current..] {
        // What: `if row.pos != pos { break; }` stops at the first row of a different speaker group.
        // Why: A group's rows must be contiguous in the layout map this walker received.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (row.pos !== pos) break;
        // ```
        if row.pos != pos {
            break;
        }
        // What: `if row.syn_ele == TYPE_CPE` checks for a channel pair row,
        // which contributes two channels and occupies both speakers of a pair.
        // Why: CPE rows and single-channel rows follow different pairing rules below.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (row.syn_ele === TYPE_CPE) { ... } else { ... }
        // ```
        if row.syn_ele == TYPE_CPE {
            // What: `if sce_parity` checks whether a single channel is still waiting for a partner.
            // Why: A CPE cannot follow an unpaired SCE except in the front group's leading centre slot.
            // In TS you'd write (pseudocode):
            // ```ts
            // if (sceParity) { ... }
            // ```
            if sce_parity {
                // What: `if pos == POS_FRONT && !first_cpe` allows exactly one leading SCE
                // before any CPE in the front group, which is the centre speaker FC.
                // Why: Front layouts such as mono-plus-pair are SCE then CPE; other groups have no such slot.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (pos === POS_FRONT && !firstCpe) { sceParity = false; } else { return -1; }
                // ```
                if pos == POS_FRONT && !first_cpe {
                    // What: `sce_parity = false` absorbs the leading front SCE into the allowed centre slot.
                    // Why: The following CPE is not blocked by that centre channel any more.
                    sce_parity = false;
                } else {
                    // What: `return -1` reports that this group cannot be paired.
                    // Why: FFmpeg treats that layout as unsniffable, and `sniff_channel_order` returns mask 0.
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return -1;
                    // ```
                    return -1;
                }
            }
            // What: `n += 2` counts both channels of the CPE.
            // Why: Each channel needs its own speaker record later.
            // In TS you'd write (pseudocode):
            // ```ts
            // n += 2;
            // ```
            n += 2;
            // What: `first_cpe = true` remembers that a CPE has now appeared.
            // Why: That changes whether a later CPE may consume a leading front SCE.
            first_cpe = true;
        } else {
            // What: `n += 1` counts a single-channel element (SCE or LFE) as one channel.
            // Why: A single element occupies one speaker slot, not a pair.
            // In TS you'd write (pseudocode):
            // ```ts
            // n += 1;
            // ```
            n += 1;
            // What: `sce_parity ^= pos != POS_LFE` toggles the unpaired-single flag for
            // every SCE or back/centre channel, but never for LFE.
            // Why: SCEs in front/side/back must come in pairs except for the leading front centre;
            // LFE channels are independent single channels and may appear once or twice.
            // Gotcha: `^=` is bitwise exclusive-or assignment on a bool; it flips the flag.
            // In TS you'd write (pseudocode):
            // ```ts
            // if (pos !== POS_LFE) sceParity = !sceParity;
            // ```
            sce_parity ^= pos != POS_LFE;
        }
    }
    // What: `if sce_parity && pos == POS_FRONT && first_cpe` rejects a trailing single
    // front channel left after a CPE.
    // Why: A lone front SCE after the front pair has no centre or wide slot to take.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (sceParity && pos === POS_FRONT && firstCpe) return -1;
    // ```
    if sce_parity && pos == POS_FRONT && first_cpe {
        // What: `return -1` returns the unpaired-layout sentinel.
        // Why: `assign_channels` turns this into `Err(())` and `sniff_channel_order` returns 0.
        return -1;
    }
    // What: `return n;` hands the channel count to `assign_channels`.
    // Why: With a valid count the caller can choose speaker slots from `CHANNEL_MAP`.
    // In TS you'd write (pseudocode):
    // ```ts
    // return n;
    // ```
    return n;
}

/// What:
///     `assign_pair(e2c, map, off, left, right, pos, layout)` writes speaker records for
///     the next stereo pair at row `off`:
///     one CPE row becomes one record holding both speaker bits `left | right`,
///     while two SCE rows become two records,
///     the first on `left` and the second on `right`.
///     It returns how many input rows it consumed (1 for a CPE,
///     2 for two SCEs).
/// Why:
///     The same speaker pair slot must accept either a paired element or two single elements;
///     this function keeps the two shapes in one place.
///     The `usize` return counts rows consumed in a list index,
///     so it matches slice indexing;
///     its sibling `u8` would need casts at every `off + 1` and loop update.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // function assignPair(e2c, map, off, left, right, pos, layout): number {
/// //   if (map[off].syn_ele === TYPE_CPE) { e2c[off] = { av_position: left | right, syn_ele: TYPE_CPE, elem_id: map[off].id, aac_position: pos }; if (e2c[off].av_position !== MAX) layout.mask |= e2c[off].av_position; return 1; }
/// //   e2c[off] = { av_position: left, syn_ele: TYPE_SCE, elem_id: map[off].id, aac_position: pos };
/// //   e2c[off + 1] = { av_position: right, syn_ele: TYPE_SCE, elem_id: map[off + 1].id, aac_position: pos };
/// //   if (left !== MAX) layout.mask |= left; if (right !== MAX) layout.mask |= right; return 2;
/// // }
/// ```
fn assign_pair(
    e2c: &mut [E2c],
    map: &[Tag],
    off: usize,
    left: u64,
    right: u64,
    pos: u8,
    layout: &mut u64,
) -> usize {
    // What: `if map[off].syn_ele == TYPE_CPE` tests whether the next row is one channel-pair element.
    // Why: A CPE carries both left and right channels in one row and consumes one row of `map`.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (map[off].syn_ele === TYPE_CPE) { ... } else { ... }
    // ```
    if map[off].syn_ele == TYPE_CPE {
        // What: `e2c[off] = E2c { ... }` fills the record for the pair:
        // `av_position: left | right` ORs the two speaker bits into one mask,
        // `syn_ele` is TYPE_CPE, `elem_id` comes from the row and `aac_position` is the group.
        // Why: Later the sorter treats this record as one stereo row whose channels are split
        // by the element's sub-channel 0 and 1.
        // In TS you'd write (pseudocode):
        // ```ts
        // e2c[off] = { av_position: left | right, syn_ele: TYPE_CPE, elem_id: map[off].id, aac_position: pos };
        // ```
        e2c[off] = E2c {
            av_position: left | right,
            syn_ele: TYPE_CPE,
            elem_id: map[off].id,
            aac_position: pos,
        };
        // What: `if e2c[off].av_position != u64::MAX` guards the layout OR against
        // the all-ones sentinel from `bit(NONE)`.
        // Why: Sentinel bits must not pollute the channel mask.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (e2c[off].av_position !== MAX) layout |= e2c[off].av_position;
        // ```
        if e2c[off].av_position != u64::MAX {
            // What: `*layout |= ...` ORs the pair's bits into the accumulated layout mask
            // through the mutable pointer; `*` is needed to write through `&mut u64`.
            // Why: The caller accumulates every speaker position for the final mask.
            // Gotcha: `*layout` dereferences a mutable reference, which TS has no direct equivalent for.
            // In TS you'd write (pseudocode):
            // ```ts
            // layout |= e2c[off].av_position;
            // ```
            *layout |= e2c[off].av_position;
        }
        // What: `return 1;` reports one input row consumed.
        // Why: The caller advances `off` by the returned count to reach the next pair.
        return 1;
    } else {
        // What: `e2c[off]` and `e2c[off + 1]` are two separate SCE records,
        // the first driving the left speaker (`av_position: left`) and the second the right.
        // Why: Two single-channel elements in sequence occupy a stereo pair; each gets its own tag.
        // In TS you'd write (pseudocode):
        // ```ts
        // e2c[off] = { av_position: left, syn_ele: TYPE_SCE, elem_id: map[off].id, aac_position: pos };
        // e2c[off + 1] = { av_position: right, syn_ele: TYPE_SCE, elem_id: map[off + 1].id, aac_position: pos };
        // ```
        e2c[off] = E2c {
            av_position: left,
            syn_ele: TYPE_SCE,
            elem_id: map[off].id,
            aac_position: pos,
        };
        e2c[off + 1] = E2c {
            av_position: right,
            syn_ele: TYPE_SCE,
            elem_id: map[off + 1].id,
            aac_position: pos,
        };
        // What: `if left != u64::MAX` and `if right != u64::MAX` add each real speaker bit
        // to the layout mask, skipping the sentinel.
        // Why: A single-channel slot can have no speaker on one side, and the mask must only name real ones.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (left !== MAX) layout |= left; if (right !== MAX) layout |= right;
        // ```
        if left != u64::MAX {
            *layout |= left;
        }
        if right != u64::MAX {
            *layout |= right;
        }
        // What: `return 2;` reports that two SCE input rows were consumed.
        // Why: The caller must skip both rows to reach the next pair.
        return 2;
    }
}

/// What:
///     `assign_channels` processes the contiguous rows of `map` that belong to one height
///     layer and one speaker group (`pos`),
///     starting at `current`.
///     It writes each channel's speaker mask bit into `e2c`,
///     ORs the bits into `layout`,
///     and advances `current` past the rows it consumed.
///     It returns `Err(())` when the group cannot be paired or has no speaker slot for its channel count,
///     matching FFmpeg's -1 "cannot sniff" answer.
/// Why:
///     `sniff_channel_order` calls this once per group per layer to fill its working list;
///     for example the 5.1 front run SCE,
///     CPE has three channels,
///     so it takes FC,
///     FL and FR.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // function assignChannels(e2c, map, layout, layer, pos, current): "ok" | "error" {
/// //   let i = current; let nb = countPairedChannels(map, pos, i);
/// //   if (nb < 0 || nb > 5) return "error";
/// //   const cm = CHANNEL_MAP[layer][pos - 1];
/// //   if (pos === POS_LFE) { for (j = 0; nb > 0; nb--, i++, j++) { if (cm[j] === NONE) return "error"; e2c[i] = record(map[i], bit(cm[j]), pos); layout |= e2c[i].av_position; } current = i; return "ok"; }
/// //   while (nb % 2 === 1) { if (cm[0] === NONE) return "error"; if (cm[0] === UNUSED) break; e2c[i] = record(map[i], bit(cm[0]), pos); i++; nb--; }
/// //   let j = pos !== POS_SIDE && nb <= 3 ? 3 : 1;
/// //   while (nb >= 2) { if (cm[j] === NONE || cm[j + 1] === NONE) return "error"; i += assignPair(e2c, map, i, bit(cm[j]), bit(cm[j + 1]), pos, layout); j += 2; nb -= 2; }
/// //   while (nb % 2 === 1) { if (cm[5] === NONE) return "error"; e2c[i] = record(map[i], bit(cm[5]), pos); i++; nb--; }
/// //   if (nb !== 0) return "error"; current = i; return "ok";
/// // }
/// ```
///
/// Returns `Err(())` for FFmpeg's "-1" (layout cannot be sniffed).
pub(super) fn assign_channels(
    e2c: &mut [E2c],
    map: &[Tag],
    layout: &mut u64,
    layer: usize,
    pos: u8,
    current: &mut usize,
) -> Result<(), ()> {
    // What: `i` is a local copy of the next row index, and `nb` is the channel count
    // that `count_paired_channels` finds for this group.
    // Why: The function mutates `i` locally and writes it back to `*current` only on success,
    // so a failed group leaves the caller's position untouched.
    // In TS you'd write (pseudocode):
    // ```ts
    // let i = current; let nb = countPairedChannels(map, pos, i);
    // ```
    let mut i = *current;
    let mut nb = count_paired_channels(map, pos, i);
    // What: `if !(0..=5).contains(&nb)` checks the count is a valid channel group size
    // between zero and five inclusive; -1 from `count_paired_channels` fails here too.
    // Why: `CHANNEL_MAP` has only five usable speaker slots beside a trailing slot,
    // and -1 is the unpaired-layout sentinel; either means the layout cannot be sniffed.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!(nb >= 0 && nb <= 5)) return "error";
    // ```
    if !(0..=5).contains(&nb) {
        // What: `return Err(())` reports the failed sniff to `sniff_channel_order`.
        // Why: The caller must return mask zero and keep the program's own channel order.
        return Err(());
    }
    // What: `cm` borrows the six-slot speaker row for this height layer and group:
    // `pos - 1` maps front=1 to index 0, side=2 to 1, back=3 to 2 and LFE=4 to 3.
    // Why: Each position code has its own speaker order in `CHANNEL_MAP`.
    // Gotcha: `&CHANNEL_MAP[layer][...]` borrows a fixed-size array from the constant table.
    // In TS you'd write (pseudocode):
    // ```ts
    // const cm = CHANNEL_MAP[layer][pos - 1];
    // ```
    let cm = &CHANNEL_MAP[layer][(pos - 1) as usize];
    // What: `if pos == POS_LFE` handles the low-frequency group separately.
    // Why: LFE channels are independent single speakers (LFE then LFE2), not stereo pairs.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pos === POS_LFE) { ... }
    // ```
    if pos == POS_LFE {
        // What: `let mut j = 0;` starts at the first LFE speaker slot.
        // Why: LFE channels use slots 0 and 1 (LFE, LFE2) in order.
        let mut j = 0;
        // What: `while nb > 0` walks each counted LFE channel, writing one record per turn.
        // Why: Each LFE channel gets its own speaker bit from the LFE row.
        // In TS you'd write (pseudocode):
        // ```ts
        // while (nb > 0) { ... }
        // ```
        while nb > 0 {
            // What: `if cm[j] == NONE` checks that this LFE slot actually exists in this layer.
            // Why: Top and bottom LFE rows are all NONE; extra LFEs there make the layout unsniffable.
            // In TS you'd write (pseudocode):
            // ```ts
            // if (cm[j] === NONE) return "error";
            // ```
            if cm[j] == NONE {
                // What: `return Err(())` fails the group.
                // Why: No speaker exists for this LFE channel, so the whole sniff must fall back.
                return Err(());
            }
            // What: `e2c[i] = E2c { ... }` writes one record whose speaker mask is `bit(cm[j])`,
            // copying element type and tag from `map[i]` and saving the group code `pos`.
            // Why: `sniff_channel_order` needs one record per LFE channel in the same form as other channels.
            // In TS you'd write (pseudocode):
            // ```ts
            // e2c[i] = { av_position: bit(cm[j]), syn_ele: map[i].syn_ele, elem_id: map[i].id, aac_position: pos };
            // ```
            e2c[i] = E2c {
                av_position: bit(cm[j]),
                syn_ele: map[i].syn_ele,
                elem_id: map[i].id,
                aac_position: pos,
            };
            // What: `*layout |= e2c[i].av_position` adds this LFE speaker bit to the mask.
            // Why: The final mask must include every speaker the layout uses.
            // In TS you'd write (pseudocode):
            // ```ts
            // layout |= e2c[i].av_position;
            // ```
            *layout |= e2c[i].av_position;
            // What: `i += 1; j += 1; nb -= 1;` advances to the next input row,
            // the next LFE speaker slot and the remaining channel count.
            // Why: Each LFE channel consumes one of each.
            // In TS you'd write (pseudocode):
            // ```ts
            // i++; j++; nb--;
            // ```
            i += 1;
            j += 1;
            nb -= 1;
        }
        // What: `*current = i` writes the advanced row index back through the mutable reference.
        // Why: The next speaker group starts at the row after all LFE rows.
        // Gotcha: `*current` writes through the `&mut usize` pointer.
        // In TS you'd write (pseudocode):
        // ```ts
        // current = i;
        // ```
        *current = i;
        // What: `return Ok(())` reports that the LFE group was assigned.
        // Why: `sniff_channel_order` moves on to the next group.
        // In TS you'd write (pseudocode):
        // ```ts
        // return "ok";
        // ```
        return Ok(());
    }
    // What: `while nb & 1 == 1` handles an odd channel count by placing the first
    // channel in slot `cm[0]` (centre FC for front, mark UNUSED for side/back).
    // Why: In AAC a centre channel comes first when the count is odd;
    // `& 1 == 1` tests whether the count is odd.
    // In TS you'd write (pseudocode):
    // ```ts
    // while (nb % 2 === 1) { ... }
    // ```
    while nb & 1 == 1 {
        // What: `if cm[0] == NONE` checks whether slot zero has no speaker at all.
        // Why: A group that needs a centre speaker but has none cannot be assigned.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (cm[0] === NONE) return "error";
        // ```
        if cm[0] == NONE {
            // What: `return Err(())` fails the group.
            // Why: FFmpeg refuses such a layout.
            return Err(());
        }
        // What: `if cm[0] == UNUSED { break; }` leaves the odd channel for the trailing
        // single slot instead of using slot zero.
        // Why: Side and back rows start with UNUSED; their odd channel (if any) belongs at
        // the end of the row (cm[5]) after the pairs, for example BC in a five-channel back group.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (cm[0] === UNUSED) break;
        // ```
        if cm[0] == UNUSED {
            break;
        }
        // What: `e2c[i] = E2c { ... }` gives this first odd channel the speaker bit `bit(cm[0])`.
        // Why: For a three-channel front group this is FC (bit 2).
        // In TS you'd write (pseudocode):
        // ```ts
        // e2c[i] = { av_position: bit(cm[0]), syn_ele: map[i].syn_ele, elem_id: map[i].id, aac_position: pos };
        // ```
        e2c[i] = E2c {
            av_position: bit(cm[0]),
            syn_ele: map[i].syn_ele,
            elem_id: map[i].id,
            aac_position: pos,
        };
        // What: `*layout |= e2c[i].av_position` merges the centre bit into the layout mask.
        // Why: The layout mask must record every speaker, including the centre channel.
        // In TS you'd write (pseudocode):
        // ```ts
        // layout |= e2c[i].av_position;
        // ```
        *layout |= e2c[i].av_position;
        // What: `i += 1; nb -= 1;` consumes one input row and one channel.
        // Why: The remaining count becomes even for the pair loop below.
        // In TS you'd write (pseudocode):
        // ```ts
        // i++; nb--;
        // ```
        i += 1;
        nb -= 1;
    }
    // What: `j` picks the starting slot for stereo pairs:
    // slot 3 (FL/FR) when the remaining count is at most three and this is not the side group,
    // otherwise slot 1 (the wide or side pair).
    // Why: Two or three front/back channels use the main FL/FR pair;
    // four or five front channels use FLC/FRC first then FL/FR;
    // the side row starts at slot 1 because slot 0 is UNUSED.
    // In TS you'd write (pseudocode):
    // ```ts
    // let j = pos !== POS_SIDE && nb <= 3 ? 3 : 1;
    // ```
    let mut j = if pos != POS_SIDE && nb <= 3 { 3 } else { 1 };
    // What: `while nb >= 2` assigns stereo pairs, two channels at a time.
    // Why: `assign_pair` writes either one CPE record or two SCE records and
    // consumes one or two input rows.
    // In TS you'd write (pseudocode):
    // ```ts
    // while (nb >= 2) { ... }
    // ```
    while nb >= 2 {
        // What: `if cm[j] == NONE || cm[j + 1] == NONE` checks both speaker slots exist.
        // Why: A pair needs two speakers; a missing slot (for example in the top layer) fails the group.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (cm[j] === NONE || cm[j + 1] === NONE) return "error";
        // ```
        if cm[j] == NONE || cm[j + 1] == NONE {
            // What: `return Err(())` fails the layout sniff.
            // Why: The caller must fall back to the program's own order.
            return Err(());
        }
        // What: `assign_pair(e2c, map, i, bit(cm[j]), bit(cm[j + 1]), pos, layout)`
        // writes the records for the left and right speaker bits and returns the rows consumed.
        // `&mut e2c` and `layout` lend the buffers so the helper fills them in place.
        // Why: The pair can be one CPE row or two SCE rows; `assign_pair` handles both.
        // In TS you'd write (pseudocode):
        // ```ts
        // i += assignPair(e2c, map, i, bit(cm[j]), bit(cm[j + 1]), pos, layout);
        // ```
        i += assign_pair(e2c, map, i, bit(cm[j]), bit(cm[j + 1]), pos, layout);
        // What: `j += 2; nb -= 2;` moves to the next pair of speaker slots and
        // removes two channels from the count.
        // Why: Each loop iteration consumes one pair.
        // In TS you'd write (pseudocode):
        // ```ts
        // j += 2; nb -= 2;
        // ```
        j += 2;
        nb -= 2;
    }
    // What: `while nb & 1 == 1` handles a channel left over after the pairs (an odd count
    // such as five back channels), assigning it the trailing speaker slot `cm[5]` (BC for back).
    // Why: The leftover single channel has no pair partner and must take the group's last slot.
    // In TS you'd write (pseudocode):
    // ```ts
    // while (nb % 2 === 1) { ... }
    // ```
    while nb & 1 == 1 {
        // What: `if cm[5] == NONE` checks whether the trailing slot has a speaker.
        // Why: Front and side rows end with NONE, so an odd leftover there fails;
        // back rows end with BC, which accepts the fifth back channel.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (cm[5] === NONE) return "error";
        // ```
        if cm[5] == NONE {
            // What: `return Err(())` fails the group.
            // Why: No speaker slot can hold this channel.
            return Err(());
        }
        // What: `e2c[i] = E2c { ... }` writes the leftover channel's record with speaker bit `bit(cm[5])`.
        // Why: It is one single-channel element using the trailing speaker.
        // In TS you'd write (pseudocode):
        // ```ts
        // e2c[i] = { av_position: bit(cm[5]), syn_ele: map[i].syn_ele, elem_id: map[i].id, aac_position: pos };
        // ```
        e2c[i] = E2c {
            av_position: bit(cm[5]),
            syn_ele: map[i].syn_ele,
            elem_id: map[i].id,
            aac_position: pos,
        };
        // What: `*layout |= e2c[i].av_position` adds that speaker bit to the layout mask.
        // Why: The trailing speaker is part of the layout.
        // In TS you'd write (pseudocode):
        // ```ts
        // layout |= e2c[i].av_position;
        // ```
        *layout |= e2c[i].av_position;
        // What: `i += 1; nb -= 1;` advances one row and consumes the last channel.
        // Why: The count should now be zero.
        // In TS you'd write (pseudocode):
        // ```ts
        // i++; nb--;
        // ```
        i += 1;
        nb -= 1;
    }
    // What: `if nb != 0` is a defensive check that the pair and single loops consumed
    // every counted channel.
    // Why: A non-zero remainder means the assignment logic could not place the group evenly.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (nb !== 0) return "error";
    // ```
    if nb != 0 {
        // What: `return Err(())` refuses the layout.
        // Why: A partially assigned group would misplace speakers.
        return Err(());
    }
    // What: `*current = i` commits the advanced input row index.
    // Why: The next group starts after the rows this call consumed.
    *current = i;
    // What: `return Ok(())` reports a fully assigned group.
    // Why: `sniff_channel_order` continues with the next speaker group.
    // In TS you'd write (pseudocode):
    // ```ts
    // return "ok";
    // ```
    return Ok(());
}
