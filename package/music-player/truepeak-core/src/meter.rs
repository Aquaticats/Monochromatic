//! The shared eight-phase windowed-sinc true-peak meter.
//!
//! This is the one measurement unit that makes full-scan peaks and window-probe peaks comparable:
//!  both feed the SAME meter.
//!  It reads decoded interleaved `f32` PCM,
//!  keeps the last fifty-two real samples of each channel,
//!  and once a channel has fifty-two real samples it evaluates eight phases of a Kaiser-windowed
//!  sinc interpolation between samples,
//!  tracking the largest magnitude.
//!  The gain math that turns the measured peak into a normalization gain lives in `gain.rs`.

/// What:
///      `const TAPS: usize = 52;`.
///  Number of consecutive samples one phase's finite impulse response uses.
///  `usize` (siblings `u32`/`u64`) because it sizes and indexes arrays.
/// Why:
///      Fifty-two taps per phase at eight phases (416 coefficients) is the shortest Kaiser-windowed
///      sinc that stays within a few tenths of a decibel of a 32-times,
///      129-tap reference on the
///      invented signals in `meter_reference_tests.rs`,
///      including hard-clipped noise near half the
///      sampling rate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAPS = 52;
/// ```
const TAPS: usize = 52;

/// What:
///      `const PHASES: usize = 8;`.
///  Number of interpolation positions the filter evaluates between two stored samples.
///  `usize` (siblings `u32`/`u64`) because it sizes arrays and indexes loops.
/// Why:
///      Eight phases keep the worst-phase under-read of a peak near half the sampling rate at
///      0.17 dB (I.T.U.-R BS.1770-5 Annex 2,
///      Attachment 1 table),
///      where the recommendation's
///      four-phase grid leaves 0.69 dB and fails the same bound on clipped tones and noise.
///      The same filter runs at every sample rate because the meter takes no rate and one filter
///      keeps full scans and window probes on the same measurement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PHASES = 8;
/// ```
const PHASES: usize = 8;

/// What:
///      `const COEFFICIENTS: [[f32; PHASES]; TAPS]`.
///  The 8-phase,
///      52-tap Kaiser-windowed (beta 3) sinc interpolation filter,
///  row `tap` holding the eight phase coefficients for one sample,
///  each phase normalized to unit DC gain and written in the shortest decimal that parses to
///  its exact `f32`.
///  Row `tap` is the coefficient for the sample `tap` places before the newest one,
///  matching the newest-first history so the inner phase loop reads one contiguous row.
/// Why:
///      Four phases and the 48-tap recommendation filter leave up to 1.94 dB under-read on
///      hard-clipped noise and clipped tones at 45 percent of the sampling rate;
///      this longer,
///      denser filter is the smallest tested one whose worst invented-signal error
///      is a few tenths of a decibel (0.31 dB).
///      A plain fixed-size array lets the compiler vectorize the phase loop with no unsafe code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COEFFICIENTS: number[][] = [ /* 52 rows of 8 phase coefficients */ ];
/// ```
const COEFFICIENTS: [[f32; PHASES]; TAPS] = [
    [-0.0004960888, -0.0014514569, -0.002230645, -0.0027003065, -0.0027693869, -0.0024062784, -0.0016469316, -0.00059211435],
    [0.0006066281, 0.0017710447, 0.0027161026, 0.0032813002, 0.0033586083, 0.002912655, 0.0019898019, 0.00071409094],
    [-0.0007303078, -0.0021284786, -0.0032588358, -0.0039305934, -0.004016854, -0.0034781494, -0.0023725692, -0.0008502158],
    [0.0008682891, 0.0025271217, 0.003863962, 0.0046543246, 0.004750364, 0.0041081393, 0.0027988856, 0.0010017923],
    [-0.0010218982, -0.0029708208, -0.0045373463, -0.0054595396, -0.005566315, -0.0048088185, -0.0032729649, -0.0011703271],
    [0.0011926709, 0.0034640383, 0.0052858037, 0.0063544414, 0.0064730737, 0.0055874237, 0.003799739, 0.0013575864],
    [-0.0013824106, -0.004012025, -0.006117367, -0.007348716, -0.007480541, -0.0064525306, -0.004385063, -0.0015656712],
    [0.0015932667, 0.0046210485, 0.0070416443, 0.008453969, 0.008600599, 0.0074144527, 0.005035991, 0.0017971171],
    [-0.0018278378, -0.0052987025, -0.008070295, -0.009684309, -0.009847722, -0.008485775, -0.0057611475, -0.0020550303],
    [0.0020893132, 0.006054323, 0.009217682, 0.011057154, 0.011239809, 0.009682093, 0.0065712393, 0.0023432747],
    [-0.0023816677, -0.0068995683, -0.010501779, -0.012594337, -0.012799347, -0.0110230325, -0.00747977, -0.002666732],
    [0.0027099343, 0.007849232, 0.011945434, 0.014323678, 0.014555043, 0.01253371, 0.008504055, 0.0030316776],
    [-0.003080596, -0.008922409, -0.013578213, -0.016281247, -0.01654421, -0.014246839, -0.009666704, -0.0034463226],
    [0.0035021566, 0.01014421, 0.015439085, 0.018514719, 0.01881628, 0.016205875, 0.0109978225, 0.003921632],
    [-0.003986002, -0.011548346, -0.017580513, -0.021088446, -0.021438176, -0.018469818, -0.012538411, -0.004472581],
    [0.0045477296, 0.013181144, 0.020074822, 0.024091428, 0.024502758, 0.021120807, 0.0143457465, 0.005120165],
    [-0.0052092853, -0.015108018, -0.023024516, -0.027650295, -0.02814265, -0.024276625, -0.01650229, -0.005894734],
    [0.0060025277, 0.017424349, 0.026579719, 0.031951334, 0.032553885, 0.028112195, 0.019131105, 0.006841813],
    [-0.006975493, -0.020274704, -0.030969221, -0.03728005, -0.03803862, -0.032898735, -0.022424176, -0.008032865],
    [0.00820407, 0.023889009, 0.036559373, 0.044096828, 0.045087654, 0.039080117, 0.02669813, 0.009586697],
    [-0.009815475, -0.028656004, -0.043975107, -0.05319427, -0.05455402, -0.047435436, -0.032514457, -0.011716253],
    [0.0120402565, 0.03528833, 0.054375865, 0.06606134, 0.068061225, 0.059467804, 0.040971935, 0.014844481],
    [-0.015343526, -0.04524739, -0.07018042, -0.08586087, -0.08912407, -0.078497306, -0.054549534, -0.019947242],
    [0.020824248, 0.062074546, 0.09741003, 0.1206958, 0.12702842, 0.11358969, 0.08026119, 0.029893728],
    [-0.031851027, -0.09712903, -0.15636249, -0.19941767, -0.21690466, -0.2014449, -0.14875065, -0.05835632],
    [0.0661669, 0.2176982, 0.3854421, 0.55605924, 0.715094, 0.8485444, 0.9444194, 0.994066],
    [0.994066, 0.9444194, 0.8485444, 0.715094, 0.55605924, 0.3854421, 0.2176982, 0.0661669],
    [-0.05835632, -0.14875065, -0.2014449, -0.21690466, -0.19941767, -0.15636249, -0.09712903, -0.031851027],
    [0.029893728, 0.08026119, 0.11358969, 0.12702842, 0.1206958, 0.09741003, 0.062074546, 0.020824248],
    [-0.019947242, -0.054549534, -0.078497306, -0.08912407, -0.08586087, -0.07018042, -0.04524739, -0.015343526],
    [0.014844481, 0.040971935, 0.059467804, 0.068061225, 0.06606134, 0.054375865, 0.03528833, 0.0120402565],
    [-0.011716253, -0.032514457, -0.047435436, -0.05455402, -0.05319427, -0.043975107, -0.028656004, -0.009815475],
    [0.009586697, 0.02669813, 0.039080117, 0.045087654, 0.044096828, 0.036559373, 0.023889009, 0.00820407],
    [-0.008032865, -0.022424176, -0.032898735, -0.03803862, -0.03728005, -0.030969221, -0.020274704, -0.006975493],
    [0.006841813, 0.019131105, 0.028112195, 0.032553885, 0.031951334, 0.026579719, 0.017424349, 0.0060025277],
    [-0.005894734, -0.01650229, -0.024276625, -0.02814265, -0.027650295, -0.023024516, -0.015108018, -0.0052092853],
    [0.005120165, 0.0143457465, 0.021120807, 0.024502758, 0.024091428, 0.020074822, 0.013181144, 0.0045477296],
    [-0.004472581, -0.012538411, -0.018469818, -0.021438176, -0.021088446, -0.017580513, -0.011548346, -0.003986002],
    [0.003921632, 0.0109978225, 0.016205875, 0.01881628, 0.018514719, 0.015439085, 0.01014421, 0.0035021566],
    [-0.0034463226, -0.009666704, -0.014246839, -0.01654421, -0.016281247, -0.013578213, -0.008922409, -0.003080596],
    [0.0030316776, 0.008504055, 0.01253371, 0.014555043, 0.014323678, 0.011945434, 0.007849232, 0.0027099343],
    [-0.002666732, -0.00747977, -0.0110230325, -0.012799347, -0.012594337, -0.010501779, -0.0068995683, -0.0023816677],
    [0.0023432747, 0.0065712393, 0.009682093, 0.011239809, 0.011057154, 0.009217682, 0.006054323, 0.0020893132],
    [-0.0020550303, -0.0057611475, -0.008485775, -0.009847722, -0.009684309, -0.008070295, -0.0052987025, -0.0018278378],
    [0.0017971171, 0.005035991, 0.0074144527, 0.008600599, 0.008453969, 0.0070416443, 0.0046210485, 0.0015932667],
    [-0.0015656712, -0.004385063, -0.0064525306, -0.007480541, -0.007348716, -0.006117367, -0.004012025, -0.0013824106],
    [0.0013575864, 0.003799739, 0.0055874237, 0.0064730737, 0.0063544414, 0.0052858037, 0.0034640383, 0.0011926709],
    [-0.0011703271, -0.0032729649, -0.0048088185, -0.005566315, -0.0054595396, -0.0045373463, -0.0029708208, -0.0010218982],
    [0.0010017923, 0.0027988856, 0.0041081393, 0.004750364, 0.0046543246, 0.003863962, 0.0025271217, 0.0008682891],
    [-0.0008502158, -0.0023725692, -0.0034781494, -0.004016854, -0.0039305934, -0.0032588358, -0.0021284786, -0.0007303078],
    [0.00071409094, 0.0019898019, 0.002912655, 0.0033586083, 0.0032813002, 0.0027161026, 0.0017710447, 0.0006066281],
    [-0.00059211435, -0.0016469316, -0.0024062784, -0.0027693869, -0.0027003065, -0.002230645, -0.0014514569, -0.0004960888],
];

/// What:
///      `pub struct TruePeakMeter { ... }`.
///  Running state for the streaming peak scan:
///  how many channels,
///  a 52-sample sliding window PER channel (newest at index 0,
///      oldest at index 51),
///  how many real samples each channel has seen,
///  the next sample's channel index
///           (so chunk boundaries that fall mid-frame still route correctly),
///  and the largest magnitude so far.
///  `pub` so the shared service and tests can feed it directly.
/// Why:
///       Lets a caller scan a track chunk by chunk without holding the whole track in memory (constant memory:
///  fifty-two floats per channel).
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
    ///  One fixed-size array of the last fifty-two samples per channel.
    ///  `[f32; TAPS]` is a fixed-length array (sibling `Vec<f32>`,
    ///           a growable one);
    ///  fixed because the filter never changes size.
    /// Why:
    ///       The polyphase filter needs the newest fifty-two real samples of a channel.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// history: number[][]; // each inner array length 52
    /// ```
    history: Vec<[f32; TAPS]>,
    /// What:
    ///      `filled: Vec<usize>`.
    ///  Per channel,
    ///  how many real samples have arrived
    ///           (capped at TAPS).
    ///  `usize` counts.
    /// Why:
    ///       Only interpolate once a channel's window holds fifty-two real samples,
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
        //           channels]` builds `channels` copies of a zeroed 52-array;
        //           `vec![0; channels]` builds `channels` zero counts. Tail -> return.
        // Why:      One window and one counter per channel, peak and cursor start at 0.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { channels, history: Array.from({length: channels}, () => new Array(52).fill(0)),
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
    ///  and (once the window is full) evaluate the eight filter phases.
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
        // What:     `self.history[channel].copy_within(0..TAPS - 1, 1);`. Shift the last
        //           fifty-one samples one place toward older ages (a memmove of a
        //           fixed-size array). `copy_within` handles overlapping source and
        //           destination.
        // Why:      Drop the oldest sample without a hand-written loop so the copy stays a
        //           fixed sequence of vector moves.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.history[channel].copyWithin(1, 0, 51);
        // ```
        self.history[channel].copy_within(0..TAPS - 1, 1);
        // What:     `self.history[channel][0] = sample;`. Store the new newest sample at
        //           index 0 of the newest-first window.
        // Why:      The window now holds the last fifty-two real samples in time order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.history[channel][0] = sample;
        // ```
        self.history[channel][0] = sample;
        // What:     `let filled = (self.filled[channel] + 1).min(TAPS);`. Count real
        //           samples, capping at fifty-two.
        // Why:      Know when a full window of real samples is available.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const filled = Math.min(this.filled[channel] + 1, 52);
        // ```
        let filled = (self.filled[channel] + 1).min(TAPS);
        // What:     `self.filled[channel] = filled;`. Store the capped count.
        // Why:      Next push builds on it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.filled[channel] = filled;
        // ```
        self.filled[channel] = filled;
        // What:     `let mut local_peak = sample.abs();`. Start from this sample's
        //           magnitude. `.abs()` is absolute value. `let mut` because the
        //           interior points below may raise it.
        // Why:      The stored sample itself is a peak candidate, and it is also the only
        //           candidate before the window fills.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let localPeak = Math.abs(sample);
        // ```
        let mut local_peak = sample.abs();
        // What:     `if filled == TAPS { ... }`. Only interpolate once the window holds
        //           fifty-two real samples.
        // Why:      The filter needs fifty-two real points to reconstruct between samples,
        //           and adding no synthetic padding at a window's start is part of `meter_id`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (filled === 52) { ... }
        // ```
        if filled == TAPS {
            // What:     `let outputs = filter_phases(&self.history[channel]);`. Evaluate
            //           the eight polyphase filter outputs for this channel's window.
            // Why:      Eight interior positions between samples are the oversampling.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const outputs = filterPhases(this.history[channel]);
            // ```
            let outputs = filter_phases(&self.history[channel]);
            // What:     `for value in outputs { local_peak = local_peak.max(value.abs()); }`.
            //           Iterate the eight outputs by value; `value.abs()` is magnitude.
            // Why:      The highest of the eight reconstructed interior values competes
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
///  Evaluate the eight polyphase filter outputs over one channel's window.
///  `&[f32; TAPS]` borrows a fixed-size window of fifty-two samples.
/// Why:
///      The convolution is two plain fixed-size loops over plain arrays of constant
///      length,
///      so the compiler vectorizes the eight phase accumulators with no unsafe code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filterPhases(history: number[]): number[] {
///   const outputs = new Array(8).fill(0);
///   for (let tap = 0; tap < 52; tap++) {
///     for (let phase = 0; phase < 8; phase++) outputs[phase] += COEFFICIENTS[tap][phase] * history[tap];
///   }
///   return outputs;
/// }
/// ```
fn filter_phases(history: &[f32; TAPS]) -> [f32; PHASES] {
    // What:     `let mut outputs = [0.0; PHASES];`. Eight zeroed float accumulators.
    // Why:      One accumulator for each eighth-sample phase.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outputs = new Array(8).fill(0);
    // ```
    let mut outputs = [0.0_f32; PHASES];
    // What:     `for tap in 0..TAPS { ... }`. Iterate the fifty-two history positions.
    // Why:      Each past sample contributes to every phase through its coefficient row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let tap = 0; tap < 52; tap++) { ... }
    // ```
    for tap in 0..TAPS {
        // What:     `let past = history[tap];`. Read one stored sample by value.
        // Why:      Reuse it across the eight phase products.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const past = history[tap];
        // ```
        let past = history[tap];
        // What:     `let row = COEFFICIENTS[tap];`. Copy the eight coefficients for this tap.
        // Why:      The inner loop reads one contiguous row for all phases.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row = COEFFICIENTS[tap];
        // ```
        let row = COEFFICIENTS[tap];
        // What:     `for phase in 0..PHASES { ... }`. Accumulate the eight phase outputs.
        // Why:      Fixed length eight is two full four-lane vectors the compiler can pair
        //           with the row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let phase = 0; phase < 8; phase++) outputs[phase] += row[phase] * past;
        // ```
        for phase in 0..PHASES {
            outputs[phase] += row[phase] * past;
        }
    }
    // What:     `outputs`. The eight reconstructed interior amplitudes. Tail -> return.
    // Why:      Hand the eight phase values to the caller's peak comparison.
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

/// What:
///      `#[cfg(test)] #[path = "meter_reference_tests.rs"] mod reference_tests;`
///           declares the sidecar test module that checks this meter against an independent
///           32-times oversampled reference on invented signals.
/// Why:
///       The reference and signal generators are long enough to keep in their own sidecar test
///       file,
///      so `meter.rs` stays production-only and under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // meter.reference.test.ts, run only by the test runner
/// ```
#[cfg(test)]
#[path = "meter_reference_tests.rs"]
mod reference_tests;

/// What:
///      `#[cfg(test)] #[path = "meter_reference_signals_tests.rs"]
///           mod reference_signals_tests;`
///           declares the sidecar that builds the invented signals both reference checks use.
/// Why:
///       Keeping the signal builders in their own sidecar keeps each test file under the
///       code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // meter.reference.signals.test.ts, run only by the test runner
/// ```
#[cfg(test)]
#[path = "meter_reference_signals_tests.rs"]
mod reference_signals_tests;
