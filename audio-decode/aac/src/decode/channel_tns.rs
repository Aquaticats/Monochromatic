//! Temporal noise shaping (TNS) filter parsing (ISO/IEC 14496-3 §4.6.9.3 and §4.4.2.7).
//!
//! What:
//!     TNS filters the spectrum of each window along the frequency axis to
//!     spread quantisation noise over time,
//!     so noise hidden under a transient
//!     before it is masked in the decoded sound.
//!     The bitstream does not send
//!     filter taps;
//!     it sends quantised reflection coefficients and the decoder
//!     converts them by a step-up recursion.
//!     This file holds:
//!     the four-row reflection-coefficient table `TNS_PARCOR`,
//!     the parsed filter record `TnsFilter`,
//!     the per-channel record `Tns`,
//!     the recursion `parcor_to_lpc` that turns reflection coefficients into
//!     filter coefficients,
//!     and the parser `parse_tns` that reads the TNS payload of one channel
//!     after `tns_data_present` was set.
//! Why:
//!     The table of sine values must match the reference decoders bit for bit
//!     (they use truncated eight-digit constants,
//!     not correctly-rounded sines),
//!     because the filter is recursive:
//!     a one-ulp difference in a coefficient
//!     can grow over the filter's memory and change decoded samples.
//!     Parsing
//!     TNS in its own file keeps the table and the recursion beside the one
//!     place that reads them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Tns = { present: boolean; windows: TnsFilter[][] };
//! type TnsFilter = { length: number; order: number; direction: boolean; lpc: number[] };
//! function parseTns(r: BitReader, sx: Syntax, info: IcsInfo): Tns { /* §4.4.2.7 tns_data() */ }
//! ```

/// What:
///     `BitReader` is the MSB-first cursor over one AAC packet that supplies
///     the filter counts,
///     lengths,
///     orders,
///     direction and compressed
///     coefficients in bitstream order.
/// Why:
///     `parse_tns` reads a variable-length nested structure of filters and
///     windows;
///     one borrowed reader threaded through both loops keeps the
///     position exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { BitReader } from '../bits.ts';
/// ```
use crate::bits::BitReader;
/// What:
///     `aot` is the Audio Object Type constant module (AAC Main is 1).
/// Why:
///     Only AAC Main allows a TNS filter order up to 20;
///     every other long
///     profile allows 12,
///     so the parser compares the stream's object type
///     with this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { aot } from '../config.ts';
/// ```
use crate::config::aot;
/// What:
///     `IcsInfo` supplies the window sequence (to tell eight-short from long)
///     and the window count;
///     `WindowSequence` is the enum compared with
///     `EightShort`.
/// Why:
///     Short windows carry at most one filter per window with smaller field
///     widths,
///     while a long window carries up to three filters with 2-bit
///     counts and 5/6-bit lengths and orders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { IcsInfo, WindowSequence } from '../ics.ts';
/// ```
use crate::ics::{
    IcsInfo,
    WindowSequence,
};
/// What:
///     `Error` is the crate's decoding failure enum and `Result<T>` its
///     result alias.
/// Why:
///     A filter order above the profile's limit is malformed input
///     (`InvalidData`),
///     and a truncated coefficient fails through `?` with the
///     same error type the rest of the decoder uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { Error, Result } from '../error.ts';
/// ```
use crate::{
    Error,
    Result,
};

/// What:
///     `Syntax` is the three stream facts the parser needs:
///     object type,
///     sampling-frequency index and frame length.
/// Why:
///     It is the small `Copy` record every channel parser receives,
///     so
///     `parse_tns` takes it as a borrow without owning the decoder
///     configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Syntax } from './channel.ts';
/// ```
use super::channel::Syntax;

/// Dequantised TNS reflection coefficients `sin(c / iqfac)` (ISO 14496-3 §4.6.9.3),
/// indexed by the raw two's-complement code,
/// for `coef_compress * 2 + coef_res`:
/// row 0 is a direct 3-bit code (8 entries, -4..=3),
/// row 1 a direct 4-bit code (16 entries, -8..=7),
/// row 2 a 3-bit code compressed by one bit to 2 bits (4 entries, -2..=1),
/// row 3 a 4-bit code compressed by one bit to 3 bits (8 entries, -4..=3).
/// These are the 8-digit values the reference decoders tabulate (not correctly-rounded sines):
/// matching them keeps the recursive TNS filter sample-exact.
///
/// What:
///     `TNS_PARCOR: [&[f32]; 4]` is a fixed array of four borrowed rows,
///     each
///     row a slice of `f32` reflection coefficients in raw-code order.
///     The
///     siblings of `&[f32]` are an owned `Vec<f32>` and a fixed `[f32; N]`;
///     the rows here are compile-time constants of different lengths (8,
///     16,
///     4,
///     8),
///     and a borrowed slice lets the four rows share one array without
///     copying or allocating.
///     `f32` is the decoder's coefficient type;
///     its
///     sibling `f64` is not used by any kernel here.
/// Why:
///     Example:
///     in row 0,
///     raw 3-bit code `100` is two's-complement -4 and
///     selects -0.9848077;
///     code `011` is +3 and selects 0.9749279.
///     The values
///     are the reference decoder's own constants so every coefficient is
///     bit-identical.
const TNS_PARCOR: [&[f32]; 4] = [
    // Direct 3-bit codes (-4..=3 in two's complement).
    &[
        0.0,
        0.43388373,
        0.781_831_5,
        0.974_927_9,
        -0.984_807_7,
        -0.866_025_4,
        -0.642_787_6,
        -0.34202015,
    ],
    // Direct 4-bit codes (-8..=7).
    &[
        0.0,
        0.207_911_7,
        0.40673664,
        0.58778524,
        0.743_144_8,
        0.866_025_4,
        0.95105654,
        0.994_521_9,
        -0.99573416,
        -0.961_825_6,
        -0.895_163_3,
        -0.798_017_2,
        -0.673_695_6,
        -0.52643216,
        -0.36124167,
        -0.18374951,
    ],
    // 3-bit codes compressed to 2 bits (-2..=1).
    &[0.0, 0.43388373, -0.642_787_6, -0.34202015],
    // 4-bit codes compressed to 3 bits (-4..=3).
    &[
        0.0,
        0.207_911_7,
        0.40673664,
        0.58778524,
        -0.673_695_6,
        -0.52643216,
        -0.36124167,
        -0.18374951,
    ],
];

/// What:
///     `TnsFilter` is one parsed TNS filter:
///     `length` bands it spans,
///     `order` filter taps,
///     `direction` (false starts at the low-frequency
///     band,
///     true at the high-frequency band),
///     and `lpc` its filter
///     coefficients with `lpc[0] = 1` and `lpc[1..=order]` the taps.
/// Why:
///     The syntax gives band span,
///     order,
///     direction and compressed
///     reflection coefficients;
///     `parse_tns` converts the coefficients once
///     with `parcor_to_lpc` and stores this record so the synthesis filter
///     in `tools.rs` can run without parsing again.
///     `#[derive(Clone, Default)]` generates copying and a neutral
///     zero-order filter for tests and fresh records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TnsFilter = { length: number; order: number; direction: boolean; lpc: number[] };
/// ```
#[derive(Clone, Default)]
pub struct TnsFilter {
    /// What:
    ///     `length: usize` is how many scalefactor bands the filter covers,
    ///     counted downward from the previous filter's bottom (the first
    ///     filter starts from the window's top band).
    /// Why:
    ///     The filter walks coefficients of the band range it covers;
    ///     `tools.rs`
    ///     computes `top = bottom`,
    ///     `bottom = top - length` and clips both
    ///     through the band table.
    ///     `usize` is the subtraction/index type of
    ///     those slices;
    ///     `u8` would need casts and a saturating subtraction.
    pub length: usize,
    /// What:
    ///     `order: usize` is the filter order (number of taps,
    ///     0..=7 short,
    ///     0..=12 long,
    ///     0..=20 AAC Main).
    /// Why:
    ///     Order 0 means no filter is applied even though the syntax carries
    ///     the filter entry;
    ///     order > 0 means `lpc` has `order + 1` entries and
    ///     the recursion in `tools.rs` runs `order` terms per sample.
    ///     `usize` bounds the `lpc` slice loops (`1..=order`);
    ///     its siblings
    ///     `u8`/`u16` would need casts at each index.
    pub order: usize,
    /// What:
    ///     `direction: bool` is the `direction` bit:
    ///     false filters from the
    ///     lowest coefficient upward,
    ///     true from the highest coefficient
    ///     downward (the filter's state runs in the opposite direction).
    /// Why:
    ///     The time-to-frequency mapping of the transform means the two
    ///     directions shape noise differently;
    ///     `tools.rs` picks start index
    ///     and step (`+1` or `-1`) from this flag.
    pub direction: bool,
    /// What:
    ///     `lpc: Vec<f32>` is the filter's linear-prediction coefficients:
    ///     `order + 1` entries with `lpc[0]` always 1.0 and `lpc[i]`
    ///     (i = 1..=order) the taps.
    /// Why:
    ///     The decode (synthesis) filter computes
    ///     `y[n] = x[n] - sum(lpc[i] * y[n - i])`;
    ///     for example order 1 with
    ///     `lpc = [1.0, 0.5]` gives `y[n] = x[n] - 0.5 * y[n-1]`,
    ///     an all-pole
    ///     filter that smooths the spectrum and extends a transient's noise
    ///     in time.
    ///     The vector has variable length because the order comes
    ///     from the bitstream;
    ///     its sibling `[f32; 21]` would copy 21 floats
    ///     into every filter record,
    ///     while misses (order 0) would still spend
    ///     the space,
    ///     and `&[f32]` could not own the parsed taps.
    pub lpc: Vec<f32>,
}

/// What:
///     `Tns` is the TNS payload of one channel frame:
///     `present` says whether
///     TNS data was read,
///     and `windows` holds one filter list per transform
///     window (one list for a long window,
///     eight for eight-short).
/// Why:
///     `ChannelData.tns` stores this record from parsing until the synthesis
///     filter runs;
///     `present` lets the caller skip the filter pass entirely
///     for the common frame with no TNS.
///     `#[derive(Clone, Default)]` gives copying and an absent,
///     empty record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Tns = { present: boolean; windows: TnsFilter[][] };
/// ```
#[derive(Clone, Default)]
pub struct Tns {
    /// What:
    ///     `present: bool` is true when `parse_tns` read a TNS payload for
    ///     this channel (the syntax's `tns_data_present` bit was set).
    /// Why:
    ///     A default record has `present = false` and empty `windows`;
    ///     the
    ///     filter stage checks `present` first so a frame without TNS does no
    ///     work and cannot reuse the previous frame's filters.
    pub present: bool,
    /// What:
    ///     `windows: Vec<Vec<TnsFilter>>` is the per-window filter lists:
    ///     the
    ///     outer vector has one entry per window in the block,
    ///     and each inner
    ///     vector has the filters parsed for that window (at most three long,
    ///     one short).
    /// Why:
    ///     TNS is defined per transform window because a short block's eight
    ///     windows are filtered separately;
    ///     nesting one Vec per window keeps
    ///     the variable filter count bounded by the syntax and indexed by
    ///     window number in `tools.rs`.
    pub windows: Vec<Vec<TnsFilter>>,
}

/// What:
///     `parcor_to_lpc` converts a list of reflection coefficients (PARCOR /
///     partial correlation coefficients,
///     `k[1..=order]`) into the taps of an
///     order-`order` linear predictor:
///     `lpc[0] = 1`,
///     and the step-up
///     (Levinson-Durbin) recursion
///     `a_m[i] = a_{m-1}[i] + k_m * a_{m-1}[m - i]` for i = 1..m-1,
///     `a_m[m] = k_m`.
/// Why:
///     The AAC bitstream stores TNS coefficients in the stable reflection form
///     (each within -1..1) so any bit pattern is a stable filter;
///     the
///     synthesis filter needs direct-form taps.
///     The recursion returns a Vec
///     with one entry per coefficient including the leading 1 so the filter
///     loop can index `lpc[1..=order]` directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parcorToLpc(parcor: number[]): number[] {
///   const order = parcor.length; const lpc = [1, ...zeros(order)];
///   for (let m = 1; m <= order; m++) {
///     const tmp = [...lpc];
///     for (let i = 1; i < m; i++) tmp[i] = lpc[i] + parcor[m - 1] * lpc[m - i];
///     lpc.splice(0, m, ...tmp.slice(0, m));
///     lpc[m] = parcor[m - 1];
///   }
///   return lpc;
/// }
/// ```
fn parcor_to_lpc(parcor: &[f32]) -> Vec<f32> {
    // `parcor.len()` is the filter order: number of reflection coefficients.
    let order = parcor.len();
    // `vec![0f32; order + 1]` allocates the owned coefficient vector of
    // `order + 1` floats: index 0 for the constant 1 and indices 1..=order
    // for the taps. `Vec<f32>` is used over `&[f32]` because the function
    // builds and returns new coefficients per parsed filter.
    let mut lpc = vec![0f32; order + 1];
    // The leading coefficient of the prediction filter is always 1.
    lpc[0] = 1.0;
    // Grow the filter one reflection stage at a time: m = 1..=order.
    // `1..=order` is an inclusive range (TS `for (m = 1; m <= order; m++)`).
    for m in 1..=order {
        // `lpc.clone()` makes a working copy of the current coefficients so
        // the update can read old values while writing new ones; `clone()`
        // duplicates the Vec's contents into a fresh allocation.
        let mut tmp = lpc.clone();
        // `1..m` visits tap positions 1..m-1 of the new order; `m - i`
        // mirrors the index into the old coefficients.
        for i in 1..m {
            // Update tap i with the reflection coefficient k_m
            // (`parcor[m - 1]`) times the mirrored old tap.
            tmp[i] = lpc[i] + parcor[m - 1] * lpc[m - i];
        }
        // `copy_from_slice` copies the first m updated entries back into
        // `lpc`; both slices have length m. `&tmp[..m]` borrows the prefix.
        lpc[..m].copy_from_slice(&tmp[..m]);
        // The new last tap of order m is the reflection coefficient itself.
        lpc[m] = parcor[m - 1];
    }
    // `lpc` is the return value (no semicolon): the owned vector is moved out
    // to the caller.
    return lpc;
}

/// What:
///     `parse_tns` reads the `tns_data()` payload of one channel after the
///     `tns_data_present` bit was set (ISO/IEC 14496-3 §4.4.2.7 and
///     §4.6.9.3):
///     for each of the block's windows,
///     the number of filters,
///     one coefficient-resolution bit if filters exist,
///     and per filter its
///     band length,
///     order,
///     and (when order > 0) direction,
///     compression bit
///     and order reflection codes;
///     it converts each filter's codes through
///     `TNS_PARCOR` and `parcor_to_lpc`.
/// Why:
///     TNS is the noise-shaping step between dequantisation and filtering,
///     and the decoder must parse it before spectral decoding because the
///     syntax places TNS data before the spectrum (and,
///     in ER profiles,
///     at a
///     profile-specific position).
///     Returning a complete `Tns` with `present`
///     true hands the filter stage ready-to-run taps without a second pass
///     over the bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseTns(r: BitReader, sx: Syntax, info: IcsInfo): Tns {
///   // per window: n_filt, coef_res, then per filter length/order/direction/compress/codes -> lpc
/// }
/// ```
pub fn parse_tns(
    r: &mut BitReader,
    sx: &Syntax,
    info: &IcsInfo,
) -> Result<Tns> {
    // Short windows (eight-short blocks) use 1-bit filter counts, 4-bit
    // lengths, 3-bit orders and a maximum order of 7.
    let short = info.window_sequence == WindowSequence::EightShort;
    // Maximum order: 7 for short windows, 20 for AAC Main long windows
    // (its TNS tool allows more taps), 12 for every other long profile.
    let max_order = if short {
        // Eight-short maximum filter order.
        7
    } else if sx.aot == aot::AAC_MAIN {
        // AAC Main long-window maximum filter order.
        20
    } else {
        // Other profiles' long-window maximum filter order.
        12
    };
    // Field widths `(nf_bits, len_bits, ord_bits)`: (1, 4, 3) for short
    // windows, (2, 6, 5) for long windows. These are the bit counts the
    // syntax allocates per field.
    let (nf_bits, len_bits, ord_bits) = if short { (1, 4, 3) } else { (2, 6, 5) };
    // `Vec::with_capacity(info.num_windows)` allocates the outer per-window
    // list up front (1 or 8 entries) so pushing filters does not reallocate.
    let mut windows = Vec::with_capacity(info.num_windows);
    // One filter list per transform window (1 long or 8 short).
    for _ in 0..info.num_windows {
        // `Vec::new()` starts an empty owned inner list for this window's
        // filters; its sibling `&Vec`/array cannot own the parsed filters.
        let mut filters = Vec::new();
        // `read_bits(nf_bits)?` reads the number of TNS filters in this window;
        // `?` returns early on a truncated field.
        let n_filt = r.read_bits(nf_bits)?;
        // `coef_res` is one bit only when at least one filter exists; it adds
        // one bit of coefficient precision (3 -> 4 bits, or 2 -> 3 compressed).
        let coef_res = if n_filt > 0 { r.read_bits(1)? } else { 0 };
        // Parse each filter of this window.
        for _ in 0..n_filt {
            // `as usize` widens the bit field to a length used in band slices.
            let length = r.read_bits(len_bits)? as usize;
            // `as usize` widens the order into the tap-count loop bound.
            let order = r.read_bits(ord_bits)? as usize;
            // An order above the profile's maximum cannot come from a legal
            // stream; refuse before building a too-long filter vector.
            if order > max_order {
                // `Err` from `Error::invalid` reports malformed input.
                return Err(Error::invalid("aac: TNS filter order too large"));
            }
            // `(direction, lpc)` start as false and an empty owned vector;
            // an order-0 filter keeps them, while order > 0 fills both below.
            let (mut direction, mut lpc) = (false, Vec::new());
            // Only an order above 0 carries direction, compression and codes.
            if order > 0 {
                // `read_bool()?` reads the filter direction bit (false up,
                // true down the frequency axis).
                direction = r.read_bool()?;
                // `read_bits(1)?` reads the one-bit coef_compress flag: when
                // set, one precision bit is shifted out by the encoder and
                // the table has half as many entries per row.
                let coef_compress = r.read_bits(1)?;
                // Uncompressed coefficient width: 3 bits plus coef_res
                // (3 or 4 bits).
                let res_bits = 3 + coef_res;
                // Actual bits read per code are one fewer under compression.
                let coef_bits = res_bits - coef_compress;
                // Pick the matching table row: `coef_compress * 2 + coef_res`
                // selects row 0 (3-bit), 1 (4-bit), 2 (3->2 compressed) or
                // 3 (4->3 compressed). `as usize` widens the 1-bit fields.
                let table = TNS_PARCOR[2 * coef_compress as usize + coef_res as usize];
                // `vec![0f32; order]` allocates one slot per reflection
                // coefficient for this filter.
                let mut parcor = vec![0f32; order];
                // `for p in &mut parcor` walks the slots mutably; `&mut`
                // lends the vector for writing.
                for p in &mut parcor {
                    // Read the raw code and index the row; `?` checks the
                    // stream and `as usize` turns the bits into an index.
                    *p = table[r.read_bits(coef_bits)? as usize];
                }
                // Convert the reflection coefficients into filter taps once
                // and store them in the filter record.
                // `&parcor` lends the list read-only to the recursion.
                lpc = parcor_to_lpc(&parcor);
            }
            // `filters.push(...)` appends the finished record to this window's
            // list; the struct literal borrows no external data.
            filters.push(TnsFilter {
                length,
                order,
                direction,
                lpc,
            });
        }
        // Add this window's filters to the outer per-window list.
        windows.push(filters);
    }
    // `Ok(Tns { ... })` wraps the parsed windows with `present: true` as this
    // function's success tail value.
    return Ok(Tns {
        present: true,
        windows,
    });
}
