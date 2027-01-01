// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Timestamp and trim Matroska audio in frames at each codec's output rate.
//!     CodecDelay and DiscardPadding arrive in nanoseconds,
//!     while segment timestamps use the Segment's TimestampScale in nanoseconds per tick.
//! Why:
//!     The player counts output sample frames,
//!     so an encoder delay,
//!     a final padding trim and a block timestamp must all be converted
//!     to exact frame positions before the player can decode or seek.
//!     Based on FFmpeg n9.1 `libavformat/matroskadec.c` `matroska_parse_frame` and `matroska_parse_block`,
//!     copyright 2003 to 2008 The FFmpeg Project,
//!     LGPL 2.1 or later.
//!     RFC 9559 sections 10.3.5 and 11 define contiguous laces and the block clock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function frames(nanos: bigint, rate: number): number;
//! export function position(ticks: bigint, scale: bigint, rate: number): bigint;
//! export class Clock {
//!   stamp(cluster: bigint, relative: number, paddingNs: bigint, packets: Packet[]): void;
//! }
//! ```

/// What:
///     The `anchor` sibling module resolves a block timestamp against the codec's frame grid.
/// Why:
///     Resolving start positions before assigning packet frames is a separate step,
///     and keeping it in one sibling file keeps timestamp rounding and cluster-jump recovery together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { snapToGrid, reconcileVorbis, anchor } from './matroska_anchor.ts';
/// ```
#[path = "matroska_anchor.rs"]
mod anchor;

/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` supplies `io::Result` and `io::Error` for every timestamp conversion failure.
/// Why:
///     A timestamp overflow is an input error,
///     just like a malformed element,
///     and the packet loop returns it through the same error channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: the conversion functions throw an Error.
/// ```
use std::io;

/// What:
///     `super::codec::Codec` is the validated codec whose rate and frame spacing the clock reads.
/// Why:
///     Each codec converts nanoseconds to its own output rate and exposes its sample spacing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Codec } from './matroska_codec.ts';
/// ```
use super::codec::Codec;
/// What:
///     `super::elements::invalid` builds an `InvalidData` error for a bad timestamp or surplus trim.
/// Why:
///     A bad timestamp must not wrap around to a different playback position;
///     failing loudly lets the caller stop the track instead of seeking to a wrong time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { invalid } from './matroska_elements.ts';
/// ```
use super::elements::invalid;
/// What:
///     `crate::ogg::Packet` is the shared compressed-packet record with bytes,
///     frame count,
///     absolute start frame and both trim counts,
///     reused by Ogg and Matroska.
/// Why:
///     The clock stamps the same packet type the player's decoders consume,
///     so no second timing record has to be copied before playback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Packet } from '../ogg.ts';
/// ```
use crate::ogg::Packet;

/// What:
///     `NANOS` is the number of nanoseconds in one second.
///     `u128` is an unsigned 128-bit integer;
///     its siblings `u64` and `i64` could overflow when multiplied by a large sample rate,
///     while `u32` cannot even hold one billion times a typical rate.
/// Why:
///     CodecDelay and DiscardPadding are in nanoseconds regardless of TimestampScale,
///     so conversions multiply in a wide integer before dividing by this constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NANOS = 1_000_000_000n;
/// ```
const NANOS: u128 = 1_000_000_000;

/// What:
///     `frames` converts a nanosecond duration into output frames at `rate` frames per second,
///     multiplying before dividing and rounding to nearest.
///     `nanos` is the unsigned nanosecond count,
///     `rate` is the output sample rate,
///     and the returned `u32` is a frame count.
/// Why:
///     The two trims can be shorter than one segment tick,
///     and rounding to ticks first would lose samples,
///     especially on 2.5 ms Opus packets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function frames(nanos: bigint, rate: number): number {
///   const samples = (nanos * BigInt(rate) + 500_000_000n) / 1_000_000_000n;
///   if (samples > 0xffffffffn) throw invalid('Matroska audio trim exceeds the frame counter');
///   return Number(samples);
/// }
/// ```
pub(super) fn frames(
    nanos: u64,
    rate: u32,
) -> io::Result<u32> {
    // Add half a second's nanoseconds in rate units so the integer division rounds to nearest.
    let samples = (u128::from(nanos) * u128::from(rate) + NANOS / 2) / NANOS;
    let Ok(frames) = u32::try_from(samples) else {
        return Err(invalid("Matroska audio trim exceeds the frame counter"));
    };
    return Ok(frames);
}

/// What:
///     `position` converts signed segment ticks to a frame position without a floating-point intermediate.
///     `ticks` may be negative because a block offset is signed,
///     `scale` is nanoseconds per tick and `rate` is output frames per second.
///     `i128` is the signed 128-bit result so negative cluster offsets stay representable;
///     its siblings `i64` and `i32` could overflow on high rates,
///     and `u64` is unsigned.
/// Why:
///     The common millisecond tick is exact at 48 kHz but not at 44.1 or 22.05 kHz,
///     and rounding the scaled value in integer arithmetic keeps packet positions reproducible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function position(ticks: bigint, scale: bigint, rate: number): bigint {
///   // fast path for scale === 1_000_000n and rate divisible by 1000
///   const numerator = abs(ticks) * scale * BigInt(rate);
///   const rounded = numerator / 1_000_000_000n + (numerator % 1_000_000_000n >= 500_000_000n ? 1n : 0n);
///   return sign(ticks) * rounded;
/// }
/// ```
pub(super) fn position(
    ticks: i128,
    scale: u64,
    rate: u32,
) -> io::Result<i128> {
    /// What:
    ///     `TICKS_PER_SECOND` is the count of millisecond ticks in one second, 1000.
    ///     `u128` matches the arithmetic converted from `scale` and `rate`;
    ///     `u32` would also hold the value,
    ///     and `u128` avoids casts on every comparison.
    /// Why:
    ///     The fast path detects an exact millisecond scale and a rate divisible by this count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const TICKS_PER_SECOND = 1000n;
    /// ```
    const TICKS_PER_SECOND: u128 = 1_000;
    // The common millisecond tick is exact at 48 kHz but not at 44.1 or 22.05 kHz.
    if u128::from(scale) == NANOS / TICKS_PER_SECOND && rate.is_multiple_of(TICKS_PER_SECOND as u32)
    {
        let Some(step) = ticks.checked_mul(i128::from(rate) / TICKS_PER_SECOND as i128) else {
            return Err(invalid("Matroska timestamp exceeds the sample clock"));
        };
        return Ok(step);
    }
    let scaled_rate = u128::from(scale) * u128::from(rate);
    // `unsigned_abs` gives the magnitude of a signed tick count before the wide multiply.
    let Some(numerator) = ticks.unsigned_abs().checked_mul(scaled_rate) else {
        return Err(invalid("Matroska timestamp exceeds the sample clock"));
    };
    let whole = numerator / NANOS;
    // Round up when the remainder is at least half a second's nanoseconds.
    let rounded = whole + u128::from(numerator % NANOS >= NANOS / 2);
    // Division by a billion leaves enough room for the sign in i128.
    return Ok(rounded as i128 * ticks.signum());
}

/// What:
///     `trim` removes `padding_ns` nanoseconds of DiscardPadding from a block's decoded packets.
///     Positive padding trims the end,
///     last packet first;
///     negative padding trims the beginning after pre-skip.
///     `packets: &mut [Packet]` is a mutable borrowed slice of the block's packets,
///     and `rate` converts the nanoseconds to frames.
/// Why:
///     DiscardPadding belongs to the whole block,
///     including when a trim spans several laced packets,
///     so trimming must walk packets in the order that matches the sign.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trim(packets: Packet[], paddingNs: bigint, rate: number): void {
///   let left = frames(abs(paddingNs), rate);
///   if (paddingNs > 0n) for (const p of [...packets].reverse()) { /* cut tail */ }
///   else if (paddingNs < 0n) for (const p of packets) { /* cut head */ }
///   if (left !== 0) throw invalid('Matroska DiscardPadding exceeds the block');
/// }
/// ```
fn trim(
    packets: &mut [Packet],
    padding_ns: i64,
    rate: u32,
) -> io::Result<()> {
    // `unsigned_abs` turns the signed nanosecond padding into a positive count before conversion.
    let mut left = frames(padding_ns.unsigned_abs(), rate)?;
    if padding_ns > 0 {
        // A positive value removes the end of the block, last packet first.
        for packet in packets.iter_mut().rev() {
            // A packet can contribute at most the frames not already trimmed off its start.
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
///     `Clock` tracks both the encoded timeline and the first retained frame of the next packet.
///     It holds the track rate,
///     its frame spacing and the accumulated skip,
///     delay and audible position.
///     `#[derive(Clone, Copy)]` lets a save point restore all fields as one value.
/// Why:
///     Packet duration comes from the selected decoder,
///     and millisecond container ticks cannot exactly describe adjacent 2.5 ms packets or a 6.5 ms encoder delay.
///     Keeping the predicted raw end beside the audible position lets rounding stay invisible and real gaps stay visible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Clock = {
///   rate: number; exactStep: number; quantum: number; window?: number; probePrimer: boolean;
///   lastTick: bigint; scale: bigint; delay: number; skip: number;
///   expected?: bigint; audible: bigint; origin?: bigint;
/// };
/// ```
#[derive(Clone, Copy)]
pub(super) struct Clock {
    /// Frames per second of the decoded track.
    /// `u32` matches the player's sample rate type;
    /// its siblings `u64` and `usize` are wider,
    /// and `u16` would truncate 96 kHz output.
    rate: u32,
    /// Integer frames per tick,
    /// or zero for a fractional tick.
    /// `u32` holds a per-tick frame count;
    /// `u64` would need overflow care on every multiply.
    exact_step: u32,
    /// Nonzero when all complete blocks contain multiples of this many frames.
    /// `u32` matches packet frame counts;
    /// `usize` varies by platform.
    quantum: u32,
    /// For Vorbis,
    /// remembers the previous window;
    /// zero denotes the primer.
    /// `Option<u32>` is `number | undefined`;
    /// its sibling `u32` with zero would also work,
    /// but None distinguishes non-Vorbis codecs from a Vorbis primer.
    window: Option<u32>,
    /// Only a separate opening Vorbis packet can imply undeclared lead time.
    probe_primer: bool,
    /// Distinguish repeated or closely spaced Vorbis timestamps from backward jumps.
    last_tick: i128,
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

/// What:
///     The `impl Clock` block creates the packet clock and advances it one block at a time.
/// Why:
///     The clock stays independent of the number of packets in a block,
///     so both single-packet and laced blocks use the same stamp loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Clock
/// ```
impl Clock {
    /// What:
    ///     `new` initializes the one-time skip from the selected track's scale,
    ///     delay and codec.
    ///     `scale` is nanoseconds per segment tick,
    ///     `delay` is CodecDelay in output frames,
    ///     and `codec` supplies the output rate and sample spacing.
    /// Why:
    ///     Most Matroska files use 1 ms ticks;
    ///     at 48 kHz that leaves one multiply per packet
    ///     and keeps the wide integer division off the playback path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(scale: bigint, delay: number, codec: Codec): Clock { /* fill fields */ }
    /// ```
    pub(super) fn new(
        scale: u64,
        delay: u32,
        codec: &Codec,
    ) -> Self {
        // Most Matroska files use 1 ms ticks. For 48 kHz, this leaves a single
        // multiply per packet and keeps wide division off the playback path.
        let rate = codec.rate();
        let scaled = u128::from(rate) * u128::from(scale);
        // A tick that is a whole number of frames takes the exact-step fast path.
        let exact_step = if scaled.is_multiple_of(NANOS) {
            // `unwrap_or(0)` falls back to the fractional path if the per-tick count exceeds u32.
            u32::try_from(scaled / NANOS).unwrap_or(0)
        } else {
            0
        };
        return Self {
            rate,
            exact_step,
            quantum: codec.quantum(),
            probe_primer: false,
            last_tick: 0,
            // `then_some(0)` gives Vorbis a primer window and gives other codecs `None`.
            window: matches!(codec, Codec::Vorbis(_)).then_some(0),
            scale,
            delay,
            skip: delay,
            expected: None,
            audible: 0,
            origin: None,
        };
    }

    /// What:
    ///     `at_cluster` builds a clock for a later cluster reached without its previous packet.
    ///     `origin` is the absolute frame position from the seek index,
    ///     while `scale`,
    ///     `delay` and `codec` match the initial clock.
    /// Why:
    ///     CodecDelay still shifts presentation times,
    ///     but a later cluster has no pre-skip left to trim from decoder output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static atCluster(scale: bigint, delay: number, origin: bigint, codec: Codec): Clock {
    ///   return { ...Clock.new(scale, delay, codec), skip: 0, origin };
    /// }
    /// ```
    pub(super) fn at_cluster(
        scale: u64,
        delay: u32,
        origin: u64,
        codec: &Codec,
    ) -> Self {
        return Self {
            skip: 0,
            origin: Some(origin),
            // `..Self::new(...)` copies the remaining fields from a fresh initial clock.
            ..Self::new(scale, delay, codec)
        };
    }

    /// Absolute frame after all packets of the most recently parsed block.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// end(): bigint { return this.audible; }
    /// ```
    pub(super) fn end(&self) -> u64 {
        return self.audible;
    }

    /// What:
    ///     `presentation_delay` returns the implicit Vorbis primer delay in output frames.
    ///     The seek index needs the same offset as the initial playback clock.
    /// Why:
    ///     A Vorbis primer changes presentation times without removing PCM,
    ///     and the seek index must subtract the same value the playback clock used.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// presentationDelay(): number { return this.delay; }
    /// ```
    pub(super) fn presentation_delay(&self) -> u32 {
        return self.delay;
    }

    /// What:
    ///     `stamp` resolves one block's timestamp,
    ///     applies encoder delay once,
    ///     distributes block padding and assigns each packet's start and trim counts.
    ///     `cluster` is the absolute cluster timestamp in segment ticks,
    ///     `relative` is the signed block offset,
    ///     and `padding_ns` is DiscardPadding in nanoseconds.
    /// Why:
    ///     Applying the delay and trimming the first block only once keeps every later packet aligned,
    ///     even when the first MuxEd block is partly or completely discarded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stamp(cluster: bigint, relative: number, paddingNs: bigint, packets: Packet[]): void {
    ///   let raw = this.anchor(BigInt(cluster) + BigInt(relative));
    ///   for (const packet of packets) { /* Vorbis windows, pre-skip and timestamps */ }
    ///   if (paddingNs !== 0n) trim(packets, paddingNs, this.rate);
    ///   this.expected = raw;
    /// }
    /// ```
    pub(super) fn stamp(
        &mut self,
        cluster: u64,
        relative: i16,
        padding_ns: i64,
        packets: &mut [Packet],
    ) -> io::Result<()> {
        // Add the signed block offset to the unsigned cluster timestamp in a wide signed type.
        let ticks = i128::from(cluster) + i128::from(relative);
        let mut raw = self.anchor(ticks)?;
        if let Some(previous) = self.window {
            // A single opening Vorbis packet with no origin and no delay may imply the primer interval.
            self.probe_primer =
                previous == 0 && self.origin.is_none() && self.delay == 0 && packets.len() == 1;
            self.last_tick = ticks;
        }
        for packet in packets.iter_mut() {
            // The first Vorbis packet primes the overlap without producing samples.
            // Account for its declared delay once. Later windows meet at their centers.
            if let Some(previous) = self.window {
                let current = packet.decoded_frames;
                self.window = Some(current);
                // The overlap of two windows is a quarter of their sum in Vorbis frames.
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
            // The trim start is the later of the remaining pre-skip and the pre-zero part of the track.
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
            // `checked_add` rejects a frame position that overflows the unsigned 64-bit counter.
            let Some(audible) = self.audible.checked_add(u64::from(kept)) else {
                return Err(invalid("Matroska audio frame position overflow"));
            };
            self.audible = audible;
        }
        self.expected = Some(raw);
        return Ok(());
    }

    /// What:
    ///     `finish` verifies that the stream ended at or after its initial delay began.
    /// Why:
    ///     A cut-off stream must not appear to have completed its initial delay,
    ///     so a short file that ends inside the discarded lead-in returns malformed input.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finish(): void {
    ///   if (this.skip !== 0 || this.expected === undefined) throw invalid('Matroska audio ends before the selected stream starts');
    /// }
    /// ```
    pub(super) fn finish(&self) -> io::Result<()> {
        if self.skip != 0 || self.expected.is_none() {
            return Err(invalid(
                "Matroska audio ends before the selected stream starts",
            ));
        }
        return Ok(());
    }
}
