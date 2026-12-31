// SPDX-License-Identifier: LGPL-3.0-or-later
//! Timestamp and trim Matroska Opus blocks in 48 kHz frames.
//! Based on FFmpeg n9.1 libavformat/matroskadec.c matroska_parse_frame and
//! matroska_parse_block,
//! copyright 2003 to 2008 The FFmpeg Project,
//! LGPL 2.1 or later.
//! RFC 9559 sections 10.3.5 and 11 define contiguous laces and the block clock.

/// A timestamp overflow is an input error,
/// just like a malformed element.
use std::io;

/// A bad timestamp must not wrap around to a different playback position.
use super::elements::invalid;
/// Share the Opus packet and clock units with Ogg playback.
use crate::ogg::Packet;
/// Opus decodes to 48 kHz independently of the encoder's input sample rate.
use crate::opus::RATE;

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
pub(super) fn frames(nanos: u64) -> io::Result<u32> {
    let samples = (u128::from(nanos) * u128::from(RATE) + NANOS / 2) / NANOS;
    return u32::try_from(samples).map_err(|_| {
        return invalid("Matroska Opus trim exceeds the frame counter");
    });
}

/// Convert signed ticks to a frame position without a floating-point intermediate.
pub(super) fn position(
    ticks: i128,
    scale: u64,
) -> io::Result<i128> {
    // RFC 9559's default millisecond tick maps to an exact number of
    // frames. Ticks here are a u64 plus a signed i16, so the product fits.
    const TICKS_PER_SECOND: u128 = 1_000;
    if u128::from(scale) == NANOS / TICKS_PER_SECOND {
        return ticks
            .checked_mul(i128::from(RATE) / TICKS_PER_SECOND as i128)
            .ok_or_else(|| return invalid("Matroska timestamp exceeds the Opus clock"));
    }
    let scaled_rate = u128::from(scale) * u128::from(RATE);
    let Some(numerator) = ticks.unsigned_abs().checked_mul(scaled_rate) else {
        return Err(invalid("Matroska timestamp exceeds the Opus clock"));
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
) -> io::Result<()> {
    let mut left = frames(padding_ns.unsigned_abs())?;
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
///     Packet duration comes from Opus itself.
///     Millisecond container ticks cannot
///     exactly describe adjacent 2.5 ms packets or the 6.5 ms encoder delay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Clock = { scale: bigint, delay: number, skip: number, expected?: bigint, audible: bigint };
/// ```
#[derive(Clone, Copy)]
pub(super) struct Clock {
    /// Duration of one timestamp unit in nanoseconds.
    scale: u64,
    /// Initial delay subtracted from every block timestamp.
    delay: u32,
    /// Delay still to trim from decoder output.
    skip: u32,
    /// Next raw timestamp implied by exact Opus packet durations.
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
    ) -> Self {
        return Self {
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
    ) -> Self {
        return Self {
            skip: 0,
            origin: Some(origin),
            ..Self::new(scale, delay)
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
        let mut measured = position(ticks, self.scale)?;
        let tick = (u128::from(self.scale) * u128::from(RATE)).div_ceil(NANOS);
        if let Some(start) = self.origin.take() {
            // Each Opus packet contains a multiple of 2.5 ms (RFC 6716 section 3.1).
            // Restore the sample grid only when a single tick can explain the rounding
            // and that tick is small enough to identify one unique grid point.
            const QUANTUM: i128 = RATE as i128 / 400;
            let delta = measured - i128::from(start);
            let rounded = (delta + QUANTUM / 2).div_euclid(QUANTUM) * QUANTUM;
            if tick < QUANTUM as u128 / 2 && delta.abs_diff(rounded) <= tick {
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
                return Err(invalid("Matroska Opus block timestamps overlap"));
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
            // A packet before time zero is still decoded to establish decoder state.
            let before_zero =
                (i128::from(self.delay) - raw).clamp(0, i128::from(packet.decoded_frames));
            let skip = self.skip.min(packet.decoded_frames);
            packet.trim_start = skip.max(before_zero as u32);
            self.skip -= skip;
            raw += i128::from(packet.decoded_frames);
        }
        trim(packets, padding_ns)?;
        for packet in packets {
            packet.start_frame = self.audible;
            let kept = packet.decoded_frames - packet.trim_start - packet.trim_end;
            self.audible = self.audible.checked_add(u64::from(kept)).ok_or_else(|| {
                return invalid("Matroska Opus frame position overflow");
            })?;
        }
        self.expected = Some(raw);
        return Ok(());
    }

    /// A cut-off stream must not appear to have completed its initial delay.
    pub(super) fn finish(&self) -> io::Result<()> {
        if self.skip != 0 || self.expected.is_none() {
            return Err(invalid("Matroska audio ends before the Opus stream starts"));
        }
        return Ok(());
    }
}
