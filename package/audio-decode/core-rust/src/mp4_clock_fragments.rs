//! Extend the sample clock as each ISO track fragment becomes readable.
//! Times are accumulated in the media time base,
//! including when the output
//! rate differs from the encoded clock (HE-AAC).

use super::{
    Clock,
    Run,
    invalid,
    rescale,
};
use std::io;

impl Clock {
    /// Decode time immediately following the last fully indexed packet.
    /// Packet count and tick delta are u32,
    /// so the product always fits u64.
    pub(crate) fn ticks(&self) -> u64 {
        let Some(last) = self.runs.last() else {
            return 0;
        };
        return last.tick + u64::from(self.count - last.packet) * u64::from(last.delta);
    }

    /// What:
    /// Append run-length encoded durations atomically.
    /// Why:
    /// A cancelled or rejected fragment must never advance the timing
    /// cursor while the corresponding byte offsets remain unavailable.
    /// In TypeScript,
    /// `clock.append(validate(timingRuns))`.
    pub(crate) fn extend(
        &mut self,
        times: &[(u32, u32)],
    ) -> io::Result<()> {
        let mut count = self.count;
        let mut tick = self.ticks();
        for &(length, delta) in times {
            if length == 0 || delta == 0 {
                return Err(invalid("empty MP4 fragment timing run"));
            }
            let Some(added) = count.checked_add(length) else {
                return Err(invalid("MP4 fragment sample count overflow"));
            };
            count = added;
            tick += u64::from(length) * u64::from(delta);
        }
        let total = rescale(tick, self.media_rate, self.output_rate)?;
        self.runs
            .try_reserve(times.len())
            .map_err(io::Error::other)?;
        let mut from = self.ticks();
        for &(length, delta) in times {
            let starts_run = match self.runs.last() {
                Some(last) => last.delta != delta,
                None => true,
            };
            if starts_run {
                self.runs.push(Run {
                    packet: self.count,
                    tick: from,
                    delta,
                });
            }
            self.count += length;
            from += u64::from(length) * u64::from(delta);
        }
        self.audible.end = self.limit.min(total);
        return Ok(());
    }

    /// Apply the same edit and pre-skip to an optional advertised duration.
    /// This value is for display only.
    /// Packet decoding always uses the index.
    pub(crate) fn advertised(
        &self,
        ticks: u64,
        rate: u32,
    ) -> io::Result<Option<u64>> {
        if ticks == 0 || rate == 0 {
            return Ok(None);
        }
        let end = rescale(ticks, rate, self.output_rate)?.min(self.limit);
        let Some(frames) = end.checked_sub(self.audible.start) else {
            return Ok(None);
        };
        if frames == 0 {
            return Ok(None);
        }
        return Ok(Some(frames));
    }
}
