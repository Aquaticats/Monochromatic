// SPDX-License-Identifier: LGPL-3.0-or-later
//! Resolve RFC 9559 section 11 block timestamps against exact decoder frame intervals.
//! Adapted from FFmpeg n9.1 libavformat/matroskadec.c matroska_parse_block,
//! copyright 2003 to 2008 The FFmpeg Project,
//! LGPL 2.1 or later.

/// The packet clock retains the previous window and the initial presentation offset.
use super::{
    Clock,
    NANOS,
    invalid,
    position,
};
/// Malformed positions fail before they can offset an unrelated frame.
use std::io;

impl Clock {
    /// Restore a known sample grid after jumping to a cluster with rounded timestamps.
    /// For Vorbis the first packet only primes synthesis.
    /// The first packet with audible output must also be placed on the grid.
    fn snap_to_grid(
        &mut self,
        measured: i128,
        tick: u128,
    ) -> i128 {
        let Some(start) = self.origin else {
            return measured;
        };
        if self.window != Some(0) {
            self.origin = None;
        }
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
        let rounded = (delta + quantum / 2).div_euclid(quantum) * quantum;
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

    /// Vorbis I section 4.3.8 requires every adjacent pair of windows in decoding order.
    /// Some muxers round the first half-window to ticks before adding all later timestamps.
    /// Detect that interval only once and never count it as audible silence.
    fn reconcile_vorbis(
        &mut self,
        ticks: i128,
        measured: i128,
        predicted: i128,
        tick: u128,
    ) -> Option<i128> {
        let previous = self.window?;
        if measured < predicted && ticks >= self.last_tick {
            return Some(predicted);
        }
        if self.probe_primer
            && let Ok(lead) = u32::try_from(measured - predicted)
            && u128::from(lead.abs_diff(previous / 2)) <= tick
        {
            self.delay = lead;
            return Some(measured);
        }
        return None;
    }

    /// Resolve a signed timestamp while preserving actual gaps between clusters.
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
        let Ok(audible) = u64::try_from(start.max(0)) else {
            return Err(invalid("Matroska timestamp exceeds the frame counter"));
        };
        self.audible = audible;
        return Ok(measured);
    }
}
