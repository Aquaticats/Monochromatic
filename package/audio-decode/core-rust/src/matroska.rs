// SPDX-License-Identifier: LGPL-3.0-or-later
//! Stream Opus packets from the first audio track of a Matroska or WebM Segment.
//!
//! Rust port of FFmpeg n9.1 libavformat/matroskadec.c matroska_parse_cluster,
//! copyright 2003 to 2008 The FFmpeg Project,
//! LGPL 2.1 or later.
//! The block parser implements RFC 9559 lacing.
//! The packet clock also follows
//! the player's Symphonia fork in converting CodecDelay once at 48 kHz.
//!
//! This reader accepts a single Segment with its tracks before the first Cluster.
//! It handles known and unknown lengths for Segment and Cluster and skips other
//! tracks by seeking.
//! Header removal,
//! encryption,
//! non-unit TrackTimestampScale
//! and changing codec state require a different reader.
//! Cues and random access
//! are outside this sequential interface.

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
mod elements;
/// Identify and unpack selected audio,
/// including BlockGroup padding.
#[path = "matroska_packets.rs"]
mod packets;
/// Convert signed block positions and trims to the Opus frame clock.
#[path = "matroska_timing.rs"]
mod timing;
/// Parse the track and container information before reading audio.
#[path = "matroska_tracks.rs"]
mod tracks;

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
/// The cluster can contain either kind of block.
use packets::{
    BLOCK_GROUP,
    SIMPLE_BLOCK,
};
/// Only one track clock is needed for playback.
use timing::Clock;
/// Segment children delimit unknown-sized clusters.
use tracks::{
    CLUSTER,
    INFO,
    TRACKS,
    Track,
};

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
/// class OpusReader<R extends Read & Seek> { input: R; track: Track; ready: Packet[]; }
/// ```
pub struct OpusReader<R> {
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

/// Initialize and advance one sequential audio stream.
impl<R: Read + Seek> OpusReader<R> {
    /// Parse the document and track headers,
    /// stopping before the first Cluster's data.
    pub fn open(mut source: R) -> io::Result<Self> {
        let at = source.stream_position()?;
        let mut input = Input {
            source,
            at,
            read: 0,
        };
        let layout = tracks::layout(&mut input)?;
        let clock = Clock::new(layout.scale, layout.track.delay);
        return Ok(Self {
            input,
            end: layout.end,
            track: layout.track,
            cluster: Some(Cluster {
                end: layout.cluster.end,
                time: None,
            }),
            clock,
            ready: VecDeque::new(),
            ended: false,
        });
    }

    /// Borrow the source for cancellation or freshness checks without changing its position.
    pub fn get_ref(&self) -> &R {
        return &self.input.source;
    }

    /// Bytes read from the underlying input,
    /// excluding skipped payloads.
    pub fn bytes_read(&self) -> u64 {
        return self.input.read;
    }

    /// OpusHead identification record.
    /// Packet trims already include the initial delay.
    pub fn header(&self) -> &OpusHeader {
        return &self.track.header;
    }

    /// Track number shared by this TrackEntry and all returned blocks.
    pub fn track_number(&self) -> u64 {
        return self.track.number;
    }

    /// Total initial delay in 48 kHz frames,
    /// before distributing it over packets.
    pub fn codec_delay_frames(&self) -> u32 {
        return self.track.delay;
    }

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
    fn fill(&mut self) -> io::Result<()> {
        while self.ready.is_empty() {
            let cluster_end = self.cluster.as_ref().and_then(|current| return current.end);
            if cluster_end == Some(self.input.at) {
                self.cluster = None;
            }
            let limit = self
                .cluster
                .as_ref()
                .and_then(|current| return current.end)
                .or(self.end);
            let Some(child) = self.input.next(limit)? else {
                return self.clock.finish();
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
                    let Some(mut block) =
                        packets::audio(&mut self.input, self.track.number, end, child.id)?
                    else {
                        continue;
                    };
                    let Some(time) = current.time else {
                        return Err(invalid("Matroska audio precedes the Cluster timestamp"));
                    };
                    self.clock
                        .stamp(time, block.relative, block.padding, &mut block.packets)?;
                    self.ready = block.packets;
                }
                _ => self.input.skip(end)?,
            }
        }
        return Ok(());
    }

    /// Return the next Opus packet,
    /// including fully trimmed decoder warm-up packets.
    /// An error ends iteration.
    /// A later call then returns None.
    pub fn next_packet(&mut self) -> io::Result<Option<Packet>> {
        if self.ready.is_empty() && !self.ended {
            self.ended = true;
            self.fill()?;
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
