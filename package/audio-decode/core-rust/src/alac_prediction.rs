// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Restore Apple Lossless samples from their linear prediction errors.
//!     Each channel of a packet starts with an adaptive predictor state:
//!     a prediction order,
//!     a quantization step and a row of weights.
//! Why:
//!     ALAC stores prediction errors,
//!     not samples.
//!     The predictor rebuilds each sample from the previous ones and the error,
//!     then updates its weights from the same error for the next sample.
//!     The port follows FFmpeg n9.1 `libavcodec/alac.c` `lpc_prediction`,
//!     copyright (c) 2005 David Hammerton,
//!     original licence LGPL-2.1-or-later.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Predictor {
//!   static read(bits: Bits, config: Config): Predictor;
//!   decode(bits: Bits, config: Config, width: number, samples: Int32Array): void;
//! }
//! ```

/// What:
///     `Config` is the cleared stream configuration from `alac_cookie.rs`,
///     which supplies the history multiplier for the predictor's update step.
/// Why:
///     The predictor scales its coefficient updates by the stream's history constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Config } from './alac_cookie.ts';
/// ```
use super::Config;
/// What:
///     `Bits` is the bit cursor from `alac_bits.rs`,
///     borrowed mutably so this file can read the predictor header and residuals.
/// Why:
///     The predictor header precedes the channel's residuals in the same bitstream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Bits } from './alac_bits.ts';
/// ```
use super::bits::Bits;
/// What:
///     `invalid` builds the invalid-data error the parent `alac` module defines.
/// Why:
///     An unknown prediction mode is a bad packet and must use the same error shape as its other errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Imported from ./alac.rs
/// throw Object.assign(new Error(message), { kind: 'InvalidData' });
/// ```
use super::invalid;
/// What:
///     `std::io` is Rust's standard input and output module,
///     used through `io::Result` and `io::Error`.
/// Why:
///     `Predictor::read` and `Predictor::decode` return `io::Result`
///     so an unknown mode or a truncated weight reaches `alac.rs` as an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: throw an Error.
/// ```
use std::io;

/// What:
///     `DIFFERENCES` is the largest prediction order,
///     31 (`(1 << 5) - 1`),
///     which is also the five-bit all-ones order value that means simple differences.
///     `usize` is the memory-sized unsigned integer (its siblings `u32` and `u16` are fixed-width);
///     it is chosen because it sizes the weight array.
/// Why:
///     Five bits of the header encode the order,
///     so the all-ones value doubles as the difference mode and the largest weight count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DIFFERENCES = (1 << 5) - 1;
/// ```
const DIFFERENCES: usize = (1 << 5) - 1;
/// What:
///     `DOUBLE_PASS` is the only supported non-zero prediction mode, 15.
///     `u32` matches the four-bit header field (its siblings `u8` and `u16` are narrower).
/// Why:
///     Mode 15 runs one extra first-order pass before the normal predictor;
///     every other non-zero mode is unknown to this decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DOUBLE_PASS = 15;
/// ```
const DOUBLE_PASS: u32 = 15;

/// What:
///     `Predictor` holds one channel's predictor state for one packet.
///     The weights are stored oldest sample's weight first,
///     the reverse of the order they arrive in the stream.
/// Why:
///     Each packet carries its own predictor state,
///     so a seek or a replayed packet produces the same samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Predictor = { doublePass: boolean; quant: number; multiplier: number; order: number; weights: Int16Array };
/// ```
pub(super) struct Predictor {
    /// What:
    ///     `double_pass: bool` records whether the header asked for the extra first-order pass (mode 15).
    /// Why:
    ///     The pass integrates the residuals before the normal prediction runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// doublePass: boolean;
    /// ```
    double_pass: bool,
    /// What:
    ///     `quant: u32` is the four-bit quantization step of the coefficient update.
    ///     `u32` is the shift count type Rust's `>>` expects (its siblings `u8` and `u16` would widen for every shift).
    /// Why:
    ///     Both the prediction sum and the weight adjustment are shifted by this count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// quant: number;
    /// ```
    quant: u32,
    /// What:
    ///     `multiplier: u32` is the three-bit header value scaled by the cookie's history multiplier and divided by four.
    ///     `u32` joins directly with the 32-bit residual history arithmetic.
    /// Why:
    ///     The predictor passes its own scaled multiplier to the Rice decoder for one channel.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// multiplier: number;
    /// ```
    multiplier: u32,
    /// What:
    ///     `order: usize` is the number of past samples each prediction uses,
    ///     from 0 to 31.
    ///     `usize` indexes the weights and the sample window without casts;
    ///     its siblings `u32` and `u8` would need widening.
    /// Why:
    ///     The order sizes both the filter window and the warm-up count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// order: number;
    /// ```
    order: usize,
    /// What:
    ///     `weights: [i16; DIFFERENCES]` is a fixed-size array of thirty-one signed 16-bit coefficients.
    ///     `i16` matches the two bytes each coefficient occupies in the header,
    ///     and its siblings `i32` and `i64` would hold values the format's weights never reach while widening every product.
    /// Why:
    ///     The adaptive predictor adjusts weights by small signed steps and multiplies them with sample differences.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// weights: Int16Array;
    /// ```
    weights: [i16; DIFFERENCES],
}

/// What:
///     The `impl Predictor` block holds reading and decoding one channel.
/// Why:
///     The state read from the header is used only by this channel's own prediction methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on Predictor.
/// ```
impl Predictor {
    /// What:
    ///     `read` reads one channel's predictor header from the packet bitstream and returns its state.
    ///     `bits: &mut Bits<'_>` borrows the packet cursor mutably so this read advances it;
    ///     the `'_` means the packet lifetime is not named in the signature,
    ///     and `config: &Config` borrows the stream constants read-only.
    /// Why:
    ///     The channel headers precede both the saved low bytes and the coded residuals,
    ///     and the mode must be rejected before any sample data is decoded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static read(bits: Bits, config: Config): Predictor {
    ///   const mode = bits.take(4), quant = bits.take(4), multiplier = bits.take(3) * config.historyMultiplier / 4;
    ///   const order = bits.take(5);
    ///   const weights = new Int16Array(31);
    ///   for (let i = order - 1; i >= 0; i--) weights[i] = bits.take(16);
    ///   return { doublePass: mode === 15, quant, multiplier, order, weights };
    /// }
    /// ```
    pub(super) fn read(
        bits: &mut Bits<'_>,
        config: &Config,
    ) -> io::Result<Self> {
        // Read the four-bit prediction mode; 0 is plain and 15 is the extra first-order pass.
        let mode = bits.take(4)?;
        // What:
        //     `if !matches!(mode, 0 | DOUBLE_PASS) { ... }` rejects every mode but the two supported ones.
        //     `matches!(value, a | b)` tests several alternatives in one expression,
        //     and the leading `!` is logical NOT.
        // Why:
        //     Another mode would need a different reconstruction,
        //     and guessing would produce noise instead of refusing the packet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (mode !== 0 && mode !== DOUBLE_PASS) throw invalid("Unknown ALAC prediction mode");
        // ```
        if !matches!(mode, 0 | DOUBLE_PASS) {
            return Err(invalid("Unknown ALAC prediction mode"));
        }
        // Read the four-bit quantization step used to shift the prediction and update arithmetic.
        let quant = bits.take(4)?;
        // What:
        //     `bits.take(3)? * config.history_multiplier / 4` scales the three-bit header value
        //     by the cookie's history multiplier and divides by four.
        //     `?` propagates a truncated field,
        //     `*` and `/` are the ordinary arithmetic here.
        // Why:
        //     This channel's history update must run slower or faster than the stream default,
        //     and the three-bit field holds its factor in quarter steps.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const multiplier = Math.floor(bits.take(3) * config.historyMultiplier / 4);
        // ```
        let multiplier = bits.take(3)? * config.history_multiplier / 4;
        // Read the five-bit prediction order, widened to `usize` for indexing.
        let order = bits.take(5)? as usize;
        // What:
        //     `let mut weights = [0; DIFFERENCES]` makes an array of thirty-one zeroed coefficients.
        //     `mut` allows writing them, and `[0; 31]` repeats 0 thirty-one times.
        // Why:
        //     Unused coefficients beyond `order` stay zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const weights = new Int16Array(DIFFERENCES);
        // ```
        let mut weights = [0; DIFFERENCES];
        // What:
        //     `for coefficient in weights[..order].iter_mut().rev()` walks the used prefix from the last coefficient down to the first.
        //     `weights[..order]` borrows the first `order` entries,
        //     `.iter_mut()` yields mutable references,
        //     and `.rev()` visits them in reverse order.
        // Why:
        //     The stream stores the newest sample's weight first,
        //     while `restore` multiplies oldest first,
        //     so filling the prefix backwards lands each weight in its place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = order - 1; i >= 0; i--) weights[i] = bits.take(16);
        // ```
        for coefficient in weights[..order].iter_mut().rev() {
            // Read one sixteen-bit weight and cast it to signed 16 bits.
            // `as i16` reinterprets the low 16 bits as a signed value.
            *coefficient = bits.take(u16::BITS)? as i16;
        }
        // What:
        //     `Ok(Self { ... })` wraps the finished predictor state as the success value.
        //     `double_pass: mode == DOUBLE_PASS` records whether the extra pass was asked for.
        // Why:
        //     Every header field was read and the mode accepted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { doublePass: mode === DOUBLE_PASS, quant, multiplier, order, weights };
        // ```
        return Ok(Self {
            double_pass: mode == DOUBLE_PASS,
            quant,
            multiplier,
            order,
            weights,
        });
    }

    /// What:
    ///     `decode` restores one whole channel's samples in place from the packet's residuals.
    ///     `bits` is the packet cursor,
    ///     `config` the stream constants,
    ///     `width` the bit width of the coded residuals,
    ///     and `samples: &mut [i32]` the channel slice already sized to the packet's frame count.
    /// Why:
    ///     Each packet contains independent prediction history.
    ///     Reusing the same allocation after an error or seek does not affect the waveform,
    ///     and the steps are applied in the standard order:
    ///     read errors,
    ///     undo differences and double pass,
    ///     then predict.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decode(bits: Bits, config: Config, width: number, samples: Int32Array): void {
    ///   if (!bits.residuals(config, this.multiplier, width, samples)) return;
    ///   const clip = 32 - width;
    ///   if (this.doublePass) integrate(samples, clip);
    ///   if (this.order === 0) return;
    ///   if (this.order === 31) { integrate(samples, clip); return; }
    ///   integrate(samples.subarray(0, Math.min(this.order + 1, samples.length)), clip);
    ///   this.restore(samples, clip);
    /// }
    /// ```
    pub(super) fn decode(
        &mut self,
        bits: &mut Bits<'_>,
        config: &Config,
        width: u32,
        samples: &mut [i32],
    ) -> io::Result<()> {
        // What:
        //     `if !bits.residuals(config, self.multiplier, width, samples)? { return Ok(()); }`
        //     decodes the prediction errors into `samples` and returns early when every error was zero.
        //     `?` propagates a truncation error,
        //     and the leading `!` takes the "all zero" answer.
        // Why:
        //     An all-zero residual channel is already silence in the input's representation,
        //     so no integration or prediction pass can change it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!bits.residuals(config, this.multiplier, width, samples)) return;
        // ```
        if !bits.residuals(config, self.multiplier, width, samples)? {
            return Ok(());
        }
        // How many bits sit above the transmitted sample width in a 32-bit word.
        let clip = i32::BITS - width;
        // A double-pass packet integrates its residuals once before the normal prediction runs.
        if self.double_pass {
            integrate(samples, clip);
        }
        // With no prediction order there is nothing more to reconstruct.
        if self.order == 0 {
            return Ok(());
        }
        // What:
        //     `if self.order == DIFFERENCES { integrate(samples, clip); return Ok(()); }`
        //     handles the all-ones order as a plain difference stream.
        //     The comparison is against the same constant that sizes the weight array.
        // Why:
        //     An order of 31 does not run the weight filter;
        //     it only integrates the differences.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.order === 31) { integrate(samples, clip); return; }
        // ```
        if self.order == DIFFERENCES {
            integrate(samples, clip);
            return Ok(());
        }
        // What:
        //     `(self.order + 1).min(samples.len())` is how many warm-up samples to integrate:
        //     the predictor needs the sample before its window plus `order` samples in the window,
        //     capped by the packet's own length.
        //     `.min(...)` returns the smaller of the two values.
        // Why:
        //     The final packet may be shorter than the predictor warm-up.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const warm = Math.min(this.order + 1, samples.length);
        // ```
        let warm = (self.order + 1).min(samples.len());
        // What:
        //     `&mut samples[..warm]` borrows the warm-up prefix mutably and passes it to `integrate`.
        //     `&mut` is a mutable borrow of that sub-slice,
        //     and the range `[..warm]` selects it from the start.
        // Why:
        //     Only the first `order + 1` samples need integrating;
        //     `restore` computes the rest from them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // integrate(samples.subarray(0, warm), clip);
        // ```
        integrate(&mut samples[..warm], clip);
        // What:
        //     `match self.order { 4 => ..., 6 => ..., 8 => ..., _ => ... }` runs the restore loop
        //     with the common orders fixed at compile time,
        //     so LLVM specializes the multiply and weight update loops for 4,
        //     6 and 8 and uses one generic loop otherwise.
        //     `restore::<N>` passes the order as a compile-time parameter;
        //     `0` tells it to use the runtime order instead.
        // Why:
        //     Apple's `dp_dec.c` specializes 4 and 8.
        //     `tone.alac.m4a` uses 6 and 4,
        //     and `seek.alac.m4a` uses 4 in every packet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.restore(samples, clip, this.order);
        // ```
        match self.order {
            4 => self.restore::<4>(samples, clip),
            6 => self.restore::<6>(samples, clip),
            8 => self.restore::<8>(samples, clip),
            _ => self.restore::<0>(samples, clip),
        }
        // Every sample has been predicted.
        return Ok(());
    }

    /// What:
    ///     `restore<const FIXED: usize>` predicts each sample relative to the value preceding the filter window
    ///     and adapts the weights from the residual.
    ///     `const FIXED: usize` is the compile-time order for the specialized copies,
    ///     or 0 to read the runtime `self.order`.
    ///     `samples: &mut [i32]` is the channel's samples,
    ///     already integrated through the warm-up.
    ///     `clip: u32` is the number of high bits above the transmitted width.
    /// Why:
    ///     Both multiplication and addition use 32-bit modular arithmetic,
    ///     and the original bit width determines the sign extension of each resulting sample.
    ///     The prediction base is the sample before the filter window,
    ///     so each predicted sample is coded relative to that base.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function restore(samples: Int32Array, clip: number): void {
    ///   // predict each sample and adjust the weights from its residual
    /// }
    /// ```
    fn restore<const FIXED: usize>(
        &mut self,
        samples: &mut [i32],
        clip: u32,
    ) {
        // Use the compile-time order when the caller fixed one, else the runtime order.
        let size = if FIXED == 0 { self.order } else { FIXED };
        // Borrow the used weights as a mutable slice so the update loop can change them.
        let weights = &mut self.weights[..size];
        // What:
        //     `let half = (1i32 << self.quant) >> 1;` is half of the quantization step,
        //     used as rounding before the shift.
        //     `1i32` is a typed literal: the `i32` suffix picks signed 32-bit.
        //     A shift of zero needs no rounding,
        //     which the right shift by one gives for step one and larger steps alike.
        // Why:
        //     The prediction sum is shifted right by `quant` and half a step rounds it to nearest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const half = (1 << this.quant) >> 1;
        // ```
        let half = (1i32 << self.quant) >> 1;
        // What:
        //     `for index in size + 1..samples.len()` walks every sample after the predictor warm-up.
        //     The range is half-open: it starts after the first `size + 1` samples and stops before the length.
        //     `size + 1` leaves one base sample before the window.
        // Why:
        //     The first `size + 1` samples are absolute or already integrated,
        //     and each later sample is predicted from the window behind it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let index = size + 1; index < samples.length; index++) { ... }
        // ```
        for index in size + 1..samples.len() {
            // What:
            //     `samples.split_at_mut(index)` splits the slice into the past (before `index`)
            //     and the future starting at `index`,
            //     returning a pair of mutable slices.
            //     `past` borrows the already-restored samples and `next` starts with the sample to restore.
            // Why:
            //     The predictor reads the previous `size + 1` samples and writes the current one;
            //     the split gives both borrows at once without copying.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const past = samples.subarray(0, index), next = samples.subarray(index);
            // ```
            let (past, next) = samples.split_at_mut(index);
            // The prediction error stored at this sample.
            let residual = next[0];
            // What:
            //     `base = past[index - size - 1]` is the sample just before the filter window.
            //     `window = &past[index - size..]` borrows the `size` samples right before the current one.
            //     The `&` borrows that slice read-only.
            // Why:
            //     Each window sample is coded as its difference from `base`,
            //     so differences use only variations inside the window and an absolute offset needs no coefficient.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const base = past[index - size - 1];
            // const window = past.subarray(index - size);
            // ```
            let base = past[index - size - 1];
            let window = &past[index - size..];
            // Start the sum at the rounding half step.
            let mut sum = half;
            // What:
            //     `for n in 0..size` walks each coefficient in order from oldest to newest.
            //     The shift `0..size` is a half-open range over the weights.
            // Why:
            //     The prediction is a weighted sum of the `size` window differences.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let n = 0; n < size; n++) { ... }
            // ```
            for n in 0..size {
                // What:
                //     `window[n].wrapping_sub(base)` is the difference between a window sample and the base.
                //     `wrapping_sub` subtracts modulo 2^32 so a difference outside the range wraps as in the encoder.
                // Why:
                //     Coding differences relative to the base keeps them small even in loud passages.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const value = (window[n] - base) | 0;
                // ```
                let value = window[n].wrapping_sub(base);
                // What:
                //     `sum.wrapping_add(value.wrapping_mul(i32::from(weights[n])))` adds one term to the sum.
                //     `value.wrapping_mul(...)` multiplies modulo 2^32,
                //     `i32::from(weights[n])` widens the 16-bit weight to 32 bits,
                //     and `wrapping_add` keeps the total in 32-bit modular arithmetic.
                // Why:
                //     The filter runs in the encoder's 32-bit arithmetic,
                //     so overflow must wrap rather than panic or saturate.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // sum = (sum + Math.imul(value, weights[n])) | 0;
                // ```
                sum = sum.wrapping_add(value.wrapping_mul(i32::from(weights[n])));
            }
            // What:
            //     `(sum >> self.quant).wrapping_add(base).wrapping_add(residual)` rebuilds the sample:
            //     shift the weighted sum down by the quantization step (an arithmetic shift of the signed sum),
            //     add the base and then the prediction error.
            //     Both additions wrap in 32-bit arithmetic.
            //     `(sample << clip) >> clip` then sign-extends the low `width` bits to 32 bits.
            // Why:
            //     The transmitted sample has only the stream's bit width,
            //     and the encoder's sign extension must match.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let sample = ((sum >> this.quant) + base + residual) | 0;
            // next[0] = (sample << clip) >> clip;
            // ```
            let sample = (sum >> self.quant)
                .wrapping_add(base)
                .wrapping_add(residual);
            next[0] = (sample << clip) >> clip;
            // A zero residual gives no reason to adjust the weights.
            if residual == 0 {
                continue;
            }
            // What:
            //     `let direction = residual.signum();` is -1,
            //     0 or 1 for the residual's sign.
            //     `.signum()` returns the sign of a signed integer (1,
            //     -1 or 0).
            // Why:
            //     The weight update compares each difference's direction with the error's direction.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const direction = Math.sign(residual);
            // ```
            let direction = residual.signum();
            // Start adjusting from the full residual and subtract each coefficient's share.
            let mut remaining = residual;
            // What:
            //     `for n in 0..size` adjusts the weights from oldest to newest.
            // Why:
            //     Each coefficient's update reduces the remaining error by its own share,
            //     and the loop stops as soon as the sign flips.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let n = 0; n < size; n++) { ... }
            // ```
            for n in 0..size {
                // What:
                //     `base.wrapping_sub(window[n])` is the negated difference used above.
                //     `step = delta.signum() * direction` gives 1 when the difference and the error point the same way,
                //     and -1 when they oppose.
                // Why:
                //     The adaptive filter nudges each weight toward reducing the error.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const delta = (base - window[n]) | 0;
                // const step = Math.sign(delta) * direction;
                // ```
                let delta = base.wrapping_sub(window[n]);
                let step = delta.signum() * direction;
                // What:
                //     `weights[n] = weights[n].wrapping_sub(step as i16)` subtracts the small step from the weight.
                //     Both are 16-bit signed values and the result wraps without panic;
                //     `as i16` narrows the step.
                //     `weights[n]` then reads the updated weight back for the next line.
                // Why:
                //     The weights stay 16-bit as in the original decoder and are updated after each error.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // weights[n] = (weights[n] - step) | 0; // stored as Int16
                // ```
                weights[n] = weights[n].wrapping_sub(step as i16);
                // What:
                //     `let scaled = delta.wrapping_mul(step) >> self.quant;` is this coefficient's share of the error.
                //     The product of the difference and its step direction is shifted down by the quantization step,
                //     with an arithmetic right shift so a negative product rounds down.
                // Why:
                //     The update stops when the remaining error no longer points the same way,
                //     which is what bounds the adaptation.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const scaled = Math.imul(delta, step) >> this.quant;
                // ```
                let scaled = delta.wrapping_mul(step) >> self.quant;
                // What:
                //     `remaining = remaining.wrapping_sub(scaled.wrapping_mul(n as i32 + 1));`
                //     subtracts this coefficient's weighted share from what is left of the error.
                //     `n as i32` widens the loop index and `+ 1` weights later coefficients more strongly.
                // Why:
                //     The stopping test checks the remaining error after each coefficient.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // remaining = (remaining - Math.imul(scaled, n + 1)) | 0;
                // ```
                remaining = remaining.wrapping_sub(scaled.wrapping_mul(n as i32 + 1));
                // Stop once the remaining error has the opposite sign to the residual.
                if remaining.wrapping_mul(direction) <= 0 {
                    break;
                }
            }
        }
    }
}

/// What:
///     `integrate(samples: &mut [i32], clip: u32)` turns a slice of differences into samples.
///     The first value is absolute,
///     and each following difference is added to the preceding reconstructed value,
///     then sign-extended to the transmitted width.
///     `clip` is the count of high bits above that width.
/// Why:
///     The difference order and the double pass both store successive steps of the waveform,
///     so a running sum restores them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function integrate(samples: Int32Array, clip: number): void {
///   let previous = samples[0];
///   for (let i = 1; i < samples.length; i++) {
///     previous = ((previous + samples[i]) << clip) >> clip;
///     samples[i] = previous;
///   }
/// }
/// ```
fn integrate(
    samples: &mut [i32],
    clip: u32,
) {
    // What:
    //     `if let Some((&mut first, tail)) = samples.split_first_mut()` takes the first sample mutably
    //     and leaves the rest as `tail`.
    //     The pattern `&mut first` binds a mutable reference directly to the first element.
    //     An empty slice has no first sample, so the block is skipped.
    // Why:
    //     The first value is the absolute starting sample, and the loop adds differences to it.
    if let Some((&mut first, tail)) = samples.split_first_mut() {
        // `previous` holds the last reconstructed sample; it starts as the first absolute one.
        let mut previous = first;
        // What:
        //     `for sample in tail` walks every later difference, borrowing each element mutably.
        // Why:
        //     Each difference is replaced in place by its reconstructed sample.
        for sample in tail {
            // What:
            //     `previous.wrapping_add(*sample)` adds the difference in 32-bit wraparound arithmetic;
            //     `*sample` reads the element through its mutable borrow.
            //     `(.. << clip) >> clip` sign-extends the result from the transmitted bit width to 32 bits.
            // Why:
            //     ALAC differences wrap at 32 bits and the sample width's sign bit must be repeated above it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // previous = ((previous + sample) << clip) >> clip;
            // ```
            previous = (previous.wrapping_add(*sample) << clip) >> clip;
            // Store the reconstructed sample back into the slice.
            *sample = previous;
        }
    }
}
