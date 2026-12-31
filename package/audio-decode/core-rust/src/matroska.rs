// SPDX-License-Identifier: LGPL-3.0-or-later
//! Stream audio packets from the first audio track of a Matroska or WebM Segment.
//!
//! Rust port of FFmpeg n9.1 libavformat/matroskadec.c matroska_parse_cluster,
//! copyright 2003 to 2008 The FFmpeg Project,
//! LGPL 2.1 or later.
//! The block parser implements RFC 9559 lacing.
//! The packet clock also follows
//! the player's Symphonia fork in converting Opus CodecDelay once at 48 kHz.
//! Other codecs use their output rates and the same nanosecond trimming rules.
//!
//! This reader accepts a single Segment with its tracks before the first Cluster.
//! It handles known and unknown lengths for Segment and Cluster and skips other
//! tracks by seeking.
//! Header removal,
//! encryption,
//! non-unit TrackTimestampScale
//! and changing codec state require a different reader.
//! Seeking uses the cue table when available and checked cluster boundaries otherwise.
//! Decoders own pre-roll.
//! Packet timestamps remain absolute after a seek.

/// The selected audio codec determines how to measure a block.
#[path = "matroska_codec.rs"]
mod codec;
/// On-demand CueTrackPositions and SeekHead offsets.
#[path = "matroska_cues.rs"]
mod cues;
/// What:
///     The path attributes keep the EBML,
///     timing and packet readers in sibling files.
/// Why:
///     Each stage checks the bounds it owns before handing data to the next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as elements from "./matroska_elements";
/// ```
#[path = "matroska_elements.rs"]
pub mod elements;
/// Segment clock,
/// first audio and moving picture selection.
#[path = "matroska_layout.rs"]
mod layout;
/// Interleaved PCM packet layout from the Audio element.
#[path = "matroska_pcm.rs"]
mod pcm;
/// Bounded top-level header recovery for unfinished recordings.
#[path = "matroska_resync.rs"]
mod resync;
pub use layout::moving_picture_duration;
/// Source ownership,
/// opening and track facts.
#[path = "matroska_open.rs"]
mod opening;
/// Public packet reader for callers decoding Opus themselves.
#[path = "matroska_opus.rs"]
mod opus;
/// Identify and unpack selected audio,
/// including BlockGroup padding.
#[path = "matroska_packets.rs"]
mod packets;
/// Indexed random access and end-of-stream measurement.
#[path = "matroska_seek.rs"]
mod seeking;
/// Convert signed block positions and trims to the selected audio clock.
#[path = "matroska_timing.rs"]
mod timing;
/// Parse the track and container information before reading audio.
#[path = "matroska_tracks.rs"]
mod tracks;
pub use opus::OpusReader;
/// Shared player path for the remaining Matroska audio codecs.
#[path = "matroska_playback.rs"]
mod playback;
pub use playback::Playback;

/// Consume one laced block's packets in order.
use std::collections::VecDeque;
/// The caller owns the seekable byte source before opening the reader.
use std::io::{
    self,
    Read,
    Seek,
};

/// Ogg and Matroska report the same packet units and trimming rules.
pub use crate::ogg::{
    OpusHeader,
    Packet,
};
/// Each header read remains inside its parent element.
use elements::{
    Element,
    Input,
    invalid,
    unsupported,
};
/// Segment children delimit unknown-sized clusters.
use layout::{
    CLUSTER,
    INFO,
    TRACKS,
};
/// The cluster can contain either kind of block.
use packets::{
    BLOCK_GROUP,
    SIMPLE_BLOCK,
};
/// Only one track clock is needed for playback.
use timing::Clock;
use tracks::Track;

/// Cluster Timestamp,
/// in Segment Ticks,
/// as defined in RFC 9559 section 5.1.3.1.
const TIMESTAMP: u32 = 0xe7;
/// Remaining top-level Segment identifiers from FFmpeg's libavformat/matroska.h.
/// They can terminate an unknown-size Cluster without containing any playable data.
const CUES: u32 = 0x1c53_bb6b;
const TAGS: u32 = 0x1254_c367;
const SEEK_HEAD: u32 = 0x114d_9b74;
const ATTACHMENTS: u32 = 0x1941_a469;
const CHAPTERS: u32 = 0x1043_a770;

/// A cluster is the local reference for the signed timestamps of the blocks it contains.
#[derive(Clone, Copy)]
struct Cluster {
    /// An unknown-size Cluster ends at another Segment child or the end of the Segment.
    end: Option<u64>,
    /// Missing until a Timestamp child establishes the reference.
    time: Option<u64>,
}

/// What:
///     Keep the source,
///     selected track,
///     cluster cursor and a single block of packets.
/// Why:
///     Attached pictures,
///     video,
///     unrelated tracks and cues never need to fit in memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Reader<R extends Read & Seek> { input: R; track: Track; ready: Packet[]; }
/// ```
struct Reader<R> {
    /// Lookup data from the source headers and previously visited blocks.
    index: seeking::Index,
    /// Source and exact read count.
    input: Input<R>,
    /// End of the current Segment,
    /// if specified.
    end: Option<u64>,
    /// Selected track and identification data.
    track: Track,
    /// None between clusters,
    /// while skipping other Segment children.
    cluster: Option<Cluster>,
    /// Accumulated decoder positions and remaining pre-skip.
    clock: Clock,
    /// Unconsumed laces in the current block.
    ready: VecDeque<Packet>,
    /// Terminal after EOF or a read error,
    /// so an incomplete element is never reparsed.
    ended: bool,
}

/// Seeking by header and counting frames can skip whole uncompressed payloads.
/// Only playback delivers bytes to a decoder.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reading {
    Playback,
    Duration,
    HeaderSeek,
}

/// Initialize and advance one sequential audio stream.
impl<R: Read + Seek> Reader<R> {
    /// Advance through Segment children without seeking to a distant index.
    fn segment_child(
        &mut self,
        element: Element,
    ) -> io::Result<()> {
        match element.id {
            CLUSTER => {
                self.cluster = Some(Cluster {
                    end: element.end,
                    time: None,
                });
            }
            INFO | TRACKS => return Err(unsupported("Matroska track or timing changed midstream")),
            _ => self.input.skip(element.limit()?)?,
        }
        return Ok(());
    }

    /// Read just enough of the next cluster to supply a block of the selected track.
    fn fill(
        &mut self,
        mode: Reading,
    ) -> io::Result<()> {
        let result = self.read_blocks(mode);
        if self.end.is_none()
            && result
                .as_ref()
                .is_err_and(|error| return error.kind() == io::ErrorKind::UnexpectedEof)
            && self.clock.finish().is_ok()
        {
            // An unfinished recording can end midway through its final Cluster.
            // Keep only complete blocks. Never turn a failed drive read into a clean end.
            self.ready.clear();
            // A short read_exact may have consumed a partial payload. Reconcile the
            // physical cursor before the next seek uses a relative offset.
            self.input.restore(self.input.at)?;
            self.index.finished(self.clock.end());
            return Ok(());
        }
        return result;
    }

    /// A ready packet has its codec's frame count and the complete block's trimming.
    fn read_blocks(
        &mut self,
        mode: Reading,
    ) -> io::Result<()> {
        while self.ready.is_empty() {
            if mode == Reading::Duration {
                self.measure_buffered_blocks()?;
            }
            let cluster_end = self.cluster.as_ref().and_then(|current| return current.end);
            if cluster_end == Some(self.input.at) {
                self.cluster = None;
            }
            let limit = self
                .cluster
                .as_ref()
                .and_then(|current| return current.end)
                .or(self.end);
            let at = self.input.at;
            let Some(child) = self.input.next(limit)? else {
                self.clock.finish()?;
                self.index.finished(self.clock.end());
                return Ok(());
            };
            if self.cluster.is_none()
                || (cluster_end.is_none()
                    && matches!(
                        child.id,
                        CLUSTER | INFO | TRACKS | CUES | TAGS | SEEK_HEAD | ATTACHMENTS | CHAPTERS
                    ))
            {
                self.segment_child(child)?;
                continue;
            }
            let Some(current) = &mut self.cluster else {
                return Err(invalid("Missing Matroska Cluster"));
            };
            let end = child.limit()?;
            match child.id {
                TIMESTAMP if current.time.is_none() => {
                    current.time = Some(self.input.integer(end, false)?)
                }
                TIMESTAMP => return Err(invalid("Repeated Matroska Cluster timestamp")),
                SIMPLE_BLOCK | BLOCK_GROUP => {
                    let Some(block) = packets::audio(
                        &mut self.input,
                        &self.track,
                        end,
                        child.id,
                        &mut self.ready,
                        mode != Reading::Playback,
                    )?
                    else {
                        continue;
                    };
                    let Some(time) = current.time else {
                        return Err(invalid("Matroska audio precedes the Cluster timestamp"));
                    };
                    let previous = self.clock;
                    self.clock.stamp(
                        time,
                        block.relative,
                        block.padding,
                        self.ready.make_contiguous(),
                    )?;
                    if let Some(packet) = self.ready.front() {
                        self.index
                            .record(packet.start_frame, at, *current, previous);
                    }
                }
                _ => self.input.skip(end)?,
            }
        }
        return Ok(());
    }

    /// Return the next compressed packet,
    /// including fully trimmed decoder warm-up packets.
    /// An error ends iteration.
    /// A later call then returns None.
    pub fn next_packet(&mut self) -> io::Result<Option<Packet>> {
        if self.ready.is_empty() && !self.ended {
            self.ended = true;
            if let Err(error) = self.fill(Reading::Playback) {
                // A later lace or the final padding can invalidate the entire block.
                self.ready.clear();
                return Err(error);
            }
            self.ended = self.ready.is_empty();
        }
        return Ok(self.ready.pop_front());
    }
}

/// Track selection,
/// exact audible duration and bounded video reads on the player's files.
#[cfg(test)]
#[path = "matroska_fixture_tests.rs"]
mod fixtures;

/// Controlled element and cluster boundaries.
#[cfg(test)]
#[path = "matroska_tests.rs"]
mod tests;

/// Integration checks on complete and partially held Matroska audio files.
#[cfg(test)]
#[path = "matroska_playback_tests.rs"]
mod playback_tests;
