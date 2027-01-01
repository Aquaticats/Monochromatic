//! Reading CPE (channel pair),
//! CCE (coupling channel) and fill-element payloads.
//!
//! What:
//!     A channel pair element (CPE) carries two channels that may share one window and apply M/S stereo,
//!     AAC-Main prediction and intensity stereo;
//!     `decode_cpe` reads its common-window information,
//!     both individual channel streams and those stereo tools.
//!     A coupling channel element (CCE) carries a target list,
//!     coupling point and per-band gains;
//!     `decode_cce` reads that side information and its single channel spectrum.
//!     A fill element carries extension payloads whose 4-bit type selects SBR data
//!     (`decode_extension_payload` stores its raw bits on the preceding element),
//!     dynamic range metadata (skipped by length) or an unknown payload (skipped whole).
//! Why:
//!     Most stereo AAC is encoded as CPEs,
//!     multichannel efficiency often uses CCE coupling,
//!     and HE-AAC's high-frequency reconstruction arrives in fill elements.
//!     These three readers share the element state and bit-stream position rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function decodeCpe(decoder: Decoder, r: BitReader, at: [number, number]): void;
//! // function decodeCce(decoder: Decoder, r: BitReader, at: [number, number]): void;
//! // function decodeExtensionPayload(decoder: Decoder, r: BitReader, cnt: number, prev?: [[number, number], number]): number;
//! ```

/// What:
///     `decode_ics` reads one channel's individual stream (side info,
///     sections,
///     scalefactors,
///     pulses,
///     TNS and spectrum);
///     `decode_ltp` reads long-term prediction side information (lag,
///     coefficient,
///     used bands);
///     and `parse_ics_info` reads the shared window/grouping information for a common window.
/// Why:
///     `decode_cpe` calls `parse_ics_info` once for a shared window and `decode_ics` for each of the two channels,
///     and reads channel 1's LTP data with `decode_ltp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { decode_ics, decode_ltp, parse_ics_info } from './channel.ts';
/// ```
use super::channel::{
    decode_ics,
    decode_ltp,
    parse_ics_info,
};
/// What:
///     `TYPE_CPE` and `TYPE_SCE` are the element type codes for a channel pair and a single channel,
///     written into a CCE target list so a coupling target knows how to read its two-bit `ch_select`.
/// Why:
///     `decode_cce` records each coupled element's type as CPE or SCE;
///     a CPE target carries an explicit left/right/both selector,
///     an SCE target uses the single-channel code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { TYPE_CPE, TYPE_SCE } from './layout.ts';
/// ```
use super::layout::{
    TYPE_CPE,
    TYPE_SCE,
};
/// What:
///     `tools` is the spectral tools module,
///     read here for `apply_ms`,
///     `apply_is`
///     and `apply_prediction`,
///     which apply the stereo and prediction tools to a decoded CPE.
///     `Coupling` is the coupling side-information struct (`point`,
///     `targets`,
///     `gains`) that `decode_cce` fills in.
/// Why:
///     After reading both channels of a CPE,
///     `decode_cpe` runs M/S stereo,
///     Main prediction
///     and intensity stereo through these functions;
///     `decode_cce` stores its parsed side information as a `Coupling` value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { tools, type Coupling } from './tools.ts';
/// ```
use super::tools::{
    self,
    Coupling,
};
/// What:
///     `EXT_DYNAMIC_RANGE`,
///     `EXT_SBR_DATA` and `EXT_SBR_DATA_CRC` are the fill-payload type codes
///     for dynamic-range metadata (11),
///     SBR data without CRC (13) and SBR data with CRC (14).
/// Why:
///     `decode_extension_payload` matches the 4-bit extension type against these constants
///     to decide how much payload to read or skip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { EXT_DYNAMIC_RANGE, EXT_SBR_DATA, EXT_SBR_DATA_CRC } from './index.ts';
/// ```
use super::{
    EXT_DYNAMIC_RANGE,
    EXT_SBR_DATA,
    EXT_SBR_DATA_CRC,
};
/// What:
///     `BitReader` is the bit-level cursor over the packet bytes:
///     it reads unsigned fields of 1 to 32 bits most-significant-bit first,
///     booleans,
///     and skips a number of bits.
/// Why:
///     All three readers take `&mut BitReader` and advance it through the element payload,
///     so the frame parser knows where the next element starts.
///     Its sibling is a plain byte slice,
///     which cannot express the unaligned 1-,
///     2-,
///     3- and 4-bit fields AAC uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { BitReader } from '../bits.ts';
/// ```
use crate::bits::BitReader;
/// What:
///     `aot` is the Audio Object Type constant module,
///     read here for `AAC_MAIN` and `AAC_LC`.
/// Why:
///     AAC-Main needs backward-adaptive prediction applied to CPE channels,
///     while implicit Parametric Stereo in an unknown-SBR fill payload is only enabled for AAC-LC.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { aot } from '../config.ts';
/// ```
use crate::config::aot;
/// What:
///     `SCALEFACTOR_BOOK` is the AAC scalefactor Huffman codebook:
///     `decode(r)` reads one code and returns an index 0 to 120 that becomes a delta after subtracting 60.
/// Why:
///     A coupling channel stores each band's gain as scalefactor-coded deltas relative to a running gain,
///     the same compact coding individual channel scalefactors use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { SCALEFACTOR_BOOK } from '../tables.ts';
/// ```
use crate::tables::SCALEFACTOR_BOOK;
/// What:
///     `Error` is the crate's error type (with `invalid` and `unsupported` constructors),
///     and `Result<T>` is shorthand for `Result<T, Error>`.
/// Why:
///     These readers return `Result<()>` or `Result<usize>` and report malformed values such as
///     `ms_mask_present = 3` through `Error::invalid`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { Error, type Result } from '../lib.ts';
/// ```
use crate::{
    Error,
    Result,
};

/// What:
///     `impl super::Decoder` adds the element payload readers to the decoder type.
/// Why:
///     They mutate the decoder's element table and noise generator state,
///     so they are methods on `Decoder` while living in their own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class Decoder { /* element readers */ }
/// ```
impl super::Decoder {
    /// What:
    ///     `decode_cpe(r, at)` reads one channel pair element at table slot `at`:
    ///     an optional common window (always present for ELD),
    ///     shared `ics_info` and window grouping,
    ///     an M/S stereo mask (`ms_mask_present` 0 none,
    ///     1 explicit bits,
    ///     2 all bands,
    ///     3 forbidden),
    ///     two individual channel streams,
    ///     and then applies M/S stereo,
    ///     AAC-Main prediction and intensity stereo to the pair.
    /// Why:
    ///     A CPE holds stereo music.
    ///     If its channels share a window (common_window true),
    ///     stereo tools can mix them;
    ///     if not,
    ///     the two channels are decoded independently.
    ///     The order of tools matters:
    ///     M/S and prediction change both spectra before intensity copies band gains from channel 0 into channel 1.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // decodeCpe(r: BitReader, at: [number, number]): void {
    /// //   const el = this.elements[at[0]][at[1]]!;
    /// //   const commonWindow = this.syntax.eld() || r.readBool();
    /// //   el.commonWindow = commonWindow; el.msPresent = 0;
    /// //   if (commonWindow) { parseIcsInfo(r, this.syntax, el.ch[0].ics); shareWindowInfo(el.ch[0].ics, el.ch[1].ics); maybeReadLtp1(r, el); readMsMask(r, el); }
    /// //   decodeIcs(r, this.syntax, el.ch[0], commonWindow, this.rng); decodeIcs(r, this.syntax, el.ch[1], commonWindow, this.rng);
    /// //   if (commonWindow && el.msPresent !== 0) applyMs(el.ch[0].ics, el.msMask, el.ch[0].data, el.ch[1].data);
    /// //   if (this.syntax.aot === AAC_MAIN) for (const c of el.ch) applyPrediction(c.ics, this.syntax.sfIndex, c.data.coeffs, c.pred, c.predInit);
    /// //   applyIs(el.ch[1].ics, el.msPresent !== 0, el.msMask, el.ch[0].data, el.ch[1].data);
    /// // }
    /// ```
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(super) fn decode_cpe(
        &mut self,
        r: &mut BitReader,
        at: (usize, usize),
    ) -> Result<()> {
        // What: `sx` copies the stream syntax (object type, frequency index, frame length)
        // and `rng` borrows the decoder's noise generator mutably for this frame's PNS bands.
        // Why: Both channel streams need the same syntax and share the one PNS sequence
        // so noise-coded bands follow the reference decoder's random order.
        // In TS you'd write (pseudocode):
        // ```ts
        // const sx = this.syntax; const rng = this.rng;
        // ```
        let sx = self.syntax;
        let rng = &mut self.rng;
        // Cannot fail: `at` comes from `get_che`, which returns only allocated slots (`instance`).
        // What: `let el = self.elements[at.0][at.1].as_mut().unwrap();` borrows the boxed
        // element at the slot `get_che` returned, as a mutable reference.
        // Why: The whole element (both channels, mask and common-window state) is written here.
        // Gotcha: `.unwrap()` cannot fail by the contract recorded above it.
        // In TS you'd write (pseudocode):
        // ```ts
        // const el = this.elements[at[0]][at[1]]!;
        // ```
        let el = self.elements[at.0][at.1].as_mut().unwrap();
        // What: `common_window` is true for ER AAC-ELD (whose syntax omits the bit)
        // or when the next bit read from the stream is 1.
        // Why: When true the two channels share window sequence, shape, grouping and band tables,
        // which enables M/S and intensity stereo; when false each channel has its own.
        // Gotcha: `||` short-circuits: for ELD, `read_bool()` is not called because `eld()` is true.
        // In TS you'd write (pseudocode):
        // ```ts
        // const commonWindow = sx.eld() || r.readBool();
        // ```
        let common_window = sx.eld() || r.read_bool()?;
        // What: `el.common_window = common_window` and `el.ms_present = 0` store the flag and
        // reset the M/S mask code to "no M/S" before reading any mask.
        // Why: A non-common window leaves M/S absent; resetting first avoids keeping a previous
        // frame's mask code.
        // In TS you'd write (pseudocode):
        // ```ts
        // el.commonWindow = commonWindow; el.msPresent = 0;
        // ```
        el.common_window = common_window;
        el.ms_present = 0;
        // What: `if common_window` handles the shared window information, channel 1's
        // non-Main LTP data and the M/S mask.
        // Why: Those fields exist only in the common-window CPE syntax.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (commonWindow) { ... }
        // ```
        if common_window {
            // What: `parse_ics_info(r, &sx, &mut el.ch[0].ics)?` reads the shared `ics_info` into
            // channel 0's side information and propagates a malformed-field error with `?`.
            // Why: Channel 0 is the template both channels copy below; `parse_ics_info` also
            // updates channel 0's previous window sequence and shape.
            // In TS you'd write (pseudocode):
            // ```ts
            // parseIcsInfo(r, sx, el.ch[0].ics);
            // ```
            parse_ics_info(r, &sx, &mut el.ch[0].ics)?;
            // What: `kbd1` saves channel 1's old `window_shape_kbd` before channel 1's side
            // information is overwritten by channel 0's copy.
            // Why: Each channel needs its own previous frame's window shape for the overlap transition;
            // channel 0's previous shape belongs to channel 0, not channel 1.
            // In TS you'd write (pseudocode):
            // ```ts
            // const kbd1 = el.ch[1].ics.info.window_shape_kbd;
            // ```
            let kbd1 = el.ch[1].ics.info.window_shape_kbd;
            // Channel 1 takes channel 0's ICS, its grouping copied into the
            // Vec channel 1 already owns (a plain clone allocated a new one
            // and freed the old every CPE frame).
            // What: This sequence moves both channels' `window_group_length` vectors out with
            // `std::mem::take`, copies channel 0's grouping into channel 1's existing vector with
            // `clone_from` (reusing its allocation), copies channel 0's whole `ics` into channel 1,
            // then restores each channel's own grouping vector.
            // Why: The two channels share current window/grouping/prediction data when common_window
            // is true, but each must keep its own heap vector and its own previous window shape.
            // `clone_from` avoids allocating and freeing a vector on every common-window CPE frame.
            // Gotcha: `std::mem::take` swaps the field with `Vec::new()` temporarily;
            // the two fields are restored at the end of the block, and `el.ch[1].ics = ...clone()`
            // would otherwise drop channel 1's old vector.
            // In TS you'd write (pseudocode):
            // ```ts
            // const g0 = el.ch[0].ics.info.windowGroupLength;
            // const g1 = el.ch[1].ics.info.windowGroupLength.cloneInto(el.ch[1].ics.info.windowGroupLength);
            // el.ch[1].ics = clone(el.ch[0].ics);
            // el.ch[0].ics.info.windowGroupLength = g0; el.ch[1].ics.info.windowGroupLength = g1;
            // ```
            let g0 = std::mem::take(&mut el.ch[0].ics.info.window_group_length);
            let mut g1 = std::mem::take(&mut el.ch[1].ics.info.window_group_length);
            g1.clone_from(&g0);
            el.ch[1].ics = el.ch[0].ics.clone();
            el.ch[0].ics.info.window_group_length = g0;
            el.ch[1].ics.info.window_group_length = g1;
            // What: `el.ch[1].ics.prev_kbd = kbd1` restores channel 1's saved previous window shape.
            // Why: The cloned channel 0 side info carried channel 0's previous shape; overlap
            // for channel 1 must use channel 1's own previous shape.
            el.ch[1].ics.prev_kbd = kbd1;
            // What: `if el.ch[1].ics.predictor_present && sx.aot != aot::AAC_MAIN`
            // checks for prediction data in a common-window non-Main profile (AAC-LTP).
            // For such a channel it reads `ltp.present`, and if set, reads the LTP lag,
            // coefficient and used bands with `decode_ltp` up to `max_sfb`.
            // Why: AAC Main prediction is shared through channel 0's cloned prediction fields;
            // LTP carries its own presence bit and parameters for the second channel.
            // In TS you'd write (pseudocode):
            // ```ts
            // if (el.ch[1].ics.predictorPresent && sx.aot !== AAC_MAIN) {
            //   el.ch[1].ics.ltp.present = r.readBool();
            //   if (el.ch[1].ics.ltp.present) decodeLtp(r, el.ch[1].ics.ltp, el.ch[1].ics.info.max_sfb);
            // }
            // ```
            if el.ch[1].ics.predictor_present && sx.aot != aot::AAC_MAIN {
                el.ch[1].ics.ltp.present = r.read_bool()?;
                if el.ch[1].ics.ltp.present {
                    // What: `m` is the number of scalefactor bands from channel 0's shared info;
                    // `decode_ltp(r, &mut el.ch[1].ics.ltp, m)?` reads one `used` flag per band.
                    // Why: LTP side information is sized to the same band layout both channels share.
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const m = el.ch[1].ics.info.max_sfb; decodeLtp(r, el.ch[1].ics.ltp, m);
                    // ```
                    let m = el.ch[1].ics.info.max_sfb as usize;
                    decode_ltp(r, &mut el.ch[1].ics.ltp, m)?;
                }
            }
            // What: `msp` reads the 2-bit `ms_mask_present` code; value 3 is reserved and returns
            // an `Error::invalid` naming it.
            // Why: Values 0, 1 and 2 select no M/S, per-band mask bits, or M/S on every band;
            // 3 has no defined meaning so a stream carrying it is malformed.
            // In TS you'd write (pseudocode):
            // ```ts
            // const msp = r.readU8(2); if (msp === 3) throw invalid("aac: ms_mask_present = 3 is reserved");
            // ```
            let msp = r.read_u8(2)?;
            if msp == 3 {
                return Err(Error::invalid("aac: ms_mask_present = 3 is reserved"));
            }
            // What: `el.ms_present = msp` stores the code for `apply_is` and rewind checks.
            // Why: Later tools need to know whether M/S was present, not just the mask bits.
            el.ms_present = msp;
            // What: `info` borrows the shared side information; `n` is
            // `num_window_groups * max_sfb` (the number of mask entries used);
            // the loop fills the first `n` entries of `el.ms_mask`:
            // code 1 reads one bool per band, code 2 sets every band true, else false.
            // Why: `ms_mask` is a fixed 128-entry vector; only entries for this frame's
            // groups and bands matter, and each of the three codes maps to its mask.
            // Gotcha: `.iter_mut().take(n)` stops after `n` entries so a malformed huge count
            // cannot walk past the 128-entry vector.
            // In TS you'd write (pseudocode):
            // ```ts
            // const info = el.ch[0].ics.info; const n = info.num_window_groups * info.max_sfb;
            // for (let i = 0; i < n; i++) el.msMask[i] = msp === 1 ? r.readBool() : msp === 2;
            // ```
            let info = &el.ch[0].ics.info;
            let n = info.num_window_groups * info.max_sfb as usize;
            for mask in el.ms_mask.iter_mut().take(n) {
                // What: The `match msp` chooses each mask entry:
                // `1 => r.read_bool()?` reads one explicit bit through `?`,
                // `2 => true` sets all bands to M/S, `_ => false` (code 0) clears them.
                // Why: The three legal `ms_mask_present` codes encode the mask in these ways.
                // Gotcha: `r.read_bool()?` inside a match arm is an expression returning the `bool`
                // or propagating an `Error`.
                // In TS you'd write (pseudocode):
                // ```ts
                // *mask = msp === 1 ? r.readBool() : msp === 2 ? true : false;
                // ```
                *mask = match msp {
                    1 => r.read_bool()?,
                    2 => true,
                    _ => false,
                };
            }
        }
        // What: `{ let [c0, c1] = &mut el.ch; decode_ics(... c0 ...)?; decode_ics(... c1 ...)?; }`
        // splits the element's two-channel array into mutable borrows `c0` and `c1` and reads
        // each channel's individual stream, passing `common_window` so `decode_ics` skips
        // shared window information when it was already read.
        // Why: Both channels borrow `rng` (the shared noise generator) and their own channel state;
        // splitting the array gives two disjoint mutable channel borrows at once.
        // In TS you'd write (pseudocode):
        // ```ts
        // decodeIcs(r, sx, el.ch[0].ics, el.ch[0].data, commonWindow, rng);
        // decodeIcs(r, sx, el.ch[1].ics, el.ch[1].data, commonWindow, rng);
        // ```
        {
            let [c0, c1] = &mut el.ch;
            decode_ics(r, &sx, &mut c0.ics, &mut c0.data, common_window, rng)?;
            decode_ics(r, &sx, &mut c1.ics, &mut c1.data, common_window, rng)?;
        }
        // What: `if common_window && el.ms_present != 0` applies M/S stereo with
        // `tools::apply_ms(&c0.ics, &el.ms_mask, &mut c0.data, &mut c1.data)`.
        // Why: M/S replaces left/right with mid/side for masked bands; it is a linear
        // sum and difference on the two spectra, so it must run before intensity stereo.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (commonWindow && el.msPresent !== 0) applyMs(el.ch[0].ics, el.msMask, el.ch[0].data, el.ch[1].data);
        // ```
        if common_window && el.ms_present != 0 {
            let [c0, c1] = &mut el.ch;
            tools::apply_ms(&c0.ics, &el.ms_mask, &mut c0.data, &mut c1.data);
        }
        // What: `if sx.aot == aot::AAC_MAIN` loops over both channels and calls
        // `tools::apply_prediction(ics, sf_index, &mut data.coeffs, pred, init)`
        // with split field borrows of each channel's side info, data, predictor states and init flag.
        // Why: AAC Main predicts each channel's spectrum backward adaptively from its own
        // previous coefficients; the prediction state persists across frames per channel.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sx.aot === AAC_MAIN) for (const c of el.ch) applyPrediction(c.ics, sx.sfIndex, c.data.coeffs, c.pred, c.predInit);
        // ```
        if sx.aot == aot::AAC_MAIN {
            for c in &mut el.ch {
                let (ics, data, pred, init) = (&c.ics, &mut c.data, &mut c.pred, &mut c.pred_init);
                tools::apply_prediction(ics, sx.sf_index, &mut data.coeffs, pred, init);
            }
        }
        // What: `tools::apply_is(&c1.ics, el.ms_present != 0, &el.ms_mask, &c0.data, &mut c1.data)`
        // applies intensity stereo: it reconstructs channel 1's intensity bands as a scaled
        // and possibly sign-flipped copy of channel 0's spectrum.
        // Why: Intensity-coded bands carry only a position scalefactor on channel 1;
        // M/S presence flips the sign convention, so both values are passed.
        // In TS you'd write (pseudocode):
        // ```ts
        // applyIs(el.ch[1].ics, el.msPresent !== 0, el.msMask, el.ch[0].data, el.ch[1].data);
        // ```
        let [c0, c1] = &mut el.ch;
        tools::apply_is(
            &c1.ics,
            el.ms_present != 0,
            &el.ms_mask,
            &c0.data,
            &mut c1.data,
        );
        // What: `return Ok(());` reports that the CPE was read and its stereo tools applied.
        // Why: The frame parser then continues with the next element tag.
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    ///     `decode_cce(r, at)` reads one coupling channel element at table slot `at`:
    ///     its two-bit coupling point (0 before TNS,
    ///     1 between TNS and IMDCT,
    ///     3 after IMDCT),
    ///     a 3-bit `num_coupled` count of coupled elements (the loop reads one more than that),
    ///     each target's CPE/SCE type,
    ///     tag and `ch_select`,
    ///     a sign bit and 2-bit scale selector,
    ///     the CCE's own single channel stream,
    ///     and then a gain table:
    ///     one gain row per target channel,
    ///     either a single value for independent (after-IMDCT) coupling or per-band values for dependent coupling,
    ///     read as Huffman-coded gain deltas.
    /// Why:
    ///     A CCE channel carries a mix of other channels so extra loudspeakers can be coded cheaply.
    ///     Its targets and gains tell `apply_coupling` how much of that mix to add to each target channel
    ///     at the right point around TNS and the transform.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // decodeCce(r: BitReader, at: [number, number]): void {
    /// //   const el = this.elements[at[0]][at[1]]!;
    /// //   let point = 2 * r.readU8(1);
    /// //   const numCoupled = r.readBits(3);
    /// //   let numGain = 0, targets = [];
    /// //   for (let i = 0; i <= numCoupled; i++) {
    /// //     numGain += 1; const isCpe = r.readBool(); const id = r.readU8(4);
    /// //     const chSelect = isCpe ? r.readU8(2) : 2; if (isCpe && chSelect === 3) numGain += 1;
    /// //     targets.push([isCpe ? TYPE_CPE : TYPE_SCE, id, chSelect]);
    /// //   }
    /// //   point += Number(r.readBool() || (point >> 1) !== 0);
    /// //   const sign = r.readBool(); const scale = [1.0905077, 1.1892071, Math.SQRT2, 2][r.readBits(2)];
    /// //   decodeIcs(r, this.syntax, el.ch[0].ics, el.ch[0].data, false, this.rng);
    /// //   /* allocate numGain gain rows of 128 floats and fill them by the rules below */
    /// //   el.coup = { point, targets, gains };
    /// // }
    /// ```
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(super) fn decode_cce(
        &mut self,
        r: &mut BitReader,
        at: (usize, usize),
    ) -> Result<()> {
        // What: `sx` copies the syntax and `rng` borrows the noise generator for the CCE's
        // single channel stream.
        // Why: `decode_ics` below needs both without borrowing `self` again.
        // In TS you'd write (pseudocode):
        // ```ts
        // const sx = this.syntax; const rng = this.rng;
        // ```
        let sx = self.syntax;
        let rng = &mut self.rng;
        // Cannot fail: `at` comes from `get_che`, which returns only allocated slots (`instance`).
        // What: `let el = self.elements[at.0][at.1].as_mut().unwrap();` borrows the CCE element
        // at the allocated slot.
        // Why: The parser fills its channel spectrum and coupling description in place.
        // In TS you'd write (pseudocode):
        // ```ts
        // const el = this.elements[at[0]][at[1]]!;
        // ```
        let el = self.elements[at.0][at.1].as_mut().unwrap();
        // What: `point = 2 * r.read_u8(1)?` reads the first coupling-point bit and shifts it
        // into bit 1 (0 or 2); `num_coupled = r.read_bits(3)? as usize` reads the 3-bit count.
        // Why: The target loop runs `num_coupled + 1` times because the field stores count minus one.
        // Gotcha: `as usize` casts the `u32` bit field to the index type `usize` for the loop.
        // In TS you'd write (pseudocode):
        // ```ts
        // let point = 2 * r.readU8(1); const numCoupled = r.readBits(3);
        // ```
        let mut point = 2 * r.read_u8(1)?;
        let num_coupled = r.read_bits(3)? as usize;
        // What: `num_gain` counts how many gain rows the target list needs;
        // `targets` is the growable list of `(element type, tag, ch_select)` tuples.
        // Why: Each target channel gets one gain row, and a CPE with separate left/right gains
        // (`ch_select == 3`) gets two.
        // In TS you'd write (pseudocode):
        // ```ts
        // let numGain = 0; const targets = [];
        // ```
        let mut num_gain = 0usize;
        let mut targets = Vec::new();
        // What: `for _ in 0..=num_coupled` reads one target per iteration (inclusive range):
        // it increments `num_gain`, reads `is_cpe` (1 bit) and `id` (4 bits),
        // reads `ch_select` (2 bits) for a CPE or sets it to 2 for an SCE,
        // adds another gain row when a CPE selects 3, and pushes the target tuple.
        // Why: A target list with CPEs can address both channels together, one channel, or both
        // with separate gains; an SCE target uses `ch_select = 2` (left channel only) so its
        // single `ch[0]` gets the gain.
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i <= numCoupled; i++) {
        //   numGain += 1; const isCpe = r.readBool(); const id = r.readU8(4);
        //   const chSelect = isCpe ? r.readU8(2) : 2; if (isCpe && chSelect === 3) numGain += 1;
        //   targets.push([isCpe ? TYPE_CPE : TYPE_SCE, id, chSelect]);
        // }
        // ```
        for _ in 0..=num_coupled {
            // What: `num_gain += 1` reserves one gain row for this target.
            // Why: Every target consumes at least one row of `coup.gains`.
            // In TS you'd write (pseudocode):
            // ```ts
            // numGain += 1;
            // ```
            num_gain += 1;
            // What: `is_cpe = r.read_bool()?` says whether this target is a two-channel pair;
            // `id = r.read_u8(4)?` reads its 4-bit element tag.
            // Why: The target is named by type and tag, and a CPE also needs a channel selector.
            // In TS you'd write (pseudocode):
            // ```ts
            // const isCpe = r.readBool(); const id = r.readU8(4);
            // ```
            let is_cpe = r.read_bool()?;
            let id = r.read_u8(4)?;
            // What: `ch_select` is read from 2 bits when `is_cpe` is true; value 3 adds a second
            // gain row; an SCE target gets the constant 2.
            // Why: Selector 0 shares one gain across both channels, 1 is right only, 2 is left only,
            // and 3 gives left and right separate gains.
            // In TS you'd write (pseudocode):
            // ```ts
            // const chSelect = isCpe ? (() => { const s = r.readU8(2); if (s === 3) numGain += 1; return s; })() : 2;
            // ```
            let ch_select = if is_cpe {
                // What: `s` is the 2-bit `ch_select` field; if it equals 3, `num_gain += 1`
                // reserves the extra row for separate left and right gains.
                // Why: A CPE with separate gains needs one row per channel instead of one shared row.
                // In TS you'd write (pseudocode):
                // ```ts
                // const s = r.readU8(2); if (s === 3) numGain += 1;
                // ```
                let s = r.read_u8(2)?;
                if s == 3 {
                    num_gain += 1;
                }
                // What: `s` is the tail value of the `if is_cpe` expression.
                // Why: The parser stores this selector in the target tuple.
                // In TS you'd write (pseudocode):
                // ```ts
                // s
                // ```
                s
            } else {
                // What: `2` is the selector stored for a single-channel target, meaning channel 0 only.
                // Why: `apply_coupling` treats selector 2 as "skip right channel"; an SCE has only `ch[0]`.
                // In TS you'd write (pseudocode):
                // ```ts
                // 2
                // ```
                2
            };
            // What: `targets.push((if is_cpe { TYPE_CPE } else { TYPE_SCE }, id, ch_select))`
            // appends one tuple whose first entry is the CPE or SCE element type code.
            // Why: `apply_coupling` matches the tuple against the current element's type and tag.
            // In TS you'd write (pseudocode):
            // ```ts
            // targets.push([isCpe ? TYPE_CPE : TYPE_SCE, id, chSelect]);
            // ```
            targets.push((if is_cpe { TYPE_CPE } else { TYPE_SCE }, id, ch_select));
        }
        // What: `point += u8::from(r.read_bool()? || (point >> 1) != 0);` reads one more bit
        // and adds 1 when that bit is set or when the first bit was 1 (point was 2).
        // Why: It maps the two bits onto coupling point 0 (before TNS), 1 (between TNS and IMDCT)
        // or 3 (after IMDCT): a first bit of 1 forces point 3 and the second bit is still consumed.
        // Gotcha: `r.read_bool()?` is the left operand of `||`, so it always reads a bit even when
        // `(point >> 1) != 0` is true; `u8::from(bool)` converts the resulting bool to 0 or 1.
        // In TS you'd write (pseudocode):
        // ```ts
        // point += Number(r.readBool() || (point >> 1) !== 0);
        // ```
        point += u8::from(r.read_bool()? || (point >> 1) != 0);
        // What: `sign` reads the one-bit gain sign flag and `scale` indexes a four-entry table
        // of f32 values `[1.090_507_7, 1.189_207_1, sqrt(2), 2.0]` with two bits.
        // Why: These four scales are the base factors from which `scale.powf(-gain)` builds
        // each coupling gain; the sign bit flips selected bands.
        // In TS you'd write (pseudocode):
        // ```ts
        // const sign = r.readBool();
        // const scale = [1.0905077, 1.1892071, Math.SQRT2, 2][r.readBits(2)];
        // ```
        let sign = r.read_bool()?;
        let scale =
            [1.090_507_7f32, 1.189_207_1, std::f32::consts::SQRT_2, 2.0][r.read_bits(2)? as usize];
        // What: `decode_ics(r, &sx, &mut el.ch[0].ics, &mut el.ch[0].data, false, rng)?`
        // reads the CCE's one channel stream with no common window.
        // Why: A coupling channel carries its own spectrum, later scaled into targets.
        // In TS you'd write (pseudocode):
        // ```ts
        // decodeIcs(r, sx, el.ch[0].ics, el.ch[0].data, false, rng);
        // ```
        decode_ics(r, &sx, &mut el.ch[0].ics, &mut el.ch[0].data, false, rng)?;
        // What: `info` is a clone of channel 0's `IcsInfo` (band grouping, max_sfb, window counts)
        // and `max_sfb` its band count as `usize`.
        // Why: The gain loop reads the info while writing `el.ch[0].data` later, and the clone
        // keeps the band metadata available without conflicting borrows; `max_sfb` is used per group.
        // In TS you'd write (pseudocode):
        // ```ts
        // const info = structuredClone(el.ch[0].ics.info); const maxSfb = info.max_sfb;
        // ```
        let info = el.ch[0].ics.info.clone();
        let max_sfb = info.max_sfb as usize;
        // What: `gains` is `num_gain` rows of 128 `f32` values, initially zero.
        // Why: One row holds one target channel's gain per band (up to 128 groups-times-bands
        // in the flat index `g * max_sfb + sfb`); independent coupling uses only row entry 0.
        // In TS you'd write (pseudocode):
        // ```ts
        // const gains = Array.from({ length: numGain }, () => new Float32Array(128));
        // ```
        let mut gains = vec![vec![0f32; 128]; num_gain];
        // What: `for (c, gc) in gains.iter_mut().enumerate()` walks each gain row `gc`
        // with its target-channel index `c`.
        // Why: Row 0 has no delta to read (its gain starts at 1.0), while later rows read their
        // own common-gain flag, starting delta and, when needed, per-band deltas.
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let c = 0; c < gains.length; c++) { const gc = gains[c]; ... }
        // ```
        for (c, gc) in gains.iter_mut().enumerate() {
            // What: `cge` starts true, `gain` starts 0 and `gain_cache` starts 1.0.
            // These are the per-row running state: `cge` says whether one common gain covers
            // all bands, `gain` is the accumulated integer exponent and `gain_cache` its f32 value.
            // In TS you'd write (pseudocode):
            // ```ts
            // let cge = true; let gain = 0; let gainCache = 1;
            // ```
            let mut cge = true;
            let mut gain = 0i32;
            let mut gain_cache = 1.0f32;
            // What: `if c > 0` handles rows after the first: it reads `cge`
            // (always true for independent AFTER_IMDCT coupling, otherwise one stream bit),
            // then reads the starting `gain` from `SCALEFACTOR_BOOK.decode(r)? - 60` when `cge` is true,
            // or 0 otherwise, and computes `gain_cache = scale.powf(-gain)`.
            // Why: Row 0's shared gain is implicitly 1.0; every other target channel states whether
            // its gain is common to its bands and its starting exponent.
            // Gotcha: `i32::from(SCALEFACTOR_BOOK.decode(r)?)` widens the decoded u8/index to `i32`
            // before subtracting 60, so the delta can be negative.
            // In TS you'd write (pseudocode):
            // ```ts
            // if (c > 0) { cge = point === AFTER_IMDCT ? true : r.readBool(); gain = cge ? decodeScalefactor(r) - 60 : 0; gainCache = Math.pow(scale, -gain); }
            // ```
            if c > 0 {
                // What: `cge` for independent coupling is set to true without reading a bit;
                // for dependent coupling it reads one stream bit.
                // Why: An independent CCE uses one gain per target channel and has no per-band
                // common-gain flag in the bitstream.
                // In TS you'd write (pseudocode):
                // ```ts
                // cge = point === AFTER_IMDCT ? true : r.readBool();
                // ```
                cge = if point == tools::AFTER_IMDCT {
                    true
                } else {
                    r.read_bool()?
                };
                // What: `gain` is the decoded scalefactor minus 60 when `cge` is true, else 0.
                // Why: Scalefactor codebooks encode 0..120; subtracting 60 centres the exponent at 0.
                // In TS you'd write (pseudocode):
                // ```ts
                // gain = cge ? decodeScalefactor(r) - 60 : 0;
                // ```
                gain = if cge {
                    i32::from(SCALEFACTOR_BOOK.decode(r)?) - 60
                } else {
                    0
                };
                // What: `gain_cache = scale.powf(-(gain as f32))` turns the integer exponent into
                // the multiplicative f32 gain (for example scale 1.189 with gain 1 gives about 0.841).
                // Why: Every band's gain starts from this value; per-band deltas update it below.
                // Gotcha: `gain as f32` casts the signed integer exponent to float; `powf(-...)`
                // inverts the scale power, because a larger scalefactor means a smaller gain.
                // In TS you'd write (pseudocode):
                // ```ts
                // gainCache = Math.pow(scale, -gain);
                // ```
                gain_cache = scale.powf(-(gain as f32));
            }
            // What: `if point == tools::AFTER_IMDCT` stores `gain_cache` in `gc[0]` only;
            // otherwise it walks every window group and scalefactor band, checking
            // `el.ch[0].data.band_type[idx] != 0` (coded band), reading a per-band delta when
            // `!cge`, applying the sign/parity rule and storing the resulting gain in `gc[idx]`.
            // Why: Independent coupling applies one time-domain gain to the whole channel,
            // while dependent coupling scales each coded spectrum band individually.
            // In TS you'd write (pseudocode):
            // ```ts
            // if (point === AFTER_IMDCT) gc[0] = gainCache;
            // else for (let g = 0; g < info.num_window_groups; g++) for (let sfb = 0; sfb < maxSfb; sfb++) { ... }
            // ```
            if point == tools::AFTER_IMDCT {
                // What: `gc[0] = gain_cache` stores the single gain in the row's first slot.
                // Why: `couple` at AFTER_IMDCT reads only `gains[0]`.
                gc[0] = gain_cache;
            } else {
                // What: `for g in 0..info.num_window_groups` walks each window group (one for long
                // windows, up to eight for short windows) and `for sfb in 0..max_sfb` walks bands
                // within it; `idx = g * max_sfb + sfb` is the flat band index used by `band_type` and gains.
                // Why: Dependent coupling gains are per group and band, and only bands the CCE
                // actually codes (`band_type[idx] != 0`) carry a gain.
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let g = 0; g < info.num_window_groups; g++) for (let sfb = 0; sfb < maxSfb; sfb++) {
                //   const idx = g * maxSfb + sfb; ...
                // }
                // ```
                for g in 0..info.num_window_groups {
                    for sfb in 0..max_sfb {
                        // What: `idx` computes the flat band index for this group and band.
                        // Why: Both `band_type` and the gain row store bands in that flattened order.
                        let idx = g * max_sfb + sfb;
                        // What: `if el.ch[0].data.band_type[idx] != 0` acts only on coded bands.
                        // Why: A band with code 0 (ZERO_HCB) has no CCE spectrum, so no gain is stored.
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // if (el.ch[0].data.band_type[idx] !== 0) { ... }
                        // ```
                        if el.ch[0].data.band_type[idx] != 0 {
                            // What: `if !cge` handles per-band gains: it reads a scalefactor delta
                            // `t = SCALEFACTOR_BOOK.decode(r)? - 60`; if `t != 0`, it adds `t` to the
                            // running `gain`, then with a local `s = 1.0f32` applies the sign and
                            // odd-parity rule:
                            // `s -= 2.0 * (t & 1) as f32` flips `s` to -1 when sign is set and the new
                            // gain is odd, `t >>= 1` halves the exponent, and
                            // `gain_cache = scale.powf(-(t as f32)) * s` stores the signed gain.
                            // Why: In AAC's coupling gain coding a delta of 0 means the gain is unchanged,
                            // and the sign flag plus the exponent's parity encode a signed value in one
                            // integer; the shift by one halves the exponent after taking its sign.
                            // Gotcha: `t >>= 1` is an arithmetic shift on a signed `i32`, so negative
                            // exponents stay negative; `(t & 1) as f32` is 1.0 for odd and 0.0 for even.
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // if (!cge) {
                            //   let t = decodeScalefactor(r) - 60;
                            //   if (t !== 0) {
                            //     let s = 1; gain += t; t = gain;
                            //     if (sign) { s -= 2 * (t & 1); t >>= 1; }
                            //     gainCache = Math.pow(scale, -t) * s;
                            //   }
                            // }
                            // gc[idx] = gainCache;
                            // ```
                            if !cge {
                                // What: `t` starts as a Huffman-decoded scalefactor delta minus 60.
                                // Why: A zero delta keeps the previous band's gain; any other updates it.
                                // In TS you'd write (pseudocode):
                                // ```ts
                                // let t = decodeScalefactor(r) - 60;
                                // ```
                                let mut t = i32::from(SCALEFACTOR_BOOK.decode(r)?) - 60;
                                // What: `if t != 0` updates the running gain, sign and cached f32 value;
                                // `if sign { s -= 2.0 * (t & 1) as f32; t >>= 1; }` flips the sign for
                                // odd gains and halves the exponent.
                                // Why: A zero delta reuses the current `gain_cache`; a non-zero one
                                // changes the exponent and possibly the sign.
                                // In TS you'd write (pseudocode):
                                // ```ts
                                // if (t !== 0) { ... }
                                // ```
                                if t != 0 {
                                    // What: `s` is the local sign multiplier, starting at +1.0.
                                    // `gain += t; t = gain;` accumulates the delta into the running
                                    // exponent and copies it for the sign/parity step.
                                    // Why: The parity sign rule applies to the newly accumulated exponent,
                                    // not just the delta.
                                    // In TS you'd write (pseudocode):
                                    // ```ts
                                    // let s = 1; gain += t; t = gain;
                                    // ```
                                    let mut s = 1.0f32;
                                    gain += t;
                                    t = gain;
                                    // What: `if sign` applies the stream's sign flag: `s -= 2.0 * (t & 1) as f32`
                                    // changes `s` from +1.0 to -1.0 when `t` is odd, and `t >>= 1` shifts
                                    // the exponent one bit right.
                                    // Why: The reference coding stores a signed gain as an exponent whose
                                    // low bit carries the sign when `sign` is enabled; shifting halves it.
                                    // In TS you'd write (pseudocode):
                                    // ```ts
                                    // if (sign) { s -= 2 * (t & 1); t >>= 1; }
                                    // ```
                                    if sign {
                                        s -= 2.0 * (t & 1) as f32;
                                        t >>= 1;
                                    }
                                    // What: `gain_cache = scale.powf(-(t as f32)) * s` computes the signed
                                    // f32 gain for the new exponent and stores it.
                                    // Why: Subsequent bands inherit this value until the next delta.
                                    // In TS you'd write (pseudocode):
                                    // ```ts
                                    // gainCache = Math.pow(scale, -t) * s;
                                    // ```
                                    gain_cache = scale.powf(-(t as f32)) * s;
                                }
                            }
                            // What: `gc[idx] = gain_cache` stores this band's gain in the row.
                            // Why: `apply_dependent_coupling` reads `gains[idx]` for each coded band.
                            gc[idx] = gain_cache;
                        }
                    }
                }
            }
        }
        // What: `el.coup = Coupling { point, targets, gains }` writes the parsed coupling
        // description onto the CCE element by moving the three values.
        // Why: `apply_coupling` later reads `point`, walks `targets` and indexes `gains`.
        // In TS you'd write (pseudocode):
        // ```ts
        // el.coup = { point, targets, gains };
        // ```
        el.coup = Coupling {
            point,
            targets,
            gains,
        };
        // What: `return Ok(());` reports that the CCE was fully read.
        // Why: The frame parser continues with the next element.
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// `extension_payload` inside a fill element.
    /// Returns bytes consumed.
    /// What:
    ///     `decode_extension_payload(r, cnt, prev)` reads a 4-bit fill-element extension type
    ///     and then its payload,
    /// with `cnt` being the remaining fill-element bytes:
    ///     for SBR data (types 13 and 14) it records the raw payload bits on the element
    ///     named by `prev` (the audio element the fill follows) for the SBR stage to decode later,
    ///     marking that the stream carried SBR and settling implicit SBR/PS state on the first frame;
    ///     for dynamic-range data (type 11) it walks and skips the DRC payload's variable fields
    ///     because this decoder does not apply the metadata;
    ///     for any other type it skips the remaining `8 * cnt - 4` bits.
    ///     The returned count tells the frame's fill loop how many bytes this step consumed.
    /// Why:
    ///     HE-AAC's high-frequency reconstruction arrives as raw bits inside fill elements,
    ///     so the frame reader must capture those bits on the preceding channel element without decoding them yet;
    ///     skipping unknown or unused metadata by its declared size keeps the bit cursor aligned
    ///     for the next syntax element.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // decodeExtensionPayload(r: BitReader, cnt: number, prev?: [[number, number], number]): number {
    /// //   const ext = r.readBits(4);
    /// //   switch (ext) {
    /// //     case EXT_SBR_DATA: case EXT_SBR_DATA_CRC: { /* capture payload on prev element or skip */ return cnt; }
    /// //     case EXT_DYNAMIC_RANGE: { /* skip optional fields by length */ return n; }
    /// //     default: { r.skip(8 * cnt - 4); return cnt; }
    /// //   }
    /// // }
    /// ```
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(super) fn decode_extension_payload(
        &mut self,
        r: &mut BitReader,
        cnt: usize,
        prev: Option<((usize, usize), u8)>,
    ) -> Result<usize> {
        // What: `ext = r.read_bits(4)?` reads the 4-bit extension payload type selecting
        // SBR, dynamic range or an unknown extension.
        // Why: A fill element can carry a chain of extension payloads, and the type says how
        // to parse or skip the bits that follow.
        // In TS you'd write (pseudocode):
        // ```ts
        // const ext = r.readBits(4);
        // ```
        let ext = r.read_bits(4)?;
        // What: `match ext` branches on the extension type:
        // `EXT_SBR_DATA | EXT_SBR_DATA_CRC` (13 or 14), `EXT_DYNAMIC_RANGE` (11),
        // or any other value in the wildcard arm.
        // Why: Each type has its own payload layout and length accounting.
        // Gotcha: `|` in a match pattern matches either constant, not bitwise OR on the value.
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (ext) { case EXT_SBR_DATA: case EXT_SBR_DATA_CRC: ... break; case EXT_DYNAMIC_RANGE: ... break; default: ... }
        // ```
        match ext {
            EXT_SBR_DATA | EXT_SBR_DATA_CRC => {
                // What: `self.saw_sbr = true` marks the stream as carrying SBR even if the
                // payload is later ignored.
                // Why: Implicit HE-AAC detection and rewind safety depend on having seen SBR.
                // In TS you'd write (pseudocode):
                // ```ts
                // this.sawSbr = true;
                // ```
                self.saw_sbr = true;
                // What: `let Some((at, _)) = prev else { r.skip(8 * cnt - 4)?; return Ok(cnt); };`
                // extracts the preceding element's table slot `at` from `prev`, discarding its
                // element type (`_`); when no audio element precedes this fill element it skips
                // the remaining `8 * cnt - 4` payload bits and returns `cnt`.
                // Why: SBR data belongs to the channel element just before the fill element;
                // without such an element there is nowhere to store the payload, so it is skipped.
                // Gotcha: `8 * cnt - 4` subtracts the four type bits already read; `cnt >= 1`
                // in the fill loop, so the subtraction cannot underflow.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!prev) { r.skip(8 * cnt - 4); return cnt; }
                // const at = prev[0];
                // ```
                let Some((at, _)) = prev else {
                    r.skip(8 * cnt - 4)?;
                    return Ok(cnt);
                };
                // What: `if self.sbr_state == Some(false)` checks explicit SBR absence;
                // when true it skips the payload bits and returns `cnt`.
                // Why: The AudioSpecificConfig declared SBR off, so a stray in-band SBR payload must
                // be ignored rather than turning SBR on.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (this.sbrState === false) { r.skip(8 * cnt - 4); return cnt; }
                // ```
                if self.sbr_state == Some(false) {
                    r.skip(8 * cnt - 4)?;
                    return Ok(cnt);
                }
                // What: `if self.sbr_state.is_none()` handles the first SBR payload when SBR
                // presence was not signalled. If `self.locked` (audio has already been parsed in an
                // earlier frame), it ignores the payload and skips; otherwise it sets
                // `sbr_state = Some(true)` and, for a mono AAC-LC stream with unknown PS, sets
                // `ps_state = Some(true)`, clones the current layout map and calls
                // `self.output_configure(map)` to rebuild output channels for PS stereo.
                // Why: HE-AAC may signal SBR only implicitly in fill elements; the first frame's
                // payload switches the stream to SBR, and mono AAC-LC SBR may carry Parametric Stereo.
                // FFmpeg ignores implicit SBR first seen after the first audio frame, so `locked` gates it.
                // Gotcha: `let map = self.oc.map.clone(); self.output_configure(map);` clones the
                // layout rows because `output_configure` needs an owned map while `self` is borrowed;
                // reconfiguring with PS on adds the second output channel for the SCE.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (this.sbrState === undefined) {
                //   if (this.locked) { r.skip(8 * cnt - 4); return cnt; }
                //   this.sbrState = true;
                //   if (this.psState === undefined && this.oc.channels() === 1 && this.cfg.object_type === AAC_LC) { this.psState = true; this.outputConfigure([...this.oc.map]); }
                // }
                // ```
                if self.sbr_state.is_none() {
                    if self.locked {
                        // Implicit SBR first seen after the first frame: ignored.
                        r.skip(8 * cnt - 4)?;
                        return Ok(cnt);
                    }
                    self.sbr_state = Some(true);
                    if self.ps_state.is_none()
                        && self.oc.channels() == 1
                        && self.cfg.object_type == aot::AAC_LC
                    {
                        self.ps_state = Some(true);
                        let map = self.oc.map.clone();
                        self.output_configure(map);
                    }
                }
                // Hand the raw payload to the SBR stage.
                // What: `bits = 8 * cnt - 4` is the payload length in bits after the 4-bit type;
                // `payload` is a heap list pre-sized to `cnt` bytes; `left` tracks unread bits.
                // Why: SBR owns its own bit parser and needs the exact bit count because the last
                // byte is only partly filled (`cnt` bytes hold `bits` bits).
                // In TS you'd write (pseudocode):
                // ```ts
                // const bits = 8 * cnt - 4; const payload: number[] = []; let left = bits;
                // ```
                let bits = 8 * cnt - 4;
                let mut payload = Vec::with_capacity(cnt);
                let mut left = bits;
                // What: `while left >= 8` reads one full byte at a time into `payload`
                // with `r.read_u8(8)?`, subtracting eight bits from `left`.
                // Why: Full bytes are copied as-is; only the possible remainder needs shifting.
                // In TS you'd write (pseudocode):
                // ```ts
                // while (left >= 8) { payload.push(r.readU8(8)); left -= 8; }
                // ```
                while left >= 8 {
                    payload.push(r.read_u8(8)?);
                    left -= 8;
                }
                // What: `if left > 0` handles 1 to 7 remaining bits: it reads `left` bits
                // with `r.read_u8(u32::try_from(left).unwrap_or(7))?` and shifts them left by
                // `8 - left` so they occupy the top bits of the last byte, then pushes that byte.
                // Why: SBR's parser reads bits most-significant first; left-aligning the partial
                // last byte preserves their order. `try_from(left).unwrap_or(7)` narrows the `usize`
                // count to the `u32` `read_u8` expects (the fallback 7 is unreachable since
                // `left < 8`, and `read_u8` accepts <= 8).
                // Gotcha: `<< (8 - left)` shifts a `u8` left within eight bits; for `left = 1`
                // one bit lands in bit 7.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (left > 0) payload.push(r.readU8(left) << (8 - left));
                // ```
                if left > 0 {
                    // `left` < 8 here, so the shifted value fills one byte exactly.
                    // What: This line reads the remaining `left` bits, left-aligns them and pushes
                    // the final payload byte.
                    // Why: The SBR bit reader starts at the payload's first bit and needs the
                    // partial byte's bits at its most significant positions.
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // payload.push(r.readU8(left) << (8 - left));
                    // ```
                    payload.push(r.read_u8(u32::try_from(left).unwrap_or(7))? << (8 - left));
                }
                // What: `let el = self.el(at);` borrows the preceding element mutably;
                // `el.sbr_payload = Some((payload, bits, ext == EXT_SBR_DATA_CRC));` stores the
                // byte list, its bit count and whether the type included a CRC byte, in the
                // present `Option` variant.
                // Why: `spectral_to_sample` runs SBR after core synthesis using this element and
                // takes the payload from it. `ext == EXT_SBR_DATA_CRC` tells the SBR decoder whether
                // to expect the CRC byte at the start.
                // Gotcha: `Some((...))` is a tagged tuple in an `Option`, the Rust shape of
                // `{ bytes, bits, crc } | undefined`.
                // In TS you'd write (pseudocode):
                // ```ts
                // this.el(at).sbr_payload = { payload, bits, crc: ext === EXT_SBR_DATA_CRC };
                // ```
                let el = self.el(at);
                el.sbr_payload = Some((payload, bits, ext == EXT_SBR_DATA_CRC));
                // What: `return Ok(cnt);` reports the whole fill payload as consumed.
                // Why: SBR payload length is defined by `cnt`; the fill loop advances by `cnt`.
                // In TS you'd write (pseudocode):
                // ```ts
                // return cnt;
                // ```
                return Ok(cnt);
            }
            EXT_DYNAMIC_RANGE => {
                // Parsed for its length; DRC is metadata and not applied (as
                // in the reference decoder's default configuration).
                // What: `n` starts at 1 to count the 4-bit type byte; the following optional
                // fields each add their byte length to `n` and skip their bits:
                // first one bool then maybe 8 bits,
                // then a bool and a loop of 7-bit band entries (up to 57 bits) while the flag is set,
                // then a bool and maybe a 4-bit increment plus 4 reserved bits and `bands` bytes,
                // then a bool and maybe one byte, and finally `bands` more bytes.
                // Why: Decoding the field lengths is necessary to advance the bit cursor past DRC
                // metadata to the next element even though its gain values are not applied.
                // In TS you'd write (pseudocode):
                // ```ts
                // let n = 1;
                // if (r.readBool()) { r.skip(8); n += 1; }
                // if (r.readBool()) { let k = 0; while (true) { r.skip(7); k += 7; if (k >= 57 || !r.readBool()) break; } n += k / 7; }
                // let bands = 1; if (r.readBool()) { const incr = r.readBits(4); r.skip(4); n += 1; bands += incr; r.skip(8 * bands); n += bands; }
                // if (r.readBool()) { r.skip(8); n += 1; }
                // r.skip(8 * bands); n += bands; return n;
                // ```
                let mut n = 1usize;
                // What: `if r.read_bool()?` reads the optional DRC field-present flag;
                // when true it skips one byte (`r.skip(8)?`) and counts one more byte (`n += 1`).
                // Why: DRC payloads begin with optional channel/band headers whose presence bits
                // come before the gain data.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (r.readBool()) { r.skip(8); n += 1; }
                // ```
                if r.read_bool()? {
                    r.skip(8)?;
                    n += 1;
                }
                // What: `if r.read_bool()?` reads another optional flag; when true a loop skips
                // 7-bit fields (`k += 7`) until `k >= 64 - 7` or the next presence bool is false,
                // then adds `k / 7` bytes to `n`.
                // Why: Each 7-bit field names a DRC band and the trailing bool says whether another
                // follows; the 57-bit cap bounds the loop.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (r.readBool()) { let k = 0; do { r.skip(7); k += 7; } while (k < 57 && r.readBool()); n += k / 7; }
                // ```
                if r.read_bool()? {
                    let mut k = 0;
                    loop {
                        r.skip(7)?;
                        k += 7;
                        if k >= 64 - 7 || !r.read_bool()? {
                            break;
                        }
                    }
                    n += k / 7;
                }
                // What: `bands` starts at 1; if the next bool says the increment is present, it reads
                // a 4-bit `incr`, skips 4 reserved bits, adds one header byte to `n`, adds `incr`
                // to `bands`, skips `8 * bands` bits and adds `bands` to `n`.
                // Why: The band data table has `1 + incr` bytes; skipping it lets the cursor reach
                // the remaining fields. `n` tracks the total bytes consumed for the fill loop.
                // In TS you'd write (pseudocode):
                // ```ts
                // let bands = 1;
                // if (r.readBool()) { const incr = r.readBits(4); r.skip(4); n += 1; bands += incr; r.skip(8 * bands); n += bands; }
                // ```
                let mut bands = 1usize;
                if r.read_bool()? {
                    let incr = r.read_bits(4)? as usize;
                    r.skip(4)?;
                    n += 1;
                    bands += incr;
                    r.skip(8 * bands)?;
                    n += bands;
                }
                // What: `if r.read_bool()?` reads one more optional flag; when true it skips one
                // byte and adds one to `n`.
                // Why: This optional single byte belongs to the DRC payload before the final band table.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (r.readBool()) { r.skip(8); n += 1; }
                // ```
                if r.read_bool()? {
                    r.skip(8)?;
                    n += 1;
                }
                // What: `r.skip(8 * bands)?; n += bands;` skips the final `bands` bytes and adds
                // them to the consumed-byte count; `return Ok(n)` reports the total.
                // Why: The final per-band byte table ends the DRC payload; the fill loop subtracts
                // `n` from its remaining count.
                // In TS you'd write (pseudocode):
                // ```ts
                // r.skip(8 * bands); n += bands; return n;
                // ```
                r.skip(8 * bands)?;
                n += bands;
                // What: `return Ok(n);` returns the number of bytes this dynamic-range payload used.
                // Why: The caller's fill loop subtracts it from the remaining fill-element bytes.
                // In TS you'd write (pseudocode):
                // ```ts
                // return n;
                // ```
                return Ok(n);
            }
            // What: `_` matches every extension type this decoder does not parse
            // (for example fill data the reference skips): `r.skip(8 * cnt - 4)?` skips the
            // rest of this fill payload after the 4-bit type and `return Ok(cnt)` reports it used.
            // Why: Unknown extension data has no internal length known here; the fill element's
            // own byte count bounds it, so skipping the remainder leaves the cursor aligned.
            // In TS you'd write (pseudocode):
            // ```ts
            // default: r.skip(8 * cnt - 4); return cnt;
            // ```
            _ => {
                // What: This line skips the remaining `8 * cnt - 4` bits of the fill payload.
                // Why: The four type bits were already read; the fill element's byte count `cnt`
                // says how much payload remains.
                // In TS you'd write (pseudocode):
                // ```ts
                // r.skip(8 * cnt - 4);
                // ```
                r.skip(8 * cnt - 4)?;
                // What: `return Ok(cnt);` reports the full fill payload as consumed.
                // Why: The fill loop then continues with the next extension payload or ends.
                // In TS you'd write (pseudocode):
                // ```ts
                // return cnt;
                // ```
                return Ok(cnt);
            }
        }
    }
}
