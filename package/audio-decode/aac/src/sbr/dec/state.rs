//! What:
//!     The state SBR keeps between frames.
//!     `SbrChannel` holds one output channel's payload fields and filterbank history,
//!     `SbrChannelState` holds the element-level header fields,
//!     band tables and both channels,
//!     `Spectrum` records the header fields that decide the band tables,
//!     and `SbrPhase` is the small snapshot the player keeps across a seek.
//! Why:
//!     SBR is a streaming filter:
//!     the QMF analysis and synthesis banks keep overlapping history,
//!     the high-band gain smoothing reads previous slots,
//!     the noise and sinusoid tables keep a running position,
//!     and a repeated header reuses the same band tables.
//!     All of that must survive from one 1024-sample core frame to the next,
//!     so it lives in these structs,
//!     one per AAC element.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class SbrChannel { /* per-channel fields below */ }
//! export class SbrChannelState { /* element fields below */ }
//! export type SbrPhase = { spectrum: Spectrum; positions: [[number, number], [number, number]] };
//! ```

/// What:
///     `QmfSynthState` is the QMF synthesis bank's history from `qmf.rs`:
///     the last ten 1280-sample slots a channel filtered.
///     Its sibling `QmfAnalysisState` does not exist because analysis history lives in `SbrChannel::ana_buf`.
/// Why:
///     Each channel owns one synthesis history so continuous sound crosses frame boundaries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { QmfSynthState } from '../../qmf.ts';
/// ```
use super::super::qmf::QmfSynthState;

/// What:
///     `Cpx` is the parent module's complex-number type `[f32; 2]`
///     (one real and one imaginary 32-bit float),
///     used by the QMF subband arrays `w`,
///     `y` and `xs`.
/// Why:
///     QMF subbands are complex numbers:
///     magnitude is loudness and phase is position in the wave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Cpx } from '../dec.ts';
/// ```
use super::Cpx;

/// What:
///     `Work` is the scratch struct from `work_scratch.rs`,
///     holding the temporary arrays of one frame's processing.
/// Why:
///     The element state stores one `Work` value between frames so `apply` can borrow it without allocating.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Work } from './work_scratch.ts';
/// ```
use super::work_scratch::Work;

/// What:
///     `SbrChannel` is one output channel's SBR data:
///     the fields read directly from the SBR payload
///     (`bs_` prefix is the standard's name for "bitstream element") and the arrays computed from them,
///     plus the QMF analysis and synthesis history of the channel,
///     the gain-smoothing history and the noise and sinusoid table positions.
///     `#[derive(Clone)]` generates a `clone()` method that copies every field;
///     `#[derive]` is Rust's built-in derive macro for common traits.
/// Why:
///     A stereo element has two channels with separate payload fields,
///     separate history
///     and separate output buffers,
///     and an element state owns exactly two of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export class SbrChannel {
///   // fields below
/// }
/// ```
#[derive(Clone)]
pub struct SbrChannel {
    /// What:
    ///     `bs_num_env` is the number of envelope time segments in this frame,
    ///     from 1 to 5.
    ///     `usize` is Rust's unsigned machine-width index type
    ///     (siblings `u32`,
    ///     `u64`,
    ///     `i32`);
    ///     it is chosen because the value is used as a loop bound
    ///     and array index directly.
    /// Why:
    ///     Every packet carries an envelope per time segment;
    ///     this count tells the loops how many segments exist.
    pub(super) bs_num_env: usize,
    /// What:
    ///     `bs_freq_res` is the frequency resolution of each envelope:
    ///     0 means the coarse low-resolution band table,
    ///     1 the finer high-resolution one.
    ///     `[u8; 7]` is a fixed inline array of seven unsigned 8-bit integers
    ///     (siblings `Vec<u8>` and a slice `&[u8]`);
    ///     it is inline because the length is fixed by
    ///     the syntax's maximum of five envelopes plus shifted index slots.
    ///     Index 0 holds the previous frame's last resolution,
    ///     so envelope `e` uses index `e + 1`.
    /// Why:
    ///     Each envelope may change between low and high resolution independently;
    ///     the shifted index lets the delta-decode compare against the previous resolution.
    pub(super) bs_freq_res: [u8; 7],
    /// What:
    ///     `t_env` holds the time border of each envelope in QMF time slots,
    ///     seven fixed `usize` entries in the same shifted layout as `bs_freq_res`:
    ///     border 0 is always 0 and border `bs_num_env` is the number of time slots.
    /// Why:
    ///     The borders split the frame into the time segments whose loudness each envelope sets.
    pub(super) t_env: [usize; 7],
    /// What:
    ///     `t_env_num_env_old` is the last time border of the previous frame in slots.
    ///     `usize` matches the slot indices of `t_env`.
    /// Why:
    ///     Gain smoothing copies the previous frame's history rows from that offset,
    ///     so the old frame's end must be remembered.
    pub(super) t_env_num_env_old: usize,
    /// What:
    ///     `t_q` holds the two or three time borders of the noise floors:
    ///     entry 0 is the first border,
    ///     entry `bs_num_noise` the last,
    ///     and entry 1 the split between the two noise floors when there are two.
    /// Why:
    ///     Noise levels may change at a different slot than envelope levels;
    ///     these borders say which floor applies to each slot.
    pub(super) t_q: [usize; 3],
    /// What:
    ///     `bs_num_noise` is the number of noise floors in this frame:
    ///     1 or 2.
    /// Why:
    ///     The noise reader and the mapping step loop over this count.
    pub(super) bs_num_noise: usize,
    /// What:
    ///     `bs_amp_res` is the amplitude resolution of the envelope levels:
    ///     `true` means 3.0 dB steps,
    ///     `false` means 1.5 dB steps.
    ///     `bool` is Rust's one-byte truth type (siblings `u8` and an enum);
    ///     it is chosen because the bitstream field has exactly two states.
    /// Why:
    ///     The resolution decides which Huffman book reads the envelope and how dequantisation scales the index.
    pub(super) bs_amp_res: bool,
    /// What:
    ///     `e_a` holds two envelope indices that mark a transient envelope:
    ///     index 0 is where the envelope count differed from the previous frame,
    ///     index 1 is the transient envelope itself,
    ///     both `-1` when none applies.
    ///     `[i32; 2]` is a fixed pair of signed 32-bit integers (siblings `isize` and `i64`);
    ///     signed because `-1` is the "none" marker.
    /// Why:
    ///     The standard treats the envelope where a transient lands specially:
    ///     noise is added there and the smoothed gain history is bypassed.
    pub(super) e_a: [i32; 2],
    /// What:
    ///     `bs_df_env` holds one differential flag per envelope:
    ///     `true` means the envelope level is coded as a time delta from the previous envelope,
    ///     `false` as frequency deltas within the envelope.
    ///     `[bool; 5]` is a fixed array for up to five envelopes.
    /// Why:
    ///     The envelope reader chooses between the two decoding loops from these flags.
    pub(super) bs_df_env: [bool; 5],
    /// What:
    ///     `bs_df_noise` is the same differential flag for each noise floor,
    ///     a fixed array of at most two entries.
    /// Why:
    ///     The noise reader chooses its decoding loop from these flags.
    pub(super) bs_df_noise: [bool; 2],
    /// What:
    ///     `bs_invf_mode` is the inverse-filter mode code (0 to 3) of each noise band:
    ///     index 0 holds this frame's four codes,
    ///     index 1 the previous frame's.
    ///     `[[u8; 5]; 2]` is two fixed arrays of five unsigned 8-bit values.
    /// Why:
    ///     The bandwidth chirp compares the two frames' modes to smooth the filter bandwidth.
    pub(super) bs_invf_mode: [[u8; 5]; 2],
    /// What:
    ///     `env_facs_q` holds the coded,
    ///     quantised envelope indices before dequantisation:
    ///     six envelope rows (row 0 is the previous frame's last envelope) of 48 bands of `i32`.
    ///     `[[i32; 48]; 6]` is two nested fixed inline arrays;
    ///     the siblings `Vec<Vec<i32>>` and a flat `Vec<i32>` would heap-allocate per channel or
    ///     need manual index arithmetic.
    /// Why:
    ///     The bitstream reader fills these indices and dequantisation turns them into linear gains;
    ///     keeping the raw indices lets the seek snapshot restore the same state.
    pub(super) env_facs_q: [[i32; 48]; 6],
    /// What:
    ///     `env_facs` is the linear envelope gain per envelope and band,
    ///     the same six-row,
    ///     48-band shape as `env_facs_q`,
    ///     as `f32` (32-bit float;
    ///     siblings `f64` and an integer).
    ///     `f32` matches the standard's single-precision arithmetic and the SIMD width.
    /// Why:
    ///     The mapping stage reads one linear gain per band for every envelope.
    pub(super) env_facs: [[f32; 48]; 6],
    /// What:
    ///     `noise_facs_q` holds the coded,
    ///     quantised noise-floor indices:
    ///     three rows (row 0 is the previous frame's last floor) of up to five noise bands.
    /// Why:
    ///     The noise reader fills these and dequantisation turns them into linear noise scales.
    pub(super) noise_facs_q: [[i32; 5]; 3],
    /// What:
    ///     `noise_facs` is the linear noise scale per noise floor and band,
    ///     the same three-row,
    ///     five-band shape as `noise_facs_q`,
    ///     as `f32`.
    /// Why:
    ///     The mapping stage copies these scales onto the QMF noise bands.
    pub(super) noise_facs: [[f32; 5]; 3],
    /// What:
    ///     `bs_add_harmonic_flag` says whether the payload carried the per-band sinusoid flags
    ///     for this channel.
    /// Why:
    ///     When false,
    ///     the old sinusoid flags stay in place instead of being overwritten.
    pub(super) bs_add_harmonic_flag: bool,
    /// What:
    ///     `bs_add_harmonic` holds one flag per high-resolution band saying whether a sinusoid is added there;
    ///     fixed array of 48 boolean entries.
    /// Why:
    ///     The mapping stage turns these band flags into the `s_indexmapped` table.
    pub(super) bs_add_harmonic: [bool; 48],
    /// What:
    ///     `s_indexmapped` marks,
    ///     per envelope row (eight rows) and per QMF band (48 entries),
    ///     whether a sinusoid sits in that band;
    ///     row 0 keeps the previous frame's last envelope
    ///     and row `e + 1` is envelope `e`.
    /// Why:
    ///     The gain stage needs to know per band whether its energy is a sinusoid or noise,
    ///     and the shifted row lets a sinusoid carry across a frame border.
    pub(super) s_indexmapped: [[bool; 48]; 8],
    /// What:
    ///     `bw_array` holds the smoothed inverse-filter bandwidth of each noise band,
    ///     a fixed array of five `f32` values from 0.0 to 0.98.
    /// Why:
    ///     The bandwidth controls how strongly each copied band is filtered;
    ///     smoothing prevents frame-to-frame jumps between the payload's codes.
    pub(super) bw_array: [f32; 5],
    /// What:
    ///     `ana_buf` is the QMF analysis bank's input history:
    ///     288 samples from before this frame followed by room for a 1024-sample core frame.
    ///     `Vec<f32>` is a heap-allocated growable array (siblings a fixed `[f32; N]` and a slice `&[f32]`);
    ///     it is used because the total length is computed at construction
    ///     (`288 + 1024`) and the buffer is owned by the channel.
    /// Why:
    ///     Each analysis slot reads 320 samples,
    ///     288 of which come from before the current frame,
    ///     so the channel must keep that history between frames.
    pub(super) ana_buf: Vec<f32>,
    /// What:
    ///     `w` holds the QMF analysis output of two alternating frames:
    ///     `Vec<[[Cpx; 32]; 32]>` is two entries,
    ///     each 32 time slots of 32 complex subbands.
    ///     The outer `Vec` has length two so the current frame's slots and the previous frame's
    ///     slots are both available while the analysis writes one of them.
    /// Why:
    ///     The low-band window mixes slots of the current frame with eight slots of the previous frame,
    ///     and the QMF analysis overwrites the frame buffer it writes into.
    pub(super) w: Vec<[[Cpx; 32]; 32]>,
    /// What:
    ///     `ypos` is which of the two entries of `w` and `y` is the current frame:
    ///     0 or 1.
    ///     `usize` is the index type used to subscript those vectors.
    /// Why:
    ///     Flipping it after each frame alternates the current and previous slot buffers
    ///     without copying their contents.
    pub(super) ypos: usize,
    /// What:
    ///     `y` holds the adjusted high band written for synthesis:
    ///     two frames (the outer `Vec`,
    ///     indexed by `ypos`),
    ///     each a `Vec` of 38 time slots,
    ///     each slot a fixed 64-entry `Cpx` array of QMF bands.
    /// Why:
    ///     Envelope adjustment runs two slots behind high-band generation and may read the previous frame's slots,
    ///     so both frames' arrays must live at once.
    pub(super) y: Vec<Vec<[Cpx; 64]>>,
    /// What:
    ///     `syn_v` is the QMF synthesis bank's state for this channel:
    ///     a 1280-sample plus spare history buffer from `qmf.rs`.
    /// Why:
    ///     The synthesis filter spans ten slots,
    ///     so each frame's sound depends on the previous frames' subbands and the channel keeps that history here.
    pub(super) syn_v: QmfSynthState,
    /// What:
    ///     `g_temp` is the gain history used by the smoothing filter:
    ///     a `Vec` of 42 rows,
    ///     each 48 `f32` band gains,
    ///     indexed by time slot plus filter delay.
    /// Why:
    ///     Smoothing averages five consecutive slots' gains;
    ///     the buffer covers the current frame's slots and the delayed history before them.
    pub(super) g_temp: Vec<[f32; 48]>,
    /// What:
    ///     `q_temp` is the noise-scale history in the same shape as `g_temp`:
    ///     42 time rows of 48 band values.
    /// Why:
    ///     Noise scales are smoothed with the same five-slot filter as the gains.
    pub(super) q_temp: Vec<[f32; 48]>,
    /// What:
    ///     `f_indexnoise` is the running position in the 512-entry noise table,
    ///     an index in 0 to 511.
    ///     `usize` because it directly indexes the table's two values per entry.
    /// Why:
    ///     The noise generator advances through the table across slots and frames,
    ///     and the seek snapshot stores this position to reproduce the same noise.
    pub(super) f_indexnoise: usize,
    /// What:
    ///     `f_indexsine` is the running phase index in the four-step sinusoid pattern,
    ///     0 to 3.
    /// Why:
    ///     Sinusoid phases cycle every slot;
    ///     keeping the index makes them continuous across frame boundaries and restorable by the seek snapshot.
    pub(super) f_indexsine: usize,
}

/// What:
///     `SbrChannel` has one private constructor,
///     `new`,
///     that builds the zeroed channel.
///     `Self` is the type of the surrounding `impl` block,
///     here `SbrChannel`.
/// Why:
///     `SbrChannelState::new` builds two of them,
///     one per channel of a stereo element.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // constructor with no arguments, inside class SbrChannel
/// ```
impl SbrChannel {
    /// What:
    ///     `new` returns a zeroed `SbrChannel` with the QMF synthesis state freshly built.
    /// Why:
    ///     A new element starts before any payload has been read,
    ///     so every field starts at its neutral value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): SbrChannel
    /// ```
    fn new() -> Self {
        // What:     `Self { ... }` constructs the struct with every field listed.
        //           `[0; 7]` and `[0; 3]` are fixed arrays of zeros; `[-1, -1]` marks both
        //           transient envelope indices as "none" (envelope indices are never negative);
        //           `false` and `0` are the neutral states of flags and counts.
        //           `vec![0.0; 288 + 1024]` allocates `ana_buf` with 288 samples of history room
        //           plus a 1024-sample frame; `288` is `320 - 32`, the part of the oldest slot
        //           that must survive to the next frame.
        //           `vec![[[[0.0; 2]; 32]; 32]; 2]` allocates two frames of 32 slots of 32 `Cpx`.
        //           `vec![vec![[[0.0; 2]; 64]; 38]; 2]` allocates two frames of 38 slots of 64 bands.
        //           `QmfSynthState::new()` builds the synthesis history buffer.
        //           `g_temp` and `q_temp` get `42` rows: the frame has up to 32 slots plus the
        //           five-tap smoothing looks back up to 5 rows and two slots of envelope delay.
        //           `return` hands the finished value back.
        // Why:      These sizes are the standard's buffer lengths;
        //           all-zero history makes the first frame fade in from silence as the standard
        //           expects.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return {
        //   bsNumEnv: 0, bsFreqRes: zeros(7), tEnv: zeros(7), tEnvNumEnvOld: 0,
        //   tQ: zeros(3), bsNumNoise: 0, bsAmpRes: false, eA: [-1, -1],
        //   bsDfEnv: zeroFlags(5), bsDfNoise: zeroFlags(2), bsInvfMode: zero2d(2, 5),
        //   envFacsQ: zero2d(6, 48), envFacs: zeroFloat2d(6, 48),
        //   noiseFacsQ: zero2d(3, 5), noiseFacs: zeroFloat2d(3, 5),
        //   bsAddHarmonicFlag: false, bsAddHarmonic: zeroFlags(48),
        //   sIndexmapped: zeroFlags2d(8, 48), bwArray: zeros(5),
        //   anaBuf: zeros(288 + 1024), w: zeroFrames(2, 32, 32),
        //   ypos: 0, y: zeroFrames(2, 38, 64), synV: QmfSynthState.new(),
        //   gTemp: zeroRows(42, 48), qTemp: zeroRows(42, 48),
        //   fIndexNoise: 0, fIndexSine: 0,
        // };
        // ```
        return Self {
            bs_num_env: 0,
            bs_freq_res: [0; 7],
            t_env: [0; 7],
            t_env_num_env_old: 0,
            t_q: [0; 3],
            bs_num_noise: 0,
            bs_amp_res: false,
            e_a: [-1, -1],
            bs_df_env: [false; 5],
            bs_df_noise: [false; 2],
            bs_invf_mode: [[0; 5]; 2],
            env_facs_q: [[0; 48]; 6],
            env_facs: [[0.0; 48]; 6],
            noise_facs_q: [[0; 5]; 3],
            noise_facs: [[0.0; 5]; 3],
            bs_add_harmonic_flag: false,
            bs_add_harmonic: [false; 48],
            s_indexmapped: [[false; 48]; 8],
            bw_array: [0.0; 5],
            ana_buf: vec![0.0; 288 + 1024],
            w: vec![[[[0.0; 2]; 32]; 32]; 2],
            ypos: 0,
            y: vec![vec![[[0.0; 2]; 64]; 38]; 2],
            syn_v: QmfSynthState::new(),
            g_temp: vec![[0.0; 48]; 42],
            q_temp: vec![[0.0; 48]; 42],
            f_indexnoise: 0,
            f_indexsine: 0,
        };
    }
}

/// What:
///     `Spectrum` is the set of six header fields that together describe the spectrum layout:
///     where the high band starts (`start_freq`),
///     where it stops (`stop_freq`),
///     the first master band used (`xover_band`),
///     and the three scale codes (`freq_scale`,
///     `alter_scale`,
///     `noise_bands`).
///     The first three are 4,
///     4 and 3-bit codes from the header;
///     the last three are 2,
///     1 and 2-bit codes that appear only when the header's extra flag is set.
///     `#[derive(Clone, Copy, PartialEq, Eq)]` generates copying,
///     field-by-field equality and hashing traits;
///     `PartialEq` lets a repeated header be compared with the old one.
///     `pub(super)` exposes it only inside the `dec` module.
/// Why:
///     When a repeated header has exactly the same `Spectrum`,
///     the band tables need not be rebuilt and the saved phase positions stay valid;
///     comparing this small value is how the decoder detects that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Spectrum = {
///   startFreq: number; stopFreq: number; xoverBand: number;
///   freqScale: number; alterScale: number; noiseBands: number;
/// };
/// ```
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Spectrum {
    /// What:
    ///     `start_freq` is the 4-bit header code (0 to 15) that picks the first high QMF band
    ///     through the `SBR_OFFSET` table;
    ///     `i32` is a signed 32-bit integer (siblings `u32`,
    ///     `usize`,
    ///     `i64`) because the tables and comparisons use signed values.
    /// Why:
    ///     It sets where the low band ends and the copied high band begins.
    pub(super) start_freq: i32,
    /// What:
    ///     `stop_freq` is the 4-bit header code (0 to 15) that sets the last high band:
    ///     codes 0 to 13 add a spacing table's first entries to the start band,
    ///     code 14 doubles the start band and code 15 triples it.
    /// Why:
    ///     It bounds the high band at the top of the spectrum.
    pub(super) stop_freq: i32,
    /// What:
    ///     `xover_band` is the 3-bit code (0 to 7) naming the first master band used as high band,
    ///     which lets the encoder drop some computed bands from the bottom of the high range.
    /// Why:
    ///     It decides which master band becomes the crossover `kx`.
    pub(super) xover_band: i32,
    /// What:
    ///     `freq_scale` is the 2-bit code selecting linear (0) or logarithmic (1 to 3) spacing of the master bands.
    /// Why:
    ///     The two spacing branches in `make_f_master` build different band tables.
    pub(super) freq_scale: i32,
    /// What:
    ///     `alter_scale` is the 1-bit warp flag:
    ///     1 uses a 1.0 centre,
    ///     0 a warped centre
    ///     (`0.769_230_8`) for the upper logarithmic region.
    /// Why:
    ///     It shifts the band spacing toward the lower frequencies in two-region tables.
    pub(super) alter_scale: i32,
    /// What:
    ///     `noise_bands` is the 2-bit code (0 to 3) for the number of noise bands;
    ///     `make_f_derived` turns it into `n_q` through `log2(k2 / kx)`.
    /// Why:
    ///     Noise levels are coded per noise band,
    ///     and this value sets their count.
    pub(super) noise_bands: i32,
}

/// What:
///     `SPECTRUM_UNSET` is the `Spectrum` value where all six codes are `-1`,
///     meaning no valid SBR header has been read yet.
///     `const` means the compiler evaluates it at compile time;
///     the struct literal lists every field.
/// Why:
///     `turnoff` resets the state to this value so the next header counts as new and rebuilds
///     the band tables instead of reusing stale ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPECTRUM_UNSET: Spectrum = { startFreq: -1, stopFreq: -1, xoverBand: -1, freqScale: -1, alterScale: -1, noiseBands: -1 };
/// ```
const SPECTRUM_UNSET: Spectrum = Spectrum {
    start_freq: -1,
    stop_freq: -1,
    xover_band: -1,
    freq_scale: -1,
    alter_scale: -1,
    noise_bands: -1,
};

/// What:
///     `SbrPhase` is a small copyable snapshot of the decoder's noise and sinusoid sequence positions:
///     the `Spectrum` they belong to and,
///     per channel,
///     the pair `(f_indexnoise, f_indexsine)` just before the high-band assembly of that frame.
///     `positions: [(usize, usize); 2]` is a fixed array of two pairs of indices.
///     `#[derive(Clone, Copy)]` lets the value be passed and stored without heap allocation.
/// Why:
///     Monochromatic keeps this snapshot across packets so a seek that replays the same header
///     can restore the noise and sinusoid positions;
///     without it,
///     a seek produces different high-frequency samples than continuous playback.
///     A new decoder starts both channels at phase zero,
///     which is what a stream without a restored snapshot gets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SbrPhase = {
///   spectrum: Spectrum;
///   positions: [[number, number], [number, number]];
/// };
/// ```
#[derive(Clone, Copy)]
pub struct SbrPhase {
    /// What:
    ///     `spectrum` is the header layout this snapshot was taken under;
    ///     `pub(super)` lets `apply` in `dec.rs` compare it with the current spectrum.
    /// Why:
    ///     Positions may only be restored when the snapshot came from the same spectrum layout.
    pub(super) spectrum: Spectrum,
    /// What:
    ///     `positions` holds one `(f_indexnoise, f_indexsine)` pair per channel:
    ///     entry 0 for the left or mono channel and entry 1 for the right channel.
    ///     `usize` matches the index type of the channel fields they copy.
    /// Why:
    ///     Both channels advance their noise and sinusoid tables independently,
    ///     so both positions must be captured and restored.
    pub(super) positions: [(usize, usize); 2],
}

/// What:
///     `SbrChannelState` is the whole SBR state of one AAC element:
///     the header fields (`bs_*` names from the standard),
///     the computed band tables and their counts,
///     the patch layout,
///     the two `SbrChannel` channels,
///     the optional Parametric Stereo state,
///     and the optional scratch (`wk`) and synthesis input (`xs`) buffers.
///     It is stored once per element in the AAC decode pipeline and reused every frame.
///     `#[derive(Clone)]` generates the field-by-field copy used when the decoder is cloned.
/// Why:
///     The payload header describes the whole element (its channels share band tables),
///     so these fields sit one level above the per-channel data;
///     `apply` borrows one `SbrChannelState` for the frame it processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export class SbrChannelState {
///   // fields below
/// }
/// ```
#[derive(Clone)]
pub struct SbrChannelState {
    /// What:
    ///     `sample_rate` is the SBR output rate in hertz that the payload header or caller established:
    ///     twice the core rate,
    ///     for example 44100 for a 22050 core.
    ///     `u32` is an unsigned 32-bit integer (siblings `u16`,
    ///     `usize`,
    ///     `i32`);
    ///     the value is a frequency that never needs to index memory.
    ///     It stays 0 until the first SBR payload arrives.
    /// Why:
    ///     Band tables depend on the rate,
    ///     and comparing the stream's extension rate with this value decides whether synthesis output is downsampled.
    pub(super) sample_rate: u32,
    /// What:
    ///     `start` is true while SBR is switched on:
    ///     a valid header has been read and no invalid payload has turned it off.
    ///     `bool` is used because the state has two values.
    /// Why:
    ///     When false the frame is pure upsampling and the high-band stages are skipped.
    pub(super) start: bool,
    /// What:
    ///     `reset` is set when a header changed the `Spectrum`;
    ///     it tells the decoder to rebuild the band tables and the gain smoothing history.
    /// Why:
    ///     The band tables depend on the spectrum,
    ///     so a changed spectrum must recompute them.
    pub(super) reset: bool,
    /// What:
    ///     `ready_for_dequant` is true when this frame's payload provided fresh envelope and
    ///     noise indices for dequantisation.
    /// Why:
    ///     `apply` dequantises only when data arrived,
    ///     and turns SBR off when a started stream has data missing.
    pub(super) ready_for_dequant: bool,
    /// What:
    ///     `id_aac` is the AAC element type byte this state was built for
    ///     (single channel,
    ///     channel pair or coupling channel).
    ///     `u8` is an unsigned 8-bit integer (siblings `u16`,
    ///     `usize`,
    ///     `i32`);
    ///     it is stored as the element type is stored in `decode::layout`.
    /// Why:
    ///     `apply` compares the current frame's element type with it and turns the state off
    ///     when the layout changed.
    pub(super) id_aac: u8,
    /// What:
    ///     `spectrum` is the header's spectrum layout (`Spectrum` value) last read.
    /// Why:
    ///     It is compared with a new header to decide `reset`,
    ///     and the snapshot carries it.
    pub(super) spectrum: Spectrum,
    /// What:
    ///     `bs_amp_res_header` is the header's default amplitude resolution for envelope levels:
    ///     true for 3.0 dB steps,
    ///     false for 1.5 dB steps.
    /// Why:
    ///     A one-envelope frame forces 1.5 dB in `read_grid`;
    ///     otherwise each channel takes this header default.
    pub(super) bs_amp_res_header: bool,
    /// What:
    ///     `bs_limiter_bands` is the limiter band code from the header:
    ///     1 to 3 selects a warped band spacing,
    ///     0 switches the limiter off.
    ///     `i32` is signed because the code 0 has a special meaning and the value is passed to
    ///     arithmetic selecting a table entry.
    /// Why:
    ///     It chooses the spacing used to build the limiter band table `f_tablelim`.
    pub(super) bs_limiter_bands: i32,
    /// What:
    ///     `bs_limiter_gains` is the 2-bit index (0 to 3) selecting the limiter's gain ceiling from `LIMGAIN`.
    ///     `usize` is used because it indexes a fixed array directly.
    /// Why:
    ///     The gain calculation caps each band's gain at this ceiling to stop sharp jumps.
    pub(super) bs_limiter_gains: usize,
    /// What:
    ///     `bs_interpol_freq` chooses how the current high-band energy is estimated:
    ///     true interpolates linearly across frequency over the envelope,
    ///     false sums energy per band.
    /// Why:
    ///     The standard offers both estimates;
    ///     this flag selects which loop computes `e_curr`.
    pub(super) bs_interpol_freq: bool,
    /// What:
    ///     `bs_smoothing_mode` selects the gain-smoothing path in `hf_assembly.rs`:
    ///     when it is false the history delay is 4 and the five-tap smoothing sum runs;
    ///     when it is true the delay is 0 and gains are used unsmoothed.
    /// Why:
    ///     Smoothing avoids audible steps between envelopes;
    ///     the flag selects whether the smoothing delay and filter are applied.
    pub(super) bs_smoothing_mode: bool,
    /// What:
    ///     `bs_coupling` says whether a channel pair element encoded the two channels coupled:
    ///     one shared envelope and one panning channel.
    /// Why:
    ///     The payload reader and dequantiser branch on coupling to distribute levels between the two channels.
    pub(super) bs_coupling: bool,
    /// What:
    ///     `k` holds the three band indices built by `make_f_master`:
    ///     `k[0]` is the first high low-band source band,
    ///     `k[2]` the last high band,
    ///     and `k[1]` the split between the two band regions.
    ///     Fixed array of three `usize` values.
    /// Why:
    ///     The band builders need all three to shape the master and derived tables.
    pub(super) k: [usize; 3],
    /// What:
    ///     `kx` holds the crossover band where the high band starts:
    ///     index 1 is the current frame's value,
    ///     index 0 the previous frame's.
    /// Why:
    ///     The low-band window and high-band loops read the previous crossover while this frame's
    ///     value is already set.
    pub(super) kx: [usize; 2],
    /// What:
    ///     `m` holds the number of high bands:
    ///     index 1 is the current width,
    ///     index 0 the previous frame's.
    /// Why:
    ///     Gains and noise are computed per high band,
    ///     and the synthesis input separates low from high bands at `kx + m`.
    pub(super) m: [usize; 2],
    /// What:
    ///     `kx_and_m_pushed` records that this frame's payload already copied the previous `kx` and `m` into index 0.
    /// Why:
    ///     A frame without an SBR payload must copy the values itself,
    ///     while a frame with one leaves them as the payload reader set them.
    pub(super) kx_and_m_pushed: bool,
    /// What:
    ///     `n_master` is the number of bands in the master band table `f_master`.
    /// Why:
    ///     The derived-table builder copies `n_master` entries and computes `n[1]` from it.
    pub(super) n_master: usize,
    /// What:
    ///     `n` holds the number of envelope bands for each resolution:
    ///     index 0 low resolution,
    ///     index 1 high resolution.
    /// Why:
    ///     Payload loops read one entry per band for the envelope's resolution.
    pub(super) n: [usize; 2],
    /// What:
    ///     `n_q` is the number of noise bands (1 to 5).
    /// Why:
    ///     The noise reader and mapping step loop over the noise bands.
    pub(super) n_q: usize,
    /// What:
    ///     `n_lim` is the number of limiter bands (1 to 29).
    /// Why:
    ///     The gain limiter loops over the limiter bands.
    pub(super) n_lim: usize,
    /// What:
    ///     `f_master` is the master band border table:
    ///     49 `i32` entries,
    ///     each a QMF band index where a master band starts.
    /// Why:
    ///     The high and low resolution tables and the patch layout are derived from it.
    pub(super) f_master: [i32; 49],
    /// What:
    ///     `f_tablelow` holds the low-resolution band borders,
    ///     up to 25 entries.
    /// Why:
    ///     Envelopes with low frequency resolution map their values onto these bands.
    pub(super) f_tablelow: [usize; 25],
    /// What:
    ///     `f_tablehigh` holds the high-resolution band borders,
    ///     up to 49 entries.
    /// Why:
    ///     Envelopes with high frequency resolution map their values onto these bands.
    pub(super) f_tablehigh: [usize; 49],
    /// What:
    ///     `f_tablenoise` holds the noise band borders,
    ///     up to 6 entries.
    /// Why:
    ///     Noise levels are spread across QMF bands between these borders.
    pub(super) f_tablenoise: [usize; 6],
    /// What:
    ///     `f_tablelim` holds the limiter band borders,
    ///     up to 30 entries.
    /// Why:
    ///     The gain calculator limits gains band group by band group.
    pub(super) f_tablelim: [usize; 30],
    /// What:
    ///     `num_patches` is the number of copy patches generated by `calc_patches`,
    ///     at most 6.
    /// Why:
    ///     Each patch copies one low-band range into one high-band range.
    pub(super) num_patches: usize,
    /// What:
    ///     `patch_num_subbands` is the width in subbands of each patch,
    ///     six fixed entries.
    /// Why:
    ///     The copy loop reads this many bands from each patch's source.
    pub(super) patch_num_subbands: [usize; 6],
    /// What:
    ///     `patch_start_subband` is the source low subband where each patch starts copying,
    ///     six fixed entries.
    /// Why:
    ///     Together with the width it tells the copy loop exactly which low bands feed a patch.
    pub(super) patch_start_subband: [usize; 6],
    /// What:
    ///     `data` holds the two per-channel structs,
    ///     one for a mono element or two for a pair.
    ///     `[SbrChannel; 2]` is a fixed inline array of two channels (siblings `Vec<SbrChannel>`).
    /// Why:
    ///     Channel loops index it by 0 or 1 and the fixed length makes the index in bounds.
    pub(super) data: [SbrChannel; 2],
    /// What:
    ///     `ps` is the optional Parametric Stereo state for this element.
    ///     `Option<T>` is Rust's type for a value that may be absent (`Some(value)` or `None`);
    ///     `Box<T>` is an owning pointer to a heap value (siblings `Rc<T>` and `&mut T`).
    ///     The combination means the PS state is absent on streams without PS and heap-allocated on streams with it,
    ///     keeping the element state small.
    /// Why:
    ///     Only HE-AAC v2 needs PS,
    ///     and `apply` creates its state on the first PS payload.
    pub(super) ps: Option<Box<super::super::ps::PsState>>,
    /// What:
    ///     `wk` is the optional heap-allocated scratch `Work` for this element.
    ///     The comment in the standard code says every read in a call hits a value written earlier in that call,
    ///     so the scratch never needs re-zeroing between frames.
    /// Why:
    ///     `apply` takes the scratch out for the frame and puts it back afterwards,
    ///     avoiding an allocation per frame.
    pub(super) wk: Option<Box<Work>>,
    /// What:
    ///     `xs` is the optional heap-allocated synthesis input:
    ///     two output channels of 38 time slots of 64 complex QMF bands.
    ///     `[Vec<[Cpx; 64]>; 2]` is a fixed pair of per-channel vectors of 64-band slots.
    /// Why:
    ///     The synthesis input is written every frame and reused;
    ///     the box keeps the large array out of the element struct.
    pub(super) xs: Option<Box<[Vec<[Cpx; 64]>; 2]>>,
}

/// What:
///     `SbrChannelState` has three methods:
///     `new` creates a fresh element state,
///     `turnoff` switches it to pure upsampling,
///     and the other methods live in the stage modules beside this file
///     (band tables,
///     payload reading,
///     dequantisation,
///     high-band stages).
///     `Self` is `SbrChannelState`.
/// Why:
///     The constructor and the switch-off reset belong with the fields they initialize;
///     the processing steps live in their own files so each stays short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on class SbrChannelState
/// ```
impl SbrChannelState {
    /// What:
    ///     `new` builds one element state with the given element type `id_aac`,
    ///     two zeroed channels and empty option slots,
    ///     then calls `turnoff`.
    ///     `pub(crate)` makes it visible to the whole decoder crate,
    ///     because `apply` in `dec.rs` and the decode pipeline construct states.
    /// Why:
    ///     Every new AAC element with SBR starts from the same neutral state,
    ///     and `turnoff` sets the crossover so pure upsampling is immediately safe.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new(idAac: number): SbrChannelState
    /// ```
    pub(crate) fn new(id_aac: u8) -> Self {
        // What:     `let mut s = Self { ... };` builds the state into a mutable local named `s`
        //           (`mut` marks that a field will be changed by `turnoff`).
        //           The struct literal lists every field:
        //           `id_aac` is the only parameter copied in;
        //           `spectrum: SPECTRUM_UNSET` marks "no header yet";
        //           zero, false, `None`, `[0; N]` and `[0.0; N]` fill the rest.
        //           `data: [SbrChannel::new(), SbrChannel::new()]` builds both channel structs.
        //           `ps`, `wk` and `xs` start as `None` so they are allocated lazily.
        // Why:      A new element must not read any field before the payload fills it,
        //           and a zeroed state with no header is exactly pure upsampling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let s: SbrChannelState = {
        //   sampleRate: 0, start: false, reset: false, readyForDequant: false, idAac,
        //   spectrum: SPECTRUM_UNSET, bsAmpResHeader: false, bsLimiterBands: 0,
        //   bsLimiterGains: 0, bsInterpolFreq: false, bsSmoothingMode: false,
        //   bsCoupling: false, k: zeros(3), kx: zeros(2), m: zeros(2),
        //   kxAndMPushed: false, nMaster: 0, n: zeros(2), nQ: 0, nLim: 0,
        //   fMaster: zeros(49), fTablelow: zeros(25), fTablehigh: zeros(49),
        //   fTablenoise: zeros(6), fTablelim: zeros(30), numPatches: 0,
        //   patchNumSubbands: zeros(6), patchStartSubband: zeros(6),
        //   data: [SbrChannel.new(), SbrChannel.new()], ps: undefined, wk: undefined, xs: undefined,
        // };
        // ```
        let mut s = Self {
            sample_rate: 0,
            start: false,
            reset: false,
            ready_for_dequant: false,
            id_aac,
            spectrum: SPECTRUM_UNSET,
            bs_amp_res_header: false,
            bs_limiter_bands: 0,
            bs_limiter_gains: 0,
            bs_interpol_freq: false,
            bs_smoothing_mode: false,
            bs_coupling: false,
            k: [0; 3],
            kx: [0; 2],
            m: [0; 2],
            kx_and_m_pushed: false,
            n_master: 0,
            n: [0; 2],
            n_q: 0,
            n_lim: 0,
            f_master: [0; 49],
            f_tablelow: [0; 25],
            f_tablehigh: [0; 49],
            f_tablenoise: [0; 6],
            f_tablelim: [0; 30],
            num_patches: 0,
            patch_num_subbands: [0; 6],
            patch_start_subband: [0; 6],
            data: [SbrChannel::new(), SbrChannel::new()],
            ps: None,
            wk: None,
            xs: None,
        };
        // What:     Calls the method on the local state to put it into pure-upsampling mode.
        // Why:      `new` is the same starting point as a mid-stream turnoff,
        //           so both go through one function.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // s.turnoff();
        // ```
        s.turnoff();
        // What:     `return s;` hands the initialized state to the caller.
        // Why:      The caller stores it in the element for its first SBR frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return s;
        // ```
        return s;
    }

    /// What:
    ///     `turnoff` puts the element into pure-upsampling mode until the next valid header:
    ///     it clears `start` and `ready_for_dequant`,
    ///     sets the crossover `kx[1]` to 32 and the high-band width `m[1]` to 0
    ///     (so the whole 32-band low range passes through with no high band),
    ///     clears both channels' transient marker `e_a[1]` to `-1`,
    ///     and marks the spectrum unset.
    ///     `&mut self` is a mutable borrow of the element state.
    /// Why:
    ///     A stream can end its SBR payload,
    ///     start without one,
    ///     or send an invalid payload;
    ///     in all those cases the standard keeps playing the core at the doubled sample rate with
    ///     the high half silent,
    ///     which these values give.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// turnoff(): void
    /// ```
    pub(super) fn turnoff(&mut self) {
        // What:     The six assignments set the pure-upsampling values:
        //           `false` stops SBR and stops fresh dequantisation;
        //           `kx[1] = 32` makes the synthesis pass all 32 low bands with high band empty
        //           at `kx + m = 32 + 0`;
        //           `m[1] = 0` clears the high width;
        //           `e_a[1] = -1` clears both channels' transient envelope markers;
        //           `SPECTRUM_UNSET` makes the next header rebuild the band tables.
        // Why:      One reset function keeps every path that switches SBR off consistent,
        //           so no stale parameter can leak into the next frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.start = false;
        // this.readyForDequant = false;
        // this.kx[1] = 32;
        // this.m[1] = 0;
        // this.data[0].eA[1] = -1;
        // this.data[1].eA[1] = -1;
        // this.spectrum = SPECTRUM_UNSET;
        // ```
        self.start = false;
        self.ready_for_dequant = false;
        self.kx[1] = 32;
        self.m[1] = 0;
        self.data[0].e_a[1] = -1;
        self.data[1].e_a[1] = -1;
        self.spectrum = SPECTRUM_UNSET;
    }
}
