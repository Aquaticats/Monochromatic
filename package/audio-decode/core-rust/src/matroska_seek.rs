// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Seek in a Matroska stream using prior packet boundaries,
//!     Cluster timestamps and Cues,
//!     and measure the exact duration after reaching the end.
//!     An index keeps periodic marks of byte offset,
//!     cluster state and clock so a seek can jump into a cluster
//!     and scan forward within a fixed byte budget.
//! Why:
//!     The player needs fast seeking and duration display without buffering the whole song or reading the footer at open.
//!     Based on FFmpeg n9.1 `libavformat/matroskadec.c` `matroska_read_seek`,
//!     copyright 2003 to 2008 The FFmpeg Project,
//!     LGPL 2.1 or later.
//!     The player's Symphonia fork saves the old packet queue around a seek;
//!     preserve that property so failed reads do not cost the last playback position.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Index {
//!   record(frame: bigint, at: bigint, cluster: Cluster, clock: Clock): void;
//!   finished(end: bigint): void;
//! }
//! export class Reader<R> {
//!   knownDurationFrames(): bigint | undefined;
//!   durationFrames(): bigint | undefined;
//!   seekToFrame(relative: bigint): void;
//! }
//! ```

/// What:
///     `super` names the parent `matroska` module.
///     From it this file imports `Clock` (packet clock state),
///     `Cluster` (cluster end and time),
///     `Reader` (the stream state),
///     `Reading` (how much of each block to read),
///     `cues::Cue` (a parsed cue point),
///     `elements::invalid` (malformed input error) and `layout::Layout` (the header facts opening found).
/// Why:
///     A restorable seek point must restore all three parts of a packet's location together:
///     the byte offset,
///     the cluster cursor and the exact clock,
///     and malformed lookups use the same error constructor as the rest of the reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Clock, Cluster, Reader, Reading, Layout } from './matroska.ts';
/// import { Cue } from './matroska_cues.ts';
/// import { invalid } from './matroska_elements.ts';
/// ```
use super::{
    Clock,
    Cluster,
    Reader,
    Reading,
    cues::Cue,
    elements::invalid,
    layout::Layout,
};
/// What:
///     `std::collections::BTreeMap` is Rust's sorted key-value map backed by a balanced tree.
///     Its sibling `HashMap` uses hashing and has no sorted order to search by frame.
///     `BTreeMap` is chosen so a seek can find the closest mark at or before a frame with a range query.
/// Why:
///     Seek points are ordered by the first retained frame of a block,
///     and the map must answer predecessor queries and thin itself while a long song plays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: Map with sorted keys, or a sorted array of entries.
/// const marks: Map<bigint, Mark> = new Map();
/// ```
use std::collections::BTreeMap;
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` supplies `io::Result` and `io::Error`,
///     while `Read` and `Seek` are the caller's source traits.
/// Why:
///     A seek reads cluster headers or a new packet and returns any read failure to the player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: the seek methods throw an Error.
/// ```
use std::io::{
    self,
    Read,
    Seek,
};

/// What:
///     `block` is the sibling module that scans block headers when a seek cannot read whole packet payloads.
/// Why:
///     PCM,
///     ALAC and MPEG can be counted from headers,
///     and keeping that scan beside the seek path avoids mixing it into the main loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as block from './matroska_seek_block.ts';
/// ```
#[path = "matroska_seek_block.rs"]
mod block;
/// What:
///     `duration` is the sibling module that counts buffered SimpleBlocks without allocating compressed packets.
/// Why:
///     A duration query on a 2.5 ms packet recording can measure many packets already in the buffer without copying them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as duration from './matroska_duration.ts';
/// ```
#[path = "matroska_duration.rs"]
mod duration;
/// What:
///     `find` is the sibling module that locates the closest cluster or an audio cue within it.
/// Why:
///     Cue search and cluster stepping are a separate bounded search step used by a seek candidate lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as find from './matroska_seek_cluster.ts';
/// ```
#[path = "matroska_seek_cluster.rs"]
mod find;

/// What:
///     `Mark` is a restorable point between two blocks:
///     the absolute byte position,
///     the cluster cursor and the exact clock immediately before that block.
///     `#[derive(Clone, Copy)]` lets the small record be copied into and out of the index.
/// Why:
///     A byte offset alone loses the signed block time base and whether pre-skip remains,
///     so restoring a mark must restore all three parts together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Mark = { at: bigint; cluster: Cluster | undefined; clock: Clock };
/// ```
#[derive(Clone, Copy)]
struct Mark {
    /// Absolute input position at the element header.
    /// `u64` matches file offsets;
    /// its siblings `usize` vary by platform and `u32` caps files at 4 GiB.
    at: u64,
    /// Cluster time and bounds at that position;
    /// `None` means no cluster is open.
    cluster: Option<Cluster>,
    /// Exact decoded and audible clocks immediately before this block.
    clock: Clock,
}

/// What:
///     `WINDOW` is the byte budget of one lookup window,
///     128 KiB,
///     fitting one player read-ahead piece.
///     In a 15-second film the largest cluster contains 300 blocks with less than 64 KiB of selected audio.
///     The budget counts bytes consumed by the parser,
///     excluding skipped video.
///     `u64` matches byte offsets and budgets;
///     `u32` would need casts and `usize` varies by platform.
/// Why:
///     A seek or duration query must finish in bounded work even on a large cluster,
///     and stopping at this budget lets `duration_frames` return `None` instead of scanning forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOW = 128 * 1024n;
/// ```
pub(super) const WINDOW: u64 = 128 * 1024;

/// What:
///     `Index` holds the Cues and the lazily recorded packet marks of one Matroska stream.
///     Opening never reads the Cue table at the footer.
/// Why:
///     Seek marking happens while normal playback reads packets,
///     and a bounded adaptive mark cache lets later seeks start close to any played position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Index {
///   base: bigint; cuesAt?: bigint; cues: Cue[]; first: Mark;
///   marks: Map<bigint, Mark>; stride: bigint; nextMark: bigint; origin?: bigint;
///   scale: bigint; declared?: bigint; exact?: bigint; video: boolean;
/// }
/// ```
pub(super) struct Index {
    /// Segment body offset for resolving CueClusterPosition.
    /// `u64` holds file offsets relative to the segment body start.
    base: u64,
    /// Unread Cues element offset from the SeekHead.
    /// `Option<u64>` keeps an absent Cues location distinct from offset zero.
    cues_at: Option<u64>,
    /// Optional sorted table of cluster offsets and audio block hints.
    /// `Vec<Cue>` is an owned growable list;
    /// its sibling `&[Cue]` would borrow from a read buffer.
    cues: Vec<Cue>,
    /// First Cluster body,
    /// including the untouched delay.
    first: Mark,
    /// Previously visited block offsets keyed by audible start.
    /// `BTreeMap<u64, Mark>` keeps keys sorted so a predecessor seek finds a nearby mark.
    marks: BTreeMap<u64, Mark>,
    /// Adaptive spacing keeps the packet cache bounded on long tracks.
    /// `u64` matches frame counts and doubles without overflow.
    stride: u64,
    /// Bypass tree lookups during consecutive reads between two checkpoints.
    next_mark: u64,
    /// First audible sample position in the container timeline.
    /// `Option<u64>` distinguishes an unrecorded origin from a real position zero.
    origin: Option<u64>,
    /// Nanoseconds per tick throughout this segment.
    scale: u64,
    /// Container duration in untrimmed output frames,
    /// when present.
    /// `Option<u64>` keeps a missing Duration separate from a zero estimate.
    declared: Option<u64>,
    /// Measured duration in audible frames once the final block has been visited.
    /// `Option<u64>` is `Some` only after EOF finished the stream.
    exact: Option<u64>,
    /// Whether the held-file budget must account for video.
    pub(super) video: bool,
}

/// What:
///     The `impl Index` block collects marks as normal packet reads and explicit probes discover them.
/// Why:
///     The index is built incrementally without a second pass over the file,
///     and its bounded cache must be updated on every accepted block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Index
/// ```
impl Index {
    /// What:
    ///     `new` sets up an empty index over the header's position,
    ///     cluster and clock.
    ///     `layout` supplies the segment base,
    ///     cue location,
    ///     scale,
    ///     declared duration and track rate.
    /// Why:
    ///     Opening records the first cluster mark and starts a checkpoint spacing
    ///     of one pair of ordinary 20 ms packets (16 short laces).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(layout: Layout, at: bigint, cluster: Cluster, clock: Clock): Index { /* fill fields */ }
    /// ```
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
            // `Vec::new()` starts with no parsed cues; the footer is read on demand.
            cues: Vec::new(),
            first: Mark {
                at,
                cluster: Some(cluster),
                clock,
            },
            // `BTreeMap::new()` starts with no packet marks.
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

    /// What:
    ///     `record` retains the earliest packet at each position,
    ///     including fully trimmed packets.
    ///     `frame` is the packet's audible start,
    ///     `at` its byte offset,
    ///     `cluster` the cluster state and `clock` the clock before the block.
    /// Why:
    ///     A seek to frame zero still needs the fully trimmed initial packets for decoder warm-up,
    ///     and recording their origin keeps duration subtraction correct when the track starts late.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// record(frame: bigint, at: bigint, cluster: Cluster, clock: Clock): void {
    ///   if (frame < this.nextMark) return;
    ///   this.origin ??= frame;
    ///   // skip marks closer than stride, thin the map at LIMIT, then insert this Mark
    /// }
    /// ```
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
        // `saturating_add` clamps the next checkpoint at the top of the frame range.
        self.next_mark = frame.saturating_add(self.stride);
        // `get_or_insert` keeps the earliest recorded origin and returns its value.
        self.origin.get_or_insert(frame);
        if let Some((&last, _)) = self.marks.range(..=frame).next_back()
            && frame - last < self.stride
        {
            return;
        }
        /// What:
        ///     `LIMIT` is the maximum number of marks the tree may hold,
        ///     derived from the byte-lookup window divided by the size of one entry.
        ///     `usize` matches map length comparisons;
        ///     `u32` would need casts and `u64` is wider than a length.
        /// Why:
        ///     The point cache uses the same budget as a lookup and thins as a track grows,
        ///     so seek memory stays bounded on long songs.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const LIMIT = Math.floor(WINDOW / entrySize);
        /// ```
        const LIMIT: usize = WINDOW as usize / size_of::<(u64, Mark)>();
        if self.marks.len() >= LIMIT {
            // What:
            //     `std::mem::take(&mut self.marks)` moves the whole map out and leaves an empty one in its place.
            //     `into_iter()` hands out its entries in order of their keys and frees the old map as it goes,
            //     `step_by(2)` lets the first through and then every second one,
            //     and `collect()` builds the new map from them.
            // Why:
            //     Every other mark goes, so the kept ones stay evenly spread over the whole track
            //     while a jump has at most twice as far to read on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.marks = new Map([...this.marks].filter((_, index) => index % 2 === 0));
            // ```
            self.marks = std::mem::take(&mut self.marks)
                .into_iter()
                .step_by(2)
                .collect();
            // Doubling the spacing halves the checkpoints while keeping coverage across the whole track.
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

    /// What:
    ///     `finished` records the measured duration in audible frames once the final block has been visited.
    /// Why:
    ///     Exclude a nonzero initial offset from displayed duration,
    ///     and let later duration queries answer from the exact value without rereading the file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finished(end: bigint): void {
    ///   this.exact = this.origin === undefined ? undefined : end - this.origin;
    /// }
    /// ```
    pub(super) fn finished(
        &mut self,
        end: u64,
    ) {
        // `checked_sub` gives `None` if the recorded end is somehow before the origin.
        self.exact = match self.origin {
            Some(start) => end.checked_sub(start),
            None => None,
        };
    }
}

/// What:
///     The `impl<R: Read + Seek> Reader<R>` block serves duration and seek requests on the open stream.
///     All public requests are relative to the first audible frame,
///     while returned packets retain absolute timestamps.
/// Why:
///     Duration estimation must never disturb the pending packet queue,
///     and a seek must restore the saved queue on every error just as the player's Symphonia fork did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Reader
/// ```
impl<R: Read + Seek> Reader<R> {
    /// What:
    ///     `known_duration_frames` estimates or returns the duration without any reads.
    ///     It prefers the exact end after EOF;
    ///     otherwise it uses Info.Duration after removing the initial delay and any known positive start offset.
    /// Why:
    ///     The player displays a duration as soon as a file opens,
    ///     even before it has fetched the final cluster or a held file has reached its end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// knownDurationFrames(): bigint | undefined {
    ///   if (this.index.exact !== undefined) return this.index.exact;
    ///   const declared = this.index.declared;
    ///   if (declared === undefined) return undefined;
    ///   const length = declared - BigInt(this.track.delay);
    ///   if (length < 0n) return undefined;
    ///   return length - (this.index.origin ?? 0n);
    /// }
    /// ```
    pub fn known_duration_frames(&self) -> Option<u64> {
        if self.index.exact.is_some() {
            return self.index.exact;
        }
        // `?` on `declared` and the checked subtraction stop when either is unknown or negative.
        let length = self
            .index
            .declared?
            .checked_sub(u64::from(self.track.delay))?;
        return length.checked_sub(self.index.origin.unwrap_or_default());
    }

    /// What:
    ///     `duration_frames` inspects the final indexed cluster,
    ///     restoring the pending packets and byte cursor.
    ///     When the stream has no trustworthy end within the lookup budget,
    ///     it returns `Ok(None)`.
    /// Why:
    ///     A complete file can report its exact audible duration by scanning the tail once,
    ///     while a held source without a known end keeps its previous estimate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// durationFrames(): bigint | undefined {
    ///   if (this.index.exact === undefined) this.reposition(undefined);
    ///   return this.index.exact;
    /// }
    /// ```
    pub fn duration_frames(&mut self) -> io::Result<Option<u64>> {
        if self.index.exact.is_none() {
            self.reposition(None)?;
        }
        return Ok(self.index.exact);
    }

    /// What:
    ///     `seek_to_frame` positions the next packet at or before `relative`,
    ///     a frame offset from the first sound.
    ///     Frame zero includes fully trimmed initial packets needed by the decoder.
    /// Why:
    ///     The player asks for a frame position and then calls `next_packet` expecting a packet that overlaps it;
    ///     a nearby visited AAC packet can be reused without reading or reallocating.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seekToFrame(relative: bigint): void {
    ///   if (nearVisitedAacMark(relative)) { this.resume(mark); return; }
    ///   this.reposition(relative);
    /// }
    /// ```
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
                // A failed resume must put the byte cursor back where the caller left it.
                self.input.restore(saved)?;
                return Err(error);
            }
            self.index.next_mark = frame.saturating_add(self.index.stride);
            return Ok(());
        }
        return self.reposition(Some(relative));
    }

    /// What:
    ///     `resume` installs a validated position without carrying buffered packets from another time.
    ///     `mark` supplies the byte offset,
    ///     cluster state and clock to restore.
    /// Why:
    ///     A seek must forget the queued packets and the ended flag,
    ///     and reset the next-mark throttle so subsequent reads record fresh checkpoints.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// resume(mark: Mark): void {
    ///   this.input.jump(mark.at);
    ///   this.cluster = mark.cluster;
    ///   this.clock = mark.clock;
    ///   this.index.nextMark = 0;
    ///   this.ready = [];
    ///   this.ended = false;
    /// }
    /// ```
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
    ///     `reposition` temporarily moves the packet queue out of the reader while looking up a frame.
    ///     `target: Option<u64>` is `Some(relative frame)` for a seek and `None` for a duration query.
    /// Why:
    ///     Restore on every error and after every duration query,
    ///     even from an EOF state,
    ///     so a failed seek never costs the player its last playback position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reposition(target?: bigint): void {
    ///   const saved = takeCursor(); const queued = this.ready; this.ready = [];
    ///   try { this.locate(target); } finally { if (failed || target === undefined) restore(saved, queued); }
    /// }
    /// ```
    fn reposition(
        &mut self,
        target: Option<u64>,
    ) -> io::Result<()> {
        // Save the exact cursor, cluster and clock so any failure can restore them together.
        let saved = Mark {
            at: self.input.at,
            cluster: self.cluster,
            clock: self.clock,
        };
        // `mem::take` moves the queue out and leaves an empty one for the lookup to use.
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
        // A duration query that exhausted the window returns its estimate instead of an error.
        if target.is_none() && exhausted {
            return Ok(());
        }
        return result;
    }

    /// What:
    ///     `locate` leaves the packet containing the target at the front,
    ///     or its predecessor in a gap.
    ///     `relative: Option<u64>` is `Some(frame)` for a seek and `None` to scan to the end for duration.
    /// Why:
    ///     It chooses between resuming the first cluster,
    ///     jumping to a nearby cue or cluster boundary,
    ///     and walking packets or headers forward until the target is covered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// locate(relative?: bigint): void {
    ///   if (relative === 0n) return this.resume(this.index.first);
    ///   // find origin, target, nearby mark; scan by header or by packet until target is covered
    /// }
    /// ```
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
        // `unwrap_or(u64::MAX)` makes a duration query seek beyond every frame.
        let target = origin.saturating_add(relative.unwrap_or(u64::MAX));
        let Some((&start, &known)) = self.index.marks.range(..=target).next_back() else {
            return Err(invalid("Matroska audio origin is missing"));
        };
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
                    // At EOF, leave the last packet available so the caller can play it.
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
}
