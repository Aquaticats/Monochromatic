// SPDX-License-Identifier: LGPL-3.0-or-later
//! Timestamp and trim Matroska audio in frames at each codec's output rate.
//! Based on FFmpeg n9.1 libavformat/matroskadec.c matroska_parse_frame and
//! matroska_parse_block,
//! copyright 2003 to 2008 The FFmpeg Project,
//! LGPL 2.1 or later.
//! RFC 9559 sections 10.3.5 and 11 define contiguous laces and the block clock.

/// A timestamp overflow is an input error,
/// just like a malformed element.
use std::io;

/// Each codec provides its output rate and sample spacing.
use super::codec::Codec;
/// A bad timestamp must not wrap around to a different playback position.
use super::elements::invalid;
/// Use the common compressed packet type,
/// with frame counts at the selected output rate.
use crate::ogg::Packet;

/// CodecDelay and DiscardPadding are in nanoseconds,
/// regardless of TimestampScale.
const NANOS: u128 = 1_000_000_000;

/// What:
///     Multiply before division using an explicitly wide integer and round to nearest.
/// Why:
///     The two trims can be shorter than one segment tick.
///     Rounding to ticks first
///     would lose samples,
///     especially on 2.5 ms Opus packets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const frames = (ns * rate + nanos / 2n) / nanos;
/// ```
pub(super) fn frames(
    nanos: u64,
    rate: u32,
) -> io::Result<u32> {
    let samples = (u128::from(nanos) * u128::from(rate) + NANOS / 2) / NANOS;
    return u32::try_from(samples).map_err(|_| {
        return invalid("Matroska audio trim exceeds the frame counter");
    });
}

/// Convert signed ticks to a frame position without a floating-point intermediate.
pub(super) fn position(
    ticks: i128,
    scale: u64,
    rate: u32,
) -> io::Result<i128> {
    // The common millisecond tick is exact at 48 kHz but not at 44.1 or 22.05 kHz.
    const TICKS_PER_SECOND: u128 = 1_000;
    if u128::from(scale) == NANOS / TICKS_PER_SECOND && rate.is_multiple_of(TICKS_PER_SECOND as u32)
    {
        return ticks
            .checked_mul(i128::from(rate) / TICKS_PER_SECOND as i128)
            .ok_or_else(|| return invalid("Matroska timestamp exceeds the sample clock"));
    }
    let scaled_rate = u128::from(scale) * u128::from(rate);
    let Some(numerator) = ticks.unsigned_abs().checked_mul(scaled_rate) else {
        return Err(invalid("Matroska timestamp exceeds the sample clock"));
    };
    let whole = numerator / NANOS;
    let rounded = whole + u128::from(numerator % NANOS >= NANOS / 2);
    // Division by a billion leaves enough room for the sign in i128.
    return Ok(rounded as i128 * ticks.signum());
}

/// DiscardPadding belongs to the block,
/// including when a trim spans multiple laced packets.
fn trim(
    packets: &mut [Packet],
    padding_ns: i64,
    rate: u32,
) -> io::Result<()> {
    let mut left = frames(padding_ns.unsigned_abs(), rate)?;
    if padding_ns > 0 {
        // A positive value removes the end of the block, last packet first.
        for packet in packets.iter_mut().rev() {
            packet.trim_end = left.min(packet.decoded_frames - packet.trim_start);
            left -= packet.trim_end;
        }
    } else if padding_ns < 0 {
        // A negative value removes the beginning, after any pre-skip.
        for packet in packets {
            let count = left.min(packet.decoded_frames - packet.trim_start);
            packet.trim_start += count;
            left -= count;
        }
    }
    if left != 0 {
        return Err(invalid("Matroska DiscardPadding exceeds the block"));
    }
    return Ok(());
}

/// What:
///     Track both the encoded timeline and the first retained frame of the next packet.
/// Why:
///     Packet duration comes from the selected decoder.
///     Millisecond container ticks cannot
///     exactly describe adjacent 2.5 ms packets or the 6.5 ms encoder delay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Clock = { scale: bigint, delay: number, skip: number, expected?: bigint, audible: bigint };
/// ```
#[derive(Clone, Copy)]
pub(super) struct Clock {
    /// Frames per second of the decoded track.
    rate: u32,
    /// Integer frames per tick,
    /// or zero for a fractional tick.
    exact_step: u32,
    /// Nonzero when all complete blocks contain multiples of this many frames.
    quantum: u32,
    /// For Vorbis,
    /// remember the previous window.
    /// Zero denotes the primer.
    window: Option<u32>,
    /// Duration of one timestamp unit in nanoseconds.
    scale: u64,
    /// Initial delay subtracted from every block timestamp.
    delay: u32,
    /// Delay still to trim from decoder output.
    skip: u32,
    /// Next raw timestamp implied by exact packet durations.
    expected: Option<i128>,
    /// Absolute position of the next retained frame.
    audible: u64,
    /// Initial absolute frame when starting from a later cluster without its previous packet.
    origin: Option<u64>,
}

/// Keep the clock independent of the number of packets in a block.
impl Clock {
    /// Initialize the one-time skip from the selected track.
    pub(super) fn new(
        scale: u64,
        delay: u32,
        codec: &Codec,
    ) -> Self {
        // Most Matroska files use 1 ms ticks. For 48 kHz, this leaves a single
        // multiply per packet and keeps wide division off the playback path.
        let rate = codec.rate();
        let scaled = u128::from(rate) * u128::from(scale);
        let exact_step = if scaled.is_multiple_of(NANOS) {
            u32::try_from(scaled / NANOS).unwrap_or(0)
        } else {
            0
        };
        return Self {
            rate,
            exact_step,
            quantum: codec.quantum(),
            window: matches!(codec, Codec::Vorbis(_)).then_some(0),
            scale,
            delay,
            skip: delay,
            expected: None,
            audible: 0,
            origin: None,
        };
    }

    /// CodecDelay still shifts presentation times,
    /// but a later cluster has no pre-skip.
    pub(super) fn at_cluster(
        scale: u64,
        delay: u32,
        origin: u64,
        codec: &Codec,
    ) -> Self {
        return Self {
            skip: 0,
            origin: Some(origin),
            ..Self::new(scale, delay, codec)
        };
    }

    /// Absolute frame after all packets of the most recently parsed block.
    pub(super) fn end(&self) -> u64 {
        return self.audible;
    }

    /// Resolve a block's signed timestamp,
    /// preserving genuine gaps between clusters.
    fn anchor(
        &mut self,
        ticks: i128,
    ) -> io::Result<i128> {
        let (mut measured, tick) = if self.exact_step != 0 {
            // ticks is the sum of an unsigned 64-bit and a signed 16-bit value.
            (
                ticks * i128::from(self.exact_step),
                u128::from(self.exact_step),
            )
        } else {
            (
                position(ticks, self.scale, self.rate)?,
                (u128::from(self.scale) * u128::from(self.rate)).div_ceil(NANOS),
            )
        };
        if let Some(start) = self.origin.take()
            && self.quantum != 0
        {
            // Opus packets contain multiples of 2.5 ms. AAC and fixed FLAC have a known block length.
            // Restore the sample grid only when a single tick can explain the rounding
            // and that tick is small enough to identify one unique grid point.
            let quantum = i128::from(self.quantum);
            let delta = measured - i128::from(start);
            let rounded = (delta + quantum / 2).div_euclid(quantum) * quantum;
            if tick < quantum as u128 / 2 && delta.abs_diff(rounded) <= tick {
                measured = i128::from(start) + rounded;
            }
        }
        if let Some(predicted) = self.expected {
            // Neighboring rounded timestamps can disagree by one whole tick.
            // Keep the exact decoded clock in that case, avoiding cumulative rounding drift.
            if predicted.abs_diff(measured) <= tick {
                return Ok(predicted);
            }
            if measured < predicted {
                return Err(invalid("Matroska audio block timestamps overlap"));
            }
        }
        let start = measured - i128::from(self.delay) + i128::from(self.skip);
        self.audible = u64::try_from(start.max(0)).map_err(|_| {
            return invalid("Matroska timestamp exceeds the frame counter");
        })?;
        return Ok(measured);
    }

    /// Apply the encoder delay once,
    /// then distribute block padding and positions.
    pub(super) fn stamp(
        &mut self,
        cluster: u64,
        relative: i16,
        padding_ns: i64,
        packets: &mut [Packet],
    ) -> io::Result<()> {
        let mut raw = self.anchor(i128::from(cluster) + i128::from(relative))?;
        for packet in packets.iter_mut() {
            // The first Vorbis packet primes the overlap without producing samples.
            // Account for its declared delay once. Later windows meet at their centers.
            if let Some(previous) = self.window {
                let current = packet.decoded_frames;
                self.window = Some(current);
                packet.decoded_frames = if previous == 0 {
                    self.skip
                } else {
                    (previous + current) / 4
                };
            }
            // A packet before time zero is still decoded to establish decoder state.
            let before_zero =
                (i128::from(self.delay) - raw).clamp(0, i128::from(packet.decoded_frames));
            let skip = self.skip.min(packet.decoded_frames);
            packet.trim_start = skip.max(before_zero as u32);
            self.skip -= skip;
            raw += i128::from(packet.decoded_frames);
        }
        if padding_ns != 0 {
            trim(packets, padding_ns, self.rate)?;
        }
        for packet in packets {
            packet.start_frame = self.audible;
            let kept = packet.decoded_frames - packet.trim_start - packet.trim_end;
            self.audible = self.audible.checked_add(u64::from(kept)).ok_or_else(|| {
                return invalid("Matroska audio frame position overflow");
            })?;
        }
        self.expected = Some(raw);
        return Ok(());
    }

    /// A cut-off stream must not appear to have completed its initial delay.
    pub(super) fn finish(&self) -> io::Result<()> {
        if self.skip != 0 || self.expected.is_none() {
            return Err(invalid(
                "Matroska audio ends before the selected stream starts",
            ));
        }
        return Ok(());
    }
}
