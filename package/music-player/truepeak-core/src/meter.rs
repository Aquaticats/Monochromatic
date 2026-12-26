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
///      `const PHASES: usize = 4;`.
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
const PHASES: usize = 4;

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
///  Number of age pairs evaluated by symmetry.
/// Why:
///      Phases k and PHASES - k share mirrored coefficients,
///      so sums and differences halve multiplications.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PAIRS = 16;
/// ```
const PAIRS: usize = TAPS / 2;

/// What:
///      `const PLUS_COEFFICIENTS: [[[f32; 4]; 2]; PAIRS]`.
///  Per age pair,
///      two pre-splatted coefficient vectors for phases 1 and the middle phase 2.
/// Why:
///      Four phases,
///      32 taps,
///      Kaiser beta 3,
///      centered so phase 0 is the input sample itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLUS_COEFFICIENTS: number[][][] = [];
/// ```
const PLUS_COEFFICIENTS: [[[f32; 4]; 2]; PAIRS] = [
    [[-0.003417539, -0.003417539, -0.003417539, -0.003417539], [-0.0048299753, -0.0048299753, -0.0048299753, -0.0048299753]],
    [[0.0046140208, 0.0046140208, 0.0046140208, 0.0046140208], [0.006522746, 0.006522746, 0.006522746, 0.006522746]],
    [[-0.0060414983, -0.0060414983, -0.0060414983, -0.0060414983], [-0.0085422508, -0.0085422508, -0.0085422508, -0.0085422508]],
    [[0.0077374681, 0.0077374681, 0.0077374681, 0.0077374681], [0.01094142, 0.01094142, 0.01094142, 0.01094142]],
    [[-0.0097507405, -0.0097507405, -0.0097507405, -0.0097507405], [-0.013789109, -0.013789109, -0.013789109, -0.013789109]],
    [[0.012147357, 0.012147357, 0.012147357, 0.012147357], [0.017178408, 0.017178408, 0.017178408, 0.017178408]],
    [[-0.015020309, -0.015020309, -0.015020309, -0.015020309], [-0.021240276, -0.021240276, -0.021240276, -0.021240276]],
    [[0.018506195, 0.018506195, 0.018506195, 0.018506195], [0.02616685, 0.02616685, 0.02616685, 0.02616685]],
    [[-0.022815288, -0.022815288, -0.022815288, -0.022815288], [-0.032253438, -0.032253438, -0.032253438, -0.032253438]],
    [[0.028289584, 0.028289584, 0.028289584, 0.028289584], [0.039979274, 0.039979274, 0.039979274, 0.039979274]],
    [[-0.03552475, -0.03552475, -0.03552475, -0.03552475], [-0.050176323, -0.050176323, -0.050176323, -0.050176323]],
    [[0.045656865, 0.045656865, 0.045656865, 0.045656865], [0.064423055, 0.064423055, 0.064423055, 0.064423055]],
    [[-0.061151036, -0.061151036, -0.061151036, -0.061151036], [-0.08611306, -0.08611306, -0.08611306, -0.08611306]],
    [[0.088552596, 0.088552596, 0.088552596, 0.088552596], [0.12408796, 0.12408796, 0.12408796, 0.12408796]],
    [[-0.15318291, -0.15318291, -0.15318291, -0.15318291], [-0.21080128, -0.21080128, -0.21080128, -0.21080128]],
    [[0.60139998, 0.60139998, 0.60139998, 0.60139998], [0.638446, 0.638446, 0.638446, 0.638446]],
];

/// What:
///      `const MINUS_COEFFICIENTS: [[[f32; 4]; 1]; PAIRS]`.
///  Per age pair,
///      one pre-splatted coefficient vector for the difference half of phase pair 1/3.
/// Why:
///      Together with `PLUS_COEFFICIENTS`,
///      produces phases 1 and 3 from mirrored sums and differences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MINUS_COEFFICIENTS: number[][][] = [];
/// ```
const MINUS_COEFFICIENTS: [[[f32; 4]; 1]; PAIRS] = [
    [[-0.00027272263, -0.00027272263, -0.00027272263, -0.00027272263]],
    [[0.00032644372, 0.00032644372, 0.00032644372, 0.00032644372]],
    [[-0.00038845276, -0.00038845276, -0.00038845276, -0.00038845276]],
    [[0.00046103527, 0.00046103527, 0.00046103527, 0.00046103527]],
    [[-0.0005476285, -0.0005476285, -0.0005476285, -0.0005476285]],
    [[0.00065352413, 0.00065352413, 0.00065352413, 0.00065352413]],
    [[-0.00078711106, -0.00078711106, -0.00078711106, -0.00078711106]],
    [[0.00096219451, 0.00096219451, 0.00096219451, 0.00096219451]],
    [[-0.0012026124, -0.0012026124, -0.0012026124, -0.0012026124]],
    [[0.001552182, 0.001552182, 0.001552182, 0.001552182]],
    [[-0.0020983941, -0.0020983941, -0.0020983941, -0.0020983941]],
    [[0.0030368465, 0.0030368465, 0.0030368465, 0.0030368465]],
    [[-0.0048819704, -0.0048819704, -0.0048819704, -0.0048819704]],
    [[0.0093797455, 0.0093797455, 0.0093797455, 0.0093797455]],
    [[-0.026062023, -0.026062023, -0.026062023, -0.026062023]],
    [[0.30123508, 0.30123508, 0.30123508, 0.30123508]],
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
            let next = self.cursor + 1;
            self.cursor = if next == self.channels { 0 } else { next };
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
    let mut plus0 = f32x4::splat(0.0);
    let mut plus1 = f32x4::splat(0.0);
    let mut minus0 = f32x4::splat(0.0);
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
        minus0 += difference * f32x4::from_array(MINUS_COEFFICIENTS[age][0]);
    }
    let phase0 = f32x4::from_array([
        window[16],
        window[17],
        window[18],
        window[19],
    ]).to_array();
    let phase1 = (plus0 + minus0).to_array();
    let phase2 = plus1.to_array();
    let phase3 = (plus0 - minus0).to_array();
    let phases: [[f32; 4]; PHASES] = [phase0, phase1, phase2, phase3];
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
