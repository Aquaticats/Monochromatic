//! What:
//!     Extends the MP4 presentation clock as each ISO track fragment becomes readable.
//!     A fragment is one `moof` box and its media bytes in the following `mdat` box,
//!     and its `trun` rows carry packet durations in media ticks.
//!     Times are accumulated in the media time base,
//!     including when the output rate differs from the encoded clock (HE-AAC).
//! Why:
//!     A fragmented song arrives piece by piece,
//!     so the clock must grow only after a whole fragment passes its checks.
//!     A rejected fragment leaves the previous timing cursor untouched.
//!     ISO/IEC 14496-12 sections 8.8.7 and 8.8.8 describe the track fragment header and track run boxes,
//!     and the W3C ISO BMFF byte stream format describes the media segments.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Clock {
//!   ticks(): bigint { /* sum of run ticks so far */ }
//!   extend(times: Array<[number, number]>): void { /* validate then append */ }
//!   advertised(ticks: bigint, rate: number): bigint | undefined { /* display only */ }
//! }
//! ```

/// What:
///     `super` names the parent `mp4_clock` module.
///     From it this file imports the clock type `Clock`,
///     the time-to-sample row type `Run`,
///     the two error constructors `invalid` and `rescale`,
///     where `invalid` builds an `InvalidData` error and `rescale` converts a count between rates.
/// Why:
///     Fragment timing updates the same clock runs the progressive reader builds,
///     and reuses the same rescaling and error classification.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Clock, Run, invalid, rescale } from './mp4_clock.ts';
/// ```
use super::{
    Clock,
    Run,
    invalid,
    rescale,
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io::Result` is `Result` with an `io::Error` failure and `io::Error` is the error type;
///     its sibling `String` would hold only a message and lose the error category.
/// Why:
///     Every timing failure is reported through the same error type the playback layer reads,
///     so a malformed fragment and a device failure share one return channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: the function throws an Error.
/// function extend(times: Array<[number, number]>): void { /* throws */ }
/// ```
use std::io;

/// Fragment clock extension methods.
/// The `Clock` fields come from the parent module and hold the indexed runs and rates.
impl Clock {
    /// Decode time immediately following the last fully indexed packet.
    /// Packet count and tick delta are `u32` values,
    /// so multiplying them fits `u64`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ticks(): bigint {
    ///   const last = this.runs.at(-1);
    ///   return last === undefined ? 0n : last.tick + BigInt(this.count - last.packet) * BigInt(last.delta);
    /// }
    /// ```
    pub(crate) fn ticks(&self) -> u64 {
        // `last` borrows the final run, or `None` when no table row has been added yet.
        let Some(last) = self.runs.last() else {
            // `0` is the tail expression: a clock with no rows has zero elapsed ticks.
            return 0;
        };
        // Add the packets since the run started, each lasting `last.delta` media ticks.
        return last.tick + u64::from(self.count - last.packet) * u64::from(last.delta);
    }

    /// What:
    ///     Append run-length encoded durations atomically.
    ///     `times` is a borrowed slice of `(length, delta)` pairs:
    ///     `length` is how many packets share a duration and `delta` is that duration in media ticks.
    ///     A slice `&[(u32, u32)]` lends the pairs without copying;
    ///     its siblings `Vec<(u32, u32)>` own them and `[(u32, u32); N]` fixes the count at compile time.
    /// Why:
    ///     A cancelled or rejected fragment must never advance the timing cursor
    ///     while the corresponding byte offsets remain unavailable.
    ///     The function first validates every row and computes the new total,
    ///     then reserves memory,
    ///     and only then mutates `self`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// extend(times: Array<[number, number]>): void {
    ///   // validate all rows, compute total, then append runs and update count
    /// }
    /// ```
    pub(crate) fn extend(
        &mut self,
        times: &[(u32, u32)],
    ) -> io::Result<()> {
        // Work on copies so a later validation failure leaves the live clock unchanged.
        let mut count = self.count;
        let mut tick = self.ticks();
        for &(length, delta) in times {
            if length == 0 || delta == 0 {
                return Err(invalid("empty MP4 fragment timing run"));
            }
            // `checked_add` returns `None` instead of wrapping when the total exceeds `u32`.
            let Some(added) = count.checked_add(length) else {
                return Err(invalid("MP4 fragment sample count overflow"));
            };
            count = added;
            tick += u64::from(length) * u64::from(delta);
        }
        // Convert the new total from media ticks to output frames before touching the table.
        let total = rescale(tick, self.media_rate, self.output_rate)?;
        // `try_reserve` reports allocation failure as an error rather than aborting the process.
        self.runs
            .try_reserve(times.len())
            .map_err(io::Error::other)?;
        let mut from = self.ticks();
        for &(length, delta) in times {
            // Start a new run when the duration differs from the previous run's duration.
            let starts_run = match self.runs.last() {
                Some(last) => last.delta != delta,
                None => true,
            };
            if starts_run {
                // `Run` records where this equal-duration run begins in packets and media ticks.
                self.runs.push(Run {
                    packet: self.count,
                    tick: from,
                    delta,
                });
            }
            self.count += length;
            from += u64::from(length) * u64::from(delta);
        }
        // The edit limit may be shorter than the media total; never advertise beyond either.
        self.audible.end = self.limit.min(total);
        // `Ok(())` is the success value with no payload: every fragment row was accepted.
        return Ok(());
    }

    /// Apply the same edit and pre-skip to an optional advertised duration.
    /// This value is for display only.
    /// Packet decoding always uses the index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// advertised(ticks: bigint, rate: number): bigint | undefined {
    ///   if (ticks === 0n || rate === 0) return undefined;
    ///   const end = Math.min((ticks * BigInt(this.outputRate)) / BigInt(rate), this.limit);
    ///   const frames = end - this.audible.start;
    ///   return frames > 0n ? frames : undefined;
    /// }
    /// ```
    pub(crate) fn advertised(
        &self,
        ticks: u64,
        rate: u32,
    ) -> io::Result<Option<u64>> {
        // A missing duration or timescale is unknown, not an error.
        if ticks == 0 || rate == 0 {
            return Ok(None);
        }
        // `min` clamps the declared duration to the edit's highest allowed frame boundary.
        let end = rescale(ticks, rate, self.output_rate)?.min(self.limit);
        // A start after the declared end leaves nothing to play.
        let Some(frames) = end.checked_sub(self.audible.start) else {
            return Ok(None);
        };
        // Zero audible frames is displayed as no estimate rather than a zero-length song.
        if frames == 0 {
            return Ok(None);
        }
        // `Some(frames)` wraps the positive estimate in the present `Option` variant.
        return Ok(Some(frames));
    }
}
