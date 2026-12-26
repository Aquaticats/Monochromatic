//! The shared ITU-R BS.1770-5 Annex 2 true-peak meter.
//!
//! This is the one measurement unit that makes full-scan peaks and window-probe peaks comparable:
//!  both feed the SAME meter.
//!  It reads decoded interleaved `f32` PCM,
//!  keeps the last twelve real samples of each channel,
//!  and once a channel has twelve real samples it evaluates the four phases of the
//!  I.T.U.-R BS.1770-5 Annex 2 48-tap polyphase interpolation filter between samples,
//!  tracking the largest magnitude.
//!  The gain math that turns the measured peak into a normalization gain lives in `gain.rs`.

/// What:
///      `const TAPS: usize = 12;`.
///  Number of consecutive samples one phase's finite impulse response uses.
///  `usize` (siblings `u32`/`u64`) because it sizes and indexes arrays.
/// Why:
///      The Annex 2 4-phase 48-tap filter has twelve taps per phase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAPS = 12;
/// ```
const TAPS: usize = 12;

/// What:
///      `const PHASES: usize = 4;`.
///  Number of interpolation positions the filter evaluates between two stored samples.
///  `usize` (siblings `u32`/`u64`) because it sizes arrays and indexes loops.
/// Why:
///      The Annex 2 filter is a four-times oversampling polyphase filter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PHASES = 4;
/// ```
const PHASES: usize = 4;

/// What:
///      `const COEFFICIENTS: [[f32; PHASES]; TAPS]`.
///  The Annex 2 48-tap interpolation filter,
///  arranged tap-major so the four phase coefficients for one past sample sit together.
///  Written in the shortest decimal that parses to each exact `f32` value from the table.
/// Why:
///      Row `tap` holds `h[PHASES * tap + phase]` of the recommendation's 48 kHz,
///  four-phase,
///  finite-impulse-response interpolation table (Annex 2,
///      section 3),
///  which is the smallest published filter that keeps a clipped master's overshoot.
///  Tap-major layout lets the compiler load one coefficient row as a vector next to one sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COEFFICIENTS: number[][] = [ /* 12 rows of 4 phase coefficients */ ];
/// ```
const COEFFICIENTS: [[f32; PHASES]; TAPS] = [
    [0.0017089844, -0.029174805, -0.018920898, -0.008300781],
    [0.010986328, 0.029296875, 0.033081055, 0.014892578],
    [-0.01965332, -0.051757812, -0.05822754, -0.026611328],
    [0.033203125, 0.08911133, 0.1015625, 0.047607422],
    [-0.059448242, -0.1665039, -0.20031738, -0.10229492],
    [0.1373291, 0.4650879, 0.77978516, 0.97216797],
    [0.97216797, 0.77978516, 0.4650879, 0.1373291],
    [-0.10229492, -0.20031738, -0.1665039, -0.059448242],
    [0.047607422, 0.1015625, 0.08911133, 0.033203125],
    [-0.026611328, -0.05822754, -0.051757812, -0.01965332],
    [0.014892578, 0.033081055, 0.029296875, 0.010986328],
    [-0.008300781, -0.018920898, -0.029174805, 0.0017089844],
];

/// What:
///      `pub struct TruePeakMeter { ... }`.
///  Running state for the streaming peak scan:
///  how many channels,
///  a twelve-sample sliding window PER channel,
///  how many real samples each channel has seen,
///  the next sample's channel index
///           (so chunk boundaries that fall mid-frame still route correctly),
///  and the largest magnitude so far.
///  `pub` so the shared service and tests can feed it directly.
/// Why:
///       Lets a caller scan a track chunk by chunk without holding the whole track in memory (constant memory:
///  twelve floats per channel).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TruePeakMeter { channels: number; history: number[][]; filled: number[]; cursor: number; peak: number; }
/// ```
pub struct TruePeakMeter {
    /// What:
    ///      `channels: usize`.
    ///  Channel count (interleave width).
    ///  `usize`
    ///           (siblings `u16`/`u32`) because it indexes the per-channel vectors.
    /// Why:
    ///       Demultiplex interleaved samples into per-channel windows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels: number;
    /// ```
    channels: usize,
    /// What:
    ///      `history: Vec<[f32; TAPS]>`.
    ///  One fixed-size array of the last twelve samples per channel,
    ///  newest at index zero.
    ///  `[f32; TAPS]` is a fixed-length array (sibling `Vec<f32>`,
    ///           a growable one);
    ///  fixed because the filter never changes size.
    /// Why:
    ///       The polyphase filter needs the newest twelve real samples of a channel.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// history: number[][]; // each inner array length 12, newest first
    /// ```
    history: Vec<[f32; TAPS]>,
    /// What:
    ///      `filled: Vec<usize>`.
    ///  Per channel,
    ///  how many real samples have arrived
    ///           (capped at TAPS).
    ///  `usize` counts.
    /// Why:
    ///       Only interpolate once a channel's window holds twelve real samples,
    ///  so a window starting mid-signal does not ring against synthetic zeros.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// filled: number[];
    /// ```
    filled: Vec<usize>,
    /// What:
    ///      `cursor: usize`.
    ///  The channel index the NEXT fed sample belongs to.
    ///           `usize` (sibling `u32`) because it indexes the per-channel vectors.
    /// Why:
    ///       A decoded chunk can end mid-frame,
    ///  so the next chunk's first sample is not necessarily channel 0;
    ///  persisting the cursor across `feed` calls keeps channel routing correct at chunk seams (part of `meter_id`).
    /// Gotcha:
    ///    The old per-flavor meters recomputed `index % channels` from each chunk's local index,
    ///  silently assuming whole-frame chunks;
    ///  this field removes that assumption.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cursor: number; // next sample's channel
    /// ```
    cursor: usize,
    /// What:
    ///      `peak: f32`.
    ///  Largest absolute sample or interpolated value seen so far.
    /// Why:
    ///       This is the measured true peak when the scan ends.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// peak: number;
    /// ```
    peak: f32,
}

/// What:
///      `impl TruePeakMeter { ... }`.
///  The meter's behaviour:
///  construction,
///  feeding samples,
///  and reading the accumulated peak.
/// Why:
///       Rust separates a type's fields (the struct) from its methods (the impl).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TruePeakMeter { /* methods */ }
/// ```
impl TruePeakMeter {
    /// What:
    ///      `pub fn new(channels: usize) -> TruePeakMeter`.
    ///  Build a meter sized for `channels` channels,
    ///  all windows zeroed,
    ///  cursor at channel 0.
    /// Why:
    ///       Starting state for a scan.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(channels: number) { ... }
    /// ```
    pub fn new(channels: usize) -> TruePeakMeter {
        // What:     `TruePeakMeter { ... }`. Struct literal. `vec![[0.0; TAPS];
        //           channels]` builds `channels` copies of a zeroed 12-array;
        //           `vec![0; channels]` builds `channels` zero counts. Tail -> return.
        // Why:      One window and one counter per channel, peak and cursor start at 0.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { channels, history: Array.from({length: channels}, () => new Array(12).fill(0)),
        //          filled: new Array(channels).fill(0), cursor: 0, peak: 0 };
        // ```
        return TruePeakMeter {
            channels,
            history: vec![[0.0; TAPS]; channels],
            filled: vec![0; channels],
            cursor: 0,
            peak: 0.0,
        };
    }

    /// What:
    ///      `pub fn feed(&mut self, chunk: &[f32])`.
    ///  Push one interleaved chunk of samples through the meter.
    ///  `&mut self` borrows the meter mutably;
    ///           `&[f32]` is a borrowed read-only slice.
    /// Why:
    ///       Update the running peak with this block of audio,
    ///  continuing channel routing from wherever the previous chunk ended.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// feed(chunk: number[]): void { ... }
    /// ```
    pub fn feed(
        &mut self,
        chunk: &[f32],
    ) {
        // What:     `if self.channels == 0 { return; }`. Guard a zero-channel meter,
        //           treating its input as silence and leaving `peak` at 0.0.
        // Why:      There is no channel to route samples to; returning keeps the public
        //           constructor total instead of panicking on an empty window or `% 0`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.channels === 0) return;
        // ```
        if self.channels == 0 {
            return;
        }
        // What:     `for &sample in chunk { ... }`. Iterate the slice; the `&sample`
        //           pattern COPIES each `f32` out by value (deref in the pattern).
        // Why:      Each sample is routed to the channel named by the running cursor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const sample of chunk) { ... }
        // ```
        for &sample in chunk {
            // What:     `let channel = self.cursor;`. The channel this sample belongs to.
            // Why:      The cursor persists across feed calls so mid-frame seams route
            //           correctly.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const channel = this.cursor;
            // ```
            let channel = self.cursor;
            // What:     `self.push(channel, sample);`. Feed one sample to one channel.
            // Why:      Per-channel windowing and interpolation.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.push(channel, sample);
            // ```
            self.push(channel, sample);
            // What:     `self.cursor = (self.cursor + 1) % self.channels;`. Advance the
            //           cursor to the next channel, wrapping back to 0 after the last.
            //           `%` is remainder.
            // Why:      Interleaved layout cycles channel 0,1,...,channels-1,0,...
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.cursor = (this.cursor + 1) % this.channels;
            // ```
            self.cursor = (self.cursor + 1) % self.channels;
        }
    }

    /// What:
    ///      `pub fn peak(&self) -> f32`.
    ///  Read the largest magnitude seen so far.
    ///           `&self` borrows the meter read-only.
    /// Why:
    ///       A streaming caller (full scan or window probe) reads the peak after
    ///           feeding all chunks without owning the meter's internals.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get peak(): number { return this.peak; }
    /// ```
    pub fn peak(&self) -> f32 {
        // What:     `self.peak`. The accumulated field as the tail expression.
        // Why:      Hand the measured true peak back to the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.peak;
        // ```
        return self.peak;
    }

    /// What:
    ///      `pub fn take_peak(&mut self) -> f32`.
    ///  Read the largest magnitude seen
    ///           since the last take (or since construction) and RESET that running maximum to zero,
    ///  while leaving the per-channel window,
    ///  fill counts,
    ///  and channel cursor untouched.
    ///  `&mut self` borrows the meter mutably.
    /// Why:
    ///       Segmented measurement:
    ///  feed one segment (a bin or a window),
    ///  take its peak,
    ///  then continue feeding the next segment with no discontinuity in the sliding window.
    ///  Resetting only the peak (not the window) keeps the
    ///           inter-sample interpolation continuous across segment boundaries,
    ///  so the union of segment peaks equals the continuous full-track peak exactly.
    /// Gotcha:
    ///    This resets the running max;
    ///  `peak()` after a take reflects only samples fed since.
    ///  To keep a global maximum,
    ///  fold the returned values yourself.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takePeak(): number { const p = this.peak; this.peak = 0; return p; }
    /// ```
    pub fn take_peak(&mut self) -> f32 {
        // What:     `let peak = self.peak;`. Copy the current running max out (f32 is
        //           Copy) before clearing it.
        // Why:      We return the pre-reset value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const peak = this.peak;
        // ```
        let peak = self.peak;
        // What:     `self.peak = 0.0;`. Clear the running max; the window and cursor stay.
        // Why:      Start the next segment's peak fresh while keeping interpolation
        //           continuous.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.peak = 0;
        // ```
        self.peak = 0.0;
        // What:     `peak`. The pre-reset value as the tail expression.
        // Why:      Hand the segment peak back to the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return peak;
        // ```
        return peak;
    }

    /// What:
    ///      `fn push(&mut self, channel: usize, sample: f32)`.
    ///  Slide one sample into a channel's window,
    ///  update the raw peak,
    ///  and (once the window is full) evaluate the four filter phases.
    /// Why:
    ///       The core inter-sample peak step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// push(channel: number, sample: number): void { ... }
    /// ```
    fn push(
        &mut self,
        channel: usize,
        sample: f32,
    ) {
        // What:     `let old = self.history[channel];`. COPY the 12-array out (arrays of
        //           `Copy` types are `Copy`), so we can read it without holding a
        //           borrow of `self` while we also write `self.peak` below.
        // Why:      Avoids a borrow-checker conflict between the window and the peak.
        // Gotcha:   this is a VALUE copy of the small array, not a reference; mutating
        //           `old` would not touch `self.history`. TS arrays alias by reference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const old = this.history[channel].slice(); // value copy
        // ```
        let old = self.history[channel];
        // What:     `let shifted = ...`. The window with the oldest sample dropped and
        //           the new sample at index zero (newest first).
        // Why:      Maintain the last twelve samples in the order the coefficient rows use.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shifted = [sample, ...old.slice(0, 11)];
        // ```
        let mut shifted = [0.0_f32; TAPS];
        // What:     `shifted[0] = sample;`. The newest sample sits first.
        // Why:      Tap zero is the newest sample in the filter sum.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // shifted[0] = sample;
        // ```
        shifted[0] = sample;
        // What:     `shifted[1..].copy_from_slice(&old[..TAPS - 1]);`. Copy the previous
        //           eleven newest samples behind the new one; `copy_from_slice` copies
        //           a borrowed slice into a mutable slice of equal length.
        // Why:      Preserve the filter's history without a hand-written loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // shifted.splice(1, 11, ...old.slice(0, 11));
        // ```
        shifted[1..].copy_from_slice(&old[..TAPS - 1]);
        // What:     `self.history[channel] = shifted;`. Store the advanced window.
        // Why:      Next push for this channel builds on it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.history[channel] = shifted;
        // ```
        self.history[channel] = shifted;
        // What:     `self.filled[channel] = (self.filled[channel] + 1).min(TAPS);`.
        //           Count real samples, capping at twelve. `.min(TAPS)` clamps the count.
        // Why:      Know when twelve real samples are available to interpolate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.filled[channel] = Math.min(this.filled[channel] + 1, 12);
        // ```
        self.filled[channel] = (self.filled[channel] + 1).min(TAPS);
        // What:     `let mut local_peak = sample.abs();`. Start from this sample's
        //           magnitude. `.abs()` is absolute value. `let mut` because the
        //           interior points below may raise it (mutation local to this fn).
        // Why:      The stored sample itself is a peak candidate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let localPeak = Math.abs(sample);
        // ```
        let mut local_peak = sample.abs();
        // What:     `if self.filled[channel] == TAPS { ... }`. Only interpolate once
        //           the window holds twelve real samples.
        // Why:      The filter needs twelve real points to reconstruct between samples,
        //           and adding no synthetic padding at a window's start is part of `meter_id`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.filled[channel] === 12) { ... }
        // ```
        if self.filled[channel] == TAPS {
            // What:     `let outputs = filter_phases(&shifted);`. Evaluate the four
            //           polyphase filter outputs for this sample's window.
            // Why:      Four interior positions between samples are the oversampling.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const outputs = filterPhases(shifted);
            // ```
            let outputs = filter_phases(&shifted);
            // What:     `for value in outputs { local_peak = local_peak.max(value.abs()); }`.
            //           Iterate the four outputs by value; `value.abs()` is magnitude.
            // Why:      The highest of the four reconstructed interior values competes
            //           with this sample for the local peak.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const value of outputs) localPeak = Math.max(localPeak, Math.abs(value));
            // ```
            for value in outputs {
                local_peak = local_peak.max(value.abs());
            }
        }
        // What:     `self.peak = self.peak.max(local_peak);`. Fold this sample's best
        //           candidate into the running maximum.
        // Why:      The overall true peak is the max across the whole track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.peak = Math.max(this.peak, localPeak);
        // ```
        self.peak = self.peak.max(local_peak);
    }
}

/// What:
///      `fn filter_phases(history: &[f32; TAPS]) -> [f32; PHASES]`.
///  Evaluate the four Annex 2 polyphase filter phases over one channel's window.
///  `&[f32; TAPS]` borrows a fixed-size window of twelve samples.
/// Why:
///      The convolution is written as two plain fixed-size loops over plain arrays so
///      the compiler can vectorize the four phase accumulators with no unsafe code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filterPhases(history: number[]): number[] {
///   const outputs = [0, 0, 0, 0];
///   for (let tap = 0; tap < 12; tap++) {
///     for (let phase = 0; phase < 4; phase++) outputs[phase] += COEFFICIENTS[tap][phase] * history[tap];
///   }
///   return outputs;
/// }
/// ```
fn filter_phases(history: &[f32; TAPS]) -> [f32; PHASES] {
    // What:     `let mut outputs = [0.0; PHASES];`. Four zeroed float accumulators.
    // Why:      One accumulator for each quarter-sample phase.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outputs = [0, 0, 0, 0];
    // ```
    let mut outputs = [0.0_f32; PHASES];
    // What:     `for tap in 0..TAPS { ... }`. Iterate the twelve history positions.
    // Why:      Each past sample contributes to every phase through its coefficient row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let tap = 0; tap < 12; tap++) { ... }
    // ```
    for tap in 0..TAPS {
        // What:     `let past = history[tap];`. Read one stored sample by value.
        // Why:      Reuse it across the four phase products.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const past = history[tap];
        // ```
        let past = history[tap];
        // What:     `let row = COEFFICIENTS[tap];`. Copy the four coefficients for this tap.
        // Why:      The inner loop reads one contiguous row for all phases.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row = COEFFICIENTS[tap];
        // ```
        let row = COEFFICIENTS[tap];
        // What:     `for phase in 0..PHASES { ... }`. Accumulate the four phase outputs.
        // Why:      Fixed length four is the vector width the compiler can pair with the row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let phase = 0; phase < 4; phase++) outputs[phase] += row[phase] * past;
        // ```
        for phase in 0..PHASES {
            outputs[phase] += row[phase] * past;
        }
    }
    // What:     `outputs`. The four reconstructed interior amplitudes. Tail -> return.
    // Why:      Hand the four phase values to the caller's peak comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return outputs;
    // ```
    return outputs;
}

/// What:
///      `pub fn true_peak_interleaved(samples: &[f32], channels: usize) -> f32`.
///           Run the streaming meter over an ALREADY-decoded slice of interleaved
///           `f32` PCM and return the measured true peak.
///  `samples: &[f32]` is a borrowed,
///  read-only view;
///  `channels` is the interleave width.
/// Why:
///       A one-shot convenience for tests and synthetic on-device checks:
///  feed a known signal straight into the production meter and assert the result,
///           with no decoder.
///  It shares the exact meter path the streaming scan uses.
/// Gotcha:
///    Feeds the whole slice as ONE chunk;
///  that is equivalent to many chunks,
///           because the meter's per-channel window,
///  `filled`,
///  and `cursor` state persist across samples,
///  so chunk boundaries never move the result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function truePeakInterleaved(samples: Float32Array, channels: number): number { ... }
/// ```
pub fn true_peak_interleaved(
    samples: &[f32],
    channels: usize,
) -> f32 {
    // What:     `if channels == 0 { return 0.0; }`. Guard a zero-channel request,
    //           returning a `0.0` (silence) peak.
    // Why:      Avoids the divide-by-zero `% channels` routing in `feed`; a zero peak
    //           maps to unity gain in the gain math.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (channels === 0) return 0;
    // ```
    if channels == 0 {
        return 0.0;
    }
    // What:     `let mut meter = TruePeakMeter::new(channels);`. The running scanner;
    //           `mut` because `feed` mutates it.
    // Why:      The same accumulator the streaming scan uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const meter = new TruePeakMeter(channels);
    // ```
    let mut meter = TruePeakMeter::new(channels);
    // What:     `meter.feed(samples);`. Push the whole interleaved slice through the
    //           meter in one call (`feed` borrows it read-only).
    // Why:      Update the running peak across every sample.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // meter.feed(samples);
    // ```
    meter.feed(samples);
    // What:     `meter.peak()`. The accumulated peak as the tail expression.
    // Why:      Hand the measured true peak back to the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return meter.peak;
    // ```
    return meter.peak();
}

/// What:
///      `#[cfg(test)] #[path = "meter_tests.rs"] mod tests;` declares a test-only
///           submodule whose code lives in the sibling file `meter_tests.rs`.
///           `#[cfg(test)]` gates it to test builds;
///  `#[path = "..."]` aims the module at a flat sibling file.
///  The file stays the `tests` child of meter,
///  so its `use super::*` reaches the module's private items unchanged.
/// Why:
///       Keep `meter.rs` to production code;
///  tests live beside it without inflating this file or its max-lines budget (sibling `*_tests.rs` files are exempt).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // meter.unit.test.ts, run only by the test runner
/// ```
#[cfg(test)]
#[path = "meter_tests.rs"]
mod tests;
