// SPDX-License-Identifier: LGPL-3.0-or-later
//! Timestamp and trim Matroska Opus blocks in 48 kHz frames.
//! Based on FFmpeg n9.1 libavformat/matroskadec.c matroska_parse_frame and
//! matroska_parse_block,
//! copyright 2003 to 2008 The FFmpeg Project,
//! LGPL 2.1 or later.
//! RFC 9559 sections 10.3.5 and 11 define contiguous laces and the block clock.

/// Packets stay in decoding order even when a block has no audible samples.
use std::collections::VecDeque;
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
fn position(
    ticks: i128,
    scale: u64,
) -> io::Result<i128> {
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
    packets: &mut VecDeque<Packet>,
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
        };
    }

    /// Resolve a block's signed timestamp,
    /// preserving genuine gaps between clusters.
    fn anchor(
        &mut self,
        ticks: i128,
    ) -> io::Result<i128> {
        let measured = position(ticks, self.scale)?;
        if let Some(predicted) = self.expected {
            // Neighboring rounded timestamps can disagree by one whole tick.
            // Keep the exact decoded clock in that case, avoiding cumulative rounding drift.
            let tick = (u128::from(self.scale) * u128::from(RATE)).div_ceil(NANOS);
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
        packets: &mut VecDeque<Packet>,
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
