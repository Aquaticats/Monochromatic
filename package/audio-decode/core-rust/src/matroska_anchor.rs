// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Resolve RFC 9559 section 11 block timestamps against exact decoder frame intervals.
//!     A block timestamp is a cluster time plus a signed relative value in segment ticks,
//!     while decoded audio has exact frame spacing.
//! Why:
//!     Matroska millisecond ticks can round adjacent packet times,
//!     and a cluster jump can land on a timestamp that is not exactly on the codec's frame grid.
//!     This file keeps consecutive blocks on the decoded clock and restores the grid after a jump.
//!     Adapted from FFmpeg n9.1 `libavformat/matroskadec.c` `matroska_parse_block`,
//!     copyright 2003 to 2008 The FFmpeg Project,
//!     LGPL 2.1 or later.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Clock {
//!   snapToGrid(measured: bigint, tick: bigint): bigint;
//!   reconcileVorbis(ticks: bigint, measured: bigint, predicted: bigint, tick: bigint): bigint | undefined;
//!   anchor(ticks: bigint): bigint;
//! }
//! ```

/// What:
///     `super` names the parent `matroska_timing` module.
///     It supplies `Clock` (the packet clock and its window state),
///     `NANOS` (nanoseconds per second),
///     `invalid` (the malformed-input error constructor) and `position` (the exact tick-to-frame conversion).
/// Why:
///     Timestamp anchoring needs the same clock fields and exact conversion the timing module uses,
///     so it runs as methods on that same `Clock`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Clock, NANOS, invalid, position } from './matroska_timing.ts';
/// ```
use super::{
    Clock,
    NANOS,
    invalid,
    position,
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io::Result` is `Result` with an `io::Error` failure type,
///     and `io::Error` carries the category that tells bad input from a device failure.
/// Why:
///     A timestamp that overflows the frame counter or moves backward is malformed input
///     and ends the packet read with an `InvalidData` error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: the function throws an Error.
/// ```
use std::io;

/// What:
///     The `impl Clock` block anchors one block timestamp to the decoded timeline.
///     Its methods mutate `audible`,
///     `delay`,
///     `origin` and `last_tick` as the clock advances.
/// Why:
///     Timestamp resolution depends on the previous packet's predicted end and the Vorbis window state,
///     so it must run while holding the clock mutably.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Clock
/// ```
impl Clock {
    /// What:
    ///     `snap_to_grid` moves a measured cluster-jump position onto the codec's frame grid
    ///     when the tick rounding leaves exactly one nearby grid point.
    ///     `measured` is the raw frame position from the cluster timestamp,
    ///     and `tick` is one container tick expressed in frames (rounded up).
    ///     For Vorbis the first packet only primes synthesis,
    ///     and the first packet with audible output must also be placed on the grid.
    /// Why:
    ///     A seek into a later cluster has no preceding packet to measure from,
    ///     so rounding a millisecond tick to the wrong frame would permanently shift every later packet.
    ///     This returns `measured` when the grid cannot uniquely decide the position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// snapToGrid(measured: bigint, tick: bigint): bigint {
    ///   if (this.origin === undefined) return measured;
    ///   if (this.window !== 0) this.origin = undefined;
    ///   // round relative to the grid origin and accept only when error <= tick
    /// }
    /// ```
    fn snap_to_grid(
        &mut self,
        measured: i128,
        tick: u128,
    ) -> i128 {
        // `origin` is set only after a cluster jump or at the first recorded block.
        let Some(start) = self.origin else {
            return measured;
        };
        // Snapping applies only to the first block after a cluster jump;
        // for Vorbis the origin stays through the primer until a real window arrives.
        if self.window != Some(0) {
            self.origin = None;
        }
        // A codec without a fixed packet spacing leaves the measured position untouched.
        if self.quantum == 0 {
            return measured;
        }
        // Vorbis timestamps refer to the beginning of the encoded interval.
        // The grid of audible packet centers starts after the primer.
        let base = if self.window.is_some() {
            i128::from(start) + i128::from(self.delay)
        } else {
            i128::from(start)
        };
        let quantum = i128::from(self.quantum);
        let delta = measured - base;
        // `div_euclid` keeps the quotient non-negative for negative deltas, so rounding stays symmetric.
        let rounded = (delta + quantum / 2).div_euclid(quantum) * quantum;
        // `abs_diff` returns the unsigned distance between the raw and rounded positions.
        let error = delta.abs_diff(rounded);
        // Two rounded endpoints can disagree by a tick. A Vorbis track can have
        // a finer grid. Use a half-tick interval only when the point is unique.
        if (tick < u128::from(self.quantum) / 2 && error <= tick)
            || (self.window.is_some() && tick < u128::from(self.quantum) && error * 2 <= tick)
        {
            return base + rounded;
        }
        return measured;
    }

    /// What:
    ///     `reconcile_vorbis` handles the Vorbis primer interval that some muxers declare late.
    ///     It returns a corrected frame position,
    ///     or `None` when the measured position is acceptable as-is.
    ///     `ticks` is the block's container timestamp,
    ///     `measured` is its converted frame position,
    ///     `predicted` is the position implied by earlier packets and `tick` is one tick in frames.
    /// Why:
    ///     Vorbis I section 4.3.8 requires every adjacent pair of windows in decoding order,
    ///     and some muxers round the first half-window to ticks before adding all later timestamps.
    ///     Detect that interval only once and never count it as audible silence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reconcileVorbis(ticks: bigint, measured: bigint, predicted: bigint, tick: bigint): bigint | undefined {
    ///   const previous = this.window; if (previous === undefined) return undefined;
    ///   if (measured < predicted && ticks >= this.lastTick) return predicted;
    ///   // if probePrimer and lead matches previous/2 within one tick, record delay and keep measured
    /// }
    /// ```
    fn reconcile_vorbis(
        &mut self,
        ticks: i128,
        measured: i128,
        predicted: i128,
        tick: u128,
    ) -> Option<i128> {
        // `?` returns `None` when this stream has no Vorbis window state.
        let previous = self.window?;
        // A timestamp that moves forward in ticks but behind the decoded clock keeps the decoded position.
        if measured < predicted && ticks >= self.last_tick {
            return Some(predicted);
        }
        if self.probe_primer
            && let Ok(lead) = u32::try_from(measured - predicted)
            && u128::from(lead.abs_diff(previous / 2)) <= tick
        {
            // Record the implied initial offset so later presentation times share it without trimming audio.
            self.delay = lead;
            return Some(measured);
        }
        return None;
    }

    /// What:
    ///     `anchor` resolves a signed block timestamp while preserving real gaps between clusters.
    ///     `ticks` is the signed timestamp in segment ticks,
    ///     already combining the Cluster time and the block offset.
    ///     `i128` is a signed 128-bit integer;
    ///     its siblings `i64` and `i32` can overflow on large rates
    ///     and `u64` cannot hold a negative relative block timestamp.
    /// Why:
    ///     The packet clock needs an absolute frame position for this block,
    ///     and a backward timestamp inside a stream must fail before it overwrites an earlier position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// anchor(ticks: bigint): bigint {
    ///   const raw = this.position(ticks);
    ///   const measured = this.snapToGrid(raw, tick);
    ///   if (this.expected !== undefined) { /* rounding, Vorbis, overlap checks */ }
    ///   this.audible = max(0n, measured - BigInt(this.delay) + BigInt(this.skip));
    ///   return measured;
    /// }
    /// ```
    pub(super) fn anchor(
        &mut self,
        ticks: i128,
    ) -> io::Result<i128> {
        let (raw, tick) = if self.exact_step != 0 {
            // Ticks sum an unsigned 64-bit and a signed 16-bit value.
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
        let measured = self.snap_to_grid(raw, tick);
        if let Some(predicted) = self.expected {
            // Keep the decoded clock when adjacent timestamps differ only by rounding.
            if predicted.abs_diff(measured) <= tick {
                return Ok(predicted);
            }
            if let Some(frame) = self.reconcile_vorbis(ticks, measured, predicted, tick) {
                return Ok(frame);
            }
            if measured < predicted {
                return Err(invalid("Matroska audio block timestamps overlap"));
            }
        }
        let start = measured - i128::from(self.delay) + i128::from(self.skip);
        // `max(0)` clamps a negative start before converting to the unsigned output frame type.
        let Ok(audible) = u64::try_from(start.max(0)) else {
            return Err(invalid("Matroska timestamp exceeds the frame counter"));
        };
        self.audible = audible;
        // `Ok(measured)` hands the resolved raw position to the packet loop.
        return Ok(measured);
    }
}
