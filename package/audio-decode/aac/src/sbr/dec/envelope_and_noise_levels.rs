//! What:
//!     Reading the SBR level fields after the time grid:
//!     `read_dtdf` reads the differential-coding flags for envelopes and noise floors,
//!     `read_invf` reads the inverse-filter mode codes for each noise band,
//!     `read_envelope` reads the coded envelope levels per band and envelope,
//!     `read_noise` reads the coded noise levels per noise band and noise floor,
//!     and `read_harmonics` reads the per-band sinusoid flags.
//!     A worked example in numbers:
//!     in an uncoupled 3.0 dB envelope,
//!     the first band's value is read as a 6-bit signed integer
//!     (say `1`) and each following band adds a Huffman-coded difference (say `0`,
//!     `-1`);
//!     the stored indexes are `[1, 1, 0]` (the second band inherits the first,
//!     the third subtracts one).
//!     In the coupled right channel the difference is multiplied by `delta = 2`,
//!     so the same coded steps move the index by 2;
//!     a resulting index outside 0 to 127 (for envelopes) or
//!     0 to 30 (for noise) makes the payload invalid and returns `false`.
//!     A frequency-differential envelope reads the first band directly and adds frequency deltas
//!     for the rest;
//!     a time-differential envelope adds each band's delta to the same band of the
//!     previous envelope (mapped to that envelope's resolution by the `k` index below).
//! Why:
//!     Envelope and noise indexes are the loudness description of the high band;
//!     reading them here fills the quantised tables that dequantisation turns into linear gains.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readDtdf(self: SbrChannelState, r: BitReader, ch: number): void;
//! function readInvf(self: SbrChannelState, r: BitReader, ch: number): void;
//! function readEnvelope(self: SbrChannelState, r: BitReader, ch: number): boolean;
//! function readNoise(self: SbrChannelState, r: BitReader, ch: number): boolean;
//! function readHarmonics(self: SbrChannelState, r: BitReader, ch: number): void;
//! ```

/// What:
///     `books` returns the process-wide `Books` group from `huffman.rs`:
///     the ten compiled Huffman books for envelope and noise levels.
/// Why:
///     Envelope and noise readers pick one of the ten books by channel coupling,
///     amplitude resolution and time/frequency differencing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { books } from './huffman.ts';
/// ```
use super::huffman::books;

/// What:
///     `SbrChannelState` is the element state from `state.rs` whose level readers live here.
/// Why:
///     The readers fill the per-channel envelope,
///     noise and harmonic fields on its channels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SbrChannelState } from './state.ts';
/// ```
use super::state::SbrChannelState;

/// What:
///     `Result` is the crate's result alias `Result<T, crate::Error>`.
/// Why:
///     The level readers can run out of bits and propagate the reader's error with `?`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: functions throw on a truncated bitstream.
/// ```
use crate::Result;

/// What:
///     `BitReader` is the bit-level reader from `bits.rs` (`read_bool`,
///     `read_u8`,
///     `read_i32`).
/// Why:
///     Every level field is bit-packed and read in sequence from the payload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BitReader } from '../../bits.ts';
/// ```
use crate::bits::BitReader;

/// What:
///     `SbrChannelState` has five methods here,
///     in the order the payload reader calls them:
///     `read_dtdf` (differential flags),
///     `read_invf` (inverse-filter modes),
///     `read_envelope` (envelope levels),
///     `read_noise` (noise levels),
///     and `read_harmonics` (sinusoid flags).
///     All are `pub(super)` because `sbr_payload_reading.rs` calls them;
///     all take `&mut self` because they write the channel fields,
///     and `&mut BitReader` because they advance the payload position.
/// Why:
///     Each field has its own bit layout and book choice,
///     so each reader is a short function here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // impl block with readDtdf, readInvf, readEnvelope, readNoise, readHarmonics
/// ```
impl SbrChannelState {
    /// What:
    ///     `read_dtdf` reads the `bs_df_env` flag for each of the channel's envelopes
    ///     (one boolean per envelope:
    ///     true means the envelope uses time-delta coding across envelopes,
    ///     false means frequency-delta coding within each envelope),
    ///     then the `bs_df_noise` flag for each noise floor with the same meaning.
    ///     `&mut BitReader` advances one bit per flag;
    ///     the `?` operator returns on truncation.
    ///     The `#[warn(...)]` attribute keeps the crate's cast lints active around this file.
    /// Why:
    ///     The envelope and noise readers choose their decoding loop from these flags,
    ///     so they must be read first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readDtdf(r: BitReader, ch: number): void
    /// ```
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(super) fn read_dtdf(
        &mut self,
        r: &mut BitReader,
        ch: usize,
    ) -> Result<()> {
        // What:     `d` mutably borrows channel `ch`; the first loop walks its envelope rows
        //           `0..bs_num_env` and stores `r.read_bool()?` into `bs_df_env[i]`,
        //           and the second walks `0..bs_num_noise` and stores into `bs_df_noise[i]`.
        // Why:      One flag per envelope or noise floor tells the level readers whether time or
        //           frequency differences are coded next.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const d = self.data[ch];
        // for (let i = 0; i < d.bsNumEnv; i++) d.bsDfEnv[i] = r.readBool();
        // for (let i = 0; i < d.bsNumNoise; i++) d.bsDfNoise[i] = r.readBool();
        // ```
        let d = &mut self.data[ch];
        for i in 0..d.bs_num_env {
            d.bs_df_env[i] = r.read_bool()?;
        }
        for i in 0..d.bs_num_noise {
            d.bs_df_noise[i] = r.read_bool()?;
        }
        // What:     `return Ok(())` reports success with no value.
        // Why:      The caller continues to the inverse-filter modes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    ///     `read_invf` reads the inverse-filter mode codes of the channel's noise bands:
    ///     it first copies this frame's `bs_invf_mode[0]` into the previous-frame row `bs_invf_mode[1]`,
    ///     then reads one 2-bit code (`r.read_u8(2)?`) for each of the `n_q` noise bands into `bs_invf_mode[0]`.
    /// Why:
    ///     The bandwidth chirp compares the current and previous mode codes to smooth the filter bandwidth,
    ///     and the mode code selects the target bandwidth table entry.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readInvf(r: BitReader, ch: number): void
    /// ```
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(super) fn read_invf(
        &mut self,
        r: &mut BitReader,
        ch: usize,
    ) -> Result<()> {
        // What:     `n_q` copies the noise band count; `d` mutably borrows channel `ch`.
        // Why:      The loop bound is needed before borrowing `self.data` mutably.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const nQ = self.nQ;
        // const d = self.data[ch];
        // ```
        let n_q = self.n_q;
        let d = &mut self.data[ch];
        // What:     Copies row 0 (current modes) into row 1 (previous modes) before overwriting.
        // Why:      The chirp smoothing needs the previous frame's mode value alongside this frame's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // d.bsInvfMode[1] = d.bsInvfMode[0];
        // ```
        d.bs_invf_mode[1] = d.bs_invf_mode[0];
        // What:     `d.bs_invf_mode[0].iter_mut().take(n_q)` walks the first `n_q` mode slots with
        //           mutable references `mode` and reads a 2-bit code into each.
        // Why:      The mode array has five slots but the frame may have fewer noise bands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < nQ; i++) d.bsInvfMode[0][i] = r.readU8(2);
        // ```
        for mode in d.bs_invf_mode[0].iter_mut().take(n_q) {
            *mode = r.read_u8(2)?;
        }
        // What:     `return Ok(())` reports success.
        // Why:      The caller continues to the envelope levels.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    ///     `read_envelope` reads the coded envelope levels for channel `ch`:
    ///     it picks the Huffman books and first-value bit width from whether the channel is the
    ///     coupled right channel (`self.bs_coupling && ch == 1`) and from `d.bs_amp_res`:
    ///     coupled 3 dB uses 5 bits and the `bal_3_0` books,
    ///     coupled 1.5 dB uses 6 bits and `bal_1_5`,
    ///     uncoupled 3 dB uses 6 bits and `env_3_0`,
    ///     uncoupled 1.5 dB uses 7 bits and `env_1_5` (each pair is `t` for time-delta and `f` for frequency-delta);
    ///     `delta` is 2 for the coupled right channel and 1 otherwise.
    ///     For each envelope `i` in `0..bs_num_env`:
    ///     if `bs_df_env[i]` is true it walks each band `j` of the current resolution `n[res]`,
    ///     maps `j` to the previous envelope's resolution index `k`
    ///     (`j` when the resolutions match,
    ///     `(j + odd) >> 1` when the current is high and the previous low,
    ///     `0` for the first band when the current is low and the previous high,
    ///     and `2 * j - odd` otherwise),
    ///     adds `delta * t_huff.decode(r)?` to the previous envelope's value at `k`,
    ///     checks the result is in `0..=127` (else returns `Ok(false)`),
    ///     and stores it at `env_facs_q[i + 1][j]`;
    ///     otherwise it reads the first band's value as `delta * r.read_i32(bits)?`,
    ///     then adds `delta * f_huff.decode(r)?` to the previous band's value for each remaining band `j`,
    ///     with the same range check.
    ///     After all envelopes it copies the last envelope row into row 0 for the next frame's time deltas.
    ///     A worked example:
    ///     uncoupled 3 dB with two bands and a frequency-delta envelope whose
    ///     first 6-bit value is `2` and whose next Huffman difference is `-1` stores `[2, 1]`
    ///     (delta 1);
    ///     the coupled right channel with the same codes stores `[4, 2]` (delta 2).
    /// Why:
    ///     These are the quantised loudness indexes the dequantiser turns into linear band gains;
    ///     the resolution mapping lets an envelope differ from one coded at the other resolution.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readEnvelope(r: BitReader, ch: number): boolean
    /// ```
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(super) fn read_envelope(
        &mut self,
        r: &mut BitReader,
        ch: usize,
    ) -> Result<bool> {
        // What:     `b` borrows the ten shared Huffman books from `books()`;
        //           `coupled` is true for the right channel of a coupled pair;
        //           `delta` is 2 when coupled else 1;
        //           `odd` is the parity of the high-resolution band count `n[1]`;
        //           `n` copies the two resolution band counts.
        // Why:      These values choose the books, scale each decoded difference, and let the
        //           resolution mapping compute the previous envelope's band index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const b = books();
        // const coupled = self.bsCoupling && ch === 1;
        // const delta = coupled ? 2 : 1;
        // const odd = self.n[1] & 1;
        // const n = self.n;
        // ```
        let b = books();
        let coupled = self.bs_coupling && ch == 1;
        let delta = if coupled { 2 } else { 1 };
        let odd = self.n[1] & 1;
        let n = self.n;
        // What:     `d` mutably borrows channel `ch`.
        // Why:      The loops read and write its `env_facs_q` and resolution arrays.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const d = self.data[ch];
        // ```
        let d = &mut self.data[ch];
        // What:     The tuple destructuring `(bits, t_huff, f_huff)` takes the match's result:
        //           a 2-bit truth table on `(coupled, d.bs_amp_res)` chooses
        //           `(5, &b.bal_3_0_t, &b.bal_3_0_f)` for coupled 3 dB,
        //           `(6, &b.bal_1_5_t, &b.bal_1_5_f)` for coupled 1.5 dB,
        //           `(6, &b.env_3_0_t, &b.env_3_0_f)` for uncoupled 3 dB,
        //           `(7, &b.env_1_5_t, &b.env_1_5_f)` for uncoupled 1.5 dB.
        //           The book fields are borrowed (`&`) from the shared `Books`, so no book is copied.
        // Why:      The first band's value needs more bits when the resolution is finer and the
        //           channel is uncoupled; using the matching Huffman pair keeps each difference
        //           decoded with the distribution the encoder used.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [bits, tHuff, fHuff] = !coupled
        //   ? (d.bsAmpRes ? [6, b.env30T, b.env30F] : [7, b.env15T, b.env15F])
        //   : (d.bsAmpRes ? [5, b.bal30T, b.bal30F] : [6, b.bal15T, b.bal15F]);
        // ```
        let (bits, t_huff, f_huff) = match (coupled, d.bs_amp_res) {
            (true, true) => (5, &b.bal_3_0_t, &b.bal_3_0_f),
            (true, false) => (6, &b.bal_1_5_t, &b.bal_1_5_f),
            (false, true) => (6, &b.env_3_0_t, &b.env_3_0_f),
            (false, false) => (7, &b.env_1_5_t, &b.env_1_5_f),
        };
        // What:     The loop `for i in 0..d.bs_num_env` walks this frame's envelopes.
        // Why:      Each envelope `i` writes its band values into row `i + 1` (row 0 is the
        //           previous frame's last envelope).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < d.bsNumEnv; i++) {
        // ```
        for i in 0..d.bs_num_env {
            // What:     `res` is envelope `i`'s resolution as an index (0 low, 1 high):
            //           `bs_freq_res[i + 1]` shifts past the previous-frame slot and `as usize`
            //           narrows the `u8` for indexing `n`.
            // Why:      The envelope's band count is `n[res]`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const res = d.bsFreqRes[i + 1];
            // ```
            let res = d.bs_freq_res[i + 1] as usize;
            // What:     `if d.bs_df_env[i]` selects time-delta coding (true) or frequency-delta
            //           coding (false).
            // Why:      The two flag values mean the values are coded along different axes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (d.bsDfEnv[i]) {
            // ```
            if d.bs_df_env[i] {
                // What:     `for j in 0..n[res]` walks the bands of envelope `i`.
                // Why:      One coded value or difference per band.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let j = 0; j < n[res]; j++) {
                // ```
                for j in 0..n[res] {
                    // What:     The comment says "Map to the previous envelope's resolution."
                    //           `k` is that mapped band index, chosen by the `if ... else if` chain:
                    //           same resolution gives `j`; current high (`res == 1`) maps to
                    //           `(j + odd) >> 1`; current low with `j == 0` gives 0; otherwise
                    //           `2 * j - odd`.
                    // Why:      The time delta is coded against the previous envelope's band grid,
                    //           which may have the other resolution; the mapping finds the matching
                    //           coarse or fine band.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const k = d.bsFreqRes[i + 1] === d.bsFreqRes[i] ? j
                    //   : res === 1 ? (j + odd) >> 1
                    //   : j === 0 ? 0 : 2 * j - odd;
                    // ```
                    let k = if d.bs_freq_res[i + 1] == d.bs_freq_res[i] {
                        j
                    } else if res == 1 {
                        (j + odd) >> 1
                    } else if j == 0 {
                        0
                    } else {
                        2 * j - odd
                    };
                    // What:     `v` is the previous envelope's value at band `k` plus
                    //           `delta * t_huff.decode(r)?`, where `t_huff.decode` reads one
                    //           signed Huffman difference and advances `r`, and `?` propagates a
                    //           decoding error.
                    // Why:      Time-delta coding stores changes from the previous envelope's levels;
                    //           adding the scaled difference reconstructs this envelope's value.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const v = d.envFacsQ[i][k] + delta * tHuff.decode(r);
                    // ```
                    let v = d.env_facs_q[i][k] + delta * t_huff.decode(r)?;
                    // What:     The range check `if !(0..=127).contains(&v)` returns `Ok(false)` when
                    //           the reconstructed envelope index is outside 0 to 127;
                    //           `.contains(&v)` on the inclusive range searches the value.
                    // Why:      Envelope indexes are coded in 7 bits; a value outside that range means
                    //           the delta stream or the payload is corrupt.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (v < 0 || v > 127) return false;
                    // ```
                    if !(0..=127).contains(&v) {
                        return Ok(false);
                    }
                    // What:     Stores the reconstructed value at `env_facs_q[i + 1][j]`.
                    // Why:      Row `i + 1` holds this frame's envelope `i`; dequantisation reads it
                    //           after all levels are read.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // d.envFacsQ[i + 1][j] = v;
                    // ```
                    d.env_facs_q[i + 1][j] = v;
                }
            } else {
                // What:     `d.env_facs_q[i + 1][0] = delta * r.read_i32(bits)?` reads the first
                //           band's absolute value as a `bits`-bit signed integer, scaled by `delta`,
                //           into the row's first slot.
                // Why:      Frequency-delta coding needs one absolute starting value per envelope.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // d.envFacsQ[i + 1][0] = delta * r.readI32(bits);
                // ```
                d.env_facs_q[i + 1][0] = delta * r.read_i32(bits)?;
                // What:     The loop `for j in 1..n[res]` walks the remaining bands:
                //           `v` is the previous band's value `env_facs_q[i + 1][j - 1]` plus
                //           `delta * f_huff.decode(r)?`; the range check rejects outside 0..=127 and
                //           the value is stored at `env_facs_q[i + 1][j]`.
                // Why:      Each frequency delta accumulates onto the band below, so the envelope's
                //           spectral shape is coded as a running sum across frequency.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let j = 1; j < n[res]; j++) {
                //   const v = d.envFacsQ[i + 1][j - 1] + delta * fHuff.decode(r);
                //   if (v < 0 || v > 127) return false;
                //   d.envFacsQ[i + 1][j] = v;
                // }
                // ```
                for j in 1..n[res] {
                    let v = d.env_facs_q[i + 1][j - 1] + delta * f_huff.decode(r)?;
                    if !(0..=127).contains(&v) {
                        return Ok(false);
                    }
                    d.env_facs_q[i + 1][j] = v;
                }
            }
        }
        // What:     `d.env_facs_q[0] = d.env_facs_q[d.bs_num_env]` copies this frame's last
        //           envelope row into row 0.
        // Why:      The next frame's first envelope uses row 0 as its "previous envelope" for time
        //           deltas, so the last row of this frame must be kept there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // d.envFacsQ[0] = d.envFacsQ[d.bsNumEnv];
        // ```
        d.env_facs_q[0] = d.env_facs_q[d.bs_num_env];
        // What:     `return Ok(true)` reports valid envelope levels.
        // Why:      The payload reader continues to the noise levels only on success.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return Ok(true);
    }

    /// What:
    ///     `read_noise` reads the coded noise levels for channel `ch`:
    ///     it picks the time and frequency Huffman books from coupling
    ///     (`noise_bal_t` with `bal_3_0_f` for the coupled right channel,
    ///     `noise_t` with `env_3_0_f` otherwise),
    ///     sets `delta = 2` when coupled and 1 otherwise,
    ///     and for each noise floor `i` in `0..bs_num_noise`:
    ///     if `bs_df_noise[i]` is true it adds `delta * t_huff.decode(r)?` to the previous floor's
    ///     value at each of the `n_q` noise bands,
    ///     checks the result is in `0..=30` (else returns `Ok(false)`),
    ///     and stores it at `noise_facs_q[i + 1][j]`;
    ///     otherwise it reads the first band as `delta * r.read_i32(5)?` and adds
    ///     `delta * f_huff.decode(r)?` to the previous band's value,
    ///     checking the same range.
    ///     After all floors it copies the last floor row into row 0.
    ///     A worked example:
    ///     uncoupled noise with two bands and a frequency-delta floor whose
    ///     5-bit first value is `3` and whose Huffman difference is `2` stores `[3, 5]`.
    /// Why:
    ///     The noise levels are the loudness of the added random floor per noise band;
    ///     dequantisation turns these 0 to 30 indexes into linear noise scales.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readNoise(r: BitReader, ch: number): boolean
    /// ```
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(super) fn read_noise(
        &mut self,
        r: &mut BitReader,
        ch: usize,
    ) -> Result<bool> {
        // What:     `b` borrows the Huffman books; `coupled` is true for the right channel of a
        //           coupled pair; `delta` is 2 when coupled else 1;
        //           `n_q` copies the noise band count; `d` mutably borrows channel `ch`.
        // Why:      Same setup as `read_envelope`, with the noise-specific band count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const b = books();
        // const coupled = self.bsCoupling && ch === 1;
        // const delta = coupled ? 2 : 1;
        // const nQ = self.nQ;
        // const d = self.data[ch];
        // ```
        let b = books();
        let coupled = self.bs_coupling && ch == 1;
        let delta = if coupled { 2 } else { 1 };
        let n_q = self.n_q;
        let d = &mut self.data[ch];
        // What:     `(t_huff, f_huff)` are the noise books, chosen by `if coupled`:
        //           `(&b.noise_bal_t, &b.bal_3_0_f)` for the coupled right channel or
        //           `(&b.noise_t, &b.env_3_0_f)` otherwise; both fields are borrowed from `b`.
        // Why:      The coupled channel codes its noise panning with its own time book and shares the
        //           balanced frequency difference book; the uncoupled channel uses the plain pair.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [tHuff, fHuff] = coupled ? [b.noiseBalT, b.bal30F] : [b.noiseT, b.env30F];
        // ```
        let (t_huff, f_huff) = if coupled {
            (&b.noise_bal_t, &b.bal_3_0_f)
        } else {
            (&b.noise_t, &b.env_3_0_f)
        };
        // What:     The outer loop walks noise floors `0..bs_num_noise`.
        // Why:      Its values go into row `i + 1`, while row 0 keeps the previous frame's last
        //           floor for time deltas.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < d.bsNumNoise; i++) {
        // ```
        for i in 0..d.bs_num_noise {
            // What:     `if d.bs_df_noise[i]` chooses time-delta coding (true) or
            //           frequency-delta coding (false).
            // Why:      Same two axes as envelopes, with their own flags.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (d.bsDfNoise[i]) {
            // ```
            if d.bs_df_noise[i] {
                // What:     The inner loop `for j in 0..n_q` adds `delta * t_huff.decode(r)?` to the
                //           previous floor's value `noise_facs_q[i][j]`, rejects outside 0..=30 with
                //           `return Ok(false)`, and stores at `noise_facs_q[i + 1][j]`.
                // Why:      Time deltas accumulate per noise band across floors.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let j = 0; j < nQ; j++) {
                //   const v = d.noiseFacsQ[i][j] + delta * tHuff.decode(r);
                //   if (v < 0 || v > 30) return false;
                //   d.noiseFacsQ[i + 1][j] = v;
                // }
                // ```
                for j in 0..n_q {
                    let v = d.noise_facs_q[i][j] + delta * t_huff.decode(r)?;
                    if !(0..=30).contains(&v) {
                        return Ok(false);
                    }
                    d.noise_facs_q[i + 1][j] = v;
                }
            } else {
                // What:     The first band's value is read as `delta * r.read_i32(5)?` (5-bit signed
                //           integer) into `noise_facs_q[i + 1][0]`, then the loop `for j in 1..n_q`
                //           adds `delta * f_huff.decode(r)?` to the previous band, checks 0..=30 and
                //           stores the result.
                // Why:      Frequency differencing starts from one absolute 5-bit value and walks the
                //           noise bands as a running sum.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // d.noiseFacsQ[i + 1][0] = delta * r.readI32(5);
                // for (let j = 1; j < nQ; j++) {
                //   const v = d.noiseFacsQ[i + 1][j - 1] + delta * fHuff.decode(r);
                //   if (v < 0 || v > 30) return false;
                //   d.noiseFacsQ[i + 1][j] = v;
                // }
                // ```
                d.noise_facs_q[i + 1][0] = delta * r.read_i32(5)?;
                for j in 1..n_q {
                    let v = d.noise_facs_q[i + 1][j - 1] + delta * f_huff.decode(r)?;
                    if !(0..=30).contains(&v) {
                        return Ok(false);
                    }
                    d.noise_facs_q[i + 1][j] = v;
                }
            }
        }
        // What:     Copies the last noise floor row into row 0 for the next frame's time deltas.
        // Why:      The time-delta reader of the next frame reads `noise_facs_q[0]` as its previous
        //           floor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // d.noiseFacsQ[0] = d.noiseFacsQ[d.bsNumNoise];
        // ```
        d.noise_facs_q[0] = d.noise_facs_q[d.bs_num_noise];
        // What:     `return Ok(true)` reports valid noise levels.
        // Why:      The payload reader continues to the sinusoid flags only on success.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return Ok(true);
    }

    /// What:
    ///     `read_harmonics` reads the channel's sinusoid flags:
    ///     it reads one boolean `bs_add_harmonic_flag`;
    ///     when that flag is true it reads one boolean
    ///     per high-resolution band (`n[1]` bands) into `bs_add_harmonic` entries `0..n[1]`.
    ///     When the flag is false the array is not touched;
    ///     the mapping stage checks the flag
    ///     before reading it,
    ///     so stale entries are not consulted.
    /// Why:
    ///     The sinusoid flags say which high bands carry an added tone;
    ///     the mapping stage turns them into the per-QMF-band sinusoid map the gain stage reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readHarmonics(r: BitReader, ch: number): void
    /// ```
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(super) fn read_harmonics(
        &mut self,
        r: &mut BitReader,
        ch: usize,
    ) -> Result<()> {
        // What:     `n1` copies the high-resolution band count; `d` mutably borrows channel `ch`.
        // Why:      The loop bound is needed before borrowing `self.data`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const n1 = self.n[1];
        // const d = self.data[ch];
        // ```
        let n1 = self.n[1];
        let d = &mut self.data[ch];
        // What:     `d.bs_add_harmonic_flag = r.read_bool()?` reads the present flag, and when it is
        //           true the loop reads `n1` booleans into the first `n1` entries of
        //           `d.bs_add_harmonic` (`iter_mut().take(n1)`), writing through `*harmonic`.
        // Why:      Reading flags only when the present bit is set saves n1 bits on frames that reuse
        //           the previous sinusoid map.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // d.bsAddHarmonicFlag = r.readBool();
        // if (d.bsAddHarmonicFlag)
        //   for (let i = 0; i < n1; i++) d.bsAddHarmonic[i] = r.readBool();
        // ```
        d.bs_add_harmonic_flag = r.read_bool()?;
        if d.bs_add_harmonic_flag {
            for harmonic in d.bs_add_harmonic.iter_mut().take(n1) {
                *harmonic = r.read_bool()?;
            }
        }
        // What:     `return Ok(())` reports success.
        // Why:      The payload reader finishes the channel data with this call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }
}
