//! The shared true-peak meter.
//!
//! This is the one measurement unit that makes full-scan peaks and window-probe peaks comparable:
//! both feed the SAME meter.
//! It reads decoded interleaved `f32` PCM,
//! puts each channel's samples into a line of its own behind the last ones of the piece before,
//! and keeps the largest magnitude of the samples and of what lies between them (`meter_filter.rs`).
//! The gain math that turns the measured peak into a normalization gain lives in `gain.rs`.

/// What:
///     `peak_between` answers the largest magnitude between the samples of one channel;
///     `TAPS` is how many samples it needs around a place.
/// Why:
///     The meter only hands it lines of samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TAPS, peakBetween } from './meter-filter';
/// ```
use crate::meter_filter::{
    TAPS,
    peak_between,
};

/// Samples of a channel that stay for the next piece:
/// the first new place needs all but one of the filter's samples before it.
const KEPT: usize = TAPS - 1;

/// Samples of a channel that are worked on at once.
/// A few kilobytes stay in the processor's nearest cache.
const NEW_AT_ONCE: usize = 512;

/// The samples of one channel that the next places need.
struct ChannelSamples {
    /// The samples kept from before,
    /// then room for new ones.
    line: Vec<f32>,
    /// How many samples at the start of the line are real.
    /// Between two pieces it is `KEPT` at most,
    /// and less only at the very beginning:
    /// nothing is made up before the first sample.
    held: usize,
}

/// What:
///     `pub struct TruePeakMeter { ... }` is the running state of a measurement:
///     one line of samples for each channel,
///     the channel the next sample belongs to,
///     and the largest magnitude so far.
/// Why:
///     A caller scans a track piece by piece without holding the whole track in memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TruePeakMeter { channels: ChannelSamples[]; nextChannel: number; largest: number; }
/// ```
pub struct TruePeakMeter {
    /// One line of samples for each channel.
    channels: Vec<ChannelSamples>,
    /// The channel the next sample fed belongs to.
    /// It outlives a piece,
    /// so a piece may end in the middle of a frame.
    next_channel: usize,
    /// The largest magnitude seen so far.
    largest: f32,
}

/// Making a meter,
/// feeding it and reading it.
impl TruePeakMeter {
    /// A meter for this many interleaved channels that has seen nothing yet.
    pub fn new(channels: usize) -> TruePeakMeter {
        let mut lines = Vec::with_capacity(channels);
        for _ in 0..channels {
            lines.push(ChannelSamples {
                line: vec![0.0; KEPT + NEW_AT_ONCE],
                held: 0,
            });
        }
        return TruePeakMeter {
            channels: lines,
            next_channel: 0,
            largest: 0.0,
        };
    }

    /// Takes the next piece of interleaved samples,
    /// of any length.
    pub fn feed(
        &mut self,
        chunk: &[f32],
    ) {
        let count = self.channels.len();
        // A meter without channels treats every input as silence.
        if count == 0 {
            return;
        }
        for offset in 0..count.min(chunk.len()) {
            let channel = &mut self.channels[(self.next_channel + offset) % count];
            let peak = channel.take(&chunk[offset..], count);
            self.largest = self.largest.max(peak);
        }
        self.next_channel = (self.next_channel + chunk.len()) % count;
    }

    /// The largest magnitude seen so far.
    pub fn peak(&self) -> f32 {
        return self.largest;
    }

    /// Reads the largest magnitude and starts it over,
    /// while the samples the next places need stay:
    /// a track measured in parts reads like one measured whole.
    pub fn take_peak(&mut self) -> f32 {
        let peak = self.largest;
        self.largest = 0.0;
        return peak;
    }
}

/// Working through one channel's samples.
impl ChannelSamples {
    /// Takes every `step`th sample of `interleaved`,
    /// starting with its first,
    /// and answers the largest magnitude of them and of the places they complete.
    fn take(
        &mut self,
        interleaved: &[f32],
        step: usize,
    ) -> f32 {
        let mut peak = 0.0_f32;
        // What:     `chunks(n)` cuts the slice into parts of `n` samples; only the last one may be shorter.
        // Why:      Each part holds this channel's samples for at most the free places of the line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let start = 0; start < interleaved.length; start += length) { const part = interleaved.subarray(start, start + length); }
        // ```
        for part in interleaved.chunks(NEW_AT_ONCE * step) {
            let count = part.len().div_ceil(step);
            let free = &mut self.line[self.held..self.held + count];
            for (place, sample) in free.iter_mut().zip(part.iter().step_by(step)) {
                *place = *sample;
                peak = peak.max(sample.abs());
            }
            self.held += count;
            if self.held > KEPT {
                peak = peak.max(peak_between(&self.line[..self.held]));
                self.line.copy_within(self.held - KEPT..self.held, 0);
                self.held = KEPT;
            }
        }
        return peak;
    }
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
