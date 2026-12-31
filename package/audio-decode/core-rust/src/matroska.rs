// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Stream audio packets from the first audio track of a Matroska or WebM Segment.
//!     A Segment holds a timestamp scale,
//!     tracks and a sequence of timestamped clusters whose blocks hold packets.
//!     The reader selects the first audio track,
//!     skips other tracks by offset,
//!     and hands each selected packet to the shared player decoders.
//! Why:
//!     Music Player plays WebM and Matroska files without an external demuxer,
//!     and the sequence and seek logic must agree with the timing clock and Opus pre-skip rules.
//!     Rust port of FFmpeg n9.1 `libavformat/matroskadec.c` `matroska_parse_cluster`,
//!     copyright 2003 to 2008 The FFmpeg Project,
//!     LGPL 2.1 or later.
//!     The block parser implements RFC 9559 lacing.
//!     The packet clock also follows the player's Symphonia fork in converting Opus CodecDelay once at 48 kHz.
//!     Other codecs use their output rates and the same nanosecond trimming rules.
//!     This reader accepts a single Segment with its tracks before the first Cluster.
//!     It handles known and unknown lengths for Segment and Cluster and skips other tracks by seeking.
//!     Header removal,
//!     encryption,
//!     non-unit TrackTimestampScale and changing codec state require a different reader.
//!     Seeking uses the cue table when available and checked cluster boundaries otherwise.
//!     Decoders own pre-roll,
//!     and packet timestamps remain absolute after a seek.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Reader<R extends ReadSeek> {
//!   nextPacket(): Packet | undefined;
//! }
//! export class OpusReader<R extends ReadSeek> extends Reader<R> { /* public Opus API */ }
//! export class Playback<R extends ReadSeek> { /* shared player path */ }
//! ```

/// What:
///     `matroska_codec` is the sibling module that turns a codec identifier and CodecPrivate record
///     into a validated decoder configuration.
/// Why:
///     The selected audio codec determines how to measure a block and how many frames a packet carries,
///     so the codec logic lives in its own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as codec from './matroska_codec.ts';
/// ```
#[path = "matroska_codec.rs"]
mod codec;
/// What:
///     `matroska_cues` is the sibling module that reads on-demand CueTrackPositions and SeekHead offsets.
/// Why:
///     Cues are deferred until a seek needs them,
///     keeping a Cue table at the file tail out of opening.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cues from './matroska_cues.ts';
/// ```
#[path = "matroska_cues.rs"]
mod cues;
/// What:
///     `elements` is the sibling module holding the EBML cursor and its element headers.
///     The path attributes keep the EBML,
///     timing and packet readers in sibling files.
/// Why:
///     Each stage checks the bounds it owns before handing data to the next,
///     and the public module exposes the EBML element API to the player's File details reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as elements from './matroska_elements.ts';
/// ```
#[path = "matroska_elements.rs"]
pub mod elements;
/// What:
///     `matroska_layout` is the sibling module that finds the first Cluster,
///     reads the timestamp scale and duration,
///     and selects the first audio track.
/// Why:
///     Segment clock,
///     first audio and moving-picture selection are header-only work
///     that the reader and held-file probe share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as layout from './matroska_layout.ts';
/// ```
#[path = "matroska_layout.rs"]
mod layout;
/// What:
///     `matroska_pcm` is the sibling module for the interleaved PCM packet layout from the Audio element.
/// Why:
///     Raw PCM has no codec private record,
///     so its sample geometry is parsed separately from codec headers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pcm from './matroska_pcm.ts';
/// ```
#[path = "matroska_pcm.rs"]
mod pcm;
/// What:
///     `matroska_resync` is the sibling module for bounded top-level header recovery in unfinished recordings.
/// Why:
///     A recorder can leave unused bytes before Tracks,
///     and recovery must stay bounded instead of scanning an unbounded open-ended Segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as resync from './matroska_resync.ts';
/// ```
#[path = "matroska_resync.rs"]
mod resync;
/// What:
///     `moving_picture_duration` is the layout module's public probe for a file's video duration.
/// Why:
///     File details and the player's read-ahead policy both need that answer without opening a full playback reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { movingPictureDuration } from './matroska_layout.ts';
/// ```
pub use layout::moving_picture_duration;
/// What:
///     `opening` is the sibling module for source ownership,
///     opening and track facts.
/// Why:
///     A failed probe must return the caller's original handle,
///     and the opening state is kept beside that ownership rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as opening from './matroska_open.ts';
/// ```
#[path = "matroska_open.rs"]
mod opening;
/// What:
///     `opus` is the sibling module holding the public packet reader for callers decoding Opus themselves.
/// Why:
///     A caller can read Opus packets without using the player's playback path,
///     and its public type is re-exported here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as opus from './matroska_opus.ts';
/// ```
#[path = "matroska_opus.rs"]
mod opus;
/// What:
///     `packets` is the sibling module that identifies and unpacks selected audio blocks,
///     including BlockGroup padding.
/// Why:
///     Lacing and BlockGroup children are block-level details,
///     kept separate from the cluster loop that queues the resulting packets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as packets from './matroska_packets.ts';
/// ```
#[path = "matroska_packets.rs"]
mod packets;
/// What:
///     `seeking` is the sibling module for indexed random access and end-of-stream duration measurement.
/// Why:
///     Seek points and bounded lookups carry their own state and errors,
///     and keep the sequential reader free of index bookkeeping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as seeking from './matroska_seek.ts';
/// ```
#[path = "matroska_seek.rs"]
mod seeking;
/// What:
///     `timing` is the sibling module that converts signed block positions and trims to the audio clock.
/// Why:
///     Nanosecond conversions,
///     codec delays and timebase rounding belong in one place
///     so every codec shares the same frame arithmetic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as timing from './matroska_timing.ts';
/// ```
#[path = "matroska_timing.rs"]
mod timing;
/// What:
///     `tracks` is the sibling module that parses TrackEntries before audio clusters.
/// Why:
///     Track selection and codec-private validation happen once at open time,
///     and the block loop only needs the resulting Track record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as tracks from './matroska_tracks.ts';
/// ```
#[path = "matroska_tracks.rs"]
mod tracks;
/// What:
///     `OpusReader` is the public packet reader for Matroska Opus streams.
/// Why:
///     External callers decoding Opus themselves need the packet API without the player playback wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { OpusReader } from './matroska_opus.ts';
/// ```
pub use opus::OpusReader;
/// What:
///     `playback` is the sibling module for the shared player path of the remaining Matroska audio codecs.
/// Why:
///     Opus has its own public reader,
///     while the player adapter for PCM,
///     FLAC,
///     AAC and Vorbis lives beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as playback from './matroska_playback.ts';
/// ```
#[path = "matroska_playback.rs"]
mod playback;
/// What:
///     `Playback` is the shared player track for Matroska audio codecs other than Opus.
/// Why:
///     The shared playback probe returns this type through `Opened::Matroska`,
///     so it must be reachable from the public module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Playback } from './matroska_playback.ts';
/// ```
pub use playback::Playback;

/// What:
///     `std::collections::VecDeque` is Rust's double-ended queue backed by a growable ring buffer.
///     Its siblings `Vec<T>` and `&[T]` cannot pop the first packet cheaply.
/// Why:
///     Consume one laced block's packets in order,
///     and the front packet must leave without shifting every later packet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: an array used with push() and shift().
/// const ready: Packet[] = [];
/// ```
use std::collections::VecDeque;
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` supplies `io::Result` and `io::Error`,
///     while `Read` and `Seek` are the caller's source traits.
/// Why:
///     The caller owns the seekable byte source before opening the reader,
///     and every malformed Matroska element returns one error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: the reader takes an object with read() and seek().
/// ```
use std::io::{
    self,
    Read,
    Seek,
};

/// What:
///     Ogg and Matroska report the same packet units and trimming rules,
///     so this module re-exports the shared `OpusHeader` and `Packet` types from the Ogg reader.
/// Why:
///     One Opus header parser and one compressed-packet record keep both containers' decoders identical.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { OpusHeader, Packet } from '../ogg.ts';
/// ```
pub use crate::ogg::{
    OpusHeader,
    Packet,
};
/// What:
///     `elements` supplies `Element` (identifier and optional end),
///     `Input` (the checked EBML cursor),
///     `invalid` (malformed element error) and `unsupported` (valid feature for another reader).
/// Why:
///     Every header read remains inside its parent element,
///     and the reader distinguishes corrupt input from unsupported features.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Element, Input, invalid, unsupported } from './matroska_elements.ts';
/// ```
use elements::{
    Element,
    Input,
    invalid,
    unsupported,
};
/// What:
///     `CLUSTER`,
///     `INFO` and `TRACKS` are the Segment child identifiers that delimit unknown-sized clusters
///     and mark metadata or track changes in the sequential stream.
/// Why:
///     An unknown-size Cluster ends when one of these children begins,
///     and an Info or Tracks change midstream requires another reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CLUSTER, INFO, TRACKS } from './matroska_layout.ts';
/// ```
use layout::{
    CLUSTER,
    INFO,
    TRACKS,
};
/// What:
///     `BLOCK_GROUP` and `SIMPLE_BLOCK` are the two element identifiers that carry audio or video blocks.
/// Why:
///     The cluster loop selects these two children to parse and skips all others by offset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BLOCK_GROUP, SIMPLE_BLOCK } from './matroska_packets.ts';
/// ```
use packets::{
    BLOCK_GROUP,
    SIMPLE_BLOCK,
};
/// What:
///     `Clock` is the per-track packet clock holding rate,
///     delay,
///     trims and audible positions.
/// Why:
///     Only one track clock is needed for playback,
///     and the reader stamps every selected packet through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Clock } from './matroska_timing.ts';
/// ```
use timing::Clock;
/// What:
///     `Track` is the selected track's number,
///     codec and delay.
/// Why:
///     The cluster loop needs the track number to filter blocks and the codec to count frames.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Track } from './matroska_tracks.ts';
/// ```
use tracks::Track;

/// What:
///     `TIMESTAMP` is the EBML identifier `0xE7` of a Cluster Timestamp in Segment Ticks,
///     as defined in RFC 9559 section 5.1.3.1.
/// Why:
///     Every block timestamp in the cluster is a signed offset from this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TIMESTAMP = 0xe7;
/// ```
const TIMESTAMP: u32 = 0xe7;
/// What:
///     `CUES` is the EBML identifier `0x1C53BB6B` of the Cues table,
///     from FFmpeg's `libavformat/matroska.h`.
/// Why:
///     It is a top-level Segment child that can terminate an unknown-size Cluster before any playable data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CUES = 0x1c53bb6b;
/// ```
const CUES: u32 = 0x1c53_bb6b;
/// What:
///     `TAGS` is the EBML identifier `0x1254C367` of the Tags element.
/// Why:
///     A Tags child can terminate an unknown-size Cluster and is skipped as a Segment child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAGS = 0x1254c367;
/// ```
const TAGS: u32 = 0x1254_c367;
/// What:
///     `SEEK_HEAD` is the EBML identifier `0x114D9B74` of the SeekHead element.
/// Why:
///     A SeekHead child can terminate an unknown-size Cluster and names deferred Cues offsets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SEEK_HEAD = 0x114d9b74;
/// ```
const SEEK_HEAD: u32 = 0x114d_9b74;
/// What:
///     `ATTACHMENTS` is the EBML identifier `0x1941A469` of the Attachments element.
/// Why:
///     Attachments (such as cover art) can terminate an unknown-size Cluster and are skipped by offset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ATTACHMENTS = 0x1941a469;
/// ```
const ATTACHMENTS: u32 = 0x1941_a469;
/// What:
///     `CHAPTERS` is the EBML identifier `0x1043A770` of the Chapters element.
/// Why:
///     A Chapters child can terminate an unknown-size Cluster and holds no audio packets for this reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHAPTERS = 0x1043a770;
/// ```
const CHAPTERS: u32 = 0x1043_a770;

/// What:
///     `Cluster` is the local time reference for the signed timestamps of the blocks it contains.
///     `end` is the optional absolute byte end of an unknown-size Cluster,
///     and `time` is its Timestamp once read.
///     `#[derive(Clone, Copy)]` lets the cluster state be copied into seek marks and stamps.
/// Why:
///     Blocks store signed offsets from the cluster timestamp,
///     and an unknown-size Cluster ends at another Segment child or at the Segment end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Cluster = { end?: bigint; time?: bigint };
/// ```
#[derive(Clone, Copy)]
struct Cluster {
    /// An unknown-size Cluster ends at another Segment child or the end of the Segment.
    /// `Option<u64>` is `bigint | undefined`;
    /// its sibling `u64` with zero is also a valid offset.
    end: Option<u64>,
    /// Missing until a Timestamp child establishes the reference.
    /// `Option<u64>` distinguishes an unset timestamp from a real zero cluster time.
    time: Option<u64>,
}

/// What:
///     `Reader` keeps the source,
///     selected track,
///     cluster cursor and a single block of packets.
///     `R` is the caller's seekable byte source.
/// Why:
///     Attached pictures,
///     video,
///     unrelated tracks and cues never need to fit in memory;
///     only the current block's packets and small header state stay resident.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Reader<R> {
///   index: Index; input: Input<R>; end?: bigint; track: Track; cluster?: Cluster;
///   clock: Clock; ready: Packet[]; ended: boolean;
/// }
/// ```
struct Reader<R> {
    /// Lookup data from the source headers and previously visited blocks.
    index: seeking::Index,
    /// Source and exact read count through the checked EBML cursor.
    input: Input<R>,
    /// End of the current Segment,
    /// if specified.
    /// `Option<u64>` distinguishes an open-ended Segment from one ending at byte zero.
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

/// What:
///     `Reading` says what the caller is doing with the next packet:
///     `Playback` needs the compressed bytes,
///     `Duration` counts frames for a duration query and `HeaderSeek` scans block headers only.
///     `#[derive(Clone, Copy, PartialEq, Eq)]` lets the mode be copied and compared by variant.
/// Why:
///     Seeking by header and counting frames can skip whole uncompressed payloads,
///     and only playback delivers bytes to a decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reading = 'Playback' | 'Duration' | 'HeaderSeek';
/// ```
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reading {
    /// Real playback needs each selected packet's compressed payload.
    Playback,
    /// A duration query advances the clock without keeping packet payloads.
    Duration,
    /// A seek by header skips payload bytes and keeps only geometry.
    HeaderSeek,
}

/// What:
///     The `impl<R: Read + Seek> Reader<R>` block initializes and advances one sequential stream.
/// Why:
///     The packet loop owns the cluster cursor,
///     the ready queue and the mode of reading,
///     so these methods must mutate the reader together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Reader
/// ```
impl<R: Read + Seek> Reader<R> {
    /// What:
    ///     `segment_child` advances through Segment children without seeking to a distant index.
    ///     A `CLUSTER` opens a new cluster cursor,
    ///     unknown children are skipped and an `INFO` or `TRACKS` change midstream is declined.
    /// Why:
    ///     The sequential reader only needs to enter clusters and skip metadata,
    ///     while a timing or track change would require reconfiguring the decoder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// segmentChild(element: Element): void {
    ///   if (element.id === CLUSTER) this.cluster = { end: element.end };
    ///   else if (element.id === INFO || element.id === TRACKS) throw unsupported(...);
    ///   else this.input.skip(element.limit());
    /// }
    /// ```
    fn segment_child(
        &mut self,
        element: Element,
    ) -> io::Result<()> {
        match element.id {
            CLUSTER => {
                // `Some` wraps the new cluster cursor whose Timestamp is still unset.
                self.cluster = Some(Cluster {
                    end: element.end,
                    time: None,
                });
            }
            INFO | TRACKS => return Err(unsupported("Matroska track or timing changed midstream")),
            // Other Segment children hold nothing this reader needs.
            _ => self.input.skip(element.limit()?)?,
        }
        return Ok(());
    }

    /// What:
    ///     `fill` reads just enough of the next cluster to supply a block of the selected track.
    ///     It turns an unexpected EOF in an unfinished open-ended Segment into a clean end
    ///     when the stream has already passed its initial delay.
    /// Why:
    ///     A recording can stop midway through its final Cluster,
    ///     and the complete blocks already read must stay playable without treating a drive error as EOF.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fill(mode: Reading): void {
    ///   const result = this.readBlocks(mode);
    ///   if (this.end === undefined && result is UnexpectedEof && this.clock.finish().ok) {
    ///     this.ready = []; this.input.restore(this.input.at); this.index.finished(this.clock.end());
    ///   } else result;
    /// }
    /// ```
    fn fill(
        &mut self,
        mode: Reading,
    ) -> io::Result<()> {
        let result = self.read_blocks(mode);
        if self.end.is_none()
            && matches!(
                &result,
                Err(error) if error.kind() == io::ErrorKind::UnexpectedEof
            )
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

    /// What:
    ///     `read_blocks` reads Segment and Cluster children until the ready queue holds a selected packet.
    ///     A ready packet has its codec's frame count and the complete block's trimming.
    /// Why:
    ///     Interleaved video,
    ///     other audio tracks and metadata are skipped until a block for the selected track arrives,
    ///     and each such block is stamped into the clock and index at its exact byte position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readBlocks(mode: Reading): void {
    ///   while (this.ready.length === 0) { /* read next child, handle cluster, timestamp or block */ }
    /// }
    /// ```
    fn read_blocks(
        &mut self,
        mode: Reading,
    ) -> io::Result<()> {
        while self.ready.is_empty() {
            if mode == Reading::Duration {
                self.measure_buffered_blocks()?;
            }
            let mut cluster_end = match self.cluster {
                Some(current) => current.end,
                None => None,
            };
            if cluster_end == Some(self.input.at) {
                self.cluster = None;
                cluster_end = None;
            }
            let limit = cluster_end.or(self.end);
            let at = self.input.at;
            // `?` propagates a read error and the `else` returns clean EOF with the finished duration recorded.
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
                    // The first Timestamp child sets the cluster's signed timestamp reference.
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
                // Other cluster children (video blocks, position elements) are skipped by extent.
                _ => self.input.skip(end)?,
            }
        }
        return Ok(());
    }

    /// What:
    ///     `next_packet` returns the next compressed packet,
    ///     including fully trimmed decoder warm-up packets.
    ///     It returns `Ok(None)` at clean end of stream and an error ends iteration.
    ///     A later call after a clean end returns `None`.
    /// Why:
    ///     The player consumes one packet at a time,
    ///     so the reader must remember an ended or failed stream instead of reparsing a partial element.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextPacket(): Packet | undefined {
    ///   if (this.ready.length === 0 && !this.ended) { /* fill once and clear ready on error */ }
    ///   return this.ready.shift();
    /// }
    /// ```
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
        // `pop_front` removes the next queued packet or returns `None` when empty.
        return Ok(self.ready.pop_front());
    }
}

/// What:
///     `fixtures` is the test module for track selection,
///     exact audible duration and bounded video reads.
/// Why:
///     These checks run against the player's real Matroska fixtures in a sidecar test file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // tests in matroska_fixture_tests.rs
/// ```
#[cfg(test)]
#[path = "matroska_fixture_tests.rs"]
mod fixtures;

/// What:
///     `tests` is the test module for controlled element and cluster boundaries.
/// Why:
///     Small hand-built EBML documents isolate the boundary rules from full song fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // tests in matroska_tests.rs
/// ```
#[cfg(test)]
#[path = "matroska_tests.rs"]
mod tests;

/// What:
///     `playback_tests` is the integration test module for complete and partially held Matroska audio files.
/// Why:
///     These tests exercise the player path across codecs and access modes in a sidecar file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // tests in matroska_playback_tests.rs
/// ```
#[cfg(test)]
#[path = "matroska_playback_tests.rs"]
mod playback_tests;
