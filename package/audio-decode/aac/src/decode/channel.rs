//! Side information of one AAC channel and the syntax around it.
//!
//! What:
//!     This file holds what a decoder must know about one channel before its
//!     spectral coefficients can be decoded:
//!     the stream profile (`Syntax`),
//!     the window layout and prediction flags of one block (`Ics`,
//!     `IcsInfo`),
//!     the long-term prediction side information (`Ltp`),
//!     the scalefactor-band tables and limits,
//!     the parser for `ics_info()` and LTP data (ISO/IEC 14496-3 §4.4.2.1 and §4.4.2.7),
//!     the SSR gain-control skipper,
//!     the per-channel output record (`ChannelData`),
//!     the pulse record (`Pulse`)
//!     and the linear-congruential noise step used by perceptual noise substitution.
//! Why:
//!     Every element parser in a frame reaches one channel through these records.
//!     Keeping the tables and the small parsers in one file lets the spectral
//!     decoder,
//!     the dequantiser and the stereo tools share one description of a
//!     channel without repeating table lookups or range checks.
//!     The ISO profile check and the stream's sampling-frequency index both
//!     influence which tables exist,
//!     so they live beside the records that hold them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Syntax = { aot: number; sfIndex: number; frameLen: number };
//! type Ics = { info: IcsInfo; prevSeq: WindowSequence; prevKbd: boolean; swb: number[]; tnsMaxBands: number; predictorPresent: boolean; predictorResetGroup: number; predictionUsed: boolean[]; ltp: Ltp };
//! type ChannelData = { bandType: number[]; sfo: number[]; tns: Tns; coeffs: number[]; quant: number[] };
//! function parseIcsInfo(r: BitReader, sx: Syntax, ics: Ics): void { /* §4.4.2.1 */ }
//! ```

// Untrusted input: narrowing casts are lint-enforced here (H-17).
// What:
//     The three warnings below make a narrowing integer cast a lint error in this file.
// Why:
//     AAC bitstreams are untrusted 8- to 16-bit fields; a cast such as `as u8` or
//     `as usize` must be deliberate because a wrapped value would select a wrong
//     table row or slice index.
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

/// What:
///     `BitReader` is this crate's MSB-first cursor over the bytes of one AAC packet.
///     Its methods read one bit,
///     several bits,
///     a signed field or a boolean and
///     advance the cursor;
///     a read past the end returns an error.
/// Why:
///     Every parser in this file reads fields in the order they appear in the
///     bitstream,
///     so one borrowed reader is threaded through all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { BitReader } from '../bits.ts';
/// ```
use crate::bits::BitReader;
/// What:
///     `aot` is the module of Audio Object Type numbers from ISO/IEC 14496-3
///     Table 1.18;
///     for example `AAC_LC = 2`,
///     `AAC_MAIN = 1`,
///     `ER_AAC_LD = 23`,
///     `ER_AAC_ELD = 39`.
/// Why:
///     The same bitstream field means different syntax in different profiles
///     (for example TNS appears before gain control in ER profiles and after it
///     elsewhere),
///     so the parser compares the stream's object type with these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { aot } from '../config.ts';
/// ```
use crate::config::aot;
/// What:
///     `IcsInfo` is the parsed window and band layout of one block:
///     window sequence,
///     window shape,
///     `max_sfb`,
///     window counts and group lengths.
///     Its sibling `WindowSequence` is the four-way enum of block shapes
///     (`OnlyLong`,
///     `LongStart`,
///     `EightShort`,
///     `LongStop`).
/// Why:
///     `parse_ics_info` fills one `IcsInfo` per block and every later stage
///     (scalefactors,
///     spectral decode,
///     dequantisation,
///     stereo tools,
///     filterbank)
///     reads the same layout from it.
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
///     `swb_offsets` returns the scalefactor-band offset table for the standard
///     transform lengths:
///     `swb_offsets(true, index)` for long windows and
///     `swb_offsets(false, index)` for short windows.
/// Why:
///     The 1024/128-sample tables depend only on the sampling-frequency index
///     and long-versus-short shape,
///     so the standard tables are computed here
///     while the rarer 960/120 and low-delay tables come from constants below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { swbOffsets } from '../swb.ts';
/// ```
use crate::swb::swb_offsets;
/// What:
///     The names below are ISO/IEC 14496-3 table rows for transform lengths
///     other than the standard ones,
///     plus two limits:
///     `AAC_PRED_SFB_MAX` is the highest band Main prediction predicts at a
///     sampling-frequency index;
///     `SWB_OFFSET_120`,
///     `SWB_OFFSET_480`,
///     `SWB_OFFSET_512` and `SWB_OFFSET_960`
///     are optional scalefactor-band boundary tables for 120,
///     480,
///     512 and 960
///     sample transforms (960 long and 120 short are the 960-frame pair);
///     `TNS_MAX_BANDS_480` and `TNS_MAX_BANDS_512` are the highest TNS band
///     for low-delay 480- and 512-sample transforms.
/// Why:
///     The 960/120 and low-delay tables are fixed data generated from the
///     standard,
///     and keeping them in one module lets this file choose a table
///     by profile and frame length without parsing them again per stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { AAC_PRED_SFB_MAX, SWB_OFFSET_120, SWB_OFFSET_480, SWB_OFFSET_512, SWB_OFFSET_960, TNS_MAX_BANDS_480, TNS_MAX_BANDS_512 } from '../tables_ext.ts';
/// ```
use crate::tables_ext::{
    AAC_PRED_SFB_MAX,
    SWB_OFFSET_120,
    SWB_OFFSET_480,
    SWB_OFFSET_512,
    SWB_OFFSET_960,
    TNS_MAX_BANDS_480,
    TNS_MAX_BANDS_512,
};
/// What:
///     `Error` is the crate's enum of decoding failures (`InvalidData` for a
///     malformed frame,
///     `Unsupported` for a syntax the decoder does not implement);
///     `Result<T>` is the alias for `std::result::Result<T, Error>`.
/// Why:
///     A malformed side-information field returns `InvalidData` and an
///     unimplemented profile option returns `Unsupported`,
///     so callers can
///     tell a damaged file from a legal feature left out.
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
///     `TNS_MAX_LONG` is ISO/IEC 14496-3 Table 4.A.45's highest scalefactor band
///     that a long-window TNS filter may cover,
///     indexed by sampling-frequency
///     index 0..=12 (96 kHz down to 7.35 kHz).
///     Example:
///     index 4 (44.1 kHz)
///     allows 42 bands,
///     index 0 (96 kHz) allows 31.
/// Why:
///     `parse_ics_info` copies this limit into `Ics::tns_max_bands` per frame,
///     and the TNS filter stops at the limit so a corrupt filter length cannot
///     reach the uncoded tail of the spectrum.
///     `u8` holds every band count (the largest is 51) and has the signed
///     sibling `i8` and the wider siblings `u16` and `usize`;
///     `u8` matches the
///     table's standard width and the band index stored in `IcsInfo::max_sfb`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TNS_MAX_LONG: number[] = [31, 31, 34, 40, 42, 51, 46, 46, 42, 42, 42, 39, 39];
/// ```
pub const TNS_MAX_LONG: [u8; 13] = [31, 31, 34, 40, 42, 51, 46, 46, 42, 42, 42, 39, 39];
/// What:
///     `TNS_MAX_SHORT` is the same Table 4.A.46 limit for eight-short windows:
///     at most 14 bands per short window (nine at 96 and 88.2 kHz).
/// Why:
///     A short window is 128 samples wide,
///     so its TNS filter covers far fewer
///     scalefactor bands than a long 1024-sample window;
///     the parser still uses
///     one field so the filter stage reads the same limit either way.
///     `u8` stays because the values are single-digit band counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TNS_MAX_SHORT: number[] = [9, 9, 10, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14];
/// ```
pub const TNS_MAX_SHORT: [u8; 13] = [9, 9, 10, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14];

/// What:
///     `MAX_LTP_LONG_SFB` is 40,
///     the most scalefactor bands a long window may
///     carry long-term prediction for (ISO/IEC 14496-3 Table 4.A.42 caps the
///     flagged bands at this count).
/// Why:
///     `Ltp::used` is a fixed 40-entry array,
///     and both `decode_ltp` and the
///     synthesis prediction loop stop at `min(max_sfb, 40)` so a legal
///     `max_sfb` above 40 cannot read past the array.
///     `usize` is the index and length type used by slice bounds;
///     its siblings
///     `u8`,
///     `u32` and `isize` would need casts at each use,
///     and `usize`
///     matches `max_sfb as usize` in the loops that take the minimum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_LTP_LONG_SFB = 40;
/// ```
pub const MAX_LTP_LONG_SFB: usize = 40;

/// What:
///     `MAX_PREDICTORS` is 672,
///     the number of spectral lines the AAC-Main
///     backward predictor can carry state for (the largest Main prediction
///     limit,
///     at 32 kHz,
///     is 672 lines).
/// Why:
///     `element.rs` allocates one `PredState` per entry only for AAC Main,
///     and
///     `apply_prediction` guards `k < ps.len()` so a corrupt `max_sfb` cannot
///     index past this fixed capacity.
///     `usize` is the length type of the `Vec<PredState>` it sizes;
///     `u32`
///     or `u16` would need a cast when the vector is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_PREDICTORS = 672;
/// ```
pub const MAX_PREDICTORS: usize = 672;

/// What:
///     `Syntax` is the three stream facts every channel parser needs:
///     `aot` is the Audio Object Type number (for example 2 for AAC-LC),
///     `sf_index` is the 4-bit sampling-frequency index into the 13 standard
///     AAC sample rates (0 is 96 kHz,
///     4 is 44.1 kHz),
///     `frame_len` is the transform length in samples (1024,
///     960,
///     512 or 480).
/// Why:
///     The same one-channel parser serves every supported profile and frame
///     length,
///     and passing this small `Copy` record avoids lending the whole
///     decoder configuration to every call.
///     `#[derive(Clone, Copy)]` writes the code that copies the three
///     scalars,
///     so passing a `Syntax` value never moves it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Syntax = { aot: number; sfIndex: number; frameLen: number };
/// ```
#[derive(Clone, Copy)]
pub struct Syntax {
    /// What:
    ///     `aot: u8` is the Audio Object Type number from ISO/IEC 14496-3
    ///     Table 1.18 (AAC Main 1,
    ///     AAC-LC 2,
    ///     SSR 3,
    ///     LTP 4,
    ///     ER AAC-LD 23,
    ///     ER AAC-ELD 39,
    ///     and so on).
    /// Why:
    ///     Profile-specific syntax and table choices depend on it:
    ///     low-delay
    ///     profiles use different band tables,
    ///     Main allows order-20 TNS and
    ///     prediction,
    ///     and ELD has no pulse or gain-control fields.
    ///     `u8` holds every object type number (the largest supported is 39);
    ///     its siblings are `u16`,
    ///     `u32` and `i32`.
    ///     `u8` matches the byte-sized
    ///     type field and keeps `Syntax` small enough to copy by value.
    pub aot: u8,
    /// What:
    ///     `sf_index: u8` is the 4-bit sampling-frequency index (0..=12) into
    ///     the standard AAC rate table,
    ///     used to pick scalefactor-band,
    ///     TNS and
    ///     prediction tables.
    /// Why:
    ///     Every table row below is indexed by this number,
    ///     so the parser keeps
    ///     the index rather than recomputing it from a sample rate per band.
    ///     `u8` holds 0..=12 and is the narrowest unsigned type;
    ///     `u16` or
    ///     `usize` would be wider than the 4-bit field it came from.
    pub sf_index: u8,
    /// What:
    ///     `frame_len: usize` is the transform length in samples for this
    ///     stream:
    ///     1024 or 960 for standard and 960-frame streams,
    ///     512 or 480
    ///     for low-delay profiles.
    /// Why:
    ///     `long_swb` chooses the 480 or 512 band table by comparing it,
    ///     and
    ///     `short_swb` chooses the 120 table only for a 960-sample stream.
    ///     `usize` is compared against literal sample counts and used in slice
    ///     arithmetic;
    ///     its unsigned siblings `u16` and `u32` would need casts,
    ///     and `isize` is signed when a length never is.
    pub frame_len: usize,
}

/// What:
///     The methods on `Syntax` answer the profile questions and choose the
///     scalefactor-band table that every later stage indexes.
/// Why:
///     The same comparisons (low delay,
///     ER,
///     which band table) appear in ICS
///     parsing,
///     TNS parsing and error-resistant frame parsing;
///     keeping them
///     here means a profile change is one edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Syntax {
///   eld(): boolean; er(): boolean; lowDelay(): boolean;
///   longSwb(): number[]; shortSwb(): number[];
/// }
/// ```
impl Syntax {
    /// What:
    ///     `eld()` reports whether the stream is ER AAC-ELD (object type 39).
    /// Why:
    ///     ELD omits the reserved bit,
    ///     pulse tool and gain-control fields from
    ///     `ics_info` and `individual_channel_stream`,
    ///     so the parser must
    ///     skip reading bits that an ELD bitstream does not carry.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// eld(): boolean { return this.aot === 39; }
    /// ```
    pub fn eld(&self) -> bool {
        return self.aot == aot::ER_AAC_ELD;
    }
    /// What:
    ///     `er()` reports whether the stream is one of the four error-resistant
    ///     profiles:
    ///     ER AAC-LC,
    ///     ER AAC-LTP,
    ///     ER AAC-LD or ER AAC-ELD.
    /// Why:
    ///     In ER profiles the TNS data follows the gain-control field in the
    ///     bitstream (ISO/IEC 14496-3 §4.4.2.7 syntax order),
    ///     whereas plain
    ///     AAC reads TNS before gain control;
    ///     the spectral parser branches on it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// er(): boolean { return [17, 19, 23, 39].includes(this.aot); }
    /// ```
    pub fn er(&self) -> bool {
        // `matches!` is Rust's pattern test: true when `self.aot` equals any
        // of the listed constants. It compiles to the same comparisons as a
        // chain of `||`.
        return matches!(
            self.aot,
            aot::ER_AAC_LC | aot::ER_AAC_LTP | aot::ER_AAC_LD | aot::ER_AAC_ELD
        );
    }
    /// What:
    ///     `low_delay()` reports whether the stream is ER AAC-LD or ER AAC-ELD.
    /// Why:
    ///     Low-delay transforms are 512 or 480 samples instead of 1024/960 and
    ///     use their own scalefactor-band and TNS tables,
    ///     so table choice and
    ///     validation both consult it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lowDelay(): boolean { return this.aot === 23 || this.aot === 39; }
    /// ```
    pub fn low_delay(&self) -> bool {
        // `matches!` against the two low-delay object types.
        return matches!(self.aot, aot::ER_AAC_LD | aot::ER_AAC_ELD);
    }
    /// What:
    ///     `long_swb()` returns the long-window scalefactor-band boundary table
    ///     for this stream's sampling-frequency index and transform length:
    ///     480 for low delay at 480 samples,
    ///     512 for other low-delay lengths,
    ///     960 for a 960-sample standard stream,
    ///     otherwise the standard
    ///     1024-sample table from `swb_offsets`.
    /// Why:
    ///     The boundaries are the band edges the spectral decoder and
    ///     dequantiser slice a window with;
    ///     a profile without a table for the
    ///     rate returns `Unsupported` instead of indexing a missing row.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// longSwb(): number[] {
    ///   const t = this.lowDelay() ? (this.frameLen === 480 ? SWB_OFFSET_480[this.sfIndex] : SWB_OFFSET_512[this.sfIndex])
    ///                             : (this.frameLen === 960 ? SWB_OFFSET_960[this.sfIndex] : swbOffsets(true, this.sfIndex));
    ///   if (t === undefined) throw new Error('unsupported');
    ///   return t;
    /// }
    /// ```
    fn long_swb(&self) -> Result<&'static [u16]> {
        // `as usize` widens the 4-bit index for the array lookup; the index is
        // range-checked by `sf_index` parsing upstream.
        let i = self.sf_index as usize;
        // `match` on the pair `(low delay, frame length)` is an explicit
        // if/else chain over the three non-standard table families.
        let t = match (self.low_delay(), self.frame_len) {
            // Low-delay 480-sample transforms use the 480 table.
            (true, 480) => SWB_OFFSET_480[i],
            // Other low-delay lengths (512) use the 512 table.
            (true, _) => SWB_OFFSET_512[i],
            // A standard 960-sample stream uses the 960 long table.
            (false, 960) => SWB_OFFSET_960[i],
            // Everything else uses the standard 1024-sample table.
            (false, _) => Some(swb_offsets(true, self.sf_index)),
        };
        // `match` on the optional table: present is success, absent is a
        // profile/sample-rate pair this decoder does not tabulate.
        return match t {
            // `Some(table)` extracts the borrowed table row.
            Some(table) => Ok(table),
            // `None` becomes the unsupported-profile error.
            None => Err(Error::unsupported(
                "aac: no scalefactor-band table for this low-delay rate",
            )),
        };
    }
    /// What:
    ///     `short_swb()` returns the short-window (128-sample) band table:
    ///     the 120-sample table for a 960-frame stream when that row exists,
    ///     otherwise the standard 128-sample table from `swb_offsets`.
    /// Why:
    ///     An eight-short block uses the short band table for its 8 windows;
    ///     a 960-sample stream uses 120-sample windows and their own boundaries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// shortSwb(): number[] {
    ///   if (this.frameLen === 960) return SWB_OFFSET_120[this.sfIndex] ?? swbOffsets(false, this.sfIndex);
    ///   return swbOffsets(false, this.sfIndex);
    /// }
    /// ```
    fn short_swb(&self) -> &'static [u16] {
        // Only a 960-sample stream has 120-sample short windows.
        if self.frame_len == 960 {
            // `match` on the optional 120 table: present row or fallback.
            return match SWB_OFFSET_120[self.sf_index as usize] {
                // `Some(table)` is the standard row for this rate.
                Some(table) => table,
                // Rates without a 120 table use the computed standard one.
                None => swb_offsets(false, self.sf_index),
            };
        } else {
            return swb_offsets(false, self.sf_index);
        }
    }
}

/// What:
///     `Ltp` is the long-term prediction side information of one channel:
///     `present` says whether the block predicts,
///     `lag` is the distance in samples back to the copied history (11 bits),
///     `coef` is the prediction gain from the eight-entry `LTP_COEF` table,
///     and `used` marks which scalefactor bands receive the prediction.
/// Why:
///     AAC-LTP predicts a block's tone-like spectral lines from time samples
///     of earlier frames (a pitch predictor),
///     which sharpens transients and
///     periodic sounds at low bitrate.
///     The syntax tells the decoder the lag,
///     gain and per-band on/off flags;
///     synthesis adds the filtered prediction
///     only to the flagged bands.
///     `#[derive(Clone, Copy)]` copies the 40 booleans with the rest,
///     so the
///     state can be read while the channel is mutated elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ltp = { present: boolean; lag: number; coef: number; used: boolean[] };
/// ```
#[derive(Clone, Copy)]
pub struct Ltp {
    /// What:
    ///     `present: bool` says whether this block carries LTP data at all
    ///     (the `ltp_data_present` flag in `ics_info` for non-Main profiles).
    /// Why:
    ///     Absent LTP means the synthesis step must not read `lag`,
    ///     `coef` or
    ///     `used`;
    ///     the flag gates the whole long-term prediction path.
    pub present: bool,
    /// What:
    ///     `lag: usize` is the 11-bit pitch lag:
    ///     how many samples back in the
    ///     channel's time history the prediction copies from (1..=2047).
    /// Why:
    ///     The analysis filter copies `lag` samples back into the current
    ///     block before transforming it to frequency;
    ///     the synthesis step adds
    ///     the transformed prediction to flagged spectral bands.
    ///     `usize` is used in the history index arithmetic (`i + 2048 - lag`);
    ///     its siblings `u16` or `u32` would need casts at each indexing use.
    pub lag: usize,
    /// What:
    ///     `coef: f32` is the prediction coefficient,
    ///     one of the eight values
    ///     of ISO/IEC 14496-3 Table 4.A.43 (`LTP_COEF`,
    ///     0.570829 to 1.369533),
    ///     selected by a 3-bit code in the bitstream.
    /// Why:
    ///     The prediction is the earlier time signal multiplied by this
    ///     coefficient;
    ///     the table values match the reference decoder bit for
    ///     bit so a predicted frame compares sample-exact.
    ///     `f32` is the decoder's sample format throughout (its siblings are
    ///     `f64`,
    ///     which no kernel here uses,
    ///     and integer types,
    ///     which cannot
    ///     hold the fractional gain).
    pub coef: f32,
    /// What:
    ///     `used: [bool; MAX_LTP_LONG_SFB]` has one flag per long-window
    ///     scalefactor band (up to 40) saying which bands add the prediction.
    /// Why:
    ///     The syntax may enable LTP only for selected bands so a prediction
    ///     error on noise-like highs does not harm the spectrum;
    ///     `synthesis`
    ///     checks `used[sfb]` before adding the predicted band.
    ///     `[bool; 40]` is a fixed inline array;
    ///     its siblings `Vec<bool>`
    ///     would allocate on the heap for a per-frame flag set bounded by the
    ///     standard,
    ///     and `&[bool]` cannot be owned per channel.
    pub used: [bool; MAX_LTP_LONG_SFB],
}

/// What:
///     `impl Default for Ltp` builds LTP side information with prediction
///     absent,
///     lag zero,
///     gain zero and no band flagged.
/// Why:
///     Every new channel or AAC-LC frame resets the record to this neutral
///     state so a previous frame's prediction flags cannot leak through when
///     the profile stops sending LTP data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultLtp(): Ltp { return { present: false, lag: 0, coef: 0, used: Array(40).fill(false) }; }
/// ```
impl Default for Ltp {
    /// What:
    ///     `Ltp::default()` returns the neutral LTP record described above.
    /// Why:
    ///     `Ics::default` and frame resets need one value with every field
    ///     defined,
    ///     and `..Default::default()` in tests relies on it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function defaultLtp(): Ltp { return { present: false, lag: 0, coef: 0, used: Array(40).fill(false) }; }
    /// ```
    fn default() -> Self {
        // `Self { ... }` constructs the struct with every field initialised;
        // `0.0` is a float literal and `[false; 40]` repeats false 40 times
        // (equivalent to `Array(40).fill(false)`).
        return Self {
            present: false,
            lag: 0,
            coef: 0.0,
            used: [false; MAX_LTP_LONG_SFB],
        };
    }
}

/// What:
///     `Ics` is the persistent side information of one channel (FFmpeg's
///     `IndividualChannelStream`):
///     this block's layout (`info`),
///     the previous
///     block's window shape and sequence (needed for the window transition),
///     the band table in use (`swb`),
///     the TNS band limit and the AC/Main
///     prediction fields,
///     plus the LTP record.
/// Why:
///     Some fields carry history from the previous frame:
///     the filterbank needs
///     `prev_seq` and `prev_kbd` to choose the overlap window,
///     and the
///     predictor reset group is shared between the two channels of a common
///     window.
///     One record per channel lets all stages read the layout instead
///     of recomputing it.
///     `#[derive(Clone)]` copies the record,
///     including the owned group-length
///     vector,
///     when a common window copies one channel's layout to the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ics = { info: IcsInfo; prevSeq: WindowSequence; prevKbd: boolean; swb: number[]; tnsMaxBands: number; predictorPresent: boolean; predictorResetGroup: number; predictionUsed: boolean[]; ltp: Ltp };
/// ```
#[derive(Clone)]
pub struct Ics {
    /// What:
    ///     `info: IcsInfo` is this block's parsed window sequence,
    ///     window
    ///     shape,
    ///     `max_sfb`,
    ///     window count,
    ///     group lengths and band count.
    /// Why:
    ///     Every stage of one frame reads the same layout:
    ///     the scalefactor
    ///     loop iterates its groups and bands,
    ///     dequantisation slices windows
    ///     with it,
    ///     and synthesis chooses the transform shape from it.
    ///     `IcsInfo` is the crate's shared description type (its sibling is
    ///     this struct,
    ///     which adds stream history and tables).
    pub info: IcsInfo,
    /// What:
    ///     `prev_seq: WindowSequence` is the window sequence of the previous
    ///     block,
    ///     kept so the overlap-add filterbank knows which long/start/
    ///     short/stop transition window its left half uses.
    /// Why:
    ///     A block's first half overlaps the previous block's second half;
    ///     the
    ///     pair of sequences selects the exact window pair (for example
    ///     LONG_START followed by EIGHT_SHORT),
    ///     so `ics_info()` updates this
    ///     history exactly as the reference decoder does.
    pub prev_seq: WindowSequence,
    /// What:
    ///     `prev_kbd: bool` says whether the previous block used the
    ///     Kaiser-Bessel-derived window shape (`true`) or the sine shape
    ///     (`false`).
    /// Why:
    ///     Two different window shapes must not be mixed across an overlap,
    ///     so the filterbank needs the previous shape beside the current
    ///     `info.window_shape_kbd`.
    pub prev_kbd: bool,
    /// What:
    ///     `swb: &'static [u16]` borrows the scalefactor-band boundary table
    ///     chosen for this block:
    ///     band `i` covers coefficients `swb[i]` up to
    ///     `swb[i + 1]`.
    /// Why:
    ///     All banded loops (spectral decode,
    ///     dequantisation,
    ///     TNS,
    ///     M/S,
    ///     intensity,
    ///     prediction) index the same table;
    ///     borrowing the static
    ///     table costs no allocation and lives as long as the decoder.
    ///     Its siblings are `Vec<u16>` (owned,
    ///     allocated per block) and
    ///     `[u16; N]` (fixed length,
    ///     cannot represent the variable band count).
    pub swb: &'static [u16],
    /// What:
    ///     `tns_max_bands: u8` is the highest scalefactor band index a TNS
    ///     filter of this block may cover,
    ///     copied from `TNS_MAX_LONG`,
    ///     `TNS_MAX_SHORT` or the low-delay tables by sampling-frequency index.
    /// Why:
    ///     The filter stage caps its band loop with this value so a corrupt
    ///     filter length cannot reach bands where TNS is not defined.
    ///     `u8` holds a band index below 64;
    ///     its wider siblings `u16` and
    ///     `usize` would need casts when compared with `max_sfb as usize`.
    pub tns_max_bands: u8,
    /// What:
    ///     `predictor_present: bool` is the `predictor_data_present` bit of
    ///     `ics_info`:
    ///     true when this block carries prediction side data
    ///     (Main prediction or LTP,
    ///     depending on profile).
    /// Why:
    ///     The flag gates reading `predictor_reset_group`,
    ///     `prediction_used`
    ///     and `ltp`;
    ///     `apply_prediction` also checks it per band.
    pub predictor_present: bool,
    /// What:
    ///     `predictor_reset_group: u8` is the Main profile's predictor reset
    ///     group (1..=30,
    ///     or 0 when no reset is signalled);
    ///     every 30th
    ///     spectral line is reset starting at group - 1.
    /// Why:
    ///     The decoder and encoder must reset the same lattice predictors at
    ///     the same lines so prediction stays in step across frames;
    ///     a
    ///     reset group of 0 or above 30 is refused while parsing.
    ///     `u8` holds 0..=30 from the 5-bit field;
    ///     `u32` or `usize` would be
    ///     wider than the syntax and need no advantage.
    pub predictor_reset_group: u8,
    /// What:
    ///     `prediction_used: [bool; 41]` marks which of the first 41
    ///     scalefactor bands enable Main prediction in this block.
    /// Why:
    ///     Main prediction predicts selected lines only;
    ///     the flag array is
    ///     read once per band by `apply_prediction`.
    ///     41 is the largest
    ///     `AAC_PRED_SFB_MAX` entry (at 32 kHz),
    ///     so every legal flag fits
    ///     inline without a heap allocation.
    pub prediction_used: [bool; 41],
    /// What:
    ///     `ltp: Ltp` is this block's long-term prediction data (present,
    ///     lag,
    ///     gain and per-band flags).
    /// Why:
    ///     It is part of one channel's side information and survives from the
    ///     `ics_info` parse to the LTP synthesis step in `synthesis.rs`.
    pub ltp: Ltp,
}

/// What:
///     `impl Default for Ics` builds a neutral long-window state:
///     ONLY_LONG
///     sequence,
///     sine window shape,
///     `max_sfb` 0,
///     one window in one group,
///     a
///     one-entry band table and no prediction.
/// Why:
///     A freshly opened or rewound channel has no previous block,
///     and the
///     filterbank must start from a defined long-window state;
///     AAC-LC never
///     signals prediction,
///     so the neutral values are also the AAC-LC norm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultIcs(): Ics { return { info: {windowSequence: 'ONLY_LONG', windowShapeKbd: false, maxSfb: 0, numWindows: 1, numWindowGroups: 1, windowGroupLength: [1], numSwb: 0}, prevSeq: 'ONLY_LONG', prevKbd: false, swb: [0], tnsMaxBands: 0, predictorPresent: false, predictorResetGroup: 0, predictionUsed: Array(41).fill(false), ltp: defaultLtp() }; }
/// ```
impl Default for Ics {
    /// What:
    ///     `Ics::default()` returns the neutral long-window record above.
    /// Why:
    ///     `Sce::new` and `rewind_lc` initialise every channel with it,
    ///     and
    ///     `parse_ics_info` reads the previous sequence and shape from it on
    ///     the first frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function defaultIcs(): Ics { /* fields as on the struct */ }
    /// ```
    fn default() -> Self {
        // `Self { ... }` builds the struct; `vec![1]` allocates a one-entry
        // length list (the sibling `&[1]` would be borrowed and immutable, but
        // `parse_ics_info` later clears and refills this Vec in place).
        return Self {
            info: IcsInfo {
                window_sequence: WindowSequence::OnlyLong,
                window_shape_kbd: false,
                max_sfb: 0,
                num_windows: 1,
                num_window_groups: 1,
                window_group_length: vec![1],
                num_swb: 0,
            },
            prev_seq: WindowSequence::OnlyLong,
            prev_kbd: false,
            // `&[0]` is a static one-entry slice: band 0 starts at coefficient 0.
            swb: &[0],
            tns_max_bands: 0,
            predictor_present: false,
            predictor_reset_group: 0,
            // `[false; 41]` is a fixed inline array of 41 false flags.
            prediction_used: [false; 41],
            // `Ltp::default()` is the neutral long-term prediction record.
            ltp: Ltp::default(),
        };
    }
}

/// What:
///     `seq_from_bits` maps the two-bit `window_sequence` field of `ics_info`
///     to the enum variant:
///     0 ONLY_LONG,
///     1 LONG_START,
///     2 EIGHT_SHORT,
///     3 LONG_STOP (ISO/IEC 14496-3 §4.4.2.1).
/// Why:
///     The bitstream stores the sequence as a two-bit number,
///     while all later
///     code matches on the enum so an impossible value cannot be mistaken for
///     a real shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function seqFromBits(v: number): WindowSequence {
///   return [WindowSequence.OnlyLong, WindowSequence.LongStart, WindowSequence.EightShort, WindowSequence.LongStop][v];
/// }
/// ```
fn seq_from_bits(v: u32) -> WindowSequence {
    // `match` on the two-bit integer; `_` catches 3, the only remaining value.
    match v {
        // 0 = one long 1024/960-sample window.
        0 => return WindowSequence::OnlyLong,
        // 1 = a long window shaped to start into short windows.
        1 => return WindowSequence::LongStart,
        // 2 = eight 128/120-sample short windows.
        2 => return WindowSequence::EightShort,
        // 3 = a long window shaped to stop after short windows.
        _ => return WindowSequence::LongStop,
    }
}

/// What:
///     `decode_ltp` reads the three LTP fields of one channel:
///     the 11-bit
///     lag,
///     the 3-bit gain-code index into `LTP_COEF`,
///     and one `using_ltp`
///     flag per scalefactor band up to `max_sfb` (capped at 40 bands).
/// Why:
///     The bitstream stores prediction as a lag,
///     a gain code and band flags;
///     reading them in order (the syntax is 11 + 3 + `min(max_sfb, 40)` bits)
///     leaves the reader positioned at the next syntax field,
///     and the caller
///     "if ltp present" already set `ltp.present`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeLtp(r: BitReader, ltp: Ltp, maxSfb: number): void {
///   ltp.lag = r.readBits(11); ltp.coef = LTP_COEF[r.readBits(3)];
///   for (let i = 0; i < Math.min(maxSfb, 40); i++) ltp.used[i] = r.readBool();
/// }
/// ```
pub fn decode_ltp(
    r: &mut BitReader,
    ltp: &mut Ltp,
    max_sfb: usize,
) -> Result<()> {
    // `as usize` turns the 11-bit unsigned field into an index/lag; the value
    // is at most 2047, which fits the history offset in synthesis.
    ltp.lag = r.read_bits(11)? as usize;
    // `as usize` indexes the eight-entry gain table; `?` returns early if
    // fewer than 3 bits remain.
    ltp.coef = crate::tables_ext::LTP_COEF[r.read_bits(3)? as usize];
    // `iter_mut` walks the flags in place and `&mut` lends each slot for
    // writing; `take(n)` stops at the smaller of `max_sfb` and 40, so a long
    // window's large `max_sfb` cannot write past the fixed array.
    for used in ltp.used.iter_mut().take(max_sfb.min(MAX_LTP_LONG_SFB)) {
        // `read_bool()` reads one bit; `?` propagates a truncated stream.
        *used = r.read_bool()?;
    }
    // `Ok(())` is the success variant of `Result` with no value; no trailing
    // semicolon makes it this function's return value.
    return Ok(());
}

/// What:
///     `parse_ics_info` reads the `ics_info()` side information of one block
///     (ISO/IEC 14496-3 §4.4.2.1) into `ics`:
///     the window sequence and shape
///     (updating the previous-block history),
///     the scalefactor grouping of an
///     eight-short block,
///     `max_sfb`,
///     the band table,
///     the TNS band limit and,
///     for long non-ELD windows,
///     the Main or LTP prediction data.
/// Why:
///     Every channel stream starts with its block layout.
///     Parsing it in one
///     place keeps the bitstream order exact (five fields for long,
///     eight for
///     short),
///     validates `max_sfb` against the table,
///     and updates the two
///     history fields the filterbank needs for its overlap window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseIcsInfo(r: BitReader, sx: Syntax, ics: Ics): void {
///   // read sequence, shape, max_sfb, grouping or predictor flags; set ics.swb and tnsMaxBands
/// }
/// ```
pub fn parse_ics_info(
    r: &mut BitReader,
    sx: &Syntax,
    ics: &mut Ics,
) -> Result<()> {
    // ELD has no reserved bit, no sequence field and no window shape: its
    // window is fixed to one long low-delay block, so the history is kept as is.
    if !sx.eld() {
        // `let _reserved ... ?` reads the one reserved bit; the leading
        // underscore names it as unused while `?` still fails on a short frame.
        let _reserved = r.read_bit()?;
        // Carry this block's upcoming sequence into history before overwriting
        // it: the filterbank pairs previous and current shapes.
        ics.prev_seq = ics.info.window_sequence;
        // `read_bits(2)?` reads the two-bit window sequence; `?` returns early
        // on a truncated stream and `seq_from_bits` maps it to the enum.
        ics.info.window_sequence = seq_from_bits(r.read_bits(2)?);
        // AAC-LD is defined only with a single long window, so any other
        // sequence is a malformed or unsupported frame.
        if sx.aot == aot::ER_AAC_LD && ics.info.window_sequence != WindowSequence::OnlyLong {
            // Force a defined state before reporting the error so a reused
            // channel does not keep a half-updated window shape.
            ics.info.window_sequence = WindowSequence::OnlyLong;
            // `Err(Error::invalid(...))` is the failure variant for malformed
            // input; the string names the profile restriction.
            return Err(Error::invalid(
                "aac: AAC-LD is only defined for ONLY_LONG_SEQUENCE",
            ));
        }
        // Save the previous window shape for the overlap-add transition.
        ics.prev_kbd = ics.info.window_shape_kbd;
        // `read_bool()?` reads the one window_shape bit: false sine, true KBD.
        ics.info.window_shape_kbd = r.read_bool()?;
    }
    // The grouping is rebuilt in the Vec the ICS already owns (capacity <= 8
    // after the first short block): a fresh `vec!` per channel per frame was
    // an allocation plus a free.
    ics.info.num_window_groups = 1;
    // `&mut` borrows the length vector for mutation so `clear`/`push` reuse its
    // allocation instead of building a new Vec.
    let groups = &mut ics.info.window_group_length;
    // `clear()` keeps the allocation and drops the logical entries.
    groups.clear();
    // `push(1)` starts with one group holding one window.
    groups.push(1);
    // No prediction unless the fields below say otherwise.
    ics.predictor_present = false;
    // Short windows have their own branch: eight windows, 4-bit max_sfb,
    // seven grouping bits and the short band table.
    if ics.info.window_sequence == WindowSequence::EightShort {
        // `read_u8(4)?` reads the 4-bit max_sfb and `?` checks the read.
        ics.info.max_sfb = r.read_u8(4)?;
        // Borrow the group lengths again to append per the seven grouping bits.
        let group_lengths = &mut ics.info.window_group_length;
        // Seven bits describe windows 1..7 relative to the group before: a 1
        // adds the window to the current group, a 0 starts a new group.
        for _ in 0..7 {
            // `read_bool()?` reads one grouping bit.
            if r.read_bool()? {
                // `last_mut()` borrows the current group and `unwrap()` reads
                // its count; the group was pushed above, so it exists.
                // `+= 1` adds one more window to the group.
                *group_lengths.last_mut().unwrap() += 1;
            } else {
                // `push(1)` opens a new one-window group.
                group_lengths.push(1);
            }
        }
        // `len()` counts groups after the seven bits.
        ics.info.num_window_groups = ics.info.window_group_length.len();
        // Eight short windows make this block.
        ics.info.num_windows = 8;
        // `short_swb()` lends the 120- or 128-sample band table.
        ics.swb = sx.short_swb();
        // `as usize` indexes the 13-entry TNS table by the rate index.
        ics.tns_max_bands = TNS_MAX_SHORT[sx.sf_index as usize];
    } else {
        // Long windows signal a 6-bit max_sfb (up to 63 bands).
        ics.info.max_sfb = r.read_u8(6)?;
        // One long window covers the block.
        ics.info.num_windows = 1;
        // `long_swb()?` selects the long band table or fails for an
        // unsupported low-delay rate; `?` returns the unsupported error.
        ics.swb = sx.long_swb()?;
        // `as usize` indexes the TNS table rows by the rate index.
        let i = sx.sf_index as usize;
        // Low-delay lengths use the 480/512 table, standard long windows the
        // 1024/960 table; the match is an explicit if/else chain.
        ics.tns_max_bands = match (sx.low_delay(), sx.frame_len) {
            // Low-delay 480-sample tables.
            (true, 480) => TNS_MAX_BANDS_480[i],
            // Other low-delay lengths use the 512 table.
            (true, _) => TNS_MAX_BANDS_512[i],
            // Standard long windows use the main table.
            _ => TNS_MAX_LONG[i],
        };
        // ELD has no predictor_data_present field in its syntax.
        if !sx.eld() {
            // `read_bool()?` reads predictor_data_present.
            ics.predictor_present = r.read_bool()?;
            // No reset group unless Main signals one below.
            ics.predictor_reset_group = 0;
        }
        // Only a block that signalled predictor data carries any prediction fields.
        if ics.predictor_present {
            // Main uses the backward-adaptive prediction fields; the other
            // profiles carry LTP, and AAC-LC has no prediction at all.
            if sx.aot == aot::AAC_MAIN {
                // `read_bool()?` reads predictor_reset.
                if r.read_bool()? {
                    // `read_u8(5)?` reads the 5-bit reset group (1..=30).
                    ics.predictor_reset_group = r.read_u8(5)?;
                    // Group 0 and groups above 30 are invalid per the syntax.
                    if ics.predictor_reset_group == 0 || ics.predictor_reset_group > 30 {
                        // Malformed reset group.
                        return Err(Error::invalid("aac: invalid predictor reset group"));
                    }
                }
                // `min` caps the flag count at the profile's band limit, and
                // `as usize` makes the table value a length.
                let pred_count = (ics.info.max_sfb as usize).min(AAC_PRED_SFB_MAX[i] as usize);
                // `iter_mut` borrows the fixed flag array; `take(pred_count)`
                // stops at the legal band count.
                for used in ics.prediction_used.iter_mut().take(pred_count) {
                    // `read_bool()?` reads one prediction_used flag.
                    *used = r.read_bool()?;
                }
            } else if sx.aot == aot::AAC_LC || sx.aot == aot::ER_AAC_LC {
                // AAC-LC has no prediction tool, so the bit cannot be set in a
                // legal LC stream.
                return Err(Error::invalid("aac: prediction is not allowed in AAC-LC"));
            } else {
                // ER AAC-LD's LTP syntax is parsed nowhere in this decoder.
                if sx.aot == aot::ER_AAC_LD {
                    // Legal stream, unsupported feature.
                    return Err(Error::unsupported("aac: LTP in ER AAC-LD is not supported"));
                }
                // `read_bool()?` reads ltp_data_present for this channel.
                ics.ltp.present = r.read_bool()?;
                // Only a present LTP record has lag, gain and band flags.
                if ics.ltp.present {
                    // `as usize` supplies the band count as a length.
                    let m = ics.info.max_sfb as usize;
                    // `&mut ics.ltp` borrows the record for decoding while
                    // `ics` also supplies the band count; `?` propagates a
                    // truncated LTP field.
                    decode_ltp(r, &mut ics.ltp, m)?;
                }
            }
        }
    }
    // A table with N+1 boundaries has N bands; the last entry is the end of
    // the highest band, not the start of another.
    ics.info.num_swb = ics.swb.len() - 1;
    // A max_sfb above the table's band count would index past the table in
    // later loops, so refuse the frame and clear max_sfb so a reused channel
    // stays in a defined state.
    if ics.info.max_sfb as usize > ics.info.num_swb {
        ics.info.max_sfb = 0;
        return Err(Error::invalid(
            "aac: max_sfb exceeds the number of scalefactor bands",
        ));
    }
    // `Ok(())` reports a fully parsed side-information block.
    return Ok(());
}

/// What:
///     `decode_ics` is the one-channel spectral parser re-exported from
///     `channel_spectral.rs`,
///     so callers read one channel's `individual_channel_stream`
///     through this module.
/// Why:
///     The frame and element parsers import channel helpers from `channel`;
///     re-exporting the entry point keeps that import surface stable while the
///     implementation lives beside its siblings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // export { decodeIcs } from './channel_spectral.ts';
/// ```
pub(crate) use super::channel_spectral::decode_ics;
/// What:
///     `Tns` is the parsed TNS record (present flag and per-window filters),
///     re-exported from `channel_tns.rs` for the same import surface.
/// Why:
///     The frame parser,
///     channel data and tools all name one `Tns` type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // export type { Tns } from './channel_tns.ts';
/// ```
pub(crate) use super::channel_tns::Tns;

/// What:
///     `skip_gain_control` consumes the SSR `gain_control_data` fields of one
///     channel without storing them (ISO/IEC 14496-3 §4.4.2.7's
///     `ssr_gain_control_data`).
/// Why:
///     SSR's gain-control filterbank is not implemented anywhere in practice,
///     and the reference decoders discard the data too;
///     skipping the exact
///     bit count keeps the reader at the right position for the spectral data
///     that follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function skipGainControl(r: BitReader, seq: WindowSequence): void {
///   const [wdNum, wdTest, aloc] = [[1,false,5],[2,true,2],[8,false,2],[2,true,5]][seq];
///   const maxBand = r.readBits(2);
///   for (let band = 0; band < maxBand; band++) for (let wd = 0; wd < wdNum; wd++) {
///     const n = r.readBits(3);
///     for (let i = 0; i < n; i++) r.skip(4 + ((wd === 0 && wdTest) ? 4 : aloc));
///   }
/// }
/// ```
pub(crate) fn skip_gain_control(
    r: &mut BitReader,
    seq: WindowSequence,
) -> Result<()> {
    // Per window sequence: how many window groups' gain data follow, whether
    // the first group carries a test bit, and how many allocation bits each
    // band adjustment has. Indexed by `seq as usize` (0 long, 1 start,
    // 2 eight short, 3 stop).
    // `[(usize, bool, u32); 4]` is a fixed inline array of triples; each
    // triple holds an unsigned count, a flag and a bit count. `usize` is the
    // loop bound, `bool` the test flag, `u32` the bit count accepted by
    // `read_bits`.
    let mode: [(usize, bool, u32); 4] = [(1, false, 5), (2, true, 2), (8, false, 2), (2, true, 5)];
    // `as usize` converts the enum's numeric discriminant to an index.
    let (wd_num, wd_test, aloc) = mode[seq as usize];
    // `read_bits(2)?` reads max_band (0..=3) and `?` checks truncation.
    let max_band = r.read_bits(2)?;
    // Each band has gain data for every window in the active groups.
    for _ in 0..max_band {
        // `wd` counts the window groups.
        for wd in 0..wd_num {
            // `read_bits(3)?` reads how many adjustments follow for this band.
            let adjust_num = r.read_bits(3)?;
            // Each adjustment is one 4-bit level field plus `aloc` bits, or 4
            // bits more for the first group of a start/stop window that has a
            // test bit.
            for _ in 0..adjust_num {
                // `r.skip(...)` consumes the bits; `as usize` widens the count.
                r.skip(4 + if wd == 0 && wd_test { 4 } else { aloc as usize })?;
            }
        }
    }
    // `Ok(())` reports that the reader now sits at the next syntax field.
    return Ok(());
}

/// What:
///     `ChannelData` is one channel's decoded payload for the current frame:
///     `band_type` (one codebook or special marker per group-band slot),
///     `sfo` (one scalefactor offset,
///     intensity position or noise energy per
///     slot),
///     the four TNS filter lists (`tns`),
///     the dequantised spectrum
///     (`coeffs`,
///     1024 coefficients with 8 short windows at stride 128) and the
///     reused integer scratch buffer (`quant`).
/// Why:
///     The spectral decoder fills these fields from the bitstream;
///     dequantisation,
///     stereo tools,
///     prediction,
///     TNS and the filterbank then
///     read them.
///     Keeping the records per channel lets a frame reuse the
///     buffers instead of allocating a spectrum per packet.
///     `#[derive(Clone)]` copies the payload when a channel element is cloned
///     in the decoder's element table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChannelData = { bandType: number[]; sfo: number[]; tns: Tns; coeffs: number[]; quant: number[] };
/// ```
#[derive(Clone)]
pub struct ChannelData {
    /// What:
    ///     `band_type: [u8; 128]` holds one 4-bit codebook number per
    ///     `group * max_sfb + band` slot:
    ///     0 zero band,
    ///     1..=11 Huffman
    ///     codebooks,
    ///     13 perceptual noise,
    ///     14/15 intensity stereo.
    /// Why:
    ///     Scalefactor decoding needs to know which marker each band carries
    ///     before reading deltas,
    ///     and dequantisation needs the codebook per
    ///     band to choose zero,
    ///     noise or regular scaling;
    ///     128 slots cover the
    ///     largest eight-short grouping (8 groups times at most 14 bands) and
    ///     every long layout (at most 51 bands).
    ///     `u8` holds the 4-bit codebook field;
    ///     `u16` or `usize` would waste
    ///     space in a table cleared every frame,
    ///     and the array is fixed because
    ///     the largest possible band count is known at compile time.
    pub band_type: [u8; 128],
    /// What:
    ///     `sfo: [i32; 128]` holds the per-slot scalefactor value: for regular
    ///     bands the absolute scalefactor (0..=255), for intensity bands the
    ///     intensity position (-155..=100), for noise bands the noise energy
    ///     (-100..=155).
    /// Why:
    ///     The dequantiser turns a regular value into `2^(0.25 * (sf - 100))`
    ///     and a noise energy into `2^(0.25 * energy)`; intensity stereo
    ///     turns a position into `2^(-0.25 * pos)`. One signed slot per band
    ///     carries all three because the parser decodes them with separate
    ///     running offsets but stores one number each.
    ///     `i32` is the parser's delta-accumulated signed width (deltas are
    ///     -60 plus a Huffman code and the ranges fit easily); `i16` would hold
    ///     the final values but not the running offsets before range checks.
    pub sfo: [i32; 128],
    /// What:
    ///     `tns: Tns` is this frame's TNS filter list,
    ///     reset to empty when
    ///     the channel has no TNS data.
    /// Why:
    ///     `apply_tns` reads the filters after dequantisation,
    ///     and a frame
    ///     without TNS must clear the previous frame's filters so they are not
    ///     applied twice.
    pub tns: Tns,
    /// What:
    ///     `coeffs: Vec<f32>` is the channel's 1024 dequantised spectral
    ///     coefficients (or eight 128-coefficient short windows laid out back
    ///     to back),
    ///     the input to TNS,
    ///     prediction,
    ///     coupling and the inverse
    ///     transform.
    /// Why:
    ///     The buffer is owned and reused across frames so the hot decode path
    ///     does not allocate a spectrum per packet;
    ///     its sibling `[f32; 1024]`
    ///     would also work but moving or cloning a channel would copy it by
    ///     value,
    ///     while `Vec<f32>` moves a pointer.
    ///     `f32` is the sample type of the decoder and the player.
    pub coeffs: Vec<f32>,
    /// What:
    ///     `quant: Vec<i32>` is a 1024-entry integer scratch buffer for the
    ///     signed quantised coefficients,
    ///     reused across frames.
    /// Why:
    ///     Without a pulse tool,
    ///     spectral decoding writes dequantised floats
    ///     straight into `coeffs`;
    ///     with pulses,
    ///     the integers must first be
    ///     decoded,
    ///     pulse-edited and only then raised to the 4/3 power.
    ///     The
    ///     scratch keeps that two-step path allocation-free.
    ///     Its value is never relied on between frames:
    ///     the spectral decoder
    ///     fills exactly the bands it reads back.
    ///     `Vec<i32>` is chosen over an
    ///     inline array for the same move-cheap reason as `coeffs`,
    ///     and `i32`
    ///     holds signed quantised values and escape magnitudes up to 8191.
    pub quant: Vec<i32>,
}

/// What:
///     `impl Default for ChannelData` builds an empty channel payload:
///     zeroed band types and scalefactors,
///     no TNS filters,
///     a zeroed 1024-float
///     spectrum and a zeroed 1024-integer scratch.
/// Why:
///     `Sce::new` starts every channel from this record,
///     and `rewind_lc`
///     overwrites it field by field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultChannelData(): ChannelData { return { bandType: zeros(128), sfo: zeros(128), tns: defaultTns(), coeffs: zeros(1024), quant: zeros(1024) }; }
/// ```
impl Default for ChannelData {
    /// What:
    ///     `ChannelData::default()` returns the zeroed payload above.
    /// Why:
    ///     Every channel slot is created with defined silence and scratch
    ///     buffers before its first frame is parsed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function defaultChannelData(): ChannelData { /* fields as on the struct */ }
    /// ```
    fn default() -> Self {
        // `Self { ... }` builds the record; `[0; 128]` and `[0; 128]` are
        // fixed inline zero arrays, `vec![0.0; 1024]` and `vec![0; 1024]`
        // allocate the two reusable buffers once per channel.
        return Self {
            band_type: [0; 128],
            sfo: [0; 128],
            // `Tns::default()` is the empty filter list record.
            tns: Tns::default(),
            coeffs: vec![0.0; 1024],
            quant: vec![0; 1024],
        };
    }
}

/// What:
///     `lcg_random` advances the reference decoder's perceptual-noise generator
///     by one step:
///     `state * 1664525 + 1013904223` modulo 2^32.
/// Why:
///     A noise band carries only its energy,
///     not its samples;
///     the decoder must
///     invent noise of that energy.
///     Using the reference's exact linear
///     congruential recurrence (and seed `INITIAL_RNG`) makes every decoder
///     produce the same noise samples,
///     so a PNS song compares sample-exact
///     with FFmpeg rather than merely sounding equally loud.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lcgRandom(prev: number): number { return (Math.imul(prev, 1664525) + 1013904223) >>> 0; }
/// ```
#[inline]
pub fn lcg_random(prev: u32) -> u32 {
    // `wrapping_mul` and `wrapping_add` keep the arithmetic modulo 2^32;
    // plain `*` and `+` would panic on overflow in debug builds.
    return prev.wrapping_mul(1664525).wrapping_add(1013904223);
}

/// What:
///     `Pulse` is the pulse tool's payload for one long window:
///     up to four
///     pulse positions (`pos`) and signed amplitudes (`amp`),
///     and the count
///     `n` (1..=4) that is present.
/// Why:
///     The AAC pulse tool refines the quantised integers at up to four
///     coefficients to sharpen transients without spending bits on the whole
///     band.
///     The parser fills this record during `decode_ics`,
///     and
///     `dequantise_bands` applies it to the integer spectrum before the 4/3
///     power curve,
///     which is why a pulsed frame cannot use the fused
///     decode-and-dequantise path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pulse = { pos: number[]; amp: number[]; n: number };
/// ```
pub(crate) struct Pulse {
    /// What:
    ///     `pos: [usize; 4]` holds the spectral line index of each pulse
    ///     (0-based within the long window,
    ///     below the last band boundary).
    /// Why:
    ///     The dequantiser looks up the band containing each pulse position to
    ///     check it is a regular band,
    ///     then edits that integer coefficient.
    ///     `usize` indexes the coefficient slices;
    ///     its siblings `u16` and
    ///     `u32` would each need casts,
    ///     and four entries cover the syntax's
    ///     maximum.
    pub(crate) pos: [usize; 4],
    /// What:
    ///     `amp: [i32; 4]` holds each pulse's signed magnitude change (the
    ///     syntax stores a 4-bit value 0..=15;
    ///     the reference treats it as a
    ///     positive amount added to a positive coefficient or subtracted from
    ///     a negative one).
    /// Why:
    ///     The quantiser turned the pulse into a bitstream field;
    ///     the
    ///     dequantiser adds it back to the unsigned magnitude with the
    ///     coefficient's own sign.
    ///     `i32` matches the integer spectrum's type;
    ///     `i8` would hold the
    ///     4-bit value but need a cast before adding.
    pub(crate) amp: [i32; 4],
    /// What:
    ///     `n: usize` is the number of valid pulses in the arrays (1..=4).
    /// Why:
    ///     The syntax stores `number_pulse + 1`;
    ///     loops use `n` so the unused
    ///     array entries stay zero.
    ///     `usize` is the loop bound,
    ///     matching `0..p.n`.
    pub(crate) n: usize,
}

/// What:
///     Unit tests for the per-channel side information and TNS parsing in
///     this file (and for the dequantiser,
///     through `channel_tests.rs`).
/// Why:
///     The rule `rust/tests-in-sidecars` keeps test code out of the shipped
///     channel module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './channel_tests.ts';
/// ```
#[cfg(test)]
#[path = "channel_tests.rs"]
mod tests;
