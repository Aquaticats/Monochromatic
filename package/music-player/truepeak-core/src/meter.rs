//! The shared six-phase windowed-sinc true-peak meter.
//!
//! This is the one measurement unit that makes full-scan peaks and window-probe peaks comparable:
//!  both feed the SAME meter.
//!  It reads decoded interleaved `f32` PCM,
//!  keeps the last thirty-two real samples of each channel in a straight array,
//!  and once a channel has thirty-one history samples and four pending samples it evaluates six
//!  phases of a Kaiser-windowed sinc interpolation over those four samples at a time,
//!  tracking the largest magnitude.
//!  The gain math that turns the measured peak into a normalization gain lives in `gain.rs`.

/// What:
///      `use std::simd::f32x4;`.
///  Portable four-lane SIMD vector used to evaluate four samples at once.
/// Why:
///      Safe portable SIMD lets the compiler emit the machine's own vector instructions on
///      x86_64 and arm64 without unsafe code or processor-specific intrinsics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No direct TS equivalent; the compiler chooses SIMD instructions.
/// ```
use std::simd::f32x4;

/// What:
///      `const TAPS: usize = 32;`.
///  Number of consecutive samples one phase's finite impulse response uses.
///  `usize` (siblings `u32`/`u64`) because it sizes and indexes arrays.
/// Why:
///      Thirty-two taps per phase at six phases (192 coefficients) is the shortest filter
///      whose error against the 32-times windowed-sinc reference stays under 0.5 dB on all
///      invented signals,
///      including hard-clipped noise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAPS = 32;
/// ```
const TAPS: usize = 32;

/// What:
///      `const PHASES: usize = 6;`.
///  Number of interpolation positions the filter evaluates between two stored samples.
///  `usize` (siblings `u32`/`u64`) because it sizes arrays and indexes loops.
/// Why:
///      Six phases stay within 0.5 dB of the reference with the 32-tap Kaiser-windowed sinc,
///      at less cost than the eight phases that round one shipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PHASES = 6;
/// ```
const PHASES: usize = 6;

/// What:
///      `const HISTORY: usize = TAPS - 1;`.
///  Number of samples kept before the next group of four pending samples.
///  `usize` because it sizes the window array.
/// Why:
///      The group of four outputs needs the thirty-one older samples in front of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HISTORY = TAPS - 1;
/// ```
const HISTORY: usize = TAPS - 1;

/// What:
///      `const PAIRS: usize = TAPS / 2;`.
///  Number of age pairs evaluated by symmetry (age `a` with age `TAPS - 1 - a`).
///  `usize` because it sizes the coefficient rows.
/// Why:
///      Phases `k` and `PHASES - k` share the same coefficients mirrored in time,
///      so each
///      pair produces sums and differences that halve the multiplications.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PAIRS = 16;
/// ```
const PAIRS: usize = TAPS / 2;

/// What:
///      `const PLUS_COEFFICIENTS: [[[f32; 4]; 3]; PAIRS]`.
///  Per age pair,
///      three pre-splatted coefficient vectors for phases 1,
///      2 and the middle
///  phase 3.
///  Each `[f32; 4]` repeats one scalar so it can multiply a four-sample vector directly.
/// Why:
///      Six phases,
///      32 taps,
///      Kaiser beta 3,
///      centered so phase 0 is the input sample itself.
///      Storing the splatted vectors avoids a scalar broadcast inside the sample loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLUS_COEFFICIENTS: number[][][] = [ /* 16 rows of 3 four-lane coefficient vectors */ ];
/// ```
const PLUS_COEFFICIENTS: [[[f32; 4]; 3]; PAIRS] = [
    [[-0.0024179855, -0.0024179855, -0.0024179855, -0.0024179855], [-0.004184034, -0.004184034, -0.004184034, -0.004184034], [-0.0048299753, -0.0048299753, -0.0048299753, -0.0048299753]],
    [[0.0032638268, 0.0032638268, 0.0032638268, 0.0032638268], [0.0056497289, 0.0056497289, 0.0056497289, 0.0056497289], [0.006522746, 0.006522746, 0.006522746, 0.006522746]],
    [[-0.0042729981, -0.0042729981, -0.0042729981, -0.0042729981], [-0.0073983576, -0.0073983576, -0.0073983576, -0.0073983576], [-0.0085422508, -0.0085422508, -0.0085422508, -0.0085422508]],
    [[0.0054720538, 0.0054720538, 0.0054720538, 0.0054720538], [0.0094757962, 0.0094757962, 0.0094757962, 0.0094757962], [0.01094142, 0.01094142, 0.01094142, 0.01094142]],
    [[-0.0068955781, -0.0068955781, -0.0068955781, -0.0068955781], [-0.011941741, -0.011941741, -0.011941741, -0.011941741], [-0.013789109, -0.013789109, -0.013789109, -0.013789109]],
    [[0.0085903921, 0.0085903921, 0.0085903921, 0.0085903921], [0.014876926, 0.014876926, 0.014876926, 0.014876926], [0.017178408, 0.017178408, 0.017178408, 0.017178408]],
    [[-0.010622472, -0.010622472, -0.010622472, -0.010622472], [-0.018394977, -0.018394977, -0.018394977, -0.018394977], [-0.021240276, -0.021240276, -0.021240276, -0.021240276]],
    [[0.013088819, 0.013088819, 0.013088819, 0.013088819], [0.022662687, 0.022662687, 0.022662687, 0.022662687], [0.02616685, 0.02616685, 0.02616685, 0.02616685]],
    [[-0.01613894, -0.01613894, -0.01613894, -0.01613894], [-0.02793659, -0.02793659, -0.02793659, -0.02793659], [-0.032253438, -0.032253438, -0.032253438, -0.032253438]],
    [[0.020016408, 0.020016408, 0.020016408, 0.020016408], [0.034633407, 0.034633407, 0.034633407, 0.034633407], [0.039979274, 0.039979274, 0.039979274, 0.039979274]],
    [[-0.025146545, -0.025146545, -0.025146545, -0.025146545], [-0.043477637, -0.043477637, -0.043477637, -0.043477637], [-0.050176323, -0.050176323, -0.050176323, -0.050176323]],
    [[0.032343829, 0.032343829, 0.032343829, 0.032343829], [0.05584707, 0.05584707, 0.05584707, 0.05584707], [0.064423055, 0.064423055, 0.064423055, 0.064423055]],
    [[-0.043388123, -0.043388123, -0.043388123, -0.043388123], [-0.074716046, -0.074716046, -0.074716046, -0.074716046], [-0.08611306, -0.08611306, -0.08611306, -0.08611306]],
    [[0.063074387, 0.063074387, 0.063074387, 0.063074387], [0.10789969, 0.10789969, 0.10789969, 0.10789969], [0.12408796, 0.12408796, 0.12408796, 0.12408796]],
    [[-0.1107116, -0.1107116, -0.1107116, -0.1107116], [-0.18476617, -0.18476617, -0.18476617, -0.18476617], [-0.21080128, -0.21080128, -0.21080128, -0.21080128]],
    [[0.57374453, 0.57374453, 0.57374453, 0.57374453], [0.62177024, 0.62177024, 0.62177024, 0.62177024], [0.638446, 0.638446, 0.638446, 0.638446]],
];

/// What:
///      `const MINUS_COEFFICIENTS: [[[f32; 4]; 2]; PAIRS]`.
///  Per age pair,
///      two pre-splatted coefficient vectors for the difference halves of
///  phase pairs 1/5 and 2/4.
/// Why:
///      Together with `PLUS_COEFFICIENTS`,
///      these produce phases 1,
///      2,
///      4 and 5 from the
///      mirrored sums and differences of the age pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MINUS_COEFFICIENTS: number[][][] = [ /* 16 rows of 2 four-lane coefficient vectors */ ];
/// ```
const MINUS_COEFFICIENTS: [[[f32; 4]; 2]; PAIRS] = [
    [[-0.00025696113, -0.00025696113, -0.00025696113, -0.00025696113], [-0.00022278842, -0.00022278842, -0.00022278842, -0.00022278842]],
    [[0.00030757911, 0.00030757911, 0.00030757911, 0.00030757911], [0.00026667244, 0.00026667244, 0.00026667244, 0.00026667244]],
    [[-0.00036601001, -0.00036601001, -0.00036601001, -0.00036601001], [-0.00031732448, -0.00031732448, -0.00031732448, -0.00031732448]],
    [[0.00043440994, 0.00043440994, 0.00043440994, 0.00043440994], [0.00037660994, 0.00037660994, 0.00037660994, 0.00037660994]],
    [[-0.00051602206, -0.00051602206, -0.00051602206, -0.00051602206], [-0.00044733389, -0.00044733389, -0.00044733389, -0.00044733389]],
    [[0.00061584042, 0.00061584042, 0.00061584042, 0.00061584042], [0.00053381409, 0.00053381409, 0.00053381409, 0.00053381409]],
    [[-0.00074178448, -0.00074178448, -0.00074178448, -0.00074178448], [-0.00064289392, -0.00064289392, -0.00064289392, -0.00064289392]],
    [[0.00090689257, 0.00090689257, 0.00090689257, 0.00090689257], [0.00078583184, 0.00078583184, 0.00078583184, 0.00078583184]],
    [[-0.0011336918, -0.0011336918, -0.0011336918, -0.0011336918], [-0.00098205993, -0.00098205993, -0.00098205993, -0.00098205993]],
    [[0.0014636254, 0.0014636254, 0.0014636254, 0.0014636254], [0.0012672748, 0.0012672748, 0.0012672748, 0.0012672748]],
    [[-0.0019795527, -0.0019795527, -0.0019795527, -0.0019795527], [-0.0017126866, -0.0017126866, -0.0017126866, -0.0017126866]],
    [[0.0028671075, 0.0028671075, 0.0028671075, 0.0028671075], [0.0024772561, 0.0024772561, 0.0024772561, 0.0024772561]],
    [[-0.0046163596, -0.0046163596, -0.0046163596, -0.0046163596], [-0.0039779358, -0.0039779358, -0.0039779358, -0.0039779358]],
    [[0.0089039146, 0.0089039146, 0.0089039146, 0.0089039146], [0.0076218781, 0.0076218781, 0.0076218781, 0.0076218781]],
    [[-0.025103217, -0.025103217, -0.025103217, -0.025103217], [-0.020963902, -0.020963902, -0.020963902, -0.020963902]],
    [[0.38300034, 0.38300034, 0.38300034, 0.38300034], [0.20769398, 0.20769398, 0.20769398, 0.20769398]],
];

/// What:
///      `pub struct TruePeakMeter { ... }`.
///  Running state for the streaming peak scan:
///  how many channels,
///  a 35-sample straight window per channel (history in front),
///  how many history samples are filled,
///  how many pending samples wait for one four-lane group,
///  the next sample's channel index,
///  and the largest magnitude so far.
///  `pub` so the shared service and tests can feed it directly.
/// Why:
///       Lets a caller scan a track chunk by chunk without holding the whole track in memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TruePeakMeter { channels: number; windows: number[][]; filled: number[]; pending: number[]; cursor: number; peak: number; }
/// ```
pub struct TruePeakMeter {
    /// What:
    /// `channels: usize`.
    /// Interleave width.
    /// Why:
    /// Per-channel windows are stored one per channel.
    channels: usize,
    /// What:
    /// `windows: Vec<[f32; TAPS + 3]>`.
    /// One straight array per channel:
    /// `HISTORY` history
    /// samples followed by up to four pending samples.
    /// Why:
    /// Block processing reads contiguous history without moving a ring per sample.
    windows: Vec<[f32; TAPS + 3]>,
    /// What:
    /// `filled: Vec<usize>`.
    /// How many history samples each channel has.
    /// Why:
    /// Interpolation starts only after `HISTORY` real samples,
    /// with no synthetic padding.
    filled: Vec<usize>,
    /// What:
    /// `pending: Vec<usize>`.
    /// How many of the four pending samples each channel holds.
    /// Why:
    /// Four samples fill one SIMD group.
    pending: Vec<usize>,
    /// What:
    /// `cursor: usize`.
    /// Channel of the next fed sample.
    /// Why:
    /// Persists across chunks so mid-frame seams route correctly.
    cursor: usize,
    /// What:
    /// `peak: f32`.
    /// Largest magnitude seen so far.
    /// Why:
    /// The measured true peak at the end of the scan.
    peak: f32,
}

/// What:
///      `impl TruePeakMeter { ... }`.
///  Construction,
///  feeding samples,
///  reading the peak,
///  and the per-sample window update.
/// Why:
///       Rust separates fields from methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TruePeakMeter { /* methods */ }
/// ```
impl TruePeakMeter {
    /// What:
    /// `pub fn new(channels: usize) -> TruePeakMeter`.
    /// Build a meter with zeroed windows.
    /// Why:
    /// Starting state for a scan.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(channels: number) { ... }
    /// ```
    pub fn new(channels: usize) -> TruePeakMeter {
        return TruePeakMeter {
            channels,
            windows: vec![[0.0; TAPS + 3]; channels],
            filled: vec![0; channels],
            pending: vec![0; channels],
            cursor: 0,
            peak: 0.0,
        };
    }

    /// What:
    /// `pub fn feed(&mut self, chunk: &[f32])`.
    /// Push one interleaved chunk.
    /// Why:
    /// Update the peak continuing channel routing from the previous chunk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// feed(chunk: number[]): void { ... }
    /// ```
    pub fn feed(
        &mut self,
        chunk: &[f32],
    ) {
        // A zero-channel meter treats input as silence.
        if self.channels == 0 {
            return;
        }
        for &sample in chunk {
            let channel = self.cursor;
            self.push(channel, sample);
            self.cursor = (self.cursor + 1) % self.channels;
        }
    }

    /// What:
    /// `pub fn peak(&self) -> f32`.
    /// Read the largest magnitude seen so far.
    /// Why:
    /// Callers read the peak after feeding all chunks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get peak(): number { return this.peak; }
    /// ```
    pub fn peak(&self) -> f32 {
        return self.peak;
    }

    /// What:
    /// `pub fn take_peak(&mut self) -> f32`.
    /// Read and reset the running peak.
    /// Why:
    /// Segmented measurement keeps continuous window state across boundaries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takePeak(): number { const p = this.peak; this.peak = 0; return p; }
    /// ```
    pub fn take_peak(&mut self) -> f32 {
        let peak = self.peak;
        self.peak = 0.0;
        return peak;
    }

    /// What:
    /// `fn push(&mut self, channel: usize, sample: f32)`.
    /// Store one sample and run a group
    /// when four pending samples are ready.
    /// Why:
    /// The block array lets the compiler use whole SIMD vectors.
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
        self.peak = self.peak.max(sample.abs());
        let window = &mut self.windows[channel];
        if self.filled[channel] < HISTORY {
            let filled = self.filled[channel];
            window[filled] = sample;
            self.filled[channel] = filled + 1;
            return;
        }
        let pending = self.pending[channel];
        window[HISTORY + pending] = sample;
        let next_pending = pending + 1;
        if next_pending < 4 {
            self.pending[channel] = next_pending;
            return;
        }
        self.pending[channel] = 0;
        let group_peak = filter_group(window);
        self.peak = self.peak.max(group_peak);
        window.copy_within(4..TAPS + 3, 0);
    }
}

/// What:
///      `fn filter_group(window: &[f32; TAPS + 3]) -> f32`.
///  Evaluate the six-phase filter over one group of four samples.
///  `&[f32; TAPS + 3]` borrows one channel's history plus pending four.
/// Why:
///      The histories are paired around the center by symmetry,
///      so two sums plus three
///      difference vectors produce all six phases;
///      four samples are processed in one
///      `f32x4` vector per coefficient.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filterGroup(window: number[]): number {
///   const plus = [f32x4(0), f32x4(0), f32x4(0)];
///   const minus = [f32x4(0), f32x4(0)];
///   for (let a = 0; a < 16; a++) {
///     const xa = load(window, 31 - a);
///     const xj = load(window, a);
///     const sp = xa + xj; const sm = xa - xj;
///     for (let p = 0; p < 3; p++) plus[p] += sp * PLUS_COEFFICIENTS[a][p];
///     for (let p = 0; p < 2; p++) minus[p] += sm * MINUS_COEFFICIENTS[a][p];
///   }
///   return max over lanes and phases of plus +/- minus;
/// }
/// ```
fn filter_group(window: &[f32; TAPS + 3]) -> f32 {
    // Three sum accumulators cover phases 1, 2 and 3.
    let mut plus0 = f32x4::splat(0.0);
    let mut plus1 = f32x4::splat(0.0);
    let mut plus2 = f32x4::splat(0.0);
    // Two difference accumulators cover the mirrored halves of phases 1/5 and 2/4.
    let mut minus0 = f32x4::splat(0.0);
    let mut minus1 = f32x4::splat(0.0);
    for age in 0..PAIRS {
        let faster = f32x4::from_array([
            window[HISTORY - age],
            window[HISTORY + 1 - age],
            window[HISTORY + 2 - age],
            window[HISTORY + 3 - age],
        ]);
        let slower = f32x4::from_array([
            window[age],
            window[1 + age],
            window[2 + age],
            window[3 + age],
        ]);
        let sum = faster + slower;
        let difference = faster - slower;
        plus0 += sum * f32x4::from_array(PLUS_COEFFICIENTS[age][0]);
        plus1 += sum * f32x4::from_array(PLUS_COEFFICIENTS[age][1]);
        plus2 += sum * f32x4::from_array(PLUS_COEFFICIENTS[age][2]);
        minus0 += difference * f32x4::from_array(MINUS_COEFFICIENTS[age][0]);
        minus1 += difference * f32x4::from_array(MINUS_COEFFICIENTS[age][1]);
    }
    let phase0 = f32x4::from_array([
        window[16],
        window[17],
        window[18],
        window[19],
    ]).to_array();
    let phase1 = (plus0 + minus0).to_array();
    let phase2 = (plus1 + minus1).to_array();
    let phase3 = plus2.to_array();
    let phase4 = (plus1 - minus1).to_array();
    let phase5 = (plus0 - minus0).to_array();
    let phases: [[f32; 4]; PHASES] = [
        phase0, phase1, phase2, phase3, phase4, phase5,
    ];
    let mut peak = 0.0_f32;
    for phase in phases {
        for lane in 0..4 {
            peak = peak.max(phase[lane].abs());
        }
    }
    return peak;
}

/// What:
///      `pub fn true_peak_interleaved(samples: &[f32], channels: usize) -> f32`.
///  Run the streaming meter over an already-decoded interleaved slice.
///  `samples: &[f32]` borrows the samples read-only;
///      `channels` is the interleave width.
/// Why:
///      A one-shot convenience for tests and on-device checks sharing the streaming path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function truePeakInterleaved(samples: Float32Array, channels: number): number { ... }
/// ```
pub fn true_peak_interleaved(
    samples: &[f32],
    channels: usize,
) -> f32 {
    if channels == 0 {
        return 0.0;
    }
    let mut meter = TruePeakMeter::new(channels);
    meter.feed(samples);
    return meter.peak();
}

/// What:
///      `#[cfg(test)] #[path = "meter_tests.rs"] mod tests;` declares the unit test sidecar.
/// Why:
///      Keep production code in this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // meter.unit.test.ts
/// ```
#[cfg(test)]
#[path = "meter_tests.rs"]
mod tests;

/// What:
///      `#[cfg(test)] #[path = "meter_reference_tests.rs"] mod reference_tests;`
///           declares the reference check sidecar.
/// Why:
///      The reference and invented signals live in sidecar files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // meter.reference.test.ts
/// ```
#[cfg(test)]
#[path = "meter_reference_tests.rs"]
mod reference_tests;

/// What:
///      `#[cfg(test)] #[path = "meter_reference_signals_tests.rs"]
///           mod reference_signals_tests;`
///           declares the invented signal builder sidecar.
/// Why:
///      Keep each test file under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // meter.reference.signals.test.ts
/// ```
#[cfg(test)]
#[path = "meter_reference_signals_tests.rs"]
mod reference_signals_tests;
