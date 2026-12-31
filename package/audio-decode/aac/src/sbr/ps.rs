//! What:
//!     Parametric Stereo (PS), the tool HE-AAC v2 uses to carry a stereo song as one
//!     channel plus a few numbers per frequency band and short time slice.
//!     ISO/IEC 14496-3 section 8.6.4 describes it, the section the file cites in the original
//!     header.
//!     The decoder receives the mono SBR result already split into 64 complex QMF bands
//!     (one complex number per band and time slot, holding the amplitude and phase of that
//!     frequency band in that short time slice).
//!     PS adds a second channel, written into the caller's second QMF grid, using:
//!     - IID (inter-channel intensity difference): how much louder one side is than the other;
//!     - ICC (inter-channel coherence): how alike the two sides are;
//!     - IPD and OPD (inter-channel and overall phase difference), optional phase angles.
//!     The parameters arrive in envelopes: a frame is divided into up to five time ranges
//!     (envelopes) and the matrix is interpolated from slot to slot across each range.
//!     The frame goes through four stages:
//!     1. Hybrid analysis splits the five lowest QMF bands into finer sub-subbands,
//!        yielding 71 rows (20-band mode) or 91 rows (34-band mode) per time slot.
//!     2. Decorrelation filters the mono rows into a second, diffuse signal used as the side
//!        component, ducking its gain during sharp transients.
//!     3. Stereo processing builds a 2x2 mixing matrix per band from IID/ICC (and phase)
//!        and mixes the mono row and the decorrelated row into left and right rows.
//!     4. Hybrid synthesis merges the low sub-subbands back into 64 QMF bands, producing the
//!        left and right grids the QMF synthesis bank turns into audible sound.
//!     A small worked example of the mixing arithmetic:
//!     suppose one band has IID 0 (equal loudness, `iid_par_dequant` value 1.0) and ICC index 4
//!     (correlation 0.36764).
//!     The mixing table R_A gives `alpha = 0.5 * acos(0.36764) = 0.597`,
//!     `cos(alpha) = 0.827` and `sin(alpha) = 0.562`:
//!     `left = 0.827 * mono + 0.562 * decorrelated`,
//!     `right = 0.827 * mono - 0.562 * decorrelated`.
//!     Two unit-power uncorrelated inputs therefore come out as two unit-power channels whose
//!     correlation is `0.827^2 - 0.562^2 = 0.368`, the coherence the encoder asked for;
//!     with ICC index 0 instead the matrix is `left = mono, right = mono` (dead-center mono),
//!     and with IID index 3 (amplitude ratio 2.2387) and ICC index 0 the gains are 1.291 and 0.577,
//!     so the left band is 2.24 times the amplitude of the right band while their squared gains
//!     still sum to 2.
//!     Phase parameters rotate the decorrelated side before mixing, so a band can arrive at one
//!     ear earlier or inverted relative to the other.
//! Why:
//!     HE-AAC v2 sends one AAC core channel at low bitrates and rebuilds the second channel here.
//!     Getting the parameter mapping, the decorrelator and the matrix interpolation right is what
//!     makes a mono core sound like the stereo music the encoder heard;
//!     a wrong band index or a reset between frames clicks or collapses the stereo image.
//!     This module owns that reconstruction and exposes one state per stream plus the `apply`
//!     method that turns the mono QMF frame into the stereo pair.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // One Parametric Stereo state per SBR channel pair.
//! export class PsState {
//!   constructor();
//!   readData(bits: BitReader, bitsLeft: number, slots: number): number;
//!   started(): boolean;
//!   apply(leftQmf: Cpx[][], rightQmf: Cpx[][], topBand: number): void;
//! }
//! ```

/// What:
///     `hybrid_synthesis` from the sibling `hybrid_filterbank` file is imported here so the
///     frame entry point `PsState::apply` can call it on both the left and right hybrid rows
///     after stereo processing.
/// Why:
///     `apply` is the one place that runs the stages in order;
///     naming the synthesis function at
///     the top keeps the body readable and shows the dependency without a long path inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hybrid_synthesis } from './ps/hybrid_filterbank.ts';
/// ```
use self::hybrid_filterbank::hybrid_synthesis;

/// What:
///     `cached_codebooks` is the sibling file that holds the ten PS Huffman codebooks in the
///     lookup form the bitstream reader decodes with (`SbrBook`),
///     built once per process.
/// Why:
///     Parsing every frame needs the same codebooks;
///     keeping their built form in one lazy cache
///     avoids rebuilding the canonical decode tables per stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cachedCodebooks from './ps/cached_codebooks.ts';
/// ```
mod cached_codebooks;

/// What:
///     `decorrelation` is the sibling file that filters the mono subband rows into a diffuse
///     side signal (the all-pass chain with transient ducking).
/// Why:
///     The mixing stage needs a signal that is related to the mono but not identical to it,
///     and that filter has its own state and history kept across frames.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './ps/decorrelation.ts';
/// ```
mod decorrelation;

/// What:
///     `derived_tables` is the sibling file that computes,
///     once per process,
///     the mixing matrices
///     for every IID/ICC pair,
///     the smoothed phase table and the decorrelator and hybrid filter
///     coefficients from the standard's constants.
/// Why:
///     Trigonometry over hundreds of entries would cost time per frame;
///     the tables depend only on
///     constants,
///     so the first frame computes them and later frames read them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as derivedTables from './ps/derived_tables.ts';
/// ```
mod derived_tables;

/// What:
///     `extension_bitstream` is the sibling file that reads a PS extension payload (id 0),
///     which is where the optional IPD and OPD phase parameters travel.
/// Why:
///     Phase parameters are optional and sit after the IID/ICC data in their own extension
///     blocks,
///     so parsing them is a separate step called from the main PS data reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './ps/extension_bitstream.ts';
/// ```
mod extension_bitstream;

/// What:
///     `hybrid_filterbank` is the sibling file that splits low QMF bands into finer rows
///     (hybrid analysis) and merges them back (hybrid synthesis).
/// Why:
///     Stereo parameters are coded in 20 or 34 bands,
///     finer than the 64 QMF bands at low
///     frequencies,
///     so the low bands must be subdivided before mixing and merged afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as hybridFilterbank from './ps/hybrid_filterbank.ts';
/// ```
mod hybrid_filterbank;

/// What:
///     `parameter_codebooks` is the sibling file holding the ten raw Huffman codebook tables
///     as `(symbol, bit length)` rows and their integer offsets.
/// Why:
///     The tables are data separated from the reader so the bitstream file stays short and the
///     generated-looking number lists do not bury the parsing logic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as parameterCodebooks from './ps/parameter_codebooks.ts';
/// ```
mod parameter_codebooks;

/// What:
///     `parameter_mapping` is the sibling file that maps parameter values between the 10,
///     20 and
///     34 band resolutions and between the 20 and 34 band matrix sizes.
/// Why:
///     A stream may code parameters at one resolution while the decorrelator and mixer run at
///     another,
///     so the values are duplicated or averaged onto the processing grid first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as parameterMapping from './ps/parameter_mapping.ts';
/// ```
mod parameter_mapping;

/// What:
///     `ps_data_bitstream` is the sibling file that parses the `ps_data()` bitstream syntax:
///     the optional header,
///     envelope borders and the delta-coded IID and ICC parameters.
/// Why:
///     The bitstream values fill the state that every later stage reads;
///     keeping the parser in
///     one file isolates it from the sample arithmetic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './ps/ps_data_bitstream.ts';
/// ```
mod ps_data_bitstream;

/// What:
///     `state` is the sibling file with the constructors `PsState::new` and `PsState::started`
///     that allocate a fresh per-stream state and report whether a header has started PS.
/// Why:
///     The state type lives in this root file so every child module can touch its fields,
///     while
///     allocation lives beside it in a small file of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './ps/state.ts';
/// ```
mod state;

/// What:
///     `stereo_processing` is the sibling file that applies the interpolated 2x2 mixing matrices
///     to each envelope's time slots,
///     with or without phase rotation.
/// Why:
///     This is the step that actually creates two distinct channels out of the mono and
///     decorrelated rows;
///     it has the most per-slot arithmetic and deserves its own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './ps/stereo_processing.ts';
/// ```
mod stereo_processing;

/// What:
///     `sx64` converts a syntax-bounded `usize` count or position to a signed 64-bit integer
///     `i64`.
///     `usize` is this platform's unsigned index type (siblings `u32`,
///     `u64`,
///     `i32`,
///     `i64`);
///     `i64` is chosen because the count is later subtracted or compared with `-1` and
///     signed arithmetic is needed,
///     while `i32` (the sibling type the border math uses) can hold
///     these values too but the reference arithmetic here is in `i64`.
/// Why:
///
///     Bit lengths and envelope border sums in this file come from small syntax fields; the
///     function documents that the cast cannot wrap in a `debug_assert`-free way and silences the
///     lint that would otherwise warn about `as`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sx64 = (v: number): number => v;
/// ```
#[allow(
    clippy::cast_possible_wrap,
    reason = "syntax-bounded values are far below 2^63"
)]
const fn sx64(v: usize) -> i64 {
    // What:     `v as i64` reinterprets the unsigned index value as a signed 64-bit number;
    //           the `return` statement hands it back to the caller.
    // Why:      The caller mixes the result with negative sentinels and differences.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return v;
    // ```
    return v as i64;
}

/// What:
///     `sx32` converts the same kind of syntax-bounded `usize` count or position to `i32`,
///     the signed 32-bit integer used for envelope borders and band limits.
///     Its sibling `sx64` keeps 64 bits;
///     `i32` matches the width the border arrays store.
/// Why:
///     Envelope borders are subtracted from each other and stored in `i32` fields,
///     so the
///     conversion happens where the syntax value enters that arithmetic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sx32 = (v: number): number => v;
/// ```
#[allow(
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation,
    reason = "syntax-bounded values are far below 2^31"
)]
const fn sx32(v: usize) -> i32 {
    // What:     `v as i32` narrows the unsigned value to signed 32 bits;
    //           the syntax bounds keep the value far below the overflow point.
    // Why:      Border arrays and limit calculations use `i32`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return v;
    // ```
    return v as i32;
}

/// What:
///     `ux` converts a value the caller has checked or clamped to be non-negative from `i64`
///     into `usize`,
///     the unsigned machine-width type slice indexing and bit skips need.
///     Its siblings `sx64` and `sx32` go the other way;
///     `ux` is the only conversion to `usize`.
/// Why:
///     Bit reservoirs and counts are computed with signed arithmetic (where `-1` is meaningful),
///     then read by unsigned APIs;
///     this function names the point where the sign is discarded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ux = (v: number): number => v;
/// ```
#[allow(
    clippy::cast_sign_loss,
    clippy::cast_possible_truncation,
    reason = "callers clamp or check `v >= 0`; magnitudes are syntax-bounded"
)]
const fn ux(v: i64) -> usize {
    // What:     `v as usize` turns the signed value into the unsigned index type.
    // Why:      `r.skip(ux(cnt))` and array indexing require `usize`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return v;
    // ```
    return v as usize;
}

/// What:
///     `Cpx` is one complex sample stored as a two-element `f32` array:
///     index 0 is the real part
///     and index 1 the imaginary part.
///     The siblings a reader might expect are a tuple `(f32, f32)`,
///     a struct `{re, im}` and a
///     three-element array `[f32; 3]`;
///     the two-element array is chosen because it matches the QMF grid's element type in
///     `sbr` (so whole grids are copied without conversion) and its real/imaginary numbers sit
///     adjacent in memory like the `[re, im]` pairs the mixing arithmetic writes back.
/// Why:
///     A QMF band value is a complex number:
///     its magnitude is the band's loudness and its angle
///     is the phase;
///     every stage here reads and writes pairs `[re, im]`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Cpx = [number, number]; // [real, imaginary]
/// ```
type Cpx = [f32; 2];

/// What:
///     `MAX_ENV` is the largest number of envelopes in one PS frame, 5.
///     An array of envelope rows is sized with it;
///     including the repeated last envelope the
///     reader may append,
///     a frame holds at most five.
///     `usize` is used for lengths (siblings `u32`,
///     `u64`,
///     `i32`) because array lengths and
///     indices in Rust take `usize`.
/// Why:
///     The parameter arrays `iid_par`,
///     `icc_par`,
///     `ipd_par`,
///     `opd_par` and the history matrix use
///     this bound so the state holds every envelope a frame can code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_ENV = 5;
/// ```
const MAX_ENV: usize = 5;

/// What:
///     `MAX_PAR` is the largest number of stereo parameter bands,
///     34 (the 34-band mode).
///     `usize` is the array length type used by Rust arrays and slices.
/// Why:
///     The parsed parameter rows and the history/mixing matrices are fixed-size arrays whose
///     second dimension must fit the widest band mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_PAR = 34;
/// ```
const MAX_PAR: usize = 34;

/// What:
///     `MAX_SSB` is the largest number of hybrid sub-subbands per time slot,
///     91
///     (the 34-band mode's `NR_BANDS[1]`).
///     `usize` sizes the per-band state vectors.
/// Why:
///     `delay`,
///     `lbuf` and `rbuf` are allocated per hybrid row and must cover the widest mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_SSB = 91;
/// ```
const MAX_SSB: usize = 91;

/// What:
///     `AP_LINKS` is the number of all-pass filter links chained in series per band in the
///     decorrelator, 3.
/// Why:
///     The decorrelator's per-band delay history stores one line per link and the coefficient
///     array has one gain per link,
///     so the chain length is a named bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AP_LINKS = 3;
/// ```
const AP_LINKS: usize = 3;

/// What:
///     `MAX_DELAY` is the longest decorrelation delay needed,
///     14 QMF slots.
///     The delay history vectors are allocated `QMF_SLOTS + MAX_DELAY` long so the oldest
///     needed slot is still present when a frame advances.
/// Why:
///     Bands below the short-delay band use a fixed 14-slot delay and the all-pass chain reads
///     up to 14 slots back,
///     so the history must span a frame plus that delay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_DELAY = 14;
/// ```
const MAX_DELAY: usize = 14;

/// What:
///     `MAX_AP_DELAY` is the extra history each all-pass delay line keeps beyond a frame's
///     slots,
///     5 slots.
/// Why:
///     The all-pass loop reads `n + 2 - m` and writes `n + 5`,
///     so a frame of up to 32 slots
///     needs 5 slots of context stored in the same buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_AP_DELAY = 5;
/// ```
const MAX_AP_DELAY: usize = 5;

/// What:
///     `QMF_SLOTS` is the largest number of QMF time slots in one frame, 32.
///     A 1024-sample AAC frame at the core rate gives 16 quadratically mirrored analysis
///     slots,
///     doubled by the SBR output rate to 32;
///     a 960-sample frame gives 30.
///     `usize` is the index/length type used by the state's fixed arrays.
/// Why:
///     Buffers that keep one frame of history are sized from this upper bound,
///     and the state's
///     `slots` field records the actual 30 or 32 for a stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QMF_SLOTS = 32;
/// ```
const QMF_SLOTS: usize = 32;

/// What:
///     `NUM_ENV_TAB` is the table that turns the two-bit envelope count field into the number
///     of envelopes for the two frame-class values.
///     Row 0 (fixed borders) reads `[0, 1, 2, 4]`;
///     row 1 (explicit borders) reads `[1, 2, 3, 4]`.
///     It is a 2x4 array of `usize`,
///     the length type array indexing needs.
/// Why:
///     The bitstream codes a small selector rather than the count itself;
///     this table gives the
///     count directly and also explains why the fixed-border path computes equally spaced
///     borders while the explicit path reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NUM_ENV_TAB = [[0, 1, 2, 4], [1, 2, 3, 4]];
/// ```
const NUM_ENV_TAB: [[usize; 4]; 2] = [[0, 1, 2, 4], [1, 2, 3, 4]];

/// What:
///     `NR_IIDICC_PAR` maps each of the six IID/ICC quantization modes to its number of
///     parameter bands:
///     `[10, 20, 34, 10, 20, 34]`.
///     The array is six `usize` entries because modes are stored as indices.
/// Why:
///     The header's three-bit mode picks the band count and the fine/coarse quantization;
///     this table turns the mode into the count used to size the parse loop and the mixing row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NR_IIDICC_PAR = [10, 20, 34, 10, 20, 34];
/// ```
const NR_IIDICC_PAR: [usize; 6] = [10, 20, 34, 10, 20, 34];

/// What:
///     `NR_IPDOPD_PAR` maps the same six modes to the number of bands that carry phase
///     parameters:
///     `[5, 11, 17, 5, 11, 17]`.
///     The halves are the coarse choices 5/11/17 for 10/20/34 band modes.
/// Why:
///     Phase data is coded for fewer bands than IID/ICC;
///     the extension reader and the mixer need this count per chosen mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NR_IPDOPD_PAR = [5, 11, 17, 5, 11, 17];
/// ```
const NR_IPDOPD_PAR: [usize; 6] = [5, 11, 17, 5, 11, 17];

/// What:
///     `NR_PAR_BANDS` gives the number of processing parameter bands for the 20-band mode
///     (index 0: 20) and the 34-band mode (index 1:
///     34).
/// Why:
///     Later stages index it with `usize::from(is34)` to loop over the bands the mixing tables
///     and decorrelation gains actually cover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NR_PAR_BANDS = [20, 34];
/// ```
const NR_PAR_BANDS: [usize; 2] = [20, 34];

/// What:
///     `NR_IPDOPD_BANDS` gives how many parameter bands carry phase data in each mode:
///     11 bands in 20-band mode and 17 in 34-band mode.
/// Why:
///     The mixer applies the phase rotation only to these low bands,
///     leaving the remaining
///     bands with the plain IID/ICC matrix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NR_IPDOPD_BANDS = [11, 17];
/// ```
const NR_IPDOPD_BANDS: [usize; 2] = [11, 17];

/// What:
///     `NR_BANDS` gives the total number of hybrid rows (sub-subbands) in each mode:
///     71 rows for the 20-band mode and 91 rows for the 34-band mode.
/// Why:
///     Hybrid analysis writes and decorrelation reads exactly this many rows per slot,
///     and the
///     delay history is cleared above the top signal band relative to this count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NR_BANDS = [71, 91];
/// ```
const NR_BANDS: [usize; 2] = [71, 91];

/// What:
///     `DECAY_CUTOFF` is the band index in each mode at which the decorrelator's all-pass gain
///     slope begins to fall (10 in 20-band mode,
///     32 in 34-band mode).
/// Why:
///
///     The slope formula subtracts 0.05 for each band above this cutoff, tapering the all-pass
///     strength smoothly to zero at high frequencies so the decorrelated side does not sound
///     harsh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DECAY_CUTOFF = [10, 32];
/// ```
const DECAY_CUTOFF: [i32; 2] = [10, 32];

/// What:
///     `NR_ALLPASS_BANDS` is the number of hybrid rows that use the three-link all-pass
///     decorrelator in each mode:
///     30 rows in 20-band mode,
///     50 in 34-band mode.
///     Rows past this count use a fixed delay instead.
/// Why:
///     Low bands need a filter with frequency-dependent delay to sound diffuse;
///     high bands can
///     use a plain one-slot or fourteen-slot delay cheaper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NR_ALLPASS_BANDS = [30, 50];
/// ```
const NR_ALLPASS_BANDS: [usize; 2] = [30, 50];

/// What:
///     `SHORT_DELAY_BAND` is the row index where the fixed-delay decorrelator switches from
///     the longer 14-slot delay to a 1-slot delay:
///     42 in 20-band mode,
///     62 in 34-band mode.
/// Why:
///     Very high frequencies need only a tiny time offset between ears;
///     a 14-slot delay there
///     would sound like an echo,
///     so rows at or above this band use one slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORT_DELAY_BAND = [42, 62];
/// ```
const SHORT_DELAY_BAND: [usize; 2] = [42, 62];

/// What:
///     `K_TO_I_20` maps each of the 71 hybrid rows in 20-band mode to its stereo parameter
///     band (0 to 19);
///     the values come from Tables 8.48/8.49 of the standard.
///     `u8` holds indices up to 33,
///     the sibling `usize` would work but doubles memory and
///     `i8` cannot hold values above 127 safely in signed math;
///     the table is index-only.
///     For example row 0 maps to band 1,
///     rows 1 and 2 to band 0,
///     row 3 to band 1,
///     and row 4 to band 2;
///     the first rows are reordered because the hybrid filterbank's
///     sub-subbands are numbered in the standard's order,
///     not straight frequency order.
/// Why:
///     Decorrelation gains,
///     mixing matrices and parameter mapping are indexed by parameter
///     band while the arithmetic runs on hybrid rows,
///     so this turns a row index into its band.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const K_TO_I_20: readonly number[] = [1, 0, 0, 1, 2, /* ... 66 more */];
/// ```
const K_TO_I_20: [u8; 71] = [
    1, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 14, 15, 15, 15, 16, 16, 16, 16, 17, 17,
    17, 17, 17, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 19, 19, 19, 19, 19, 19, 19, 19, 19,
    19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19,
];

/// What:
///     `K_TO_I_34` maps each of the 91 hybrid rows in 34-band mode to its stereo parameter
///     band (0 to 33),
///     also from Tables 8.48/8.49.
///     `u8` is enough because the largest band index is 33.
///     Row 0 maps to band 0,
///     row 1 to band 1,
///     row 7 to band 6,
///     row 9 to band 2 and row 11 to
///     band 0;
///     rows 68 onward map to band 33.
/// Why:
///     The 34-band mode runs 91 hybrid rows through the same decorrelator and mixer and needs
///     this lookup to know which of the 34 matrices each row belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const K_TO_I_34: readonly number[] = [0, 1, 2, 3, 4, /* ... 86 more */];
/// ```
const K_TO_I_34: [u8; 91] = [
    0, 1, 2, 3, 4, 5, 6, 6, 7, 2, 1, 0, 10, 10, 4, 5, 6, 7, 8, 9, 10, 11, 12, 9, 14, 11, 12, 13,
    14, 15, 16, 13, 16, 17, 18, 19, 20, 21, 22, 22, 23, 23, 24, 24, 25, 25, 26, 26, 27, 27, 27, 28,
    28, 28, 29, 29, 29, 30, 30, 30, 31, 31, 31, 31, 32, 32, 32, 32, 33, 33, 33, 33, 33, 33, 33, 33,
    33, 33, 33, 33, 33, 33, 33, 33, 33, 33, 33, 33, 33, 33, 33,
];

/// What:
///     `PsState` is the per-stream Parametric Stereo state:
///     the parsed header flags and parameter rows for the current frame,
///     plus every history buffer the stages carry from frame to frame.
///     `#[derive(Clone)]` asks the compiler to write the code that duplicates the struct and
///     its vectors.
/// Why:
///     The decoder creates one state per stream when PS is signalled and feeds it one frame's
///     parameters (`read_data`) and one frame's QMF grid (`apply`) at a time;
///     keeping the state in one type lets `apply` borrow the buffer it reuses without
///     reallocating two matrices per frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PsState {
///   start = false;
///   iidPar = new Int8Array(MAX_ENV * MAX_PAR);
///   // ... all fields below ...
/// }
/// ```
#[derive(Clone)]
pub struct PsState {
    /// What:
    ///     `start` becomes `true` once a PS header has been read (`read_data_inner` sets it) and
    ///     `false` when a frame fails or omits one;
    ///     `started()` returns it.
    ///     `bool` has only two states,
    ///     so its siblings `u8` and an enum with two variants would
    ///     cost more bytes or code for no benefit.
    /// Why:
    ///     Until a header arrives the SBR caller copies the mono grid into the right channel
    ///     instead of running PS,
    ///     so the decoder must know whether PS has started.
    start: bool,
    /// What:
    ///     `enable_iid` records the header flag that says the frame carries IID values.
    ///     `bool` is enough for a one-bit flag.
    /// Why:
    ///     When the flag is absent the reader must reset the IID rows to zero and the mixer
    ///     must use the zero index rather than stale values from an earlier frame.
    enable_iid: bool,
    /// What:
    ///     `iid_quant` is 0 for the coarse IID quantization (values -7 to 7) and 1 for the fine
    ///     quantization (-15 to 15),
    ///     chosen by the mode being above 2.
    ///     `usize` is used as an index into the two codebook slots and the table row offset;
    ///     the siblings `u8` and `bool` would also hold it but `usize` avoids casts when indexing.
    /// Why:
    ///     Both the value limit and the row offset `7 + 23 * iid_quant` in the mixing table
    ///     depend on which quantization the stream selected.
    iid_quant: usize,
    /// What:
    ///     `nr_iid_par` is the number of IID parameter bands for this stream's mode (10,
    ///     20 or
    ///     34),
    ///     copied from `NR_IIDICC_PAR[mode]`.
    /// Why:
    ///     The reader loops over exactly this many bands and the portion check at the frame end
    ///     bounds by it.
    nr_iid_par: usize,
    /// What:
    ///     `nr_ipdopd_par` is the number of phase parameter bands for the stream's mode (5,
    ///     11 or
    ///     17),
    ///     copied from `NR_IPDOPD_PAR[mode]`.
    /// Why:
    ///     The phase extension reader uses it to read the matching number of IPD and OPD values.
    nr_ipdopd_par: usize,
    /// What:
    ///     `enable_icc` records the header flag that says the frame carries coherence values.
    /// Why:
    ///     Without it the ICC rows are cleared and the mixing table uses index 0 (coherent sides).
    enable_icc: bool,
    /// What:
    ///     `icc_mode` is the header's three-bit ICC mode (0 to 5);
    ///     modes 0 to 2 select mixing procedure R_A (`tables.h.a`) and modes 3 to 5 select R_B
    ///     (`tables.h.b`).
    ///     `usize` indexes the six-entry band table and is compared with 3.
    /// Why:
    ///     The mode decides both the number of ICC bands and which matrix family the mixer reads.
    icc_mode: usize,
    /// What:
    ///     `nr_icc_par` is the number of ICC bands for the chosen mode (10,
    ///     20 or 34),
    ///     read from
    ///     `NR_IIDICC_PAR[icc_mode]`.
    /// Why:
    ///     The ICC reader uses it to know how many deltas to decode per envelope.
    nr_icc_par: usize,
    /// What:
    ///     `enable_ext` records the header flag that says extension payloads (phase data) follow
    ///     the main parameters.
    /// Why:
    ///     Only then does the reader parse extension blocks and possibly enable IPD/OPD.
    enable_ext: bool,
    /// What:
    ///     `num_env_old` remembers the previous frame's envelope count.
    ///     `usize` is an array length and loop bound;
    ///     `u8` could hold 0 to 4 but would be cast
    ///     for indexing.
    /// Why:
    ///     The first envelope of a delta-coded frame predicts from the previous frame's last
    ///     envelope,
    ///     and stereo processing copies the previous last matrix into envelope slot 0.
    num_env_old: usize,
    /// What:
    ///     `num_env` is the current frame's envelope count after a repeated final envelope may
    ///     have been appended (so it can be one more than the coded count).
    /// Why:
    ///     Every per-envelope loop runs over this count and the repeated envelope is stored at
    ///     index `num_env` before it is incremented.
    num_env: usize,
    /// What:
    ///     `enable_ipdopd` is true when the extension payload carried phase parameters and the
    ///     current frame has them.
    /// Why:
    ///     The mixer rotates the decorrelated component by the smoothed phase only when this flag
    ///     is set,
    ///     and otherwise uses the phase-free matrix path.
    enable_ipdopd: bool,
    /// What:
    ///     `border_position` holds the envelope borders in QMF slots:
    ///     index 0 is the start-of-frame
    ///     sentinel -1 and index `e` (1 to `num_env`) is the end border of envelope `e - 1`.
    ///     It is an array of 6 `i32` because `MAX_ENV + 1` borders fit and `i32` is signed to
    ///     hold -1;
    ///     its siblings `u32` and `usize` cannot represent the sentinel.
    /// Why:
    ///     The stereo mixer converts each `(border_position[e], border_position[e + 1])` pair
    ///     into a slot range and interpolates the matrix over that range.
    border_position: [i32; MAX_ENV + 1],
    /// What:
    ///     `iid_par` stores the decoded IID values as `i8` for each envelope (first index) and
    ///     parameter band (second index);
    ///     the array is `MAX_ENV` rows of `MAX_PAR` signed bytes because the reference stores
    ///     these quantized deltas in signed 8-bit cells and their range is about -15 to 15.
    ///     Siblings `u8` cannot hold negative deltas and `i16` would waste memory.
    /// Why:
    ///     The mixer indexes the mixing table with `iid_par[e][b]` plus the quantization offset.
    iid_par: [[i8; MAX_PAR]; MAX_ENV],
    /// What:
    ///     `icc_par` stores the decoded ICC indices (0 to 7) per envelope and parameter band as
    ///     `i8`,
    ///     the same storage width as the other parameter rows.
    /// Why:
    ///     The mixing table's second index is this coherence index.
    icc_par: [[i8; MAX_PAR]; MAX_ENV],
    /// What:
    ///     `ipd_par` stores the decoded inter-channel phase difference indices (0 to 7,
    ///     modulo 8)
    ///     per envelope and phase band as `i8`.
    /// Why:
    ///     When phase is enabled,
    ///     stereo processing reads it to build the smoothed phase index
    ///     together with the previous value history.
    ipd_par: [[i8; MAX_PAR]; MAX_ENV],
    /// What:
    ///     `opd_par` stores the decoded overall phase difference indices (0 to 7) per envelope
    ///     and phase band as `i8`.
    /// Why:
    ///     It is the second angle the phase rotation combines with IPD.
    opd_par: [[i8; MAX_PAR]; MAX_ENV],
    /// What:
    ///     `is34bands` is true when the current frame's IID or ICC mode uses 34 bands;
    ///     `bool` holds the two modes.
    /// Why:
    ///     `apply` reads it to pick 20-band or 34-band tables and to decide whether the
    ///     decorrelator and mixer must reset when the mode changes.
    is34bands: bool,
    /// What:
    ///     `is34bands_old` is the previous frame's `is34bands` value.
    /// Why:
    ///     Decorrelation clears its history and stereo processing converts the mixing matrices
    ///     when the band mode toggles between frames;
    ///     comparing current with old detects that.
    is34bands_old: bool,
    /// What:
    ///     `slots` is the number of QMF time slots in this stream's frame:
    ///     32 for a 1024-sample
    ///     core frame,
    ///     30 for 960 samples;
    ///     `usize` is the loop bound and slice index type.
    ///     Its siblings `u8` and `u16` could hold the value,
    ///     but counts used as slice bounds
    ///     stay `usize` to avoid casts.
    /// Why:
    ///     `read_data` sets it from the SBR caller and every stage loops `0..slots`;
    ///     the
    ///     persistent buffers' tail beyond this count is re-zeroed in `apply`.
    slots: usize,
    /// What:
    ///     `in_buf` is the hybrid analysis history:
    ///     five low QMF bands,
    ///     each a vector of
    ///     `44` complex slots (`QMF_SLOTS` 32 plus 12 context slots for the 13-tap filter).
    ///     `Vec<[Cpx; 44]>` is used instead of a fixed array because the number of bands is the
    ///     constant five and the vector keeps the same heap-allocated buffer across frames;
    ///     its siblings `[[Cpx; 44]; 5]` and `&[[Cpx; 44]]` differ in ownership.
    /// Why:
    ///     The 13-tap hybrid filter reads 6 past and 6 lookahead slots around each output slot,
    ///     so each low band needs its sliding history stored between frames.
    in_buf: Vec<[Cpx; 44]>,
    /// What:
    ///     `delay` is the decorrelator's per-hybrid-row input history:
    ///     one vector of
    ///     `QMF_SLOTS + MAX_DELAY` (46) complex slots for each of the 91 possible rows.
    /// Why:
    ///     The all-pass chain and the fixed delays read the mono input up to 14 slots back,
    ///     so
    ///     every row keeps a frame plus that delay of its own input.
    delay: Vec<[Cpx; QMF_SLOTS + MAX_DELAY]>,
    /// What:
    ///     `ap_delay` is the all-pass chain's own history:
    ///     50 rows (the largest
    ///     `NR_ALLPASS_BANDS`),
    ///     each with 3 links and `QMF_SLOTS + MAX_AP_DELAY` (37) slots.
    /// Why:
    ///     Each all-pass link is a recursive filter whose output feeds the next link and is
    ///     retained for the next frame,
    ///     so every link has a delay line of its own.
    ap_delay: Vec<[[Cpx; QMF_SLOTS + MAX_AP_DELAY]; AP_LINKS]>,
    /// What:
    ///     `lbuf` is the persistent left/working hybrid matrix:
    ///     91 rows of 32 complex slots
    ///     (transposed from the QMF grid's slot-major layout).
    ///     `Vec<[Cpx; 32]>` keeps the allocation across frames and lets `apply` take it out
    ///     with `std::mem::take` while it calls methods needing `&mut self`.
    /// Why:
    ///     Hybrid analysis writes it,
    ///     decorrelation reads it,
    ///     stereo processing rewrites it in
    ///     place as the left channel,
    ///     and hybrid synthesis reads it back out.
    lbuf: Vec<[Cpx; 32]>,
    /// What:
    ///     `rbuf` is the matching right matrix for the hybrid rows;
    ///     after decorrelation it holds
    ///     the diffuse side signal and after stereo processing the right channel's hybrid rows.
    /// Why:
    ///     It has the same shape and lifetime as `lbuf`,
    ///     and keeping both out of `self` during
    ///     `apply` lets the decorrelation and mixing methods borrow `self` mutably.
    rbuf: Vec<[Cpx; 32]>,
    /// What:
    ///     `gain` is the decorrelator's transient ducking gain per parameter band (34 rows) and
    ///     slot (32 slots),
    ///     kept in a vector so `std::mem::take` can move it to a stack-owned
    ///     local during decorrelation and return it without a per-frame allocation.
    /// Why:
    ///     Each row multiplies its output by `gain[band][slot]`;
    ///     keeping the buffer persistent
    ///     avoids zeroing and allocating it every frame.
    gain: Vec<[f32; 32]>,
    /// What:
    ///     `peak_decay_nrg` is one running peak energy value per parameter band (34 `f32`s),
    ///     decayed each slot by 0.7659283 and raised to the current power.
    ///     `f32` matches the signal samples' precision;
    ///     its siblings `f64` would double state
    ///     memory and change rounding.
    /// Why:
    ///     The transient detector compares the current smoothed power with a decaying peak to
    ///     decide when to lower the side gain.
    peak_decay_nrg: [f32; 34],
    /// What:
    ///     `power_smooth` is the smoothed signal power per band,
    ///     a running average updated with
    ///     weight 0.25 each slot.
    /// Why:
    ///     The transient gain is `power_smooth / (1.5 * peak_decay_diff_smooth)` when that ratio
    ///     is below 1,
    ///     so the smoothed power is the numerator.
    power_smooth: [f32; 34],
    /// What:
    ///     `peak_decay_diff_smooth` is the smoothed difference between the decaying peak and the
    ///     current power,
    ///     the measure of a transient.
    /// Why:
    ///     After a loud band drops in level,
    ///     the decaying peak stays above the current power,
    ///     so this positive difference lowers the gain on the decorrelated side.
    peak_decay_diff_smooth: [f32; 34],
    /// What:
    ///     `h` holds the four mixing coefficients H11,
    ///     H12,
    ///     H21 and H22 (first index 0 to 3)
    ///     as separate real (second index 0) and imaginary (index 1) parts,
    ///     for each envelope position 0 to `MAX_ENV` (third index) and parameter band (fourth
    ///     index),
    ///     stored as `f32`.
    ///     The outer four entries sit in `[[[[f32; MAX_PAR]; MAX_ENV + 1]; 2]; 4]` because the
    ///     mixer wants to read a 4-element coefficient vector per envelope and band.
    /// Why:
    ///     Matrix coefficients change per envelope and are interpolated linearly slot by slot;
    ///     keeping the previous envelope's matrix at index 0 lets a new frame continue from the
    ///     last matrix of the previous frame instead of jumping.
    h: [[[[f32; MAX_PAR]; MAX_ENV + 1]; 2]; 4],
    /// What:
    ///     `opd_hist` is the last 3-value-smoothed OPD index per parameter band (34 `i8`s);
    ///     its siblings `u8` and `i16` differ in signedness or width,
    ///     and the low six bits
    ///     of the combined index are stored here as a signed byte because the next frame
    ///     multiplies it by 8.
    /// Why:
    ///     Phase smoothing combines the previous two angle indices with the current one;
    ///     retaining the last combined index per band makes the next smoothed index.
    opd_hist: [i8; MAX_PAR],
    /// What:
    ///     `ipd_hist` is the matching last smoothed IPD index per parameter band,
    ///     stored as
    ///     `i8` for the same reason as `opd_hist`.
    /// Why:
    ///     The IPD angle is smoothed over three values the same way OPD is.
    ipd_hist: [i8; MAX_PAR],
}

/// What:
///     This `impl PsState` block adds the frame entry point `apply` to the state.
///     `apply` turns the mono QMF grid `l` (the SBR result,
///     38 slots by 64 bands) and the
///     caller's second grid `r` into a stereo pair by running hybrid analysis,
///     decorrelation,
///     stereo processing and hybrid synthesis in that order.
/// Why:
///     The SBR decoder calls exactly one PS method per frame after the high band has been
///     reconstructed;
///     keeping the whole stage order visible in one place makes the data flow
///     obvious and matches the standard's processing chain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods of PsState
/// apply(l: Cpx[][], r: Cpx[][], top: number): void;
/// ```
impl PsState {
    /// What:
    ///     `apply` transforms the mono QMF grid `l` (38 slots x 64 complex bands) in place into
    ///     the left channel and fills `r` with the matching right channel.
    ///     The parameter `top` is the highest QMF band that carries signal;
    ///     rows derived from
    ///     bands above it have their decorrelation history cleared so stale sound cannot leak
    ///     through them.
    ///     It first clears history above the signal top,
    ///     takes the two persistent hybrid
    ///     matrices out of `self` (so methods can borrow `self` mutably while writing them),
    ///     re-zeroes unused tail slots for 960-sample frames,
    ///     runs the four stages in order and
    ///     stores the matrices back.
    /// Why:
    ///     The SBR decoder calls this once per frame only when PS has started;
    ///     a correct stage
    ///     order and persistent state are what keep the stereo image stable across frames.
    ///     A worked example of the data flow for 34-band mode with 32 slots:
    ///     `l[slot][band]` has 64 bands;
    ///     hybrid analysis splits bands 0 to 4 into 32 sub-rows
    ///     and copies bands 5 to 63 into rows 32 to 90,
    ///     giving `lbuf[row][slot]` with 91 rows;
    ///     decorrelation writes `rbuf[row][slot]`;
    ///     stereo processing mixes each row's two
    ///     complex values into new left/right values;
    ///     hybrid synthesis sums the sub-rows back
    ///     into `l[slot][band]` and `r[slot][band]` for the QMF synthesis bank.
    pub(crate) fn apply(
        &mut self,
        l: &mut [[Cpx; 64]],
        r: &mut [[Cpx; 64]],
        top: usize,
    ) {
        // What:     `is34` copies the current band-mode flag and `i34` converts the `bool` to a
        //           `usize` 0 or 1 so it can index the two-entry tables above.
        // Why:      Every table lookup in this method and the stages it calls is selected by
        //           the mode index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const is34 = this.is34bands;
        // const i34 = is34 ? 1 : 0;
        // ```
        let is34 = self.is34bands;
        let i34 = usize::from(is34);
        // What:     `top_band` is the first hybrid row that lies above the signal top:
        //           `top + NR_BANDS[i34] - 64`, clamped at zero by `saturating_sub` so a quiet
        //           frame whose `top` is below 64 doesn't wrap around.
        // Why:      Rows at or above `top_band` come from QMF bands with no SBR signal; clearing
        //           their delays keeps old echoes out of silent high bands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const topBand = Math.max(0, top + NR_BANDS[i34] - 64);
        // ```
        let top_band = (top + NR_BANDS[i34]).saturating_sub(64);
        // What:     this loop walks the delay rows from `top_band` to `NR_BANDS[i34] - 1`
        //           (the `.iter_mut().take(...).skip(...)` chain selects mutable references to
        //           that range), and `*d = [[0.0; 2]; QMF_SLOTS + MAX_DELAY]` overwrites each
        //           row with zeros. `*d` writes through the mutable reference the iterator yields.
        // Why:      A row that was active in the previous frame but is above the current signal
        //           must not carry its old noise into this frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = topBand; k < NR_BANDS[i34]; k++) {
        //   this.delay[k].fill(0);
        // }
        // ```
        for d in self.delay.iter_mut().take(NR_BANDS[i34]).skip(top_band) {
            *d = [[0.0; 2]; QMF_SLOTS + MAX_DELAY];
        }
        // What:     the same clearing runs over the all-pass delay rows `top_band` to
        //           `NR_ALLPASS_BANDS[i34] - 1`, resetting every link of each row to zeros.
        // Why:      The all-pass links are recursive and their stale state would ring into the
        //           new frame just like the fixed delays.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = topBand; k < NR_ALLPASS_BANDS[i34]; k++) {
        //   this.apDelay[k].fill(0);
        // }
        // ```
        for d in self
            .ap_delay
            .iter_mut()
            .take(NR_ALLPASS_BANDS[i34])
            .skip(top_band)
        {
            *d = [[[0.0; 2]; QMF_SLOTS + MAX_AP_DELAY]; AP_LINKS];
        }
        // What:     `std::mem::take(&mut self.lbuf)` and `&mut self.rbuf` move the two matrices
        //           out of the state, leaving empty `Vec`s behind, and bind them as mutable locals.
        //           This comment explains the persistence choice the original code kept:
        //           hybrid analysis writes every row below `NR_BANDS` and slot below `slots` of
        //           `lbuf`, decorrelation writes the same cells of `rbuf`, and every later read
        //           reads only those cells; because stereo processing indexes slots by envelope
        //           borders, slots no producer wrote are re-zeroed below, which matches the fresh
        //           zeroed buffers this replaces (saving two 23 KB allocations per frame).
        // Why:      Taking the vectors out lets `self.hybrid_analysis`, `self.decorrelation` and
        //           `self.stereo_processing` borrow `self` mutably while receiving `lbuf`/`rbuf`
        //           as separate mutable arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lbuf = this.lbuf; this.lbuf = [];
        // const rbuf = this.rbuf; this.rbuf = [];
        // ```
        let (mut lbuf, mut rbuf) = (
            std::mem::take(&mut self.lbuf),
            std::mem::take(&mut self.rbuf),
        );
        // What:     for a 960-sample frame (`slots` 30), the last two slots of every row in both
        //           matrices are set to zero: `.iter_mut().chain(...)` walks `lbuf` then `rbuf`,
        //           `row[self.slots..]` is the tail slice from slot `slots` to 32 and `.fill`
        //           overwrites it.
        // Why:      A previous 1024-sample frame may have left values in those slots; zeroing them
        //           makes the result identical to a fresh zeroed matrix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.slots < 32) {
        //   for (const row of [...lbuf, ...rbuf]) row.fill([0, 0], this.slots);
        // }
        // ```
        if self.slots < 32 {
            for row in lbuf.iter_mut().chain(rbuf.iter_mut()) {
                row[self.slots..].fill([0.0; 2]);
            }
        }
        // What:     `self.hybrid_analysis(&mut lbuf, l, is34)` splits the low QMF bands of the
        //           mono grid `l` into the hybrid rows of `lbuf`.
        // Why:      Mixing parameters are finer than QMF bands at low frequencies, so this must
        //           happen before decorrelation and stereo processing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.hybridAnalysis(lbuf, l, is34);
        // ```
        self.hybrid_analysis(&mut lbuf, l, is34);
        // What:     `self.decorrelation(&mut rbuf, &lbuf, is34)` filters the mono hybrid rows
        //           into the diffuse side signal in `rbuf`.
        // Why:      The mixer needs a second input correlated enough to fuse into a stereo image
        //           but different enough to widen it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.decorrelation(rbuf, lbuf, is34);
        // ```
        self.decorrelation(&mut rbuf, &lbuf, is34);
        // What:     `self.stereo_processing(&mut lbuf, &mut rbuf, is34)` replaces each row's
        //           mono value and side value with the interpolated 2x2-mixed left and right
        //           values in place.
        // Why:      This is where IID/ICC (and optional phase) actually become two channels.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.stereoProcessing(lbuf, rbuf, is34);
        // ```
        self.stereo_processing(&mut lbuf, &mut rbuf, is34);
        // What:     the first `hybrid_synthesis(l, &lbuf, is34, self.slots)` merges the left
        //           hybrid rows back into the 64-band QMF grid `l`;
        //           the second does the same for `rbuf` into `r`.
        // Why:      The caller's QMF synthesis bank expects slot-major 64-band grids for both
        //           channels, so both hybrid matrices are converted back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hybridSynthesis(l, lbuf, is34, this.slots);
        // hybridSynthesis(r, rbuf, is34, this.slots);
        // ```
        hybrid_synthesis(l, &lbuf, is34, self.slots);
        hybrid_synthesis(r, &rbuf, is34, self.slots);
        // What:     the final tuple assignment puts the two matrices back into the state's fields,
        //           reusing their allocations for the next frame.
        // Why:      The state keeps the vectors across frames so `std::mem::take` costs no
        //           allocation and the buffers stay warm.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.lbuf = lbuf;
        // this.rbuf = rbuf;
        // ```
        (self.lbuf, self.rbuf) = (lbuf, rbuf);
    }
}
