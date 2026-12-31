//! Audio timing for an MP4 track with one continuous presentation.
//! QuickTime File Format,
//! Edit list atom and Time-to-sample atom,
//! and
//! ISO/IEC 14496-12 sections 8.6.1.2 and 8.6.6 describe the wire fields.
//! The player's existing Symphonia fork supplies compatibility cases for rounding
//! and for iTunes gapless tags.
//! This module has no dependency on a container library.

use std::io::{
    self,
    ErrorKind,
};
use std::ops::Range;

/// The table payloads start at the FullBox version byte,
/// after size and type.
/// Rates are in ticks per second.
/// The output rate and pre-skip refer to decoded frames.
#[derive(Clone, Copy)]
pub struct Tables<'a> {
    pub movie_rate: u32,
    pub media_rate: u32,
    pub output_rate: u32,
    pub time_to_sample: &'a [u8],
    pub edit_list: Option<&'a [u8]>,
    pub itunes_gapless: Option<&'a str>,
    pub pre_skip: u32,
}

/// Output frame numbers before removing encoder delay.
pub struct Clock {
    media_rate: u32,
    output_rate: u32,
    runs: Vec<Run>,
    count: u32,
    audible: Range<u64>,
    limit: u64,
}

/// Each row represents consecutive packets with identical spacing.
/// Never expand a file's sample count into one allocation per packet.
struct Run {
    packet: u32,
    tick: u64,
    delta: u32,
}

/// Frame positions are per channel.
/// Packet zero can have a negative timestamp
/// and be fully trimmed,
/// while still being required by the decoder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Packet {
    pub timestamp: i128,
    pub trim_start: u32,
    pub frames: u32,
    pub trim_end: u32,
}

fn invalid(reason: &'static str) -> io::Error {
    return io::Error::new(ErrorKind::InvalidData, reason);
}

fn unsupported(reason: &'static str) -> io::Error {
    return io::Error::new(ErrorKind::Unsupported, reason);
}

/// What:
/// Read only complete big-endian fields and advance the borrowed slice.
/// Why:
/// A bad entry count must not consume part of the next MP4 box.
/// In TypeScript,
/// `return cursor.take(fieldWidth)`.
fn take<const N: usize>(bytes: &mut &[u8]) -> io::Result<[u8; N]> {
    let Some((value, tail)) = bytes.split_first_chunk::<N>() else {
        return Err(invalid("truncated MP4 timing field"));
    };
    *bytes = tail;
    return Ok(*value);
}

/// Check the encoded byte count before reserving space.
/// Only version one of
/// the edit list has a different field width.
fn entries(
    bytes: &mut &[u8],
    version_one: Option<usize>,
) -> io::Result<(u8, usize)> {
    let [version, a, b, c] = take(bytes)?;
    if a | b | c != 0 {
        return Err(unsupported("unknown MP4 timing flags"));
    }
    let width = match (version, version_one) {
        (0, None) => size_of::<[u32; 2]>(),
        (0, Some(_)) => size_of::<[u32; 3]>(),
        (1, Some(wide)) => wide,
        _ => return Err(unsupported("unknown MP4 timing version")),
    };
    let count = u32::from_be_bytes(take(bytes)?) as usize;
    if count.checked_mul(width) != Some(bytes.len()) {
        return Err(invalid(
            "MP4 timing entry count differs from payload length",
        ));
    }
    return Ok((version, count));
}

/// Convert absolute boundaries.
/// Rounding each packet separately loses
/// fractional frames on every iteration when the two clocks differ.
fn rescale(
    value: u64,
    from: u32,
    to: u32,
) -> io::Result<u64> {
    if from == to {
        return Ok(value);
    }
    let output = u128::from(value) * u128::from(to) / u128::from(from);
    return match u64::try_from(output) {
        Ok(scaled) => Ok(scaled),
        Err(_) => Err(invalid("MP4 frame position overflow")),
    };
}

#[path = "mp4_edits.rs"]
mod edits;
#[path = "mp4_clock_fragments.rs"]
mod fragments;

impl Tables<'_> {
    /// What:
    /// Build a searchable index over the compressed time-to-sample runs.
    /// Why:
    /// The edit belongs to the complete media timeline,
    /// including short final packets.
    /// In TypeScript,
    /// `return { runs: prefixSums(stts), audible: editRange() }`.
    pub fn clock(self) -> io::Result<Clock> {
        return self.build(false);
    }

    /// A fragmented movie can declare the edit before any sample data.
    /// ISO base media byte stream format,
    /// initialization segments (section 3),
    /// permits an open edit with zero duration.
    pub(crate) fn build(
        self,
        fragmented: bool,
    ) -> io::Result<Clock> {
        if self.movie_rate == 0 || self.media_rate == 0 || self.output_rate == 0 {
            return Err(invalid("zero MP4 clock rate"));
        }
        let mut bytes = self.time_to_sample;
        let (_, count) = entries(&mut bytes, None)?;
        if count == 0 && !fragmented {
            return Err(unsupported("MP4 track has no progressive sample times"));
        }
        let mut runs = Vec::new();
        runs.try_reserve_exact(count).map_err(io::Error::other)?;
        let mut packet = 0_u32;
        let mut tick = 0_u64;
        for _ in 0..count {
            let length = u32::from_be_bytes(take(&mut bytes)?);
            let delta = u32::from_be_bytes(take(&mut bytes)?);
            if length == 0 || delta == 0 {
                return Err(unsupported("empty MP4 audio timing run"));
            }
            runs.push(Run {
                packet,
                tick,
                delta,
            });
            let Some(next_packet) = packet.checked_add(length) else {
                return Err(invalid("MP4 sample count overflow"));
            };
            packet = next_packet;
            // Both the cumulative packet count and the largest delta fit u32.
            tick += u64::from(length) * u64::from(delta);
        }
        let total = rescale(tick, self.media_rate, self.output_rate)?;
        let mut audible = self.presentation(if fragmented { u64::MAX } else { total })?;
        // An Opus dOps pre-skip and an edit can describe the same initial delay.
        audible.start = audible.start.max(u64::from(self.pre_skip));
        if audible.start >= audible.end {
            return Err(unsupported("no audible frames in MP4 presentation"));
        }
        let limit = audible.end;
        audible.end = limit.min(total);
        return Ok(Clock {
            media_rate: self.media_rate,
            output_rate: self.output_rate,
            runs,
            count: packet,
            audible,
            limit,
        });
    }
}

impl Clock {
    /// Check that each table entry represents one decoder frame before
    /// using the packet length to size the MPEG bit reservoir.
    pub(crate) fn uniform_duration(
        &self,
        frames: u64,
    ) -> bool {
        return self.media_rate == self.output_rate
            && self.runs.len() == 1
            && u64::from(self.runs[0].delta) == frames;
    }

    /// QuickTime uncompressed tracks use one media tick per interleaved frame.
    pub(crate) fn frame_clock(&self) -> bool {
        if self.media_rate != self.output_rate {
            return false;
        }
        for row in &self.runs {
            if row.delta != 1 {
                return false;
            }
        }
        return true;
    }

    /// Clip a contiguous PCM block from a validated one-tick sample table.
    pub(crate) fn pcm(
        &self,
        number: u32,
        decoded: u32,
    ) -> io::Result<Packet> {
        if decoded == 0 || decoded > self.count.saturating_sub(number) {
            return Err(invalid("PCM block beyond MP4 timing table"));
        }
        return Ok(self.clip_packet(u64::from(number), u64::from(number + decoded), decoded));
    }
    /// Total number of compressed access units,
    /// including priming and padding.
    pub fn packet_count(&self) -> u32 {
        return self.count;
    }

    /// Indexed audio in output frames.
    /// A fragmented movie can grow as
    /// the caller requests packets from later fragments.
    pub fn frames(&self) -> u64 {
        return self.audible.end.saturating_sub(self.audible.start);
    }

    /// What:
    /// Intersect a decoded packet with the selected presentation.
    /// Why:
    /// A fixed-size AAC block can decode more frames than the last stts
    /// entry promises.
    /// An ALAC packet can instead be genuinely shorter.
    /// In TypeScript,
    /// `return intersect(decoded, declared, edit)`.
    pub fn packet(
        &self,
        number: u32,
        decoded: u32,
    ) -> io::Result<Packet> {
        if number >= self.count {
            return Err(invalid("MP4 packet index outside the timing table"));
        }
        let mut low = 0;
        let mut high = self.runs.len();
        while low < high {
            let middle = low + (high - low) / 2;
            if self.runs[middle].packet <= number {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        let run = &self.runs[low - 1];
        let tick = run.tick + u64::from(number - run.packet) * u64::from(run.delta);
        let first = rescale(tick, self.media_rate, self.output_rate)?;
        let next = rescale(
            tick + u64::from(run.delta),
            self.media_rate,
            self.output_rate,
        )?;
        if next - first > u64::from(decoded)
            || (number + 1 < self.count && next - first != u64::from(decoded))
        {
            return Err(unsupported("MP4 packet length disagrees with the decoder"));
        }
        return Ok(self.clip_packet(first, next, decoded));
    }

    fn clip_packet(
        &self,
        first: u64,
        next: u64,
        decoded: u32,
    ) -> Packet {
        let start = self
            .audible
            .start
            .saturating_sub(first)
            .min(u64::from(decoded)) as u32;
        let kept = next
            .min(self.audible.end)
            .saturating_sub(first.max(self.audible.start)) as u32;
        return Packet {
            timestamp: i128::from(first) - i128::from(self.audible.start),
            trim_start: start,
            frames: kept,
            trim_end: decoded - start - kept,
        };
    }

    /// Find the packet containing a frame relative to the first audible sample.
    /// A decoder needing history seeks to an earlier frame before calling this.
    pub fn packet_at(
        &self,
        frame: u64,
    ) -> Option<u32> {
        if frame >= self.frames() {
            return None;
        }
        let absolute = self.audible.start + frame;
        // Invert floor(tick * output / media) without rounding the target twice.
        let tick = if self.media_rate == self.output_rate {
            absolute
        } else {
            let scaled = ((u128::from(absolute) + 1) * u128::from(self.media_rate) - 1)
                / u128::from(self.output_rate);
            // The target is strictly inside the selected track, whose tick
            // count fits the product of two u32 fields.
            scaled as u64
        };
        let mut low = 0;
        let mut high = self.runs.len();
        while low < high {
            let middle = low + (high - low) / 2;
            if self.runs[middle].tick <= tick {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        let run = &self.runs[low - 1];
        let within = (tick - run.tick) / u64::from(run.delta);
        return Some(run.packet + within as u32);
    }
}

#[cfg(test)]
#[path = "mp4_clock_tests.rs"]
mod tests;
