// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Read File details from a Matroska or WebM file without decoding packets or reading cluster bodies.
//!     Matroska is an EBML document:
//!     each element has an identifier,
//!     a variable-width size,
//!     and a payload whose children are nested within its declared end.
//! Why:
//!     RFC 9559 section 5 defines the identifiers,
//!     defaults and Segment-relative SeekPosition.
//!     File details only needs the EBML header,
//!     the first Segment's metadata sections,
//!     and the chunks after a cluster that a SeekHead points at.
//!     It follows the player's previous Symphonia reader's ordering of Info and track tags,
//!     then hands the fields to the common File details row builder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function read(source: ReadSeek, extension?: string): AudioFileFacts {
//!   const sections = scanSegment(source);
//!   return collectFacts(sections.info, sections.tracks, sections.tags, sections.chapters, sections.attachments);
//! }
//! ```

/// What:
///     `crate` names this package's own library modules.
///     From it this file imports the shared `AudioFileFacts` record,
///     the shared tag-record limit `MAX_TAG_RECORDS`,
///     and `format_name_for` to label the container from the document type and file ending.
/// Why:
///     The three format readers and the two apps share one facts shape,
///     one tag cap and one display-name table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AudioFileFacts } from './public_types.ts';
/// import { MAX_TAG_RECORDS } from './tags.ts';
/// import { formatNameFor } from './words.ts';
/// ```
use crate::{
    public_types::AudioFileFacts,
    tags::MAX_TAG_RECORDS,
    words::format_name_for,
};
/// What:
///     `monochromatic_audio_decode::matroska::elements::Input` is the shared EBML element reader from playback.
///     It enforces parent bounds,
///     reads variable-width identifiers and sizes,
///     jumps within its buffer,
///     and counts bytes actually read.
/// Why:
///     Playback and File details must agree on malformed element bounds,
///     and reusing the reader keeps cluster-skipping and integer validation identical.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Input } from '../../../audio-decode/core-rust/src/matroska_elements.ts';
/// ```
use monochromatic_audio_decode::matroska::elements::Input;
/// What:
///     `std::collections::BTreeMap` is Rust's ordered key-to-value map.
///     Its siblings `HashMap` and `Vec` are unordered lookup and ordered list.
///     `std::io` provides `io::Result` and `io::Error`;
///     `Error` is the owned error value and `ErrorKind` its broad category.
///     `Read` yields bytes and `Seek` moves the cursor.
/// Why:
///     SeekHead positions need to be visited in ascending file order with duplicate positions merged,
///     so the sorted map is the natural owner;
///     `HashMap` would need an explicit sort.
///     The reader returns `io::Error` values because it shares error handling with the other containers.
///     In TypeScript,
///     `Map` is built in and a thrown `Error` with a `kind` field plays the error role.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Map for the sorted positions, Error with kind for failures, a Uint8Array cursor for bytes.
/// const positions = new Map<number, number>();
/// ```
use std::{
    collections::BTreeMap,
    io::{
        self,
        Error,
        ErrorKind,
        Read,
        Seek,
    },
};

/// What:
///     The `chapters` module reads chapter editions and attachment pictures from their own elements.
/// Why:
///     Chapters and attachments have their own nested layouts,
///     and keeping them in a sibling file keeps this file's section scan short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as chapters from './matroska_chapters.ts';
/// ```
#[path = "matroska_chapters.rs"]
mod chapters;
/// What:
///     The `tags` module selects media and audio-track tags by their target and matches chapter titles by UID.
/// Why:
///     Tag targets decide which name replaces a song field,
///     and that filter belongs with the tag parser rather than the container scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as tags from './matroska_tags.ts';
/// ```
#[path = "matroska_tags.rs"]
mod tags;
/// What:
///     The `tracks` module reads Segment Info and TrackEntry fields and chooses the first audio track.
/// Why:
///     Sound layout and codec mapping are track concerns,
///     and the track reader also supplies the UID that tag targets match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as tracks from './matroska_tracks.ts';
/// ```
#[path = "matroska_tracks.rs"]
mod tracks;

/// What:
///     `EBML` is the four-byte element identifier of the top-level EBML document header.
///     It is an unsigned 32-bit identifier,
///     whose siblings `u64` and `usize` would be wider,
///     and `u32` holds every EBML identifier because RFC 8794 caps an identifier at four bytes.
/// Why:
///     The first element must be this header before any Segment is accepted,
///     and all element identifiers in this file share the same width and lookup style.
///     RFC 9559 section 5.1 gives each constant's identifier value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EBML = 0x1a45dfa3;
/// ```
const EBML: u32 = 0x1a45_dfa3;
/// `DOC_TYPE` is the EBML header's DocType string element,
/// whose value is `matroska` or `webm`.
const DOC_TYPE: u32 = 0x4282;
/// `SEGMENT` is the identifier of the single top-level Segment container.
const SEGMENT: u32 = 0x1853_8067;
/// `SEEK_HEAD` is the identifier of a SeekHead index element.
const SEEK_HEAD: u32 = 0x114d_9b74;
/// `INFO` is the Segment's Info section,
/// holding duration and timestamp scale.
const INFO: u32 = 0x1549_a966;
/// `TRACKS` is the Segment's Tracks section,
/// holding one TrackEntry per stream.
const TRACKS: u32 = 0x1654_ae6b;
/// `CLUSTER` is a media cluster;
/// the scan stops at the first one because packet bytes are not metadata.
const CLUSTER: u32 = 0x1f43_b675;
/// `CHAPTERS` is the Segment's chapter-edition section.
const CHAPTERS: u32 = 0x1043_a770;
/// `ATTACHMENTS` is the Segment's attachment section,
/// which can hold cover pictures.
const ATTACHMENTS: u32 = 0x1941_a469;
/// `TAGS` is the Segment's tag section;
/// a file may repeat it and each copy is visited in order.
const TAGS: u32 = 0x1254_c367;

/// What:
///     `invalid` builds an `io::Error` whose kind is `InvalidData`.
///     `reason` is a `&'static str`,
///     a borrowed string literal that lives for the whole program.
/// Why:
///     Every malformed field in this reader has a fixed explanation,
///     so a static message needs no allocation and still tells the caller what failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function invalid(reason: string): Error {
///   return Object.assign(new Error(reason), { kind: 'InvalidData' });
/// }
/// ```
fn invalid(reason: &'static str) -> Error {
    // `Error::new` builds a new error value with the InvalidData category and the fixed reason.
    return Error::new(ErrorKind::InvalidData, reason);
}

/// What:
///     `Span` is the absolute byte range of one sized master element's payload.
///     `start` and `end` are `u64` file offsets:
///     `u64` is the unsigned 64-bit sibling of `u32`,
///     `usize` and `i64`,
///     and is chosen because a Matroska file can exceed four gigabytes while byte offsets are never signed.
/// Why:
///     Sections are remembered by offset instead of copied,
///     and every nested walk checks its children against the parent's `end`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Span = { start: bigint; end: bigint };
/// ```
#[derive(Clone, Copy)]
struct Span {
    /// The absolute source byte where the element payload starts.
    start: u64,
    /// The absolute source byte one past the payload's last byte.
    end: u64,
}

/// What:
///     `Walker<'a, R>` visits the sized child elements of one master element in order.
///     `'a` is a lifetime tying its borrowed `Input` to the caller:
///     the walker may not outlive the input cursor it moves.
///     `R` is the concrete source type.
///     The walker remembers the previous child's end and skips any unread bytes before reading the next header.
/// Why:
///     Every section parser has the same loop:
///     check the parent bound,
///     read one child,
///     visit its payload,
///     then skip to its declared end.
///     A named walker replaces the repeated closure callback,
///     and lets a caller read fields through `input()` while the child is current.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Walker<R> {
///   constructor(private input: Input<R>, private span: Span) {}
///   next(): { id: number; span: Span } | undefined {
///     this.input.skip(this.previousEnd);
///     const child = this.input.next(this.span.end);
///     return child && { id: child.id, span: { start: this.input.position(), end: child.limit() } };
///   }
/// }
/// ```
struct Walker<'a, R> {
    /// The shared EBML cursor this walk visits.
    input: &'a mut Input<R>,
    /// The absolute end of the parent master element.
    end: u64,
    /// The end of the child just returned,
    /// skipped before the next one is read.
    pending_skip: Option<u64>,
}

/// What:
///     The `impl Walker` block holds construction and the one-child-at-a-time step.
/// Why:
///     Keeping the skip rule here stops every section parser from repeating it and from forgetting to adjust the cursor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Walker
/// ```
impl<'a, R: Read + Seek> Walker<'a, R> {
    /// What:
    ///     `new` positions the input at `span.start` and builds a walker bounded by `span.end`.
    /// Why:
    ///     A section remembered by Span may be read after other sections were visited,
    ///     so the walker must jump back to the section's start before its first child.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newWalker(input: Input<R>, span: Span): Walker<R> {
    ///   if (input.position() !== span.start) input.jump(span.start);
    ///   return new Walker(input, span);
    /// }
    /// ```
    fn new(
        input: &'a mut Input<R>,
        span: Span,
    ) -> io::Result<Self> {
        // A cursor already at the span start needs no seek; anything else jumps there.
        if input.position() != span.start {
            input.jump(span.start)?;
        }
        // `Ok(Self { ... })` wraps the new walker in the success variant of `io::Result`.
        return Ok(Self {
            input,
            end: span.end,
            pending_skip: None,
        });
    }

    /// What:
    ///     `next` returns the next child's identifier and payload span,
    ///     or `None` when the parent's declared end is reached.
    ///     `Some((id, span))` is the present `Option` variant carrying the child;
    ///     `None` is the absent one at the end.
    /// Why:
    ///     A child's payload may be shorter than its declared end,
    ///     so the next call first skips the previous child's unread tail.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// next(): [number, Span] | undefined {
    ///   if (this.pendingSkip !== undefined) this.input.skip(this.pendingSkip);
    ///   const child = this.input.next(this.end);
    ///   if (child === undefined) return undefined;
    ///   this.pendingSkip = child.limit();
    ///   return [child.id, { start: this.input.position(), end: child.limit() }];
    /// }
    /// ```
    fn next(&mut self) -> io::Result<Option<(u32, Span)>> {
        // `if let Some(end) = self.pending_skip.take()` moves a pending end out of the option;
        // `self.input.skip(end)?` advances past the previous child's unread bytes.
        if let Some(end) = self.pending_skip.take() {
            self.input.skip(end)?;
        }
        // `self.input.next(Some(self.end))?` reads one child header bounded by the parent's end,
        // and `let Some(child) else` returns `Ok(None)` when no child remains.
        let Some(child) = self.input.next(Some(self.end))? else {
            return Ok(None);
        };
        // `child.limit()?` computes the child's declared end and rejects an unknown size.
        let end = child.limit()?;
        // `self.input.position()` is where its payload begins.
        let span = Span {
            start: self.input.position(),
            end,
        };
        // Remember this end so the next call skips whatever this caller leaves unread.
        self.pending_skip = Some(end);
        // `Ok(Some((...)))` wraps the present child pair as the function's success result.
        return Ok(Some((child.id, span)));
    }

    /// What:
    ///     `input` returns a mutable borrow of the shared EBML cursor so the current child's fields can be read.
    /// Why:
    ///     The walker only finds payload spans;
    ///     the caller reads the child's values through the same cursor while the walker holds the borrow.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// input(): Input<R> { return this.input; }
    /// ```
    fn input(&mut self) -> &mut Input<R> {
        // Reborrow the stored mutable reference to the cursor.
        return self.input;
    }
}

/// What:
///     `metadata` reports whether an element identifier names a section File details keeps.
/// Why:
///     A SeekHead can point anywhere in the Segment,
///     including cue tables and potentially hours of clusters,
///     so only metadata section identifiers are indexed and visited.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function metadata(id: number): boolean {
///   return [INFO, TRACKS, TAGS, CHAPTERS, ATTACHMENTS].includes(id);
/// }
/// ```
fn metadata(id: u32) -> bool {
    // `matches!` tests the identifier against the five kept section constants.
    return matches!(id, INFO | TRACKS | TAGS | CHAPTERS | ATTACHMENTS);
}

/// What:
///     `references` follows SeekHead entries and records the absolute positions of metadata sections.
///     `table` is the SeekHead payload span,
///     `base` is the Segment's start offset used to resolve relative SeekPosition values,
///     and `positions` collects `(absolute offset, expected element id)` pairs.
/// Why:
///     RFC 9559 section 5.1.1 defines Seek,
///     SeekID and SeekPosition.
///     Metadata written after the first cluster is reachable only through this index,
///     and a repeated position is merged in the ordered map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function references(input: Input,R, table: Span, base: bigint, positions: Map<bigint, number>): void {
///   for (const seek of children(input, table)) {
///     const { id, position } = fieldsOf(seek);
///     if (id && position && metadata(id)) positions.set(base + position, id);
///   }
/// }
/// ```
fn references<R: Read + Seek>(
    input: &mut Input<R>,
    table: Span,
    base: u64,
    positions: &mut BTreeMap<u64, u32>,
) -> io::Result<()> {
    // Walk the SeekHead's child Seek entries.
    let mut entries = Walker::new(input, table)?;
    while let Some((id, entry)) = entries.next()? {
        // Only a Seek entry adds a target, and the shared record cap bounds the index.
        if id != 0x4dbb || positions.len() >= MAX_TAG_RECORDS {
            continue;
        }
        // `kind` holds the target element identifier and `offset` its absolute position once both are read.
        // `let mut kind = None` uses `Option` because either field can be missing from a truncated entry.
        let mut kind = None;
        let mut offset = None;
        // Walk the fields of this Seek entry.
        let mut fields = Walker::new(entries.input(), entry)?;
        while let Some((field, span)) = fields.next()? {
            match field {
                // `0x53ab` is SeekID; `integer(span.end, false)?` reads its unsigned big-endian value,
                // and `u32::try_from(...).ok()` keeps it only when it fits an element identifier.
                0x53ab => kind = u32::try_from(fields.input().integer(span.end, false)?).ok(),
                // `0x53ac` is SeekPosition; `base.checked_add(...)` makes the Segment-relative offset absolute.
                0x53ac => offset = base.checked_add(fields.input().integer(span.end, false)?),
                // Other Seek fields are not needed.
                _ => {}
            }
        }
        // `if let (Some(tag), Some(at)) = (kind, offset)` enters only when both fields were present,
        // and `metadata(tag)` keeps only a metadata section target.
        if let (Some(tag), Some(at)) = (kind, offset)
            && metadata(tag)
        {
            // `positions.insert(at, tag)` records the target, replacing a repeated position with the newer entry.
            positions.insert(at, tag);
        }
    }
    // `Ok(())` reports that every Seek entry was inspected.
    return Ok(());
}

/// What:
///     `Sections` remembers the payload spans of the Segment metadata sections found so far.
///     `info`,
///     `tracks`,
///     `chapters` and `attachments` are `Option<Span>` because each section may occur once or be absent;
///     `tags` is a `Vec<Span>` because RFC 9559 allows repeated Tags sections,
///     and each revision must be visited in file order.
///     `#[derive(Default)]` writes an empty value with every field absent or empty.
/// Why:
///     The scan first collects offsets and then reads sections by role,
///     so track selection does not depend on their physical order in the Segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sections = {
///   info?: Span; tracks?: Span; chapters?: Span; attachments?: Span; tags: Span[];
/// };
/// ```
#[derive(Default)]
struct Sections {
    /// The Info section span,
    /// when present.
    info: Option<Span>,
    /// The Tracks section span,
    /// when present.
    tracks: Option<Span>,
    /// The Chapters section span,
    /// when present.
    chapters: Option<Span>,
    /// The Attachments section span,
    /// when present.
    attachments: Option<Span>,
    /// Every Tags section span in the order the sections were found.
    tags: Vec<Span>,
}

/// What:
///     The `impl Sections` block records found sections and scans the Segment until the first cluster.
/// Why:
///     The scan combines the leading sections with SeekHead targets,
///     and the two methods share the section recording rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Sections
/// ```
impl Sections {
    /// What:
    ///     `record` stores one section span under its own field,
    ///     appending Tags spans while the shared record limit allows.
    /// Why:
    ///     The scan calls it for every metadata section it meets,
    ///     and a second Tags section must not overwrite the first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// record(id: number, span: Span): void {
    ///   if (id === INFO) this.info = span;
    ///   else if (id === TRACKS) this.tracks = span;
    ///   else if (id === CHAPTERS) this.chapters = span;
    ///   else if (id === ATTACHMENTS) this.attachments = span;
    ///   else if (id === TAGS && this.tags.length < MAX_TAG_RECORDS) this.tags.push(span);
    /// }
    /// ```
    fn record(
        &mut self,
        id: u32,
        span: Span,
    ) {
        match id {
            // Info appears once; a later copy replaces the remembered span.
            INFO => self.info = Some(span),
            // Tracks appears once; its span is kept for the track reader.
            TRACKS => self.tracks = Some(span),
            // Chapters appears once; its span is kept for the chapter reader.
            CHAPTERS => self.chapters = Some(span),
            // Attachments appears once; its span is kept for the picture reader.
            ATTACHMENTS => self.attachments = Some(span),
            // Repeated Tags sections are appended in order up to the shared limit.
            TAGS if self.tags.len() < MAX_TAG_RECORDS => self.tags.push(span),
            // Other identifiers are not recorded.
            _ => {}
        }
    }

    /// What:
    ///     `scan` walks the Segment's top-level children until the first Cluster,
    ///     records metadata sections,
    ///     follows any SeekHead,
    ///     and returns the collected spans.
    ///     `end` is the Segment's declared end or `None` for an open-ended Segment.
    /// Why:
    ///     Clusters can hold hours of playable media,
    ///     so stopping at the first Cluster keeps File details fast,
    ///     and SeekHead references then recover sections written after the cluster without reading its payload.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static scan(input: Input<R>, end?: bigint): Sections {
    ///   // walk segment children until CLUSTER or end; follow SeekHead after the cluster
    /// }
    /// ```
    fn scan<R: Read + Seek>(
        input: &mut Input<R>,
        end: Option<u64>,
    ) -> io::Result<Self> {
        // `input.position()` is the Segment body's start, which is the base for SeekPosition.
        let base = input.position();
        // `Self::default()` creates the empty section record.
        let mut sections = Self::default();
        // `BTreeMap::new()` creates an empty ordered map for SeekHead targets.
        let mut positions = BTreeMap::new();
        // `cluster_end` remembers where the stopping cluster ended, or `None` when the scan reached the Segment end.
        let mut cluster_end = None;
        // Walk top-level Segment children, including the unknown-size open-segment form.
        while let Some(child) = input.next_segment_child(end)? {
            // Stop at the first Cluster; its payload is media, not metadata.
            if child.id == CLUSTER {
                cluster_end = child.end;
                break;
            }
            // A sized child has a limit; `child.limit()?` rejects an unknown size.
            let span = Span {
                start: input.position(),
                end: child.limit()?,
            };
            // A SeekHead is followed immediately; every other metadata section is recorded.
            if child.id == SEEK_HEAD {
                references(input, span, base, &mut positions)?;
            } else {
                sections.record(child.id, span);
            }
            // Skip the child's payload if the visitor did not consume it.
            input.skip(span.end)?;
        }
        // What:
        //     `previous` is the earliest absolute offset at which a SeekHead target may still be read.
        //     It starts at the end of the cluster that stopped the leading scan,
        //     or at the current cursor when no cluster was seen.
        // Why:
        //     A stale index cannot turn packet bytes inside a sized Cluster into tags,
        //     so any target before this offset is ignored.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let previous = clusterEnd ?? input.position();
        // ```
        let mut previous = cluster_end.unwrap_or(input.position());
        // Visits SeekHead targets in ascending absolute offset order.
        for (at, expected) in positions {
            // Ignore targets before the stop point, past the Segment end, or out of file order.
            if at < previous {
                continue;
            }
            if let Some(limit) = end {
                if at >= limit {
                    continue;
                }
            }
            // Jump to the target offset and read one element header.
            input.jump(at)?;
            // `if let Some(child) = input.next(end)?` reads only when the target still starts an element.
            if let Some(child) = input.next(end)?
                && child.id == expected
            {
                // The target must still hold the element type the index named.
                let span = Span {
                    start: input.position(),
                    end: child.limit()?,
                };
                // Record the found section and advance the earliest allowed next target.
                sections.record(child.id, span);
                previous = span.end;
            }
        }
        // `Ok(sections)` wraps the collected section spans in the success result.
        return Ok(sections);
    }
}

/// What:
///     `read` parses the EBML document header,
///     then finds facts only in that document's first Segment.
///     `source` is a mutable borrow of any readable seekable handle,
///     and `extension` is the optional file ending used to label WebM.
/// Why:
///     A Matroska file has one EBML header and one Segment,
///     and every section is read by role only after the scan proves its bounds.
///     A missing or wrong document type or a malformed scalar is returned as an `io::Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function read(source: ReadSeek, extension?: string): AudioFileFacts {
///   // open Input, read EBML header, find Segment, scan and parse sections
/// }
/// ```
pub(crate) fn read<R: Read + Seek>(
    source: &mut R,
    extension: Option<&str>,
) -> io::Result<AudioFileFacts> {
    // `Input::open(source)?` wraps the source in the shared buffered EBML cursor.
    let mut input = Input::open(source)?;
    // What:
    //     `input.next(None)?` reads the first top-level EBML header element,
    //     with no parent limit and `None` when the file is empty.
    //     `let Some(header) else` returns the missing-header error early.
    // Why:
    //     Without the EBML header the file is not an EBML document and no element boundary can be trusted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const header = input.next(undefined);
    // if (header === undefined) throw invalid('missing EBML header');
    // ```
    let Some(header) = input.next(None)? else {
        // `Err(invalid(...))` returns the fixed InvalidData error.
        return Err(invalid("missing EBML header"));
    };
    // The first element must be the EBML header identifier.
    if header.id != EBML {
        return Err(invalid("not an EBML file"));
    }
    // `Span { ... }` is the EBML header's payload range, starting at the cursor after its variable header.
    let document = Span {
        start: input.position(),
        end: header.limit()?,
    };
    // `container` stores the accepted DocType name after the header walk.
    let mut container = None;
    // Walk the EBML header's children looking for DocType.
    let mut header_fields = Walker::new(&mut input, document)?;
    while let Some((id, span)) = header_fields.next()? {
        if id == DOC_TYPE {
            // `tracks::text(header_fields.input(), span)?` reads the string payload,
            // and `match value.as_str()` maps the two container spellings.
            let value = tracks::text(header_fields.input(), span)?;
            container = match value.as_str() {
                "matroska" => Some("matroska"),
                "webm" => Some("webm"),
                _ => None,
            };
        }
    }
    // What:
    //     `let Some(kind) = container else` returns the error immediately when DocType was absent or unknown.
    // Why:
    //     Only the two known document types have a format label and track layout this reader understands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (container === undefined) throw invalid('unknown Matroska document type');
    // const kind = container;
    // ```
    let Some(kind) = container else {
        return Err(invalid("unknown Matroska document type"));
    };
    // The next top-level element must be the Segment.
    let Some(segment) = input.next(None)? else {
        return Err(invalid("missing Matroska segment"));
    };
    if segment.id != SEGMENT {
        return Err(invalid("missing Matroska segment"));
    }
    // Scan the Segment's metadata sections, stopping at the first Cluster and following SeekHead targets.
    let sections = Sections::scan(&mut input, segment.end)?;
    // Info is mandatory for the timestamp scale and optional duration.
    let Some(info) = sections.info else {
        return Err(invalid("missing Matroska Info"));
    };
    // Tracks is mandatory because the selected audio track supplies the sound layout and tag UID.
    let Some(entries) = sections.tracks else {
        return Err(invalid("missing Matroska Tracks"));
    };
    // `AudioFileFacts::default()` builds an empty facts record to fill in the reader.
    let mut facts = AudioFileFacts::default();
    // `tracks::info(...)` reads duration and fallback title and returns the Info title.
    let title = tracks::info(&mut input, info, &mut facts)?;
    // `tracks::read(...)` selects the first audio track and fills the sound layout.
    let audio = tracks::read(&mut input, entries, &mut facts)?;
    // `format_name_for(kind, audio.codec, extension)` turns the container and codec into the display label.
    facts.format_name = format_name_for(kind, audio.codec, extension);
    // `tags::read(...)` selects media and audio-track tags and returns per-chapter titles keyed by UID.
    let titles = tags::read(&mut input, &sections.tags, audio.uid, title, &mut facts)?;
    // Chapters are optional and use the tag titles when a chapter has none of its own.
    if let Some(span) = sections.chapters {
        chapters::read(&mut input, span, &titles, &mut facts)?;
    }
    // Attachments are optional and contribute only cover-picture rows.
    if let Some(span) = sections.attachments {
        chapters::pictures(&mut input, span, &mut facts)?;
    }
    // `Ok(facts)` wraps the finished record in the success variant of `io::Result`.
    return Ok(facts);
}

/// What:
///     The `tests` module loads the Matroska reader's unit tests from a sidecar file.
/// Why:
///     Tests stay beside the code without counting toward the shipped file's size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './matroska_tests.ts';
/// ```
#[cfg(test)]
#[path = "matroska_tests.rs"]
mod tests;
