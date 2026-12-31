// SPDX-License-Identifier: LGPL-3.0-or-later
//! Seek using prior packet boundaries,
//! Cluster timestamps and Matroska Cues.
//! Based on FFmpeg n9.1 libavformat/matroskadec.c matroska_read_seek,
//! copyright 2003 to 2008 The FFmpeg Project,
//! LGPL 2.1 or later.
//! The player's Symphonia fork saves the old packet queue around a seek.
//! Preserve that property so failed reads do not cost the last playback position.

/// Restore all three parts of a packet's location together.
use super::{
    Clock,
    Cluster,
    Reader,
    Reading,
    cues::Cue,
    elements::invalid,
    layout::Layout,
};
/// Seek points are ordered by the first retained frame of a block.
use std::collections::BTreeMap;
/// The seek may require reading cluster headers or a new packet.
use std::io::{
    self,
    Read,
    Seek,
};

/// Count buffered SimpleBlocks without allocating compressed packets.
#[path = "matroska_duration.rs"]
mod duration;
/// Locate the closest cluster or an audio cue within it.
#[path = "matroska_seek_cluster.rs"]
mod find;

/// What:
///     A restorable point between two blocks.
/// Why:
///     A byte offset alone loses the signed block time base and whether pre-skip remains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Mark = { at: bigint, cluster: Cluster | undefined, clock: Clock };
/// ```
#[derive(Clone, Copy)]
struct Mark {
    /// Absolute input position at the element header.
    at: u64,
    /// Cluster time and bounds at that position.
    cluster: Option<Cluster>,
    /// Exact decoded and audible clocks immediately before this block.
    clock: Clock,
}

/// A lookup window fits one 128 KiB player read-ahead piece.
/// In a 15-second film the
/// largest cluster contains 300 blocks,
/// with less than 64 KiB of selected audio.
/// The budget counts bytes consumed by the parser,
/// excluding skipped video.
pub(super) const WINDOW: u64 = 128 * 1024;

/// Cues and lazily recorded packet positions.
/// Opening never reads the footer.
pub(super) struct Index {
    /// Segment body offset for resolving CueClusterPosition.
    base: u64,
    /// Unread Cues element from the SeekHead.
    cues_at: Option<u64>,
    /// Optional sorted table of cluster offsets and audio block hints.
    cues: Vec<Cue>,
    /// First Cluster body,
    /// including the untouched delay.
    first: Mark,
    /// Previously visited block offsets keyed by audible start.
    marks: BTreeMap<u64, Mark>,
    /// Adaptive spacing keeps the packet cache bounded on long tracks.
    stride: u64,
    /// Bypass tree lookups during consecutive reads between two checkpoints.
    next_mark: u64,
    /// First audible sample position in the container timeline.
    origin: Option<u64>,
    /// Nanoseconds per tick throughout this segment.
    scale: u64,
    /// Container duration in untrimmed output frames,
    /// when present.
    declared: Option<u64>,
    /// Measured duration in audible frames once the final block has been visited.
    exact: Option<u64>,
    /// Whether the held-file budget must account for video.
    pub(super) video: bool,
}

/// Collect marks as normal packet reads and explicit probes discover them.
impl Index {
    /// Set up an empty index over the header's position and clock.
    pub(super) fn new(
        layout: &Layout,
        at: u64,
        cluster: Cluster,
        clock: Clock,
    ) -> Self {
        return Self {
            base: layout.segment,
            scale: layout.scale,
            cues_at: layout.cues,
            cues: Vec::new(),
            first: Mark {
                at,
                cluster: Some(cluster),
                clock,
            },
            marks: BTreeMap::new(),
            // Keep a checkpoint per pair of ordinary 20 ms packets (16 short laces).
            stride: (u64::from(layout.track.codec.rate()) / 25).max(1),
            next_mark: 0,
            origin: None,
            declared: layout.declared_frames,
            exact: None,
            video: layout.video,
        };
    }

    /// Retain the earliest packet at each position,
    /// including fully trimmed packets.
    pub(super) fn record(
        &mut self,
        frame: u64,
        at: u64,
        cluster: Cluster,
        clock: Clock,
    ) {
        if frame < self.next_mark {
            return;
        }
        self.next_mark = frame.saturating_add(self.stride);
        self.origin.get_or_insert(frame);
        if let Some((&last, _)) = self.marks.range(..=frame).next_back()
            && frame - last < self.stride
        {
            return;
        }
        // The point cache uses the same budget as a lookup and thins as a track grows.
        const LIMIT: usize = WINDOW as usize / size_of::<(u64, Mark)>();
        if self.marks.len() >= LIMIT {
            let mut keep = false;
            self.marks.retain(|_, _| {
                keep = !keep;
                return keep;
            });
            self.stride = self.stride.saturating_mul(2);
        }
        self.marks.insert(
            frame,
            Mark {
                at,
                cluster: Some(cluster),
                clock,
            },
        );
    }

    /// Exclude a nonzero initial offset from displayed duration.
    pub(super) fn finished(
        &mut self,
        end: u64,
    ) {
        self.exact = self.origin.and_then(|start| return end.checked_sub(start));
    }
}

/// All public requests are relative to the first audible frame.
/// Returned packets retain their absolute timestamps.
impl<R: Read + Seek> Reader<R> {
    /// No reads.
    /// Use the exact end after EOF,
    /// otherwise an estimate from Info.Duration
    /// after removing the initial delay and any known positive start offset.
    pub fn known_duration_frames(&self) -> Option<u64> {
        if self.index.exact.is_some() {
            return self.index.exact;
        }
        let length = self
            .index
            .declared?
            .checked_sub(u64::from(self.track.delay))?;
        return length.checked_sub(self.index.origin.unwrap_or_default());
    }

    /// Inspect the final indexed cluster,
    /// restoring the pending packets and byte cursor.
    /// When the stream has no trustworthy end within the lookup budget,
    /// return None.
    pub fn duration_frames(&mut self) -> io::Result<Option<u64>> {
        if self.index.exact.is_none() {
            self.reposition(None)?;
        }
        return Ok(self.index.exact);
    }

    /// Position the next packet at or before a frame relative to the first sound.
    /// Frame zero includes fully trimmed initial packets needed by the decoder.
    pub fn seek_to_frame(
        &mut self,
        relative: u64,
    ) -> io::Result<()> {
        // A previously visited AAC packet has both an exact start and a fixed length.
        // Reusing its mark directly leaves the existing packet queue allocation intact
        // and defers the packet read to the normal playback path.
        if relative != 0
            && let super::codec::Codec::Aac(decoder) = &self.track.codec
            && let Some(origin) = self.index.origin
            && let Some(target) = origin.checked_add(relative)
            && let Some((&frame, &mark)) = self.index.marks.range(..=target).next_back()
            && target - frame < u64::from(decoder.packet_frames())
        {
            let saved = self.input.at;
            if let Err(error) = self.resume(mark) {
                self.input.restore(saved)?;
                return Err(error);
            }
            self.index.next_mark = frame.saturating_add(self.index.stride);
            return Ok(());
        }
        return self.reposition(Some(relative));
    }

    /// Install a validated position without carrying buffered packets from another time.
    fn resume(
        &mut self,
        mark: Mark,
    ) -> io::Result<()> {
        self.input.jump(mark.at)?;
        self.cluster = mark.cluster;
        self.clock = mark.clock;
        self.index.next_mark = 0;
        self.ready.clear();
        self.ended = false;
        return Ok(());
    }

    /// What:
    ///     Temporarily move the packet queue out of the reader while looking up a frame.
    /// Why:
    ///     Restore on every error and after every duration query,
    ///     even from an EOF state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const saved = takeCursor(); try { locate(target); } catch (e) { restore(saved); throw e; }
    /// ```
    fn reposition(
        &mut self,
        target: Option<u64>,
    ) -> io::Result<()> {
        let saved = Mark {
            at: self.input.at,
            cluster: self.cluster,
            clock: self.clock,
        };
        let queued = std::mem::take(&mut self.ready);
        let ended = self.ended;
        self.input.budget = Some(WINDOW);
        let result = self.locate(target);
        let exhausted = self.input.budget == Some(0);
        self.input.budget = None;
        if result.is_err() || target.is_none() {
            self.ended = true;
            if result.is_err() {
                self.input.restore(saved.at)?;
            } else {
                self.input.jump(saved.at)?;
            }
            self.cluster = saved.cluster;
            self.clock = saved.clock;
            self.ready = queued;
            self.ended = ended;
        }
        if target.is_none() && exhausted {
            return Ok(());
        }
        return result;
    }

    /// Leave the packet containing the target at the front,
    /// or its predecessor in a gap.
    fn locate(
        &mut self,
        relative: Option<u64>,
    ) -> io::Result<()> {
        if relative == Some(0) {
            return self.resume(self.index.first);
        }
        if self.index.origin.is_none() {
            self.resume(self.index.first)?;
            self.fill(Reading::Playback)?;
        }
        let Some(origin) = self.index.origin else {
            return Err(invalid("Matroska track contains no audio"));
        };
        let target = origin.saturating_add(relative.unwrap_or(u64::MAX));
        let (&start, &known) = self
            .index
            .marks
            .range(..=target)
            .next_back()
            .ok_or_else(|| return invalid("Matroska audio origin is missing"))?;
        let candidate = self.nearby(target, start, known, origin)?;
        self.resume(candidate)?;
        if relative.is_none() {
            // The end query never needs to deliver these packets. Re-enter
            // the buffered scan after any interleaved video or laced audio.
            loop {
                self.fill(Reading::Duration)?;
                if self.ready.is_empty() {
                    return Ok(());
                }
                self.ready.clear();
            }
        }
        if matches!(
            self.track.codec,
            super::codec::Codec::Pcm(_)
                | super::codec::Codec::Alac(_)
                | super::codec::Codec::Mpeg(_, _)
        ) {
            // A timestamp in millisecond ticks needs a sample grid to resolve
            // partial ticks. A change of PCM packet size invalidates that estimate.
            let check = if candidate.at != known.at
                && matches!(self.track.codec, super::codec::Codec::Pcm(_))
            {
                Some(known)
            } else {
                None
            };
            return self.locate_by_header(target, check);
        }
        let mut previous = None;
        loop {
            let packet = self.next_packet()?;
            let Some(current) = packet else {
                if let Some(last) = previous {
                    self.ready.push_front(last);
                }
                return Ok(());
            };
            if current.start_frame > target {
                self.ready.push_front(current);
                if let Some(earlier) = previous {
                    self.ready.push_front(earlier);
                } else {
                    self.resume(known)?;
                }
                return Ok(());
            }
            let length = current.decoded_frames - current.trim_start - current.trim_end;
            if current.start_frame.saturating_add(u64::from(length)) > target {
                self.ready.push_front(current);
                return Ok(());
            }
            previous = Some(current);
        }
    }

    /// What:
    ///     Scan packet timing from the header without reading sample data.
    /// Why:
    ///     Even a single second of stereo PCM can exceed the entire seek budget.
    ///     Restore the start of the selected block so playback rereads its real bytes,
    ///     including all laces and any DiscardPadding.
    ///
    /// In TS you would write:
    /// `while (block.end <= target) skipPayload(block); rewind(block.start);`
    fn locate_by_header(
        &mut self,
        target: u64,
        mut exact: Option<Mark>,
    ) -> io::Result<()> {
        let mut previous = None;
        loop {
            let mark = Mark {
                at: self.input.at,
                cluster: self.cluster,
                clock: self.clock,
            };
            if exact.is_some() {
                // Do not index a provisional position before validating its geometry.
                self.index.next_mark = u64::MAX;
            }
            let inspected = self.fill(Reading::HeaderSeek);
            if exact.is_some() {
                self.index.next_mark = 0;
            }
            inspected?;
            if let Some(known) = exact.take()
                && let super::codec::Codec::Pcm(pcm) = &self.track.codec
                && self
                    .ready
                    .front()
                    .is_some_and(|first| return first.decoded_frames != pcm.step)
            {
                // A resampler can alternate block sizes. Count from the closest
                // exact checkpoint under the same bounded lookup allowance.
                self.resume(known)?;
                continue;
            }
            let Some(first) = self.ready.front() else {
                if let Some(last) = previous {
                    self.resume(last)?;
                }
                return Ok(());
            };
            if first.start_frame > target {
                return self.resume(previous.unwrap_or(mark));
            }
            if self.clock.end() > target {
                return self.resume(mark);
            }
            previous = Some(mark);
            self.ready.clear();
        }
    }
}
