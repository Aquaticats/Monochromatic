//! What:
//!     The per-channel `ics_info` record of ISO/IEC 14496-3 section 4.4.2.1:
//!     which window sequence one channel's transform uses,
//!     whether its window is a sine or a Kaiser-Bessel-derived (KBD) shape,
//!     how many scalefactor bands it carries,
//!     and how eight short windows are grouped to share scale factors.
//!     A window sequence is the block plan:
//!     one long 1024-sample window
//!     (`OnlyLong`),
//!     a long-start transition to short windows,
//!     eight 128-sample short windows (`EightShort`),
//!     or a long-stop transition back to a long window.
//! Why:
//!     The decoder must know the window shape and grouping before it can read
//!     scale factors or apply the inverse transform,
//!     and a wrong grouping puts a scale factor on the wrong short window.
//!     The parser is test-only here because the shipping channel parser reads the same fields in its own stream loop,
//!     while these tests check the rule in isolation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! interface IcsInfo {
//!   windowSequence: WindowSequence;
//!   windowShapeKbd: boolean;
//!   maxSfb: number;
//!   numWindows: number;
//!   numWindowGroups: number;
//!   windowGroupLength: number[];
//!   numSwb: number;
//! }
//! ```

/// What:
///     `use crate::{Error, Result}` imports this crate's error enum and its short result alias for the test-only parser.
/// Why:
///      A predictor bit in a non-LC stream must return the typed Unsupported error,
/// not panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Error, Result } from './error.ts';
/// ```
#[cfg(test)]
use crate::{
    Error,
    Result,
};

/// What:
///     `BitReader` is this crate's MSB-first bit reader,
/// the stream cursor the parser pulls fields from.
/// Why:
///      The parser reads fields of 1 to 7 bits,
/// and the reader tracks the bit position and rejects the end of data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BitReader } from './bits.ts';
/// ```
#[cfg(test)]
use crate::bits::BitReader;
/// What:
///     `swb_offsets` selects the scalefactor-band table for a sampling-frequency index and window type.
/// Why:
///      `num_swb` must equal the number of bands in the row the rest of the decoder will use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { swbOffsets } from './swb.ts';
/// ```
#[cfg(test)]
use crate::swb::swb_offsets;

/// What:
///     `WindowSequence` names the four block layouts an AAC channel can signal for one frame,
///     from a single long window through a start or stop transition to eight short windows.
///     `#[derive(Debug, Clone, Copy, PartialEq, Eq)]` gives printing,
///     free copying
///     and equality so a value can be stored and compared without a manual impl;
///     its sibling a plain struct with a number would allow values the standard forbids.
/// Why:
///     The inverse transform and the overlap rule depend on which sequence came
///     before and after this frame,
///     so the sequence is passed around as one named variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WindowSequence = 'onlyLong' | 'longStart' | 'eightShort' | 'longStop';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowSequence {
    /// What:
    ///     `OnlyLong` is the two-bit value 0,
    /// one 1024-sample window with no short windows.
    /// Why:
    ///      Ordinary steady music uses this layout for almost every frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'onlyLong'
    /// ```
    OnlyLong,
    /// What:
    ///     `LongStart` is value 1,
    /// a long window that fades into short-window overlap for the next frame.
    /// Why:
    ///      A transient ahead uses a start window so the next frame can switch to short windows without a click.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'longStart'
    /// ```
    LongStart,
    /// What:
    ///     `EightShort` is value 2,
    /// eight 128-sample short windows whose scale factors may be grouped.
    /// Why:
    ///      A sharp attack is better confined in time by short windows than smeared over one long window.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'eightShort'
    /// ```
    EightShort,
    /// What:
    ///     `LongStop` is value 3,
    /// a long window that receives the fading tail of short windows.
    /// Why:
    ///      It returns the overlap from eight short windows to the next long window without a discontinuity.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'longStop'
    /// ```
    LongStop,
}

/// What:
///     The two helpers the parser and tests call on a `WindowSequence`.
/// Why:
///     Turning the two raw bits into the enum and asking whether the layout is
///     short keep those decisions in one place instead of at each call site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isShort(sequence: WindowSequence): boolean;
/// ```
impl WindowSequence {
    /// What:
    ///     `from_bits(v)` maps the two-bit stream value to its sequence:
    ///     0 is long,
    ///     1 long start,
    ///     2 eight short and 3 long stop.
    ///     `v: u32` matches the width `read_bits(2)` returns;
    ///     its sibling `u8` would need a narrowing cast at the call.
    /// Why:
    ///     A mismatch between bit value and block layout would apply the wrong transform to the whole frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fromBits(v: number): WindowSequence { /* 0,1,2,3 */ }
    /// ```
    #[cfg(test)]
    fn from_bits(v: u32) -> Self {
        // What:     A `match` on the two-bit value returns the sequence; `_` covers value 3 and anything else as long stop.
        // Why:      The four values are the complete two-bit field, and the parser only passes two bits.
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (v) { case 0: return 'onlyLong'; /* ... */ }
        // ```
        match v {
            0 => return Self::OnlyLong,
            1 => return Self::LongStart,
            2 => return Self::EightShort,
            _ => return Self::LongStop,
        }
    }

    /// What:
    ///     `is_short(self)` is `true` only for `EightShort`.
    ///     `self` is copied because the enum is `Copy`,
    ///     so the check does not consume the caller's value.
    /// Why:
    ///     Short windows have different field widths,
    ///     a different band table and a grouping field,
    ///     so callers branch on this one question.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function isShort(self: WindowSequence): boolean { return self === 'eightShort'; }
    /// ```
    #[cfg(test)]
    pub fn is_short(self) -> bool {
        // What:     `self == Self::EightShort` compares two variants; `PartialEq` comes from the derive above.
        // Why:      Only the eight-short layout is short; the transitions are long windows.
        // In TS you'd write (pseudocode):
        // ```ts
        // return self === 'eightShort';
        // ```
        return self == Self::EightShort;
    }
}

/// What:
///     The parsed `ics_info` fields plus the grouping the parser derived for one channel:
///     the window sequence,
///     shape,
///     band count,
///     window count and short-window group lengths.
///     `#[derive(Debug, Clone)]` prints and deep-copies the record because the
///     `Vec` of group lengths is owned and tests inspect it;
///     its sibling `Copy` cannot apply to a `Vec`.
/// Why:
///     One value carries every per-frame channel setting the spectral and synthesis stages read,
///     so they do not re-read the bitstream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IcsInfo = {
///   windowSequence: WindowSequence;
///   windowShapeKbd: boolean;
///   maxSfb: number;
///   numWindows: number;
///   numWindowGroups: number;
///   windowGroupLength: number[];
///   numSwb: number;
/// };
/// ```
#[derive(Debug, Clone)]
pub struct IcsInfo {
    /// What:
    ///     `window_sequence` is the block layout this frame signalled.
    /// Why:
    ///      The synthesis stage selects long or short transforms and overlap shapes from it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// windowSequence: WindowSequence
    /// ```
    pub window_sequence: WindowSequence,
    /// Window shape for this block:
    /// false = sine,
    /// true = KBD.
    /// What:
    ///     `window_shape_kbd` picks the window curve:
    /// `false` is the sine window and `true` is the Kaiser-Bessel-derived window,
    /// which fades slightly differently.
    /// Why:
    ///      Encoder and decoder must use the same curve or the overlap adds two mismatched shapes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// windowShapeKbd: boolean
    /// ```
    pub window_shape_kbd: bool,
    /// What:
    ///     `max_sfb` is the number of scalefactor bands the bitstream actually codes,
    /// from 0 up to `num_swb`.
    /// Why:
    ///      Bands above this count are zero,
    /// so the spectral decoder stops reading at it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// maxSfb: number
    /// ```
    pub max_sfb: u8,
    /// Number of transform windows (8 for `EIGHT_SHORT`,
    /// else 1).
    /// What:
    ///     `num_windows` is 8 for `EightShort` and 1 otherwise.
    ///     `usize` is the memory-sized unsigned integer used for slice indexes;
    ///     its siblings `u8` and `u32` would need widening at each loop bound.
    /// Why:
    ///      The decoder loops over windows and multiplies by their count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// numWindows: number
    /// ```
    pub num_windows: usize,
    /// Number of window groups.
    /// What:
    ///     `num_window_groups` is how many groups the seven grouping bits created,
    /// from 1 to 8.
    /// Why:
    ///      Consecutive short windows in one group share one scale factor,
    /// so the scalefactor loop runs over groups.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// numWindowGroups: number
    /// ```
    pub num_window_groups: usize,
    /// Windows per group (`num_window_groups` entries summing to `num_windows`).
    /// What:
    ///     `window_group_length` holds the number of short windows in each group,
    /// summing to `num_windows`.
    ///     `Vec<u8>` owns a growable list whose length varies from 1 to 8;
    ///     its sibling `[u8; 8]` would always carry eight entries and a separate count.
    /// Why:
    ///      Each group's length tells the scale-factor reader how many windows repeat the same factors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// windowGroupLength: number[]
    /// ```
    pub window_group_length: Vec<u8>,
    /// Number of scalefactor bands per window for this block type.
    /// What:
    ///     `num_swb` is the number of scalefactor bands in this block type's table for the stream rate.
    /// Why:
    ///      `max_sfb` must not exceed it,
    /// and the decoder knows how many bands the row holds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// numSwb: number
    /// ```
    pub num_swb: usize,
}

/// What:
///     `parse_ics_info(r, fs_index)` reads one channel's `ics_info` from `r`
///     and derives its window,
///     group and band counts for `fs_index`.
///     `fs_index: u8` is the stream's sampling-frequency index used to pick the scalefactor-band row;
///     its siblings `u32` and `usize` would be wider than the four-bit config field.
///     The return `Result<IcsInfo>` carries this crate's error on a non-LC predictor bit or a truncated field.
/// Why:
///     The test side checks the grouping rule against the standard directly,
///     while the shipping channel parser shares the same field order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseIcsInfo(r: BitReader, fsIndex: number): IcsInfo {
///   /* read fields and derive grouping */
/// }
/// ```
#[cfg(test)]
pub fn parse_ics_info(
    r: &mut BitReader,
    fs_index: u8,
) -> Result<IcsInfo> {
    // What:     `r.read_bit()?` reads the one reserved bit and `?` returns early on a read error; the value is discarded with a leading underscore because the standard reserves it.
    // Why:      Skipping it with a read rather than a raw position bump keeps the error on a truncated stream.
    // In TS you'd write (pseudocode):
    // ```ts
    // r.readBit(); // reserved
    // ```
    let _ics_reserved = r.read_bit()?;
    // What:     Two bits select the window sequence; `read_bits(2)?` returns the raw value and `from_bits` names it.
    // Why:      Every later branch depends on which block layout the frame uses.
    // In TS you'd write (pseudocode):
    // ```ts
    // const windowSequence = WindowSequence.fromBits(r.readBits(2));
    // ```
    let window_sequence = WindowSequence::from_bits(r.read_bits(2)?);
    // `read_bool()?` reads the one-bit window shape: true is KBD, false is sine.
    let window_shape_kbd = r.read_bool()?;

    // What:     A tuple destructuring binds `max_sfb` and `scale_factor_grouping` from whichever branch runs; `Some(sfg)` carries the seven grouping bits and `None` says a long window has no grouping.
    // Why:      Short windows have seven grouping bits and a four-bit band count, long windows have a six-bit count and a predictor flag instead.
    // In TS you'd write (pseudocode):
    // ```ts
    // const [maxSfb, scaleFactorGrouping] = windowSequence.isShort() ? ... : ...;
    // ```
    let (max_sfb, scale_factor_grouping) = if window_sequence.is_short() {
        // What:     `r.read_u8(4)?` reads the four-bit short-window band count; `r.read_bits(7)?` reads the seven grouping bits.
        // Why:      These are the short-layout fields of `ics_info`.
        // In TS you'd write (pseudocode):
        // ```ts
        // const maxSfb = r.readU8(4); const sfg = r.readBits(7);
        // ```
        let max_sfb = r.read_u8(4)?;
        let sfg = r.read_bits(7)?;
        // `Some(sfg)` wraps the grouping bits as present for the match below.
        (max_sfb, Some(sfg))
    } else {
        // The long layout reads a six-bit band count and then the predictor-data flag.
        let max_sfb = r.read_u8(6)?;
        let predictor_data_present = r.read_bool()?;
        // What:     The `if` rejects a non-LC stream that carries prediction; `Err(...)` constructs the failure value and `?` returns it from the function.
        // Why:      AAC Main prediction is not decoded here, and silently ignoring the flag would misread the rest of the frame.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (predictorDataPresent) throw unsupported('...');
        // ```
        if predictor_data_present {
            // AAC-LC has no prediction; a set bit means a non-LC stream.
            return Err(Error::unsupported(
                "aac: predictor_data_present (non-LC profile) not supported",
            ));
        }
        // `None` marks that a long window has no grouping field.
        (max_sfb, None)
    };

    // What:     A `match` turns the optional grouping bits into `(num_windows, num_window_groups, window_group_length)`; its `Some(sfg)` arm builds the group list and `None` gives one window in one group.
    // Why:      The rest of the decoder indexes windows and groups through these three values.
    // In TS you'd write (pseudocode):
    // ```ts
    // const [numWindows, numWindowGroups, windowGroupLength] = sfg === undefined ? [1, 1, [1]] : /* parse 7 bits */;
    // ```
    let (num_windows, num_window_groups, window_group_length) = match scale_factor_grouping {
        // What:     `Some(sfg)` binds the seven grouping bits; the block below builds the group lengths.
        // Why:      Only short windows carry this field.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sfg !== undefined) { /* ... */ }
        // ```
        Some(sfg) => {
            // Each of the 7 grouping bits (MSB first) ties window i+1 to the
            // current group (1) or starts a new one (0).
            // What:     `vec![1u8]` creates a growable list holding one entry, the first group of one window; `u8` holds a group length up to 8 and matches the field type.
            // Why:      The seven bits then extend the current group or push a new one.
            // In TS you'd write (pseudocode):
            // ```ts
            // const groups: number[] = [1];
            // ```
            let mut groups = vec![1u8];
            // What:     `for i in 0..7` walks the seven grouping bits from the most significant; `(sfg >> (6 - i)) & 1 == 1` tests bit `i` without consuming the value.
            // Why:      Bit 0 of the field ties window 1 to window 0, and so on up to bit 6 for window 7.
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 0; i < 7; i++) if (((sfg >> (6 - i)) & 1) === 1) { /* join */ }
            // ```
            for i in 0..7 {
                if (sfg >> (6 - i)) & 1 == 1 {
                    // Cannot fail: `groups` starts with one entry.
                    // What:     `*groups.last_mut().unwrap() += 1` borrows the cell as mutable through a shared `&mut` and adds one; `last_mut()` returns `Option<&mut u8>` and `unwrap()` takes the last group.
                    // Why:      A set bit means the next short window belongs to the same group as the previous one.
                    // Gotcha:   `unwrap()` would panic on an empty vector, which the initial `vec![1u8]` rules out.
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // groups[groups.length - 1] += 1;
                    // ```
                    *groups.last_mut().unwrap() += 1;
                } else {
                    // `groups.push(1)` starts a new group holding one window.
                    groups.push(1);
                }
            }
            // `(8, groups.len(), groups)` returns eight windows, the group count and the owned group-length list as one tuple.
            (8, groups.len(), groups)
        }
        // What:     `None` matches a long window, giving one window in one group of length 1; `vec![1u8]` owns that one-entry list.
        // Why:      The long layout has no grouping bits, and callers still read the same three values.
        // In TS you'd write (pseudocode):
        // ```ts
        // return [1, 1, [1]];
        // ```
        None => (1, 1, vec![1u8]),
    };

    // What:     `swb_offsets(!window_sequence.is_short(), fs_index)` picks the long table when `is_short` is false, and `.len() - 1` gives the band count `num_swb`.
    // Why:      The table has one more entry than bands because it ends with the transform length.
    // In TS you'd write (pseudocode):
    // ```ts
    // const numSwb = swbOffsets(!windowSequence.isShort(), fsIndex).length - 1;
    // ```
    let num_swb = swb_offsets(!window_sequence.is_short(), fs_index).len() - 1;

    // What:     `Ok(IcsInfo { ... })` constructs the success value with all fields filled from the locals above; this is the function's tail expression, so Rust returns it.
    // Why:      Every field is now known and the caller gets the complete record or an earlier error.
    // In TS you'd write (pseudocode):
    // ```ts
    // return { windowSequence, windowShapeKbd, maxSfb, numWindows, numWindowGroups, windowGroupLength, numSwb };
    // ```
    return Ok(IcsInfo {
        window_sequence,
        window_shape_kbd,
        max_sfb,
        num_windows,
        num_window_groups,
        window_group_length,
        num_swb,
    });
}

/// What:
///     The unit tests for this file's tables or parser.
/// Why:
///     They check the fixed standard data and parser rules in isolation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describe('module tests', () => { /* tests */ });
/// ```
/// What:
///     The unit tests for this file live in its own sidecar file `ics_tests.rs`.
/// Why:
///     The linter asks unit tests to stay out of the source file so only decoder code lives here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { describe, expect, it } from 'vitest';
/// describe('ics', () => { /* tests */ });
/// ```
#[cfg(test)]
#[path = "ics_tests.rs"]
mod tests;
