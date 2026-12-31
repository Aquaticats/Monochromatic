//! What:
//!     Streams ISO/IEC 14496-12 movie fragments for one selected audio track
//!     while retaining a compact index of packet byte ranges and timing runs.
//!     A movie fragment is one `moof` box holding a movie fragment header and track fragments,
//!     followed by the `mdat` box holding the compressed audio bytes its runs point at.
//! Why:
//!     A fragmented MP4 or M4A can be played as fragments arrive,
//!     and seeking to a later fragment must read the skipped fragments without storing their packet bytes.
//!     Section 4 of the W3C ISO BMFF byte stream format describes media segments.
//!     Every selected run's bytes must be checked against a declared `mdat` box before any offset is published.
//!     Compare FFmpeg n9.1 `libavformat/mov.c` and the pinned fork's `stream.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Fragments {
//!   constructor(movie: Movie, extensions: Uint8Array, selected: number, clock: Clock);
//!   packetRange(number: number): [bigint, number] | undefined;
//!   extend(source: ReadSeek, clock: Clock): void;
//! }
//! ```

/// What:
///     `super` names the parent `mp4` module.
///     From it this file imports the box helpers `child`,
///     `field`,
///     `next`,
///     `required` and `word`,
///     the two error constructors `invalid` and `unsupported`,
///     and the root module's `root` namespace and `Movie` record.
///     `child` finds one child box by type,
///     `next` walks sibling boxes,
///     `required` fails when one is missing,
///     `word` reads a big-endian 32-bit field and `field` reads any fixed-width field.
/// Why:
///     Fragment parsing reads the same bounded boxes as the progressive reader
///     and needs the movie's byte origin,
///     end and segment-index list to continue where the movie header ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { child, field, next, required, word, invalid, unsupported, root, Movie } from './mp4.ts';
/// ```
use super::{
    boxes::{
        child,
        field,
        next,
        required,
        word,
    },
    invalid,
    root::{
        self,
        Movie,
    },
    unsupported,
};
/// What:
///     `Clock` is the presentation clock that grows as each audio fragment becomes readable.
/// Why:
///     A fragment's `trun` rows carry media durations and decode times,
///     and `Clock::extend` appends those timing runs only after the whole fragment has been validated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Clock } from './mp4_clock.ts';
/// ```
use crate::mp4_clock::Clock;
/// What:
///     `std::collections::HashMap` is Rust's hash map collection,
///     a key-to-value table.
///     Its siblings `BTreeMap` keep keys sorted and `Vec` stores an ordered list.
///     `Read` and `Seek` are the standard traits for reading bytes and moving a cursor,
///     and `io` is the module path for `io::Result` and `io::Error`.
/// Why:
///     `HashMap<u32, TrackDefaults>` stores one `trex` default set per track id with average constant lookup,
///     and the track ids are dense enough that no sorted order is needed.
///     `BTreeMap` would add ordering this file never reads,
///     while `Vec` would require a linear search for every track fragment.
///     `Read + Seek` lets `extend` move through a held download or a complete file through one generic source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReadSeek } from './mp4.ts';
/// const trackDefaults = new Map<number, TrackDefaults>();
/// ```
use std::{
    collections::HashMap,
    io::{
        self,
        Read,
        Seek,
    },
};

/// What:
///     The `duration` module reads duration hints from `sidx`,
///     `mehd` and `mdhd` headers for the selected track.
/// Why:
///     A fragmented movie may declare an estimate before all fragments arrive,
///     and this file asks it once while constructing the fragment state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hint } from './mp4_fragment_duration.ts';
/// ```
#[path = "mp4_fragment_duration.rs"]
mod duration;
/// What:
///     The `runs` module parses `tfhd` and `trun` boxes into track fragments and track runs.
/// Why:
///     The byte offsets and timing of each fragment's samples are parsed in a sibling file
///     that owns the row layout and flag checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runs from './mp4_fragment_runs.ts';
/// ```
#[path = "mp4_fragment_runs.rs"]
mod runs;

/// What:
///     `TrackDefaults` holds the default sample description index,
///     duration and byte size
///     that the movie's `mvex` box declares for one track in its `trex` box.
/// Why:
///     A `tfhd` box omits fields that equal these defaults,
///     so a track fragment parser needs them before it can resolve its runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TrackDefaults = { description: number; duration: number; size: number };
/// ```
struct TrackDefaults {
    /// What:
    ///     `description: u32` is the default sample description index,
    ///     which one entry of the track's `stsd` table the fragment's samples use.
    ///     Audio accepts only index one,
    ///     the single audio description this reader parses.
    /// Why:
    ///     A `tfhd` may inherit or override this index,
    ///     and a different index could mean a different codec or layout than the track description says.
    ///     `u32` matches the `trex` and `tfhd` field width;
    ///     `u64`,
    ///     `i32` and `usize` are wider or signed than the format's 32-bit index.
    description: u32,
    /// What:
    ///     `duration: u32` is the default sample duration in media ticks for runs that omit per-row durations.
    /// Why:
    ///     A compact run of equal packets stores its duration once here instead of in every row.
    ///     `u32` matches the 32-bit `trex` and `tfhd` field.
    duration: u32,
    /// What:
    ///     `size: u32` is the default sample byte size for runs that omit per-row sizes.
    /// Why:
    ///     A fixed-width run needs one width for all its packets,
    ///     and packet byte ranges are computed by multiplying that width by the packet offset.
    ///     `u32` matches the 32-bit `trex` and `tfhd` field.
    size: u32,
}

/// What:
///     `PendingFragment` is one movie fragment's parsed timing and packet runs before they become visible to the reader.
///     It starts with the current packet count and clock tick,
///     collects runs and timing rows from the fragment's `traf` boxes,
///     and is published only after media bounds are checked.
/// Why:
///     A cancelled header read discards only this fragment and leaves the preceding index intact.
///     Keeping the pending values separate from the live index makes that rollback automatic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingFragment = {
///   nextPacket: number;
///   largestPacket: number;
///   packetRuns: TrackRun[];
///   timingRuns: Array<[number, number]>;
///   nextTick: bigint;
///   decodeOrigin?: bigint;
/// };
/// ```
struct PendingFragment {
    /// What:
    ///     `next_packet: u32` is the number the next packet in this fragment will receive,
    ///     starting at the clock's current packet count and advancing by every selected run's sample count.
    /// Why:
    ///     New runs must append after already indexed packets so the run list stays sorted by packet number.
    ///     `u32` matches the clock's packet count and numbering;
    ///     `u64`,
    ///     `i32` and `usize` are wider,
    ///     signed,
    ///     or platform-sized.
    next_packet: u32,
    /// What:
    ///     `largest_packet: usize` is the largest selected packet byte length found in this fragment.
    /// Why:
    ///     The reader exposes a largest-packet bound to size its buffer,
    ///     and a pending fragment holds its own maximum until the whole fragment is accepted.
    ///     `usize` matches the slice length arithmetic used to size buffers;
    ///     `u32` could overflow a length on a 64-bit host,
    ///     `u64` would need casts,
    ///     and `i64` is signed.
    largest_packet: usize,
    /// What:
    ///     `packet_runs: Vec<runs::TrackRun>` owns the selected track's runs parsed from this fragment.
    ///     `Vec<T>` is a growable heap list of `T`,
    ///     like `T[]` in TS;
    ///     its siblings `&[T]` and `[T; N]` borrow or fix the length.
    /// Why:
    ///     A fragment has a variable number of `trun` boxes,
    ///     so the runs are collected in a list while the fragment is parsed and appended to the index on acceptance.
    ///     `&[TrackRun]` could not be owned by the fragment state,
    ///     and `[TrackRun; N]` needs a compile-time count.
    packet_runs: Vec<runs::TrackRun>,
    /// What:
    ///     `timing_runs: Vec<(u32, u32)>` holds pairs of sample count and duration in media ticks
    ///     for the selected track's runs that are not merged into adjacent equal durations yet.
    ///     A tuple is a fixed group of values,
    ///     here `count` first and `delta` second.
    /// Why:
    ///     `Clock::extend` takes the whole fragment's timing rows at once and can fail before changing the clock,
    ///     so they wait here until the fragment's media bounds have been checked.
    ///     A flat `Vec` of pairs needs no struct allocation per row;
    ///     a `HashMap` would lose the order the rows were declared in.
    timing_runs: Vec<(u32, u32)>,
    /// What:
    ///     `next_tick: u64` is the clock's next media tick after the timing rows added so far,
    ///     used to validate a `tfdt` decode time as equal to this value plus the fragment origin.
    /// Why:
    ///     A fragment with a discontinuous decode time must be rejected before its packets reach the index.
    ///     `u64` matches cumulative media ticks that can exceed `u32`;
    ///     `u32`,
    ///     `i32` and `usize` would overflow or vary by platform.
    next_tick: u64,
    /// What:
    ///     `decode_origin: Option<u64>` is the saved decode time of this track's first sample,
    ///     fixed on the first `tfdt` seen.
    ///     It records that decode time while the pending fragment starts at packet zero,
    ///     and otherwise records zero.
    ///     `Option<T>` is Rust's `T | undefined`,
    ///     with `Some(value)` and `None` variants.
    /// Why:
    ///     The first decode time can be nonzero for an excerpt,
    ///     and every later fragment's decode time must equal the origin plus the accumulated ticks.
    ///     `None` means no selected `tfdt` has fixed the origin yet;
    ///     a bare `u64` with zero would confuse an excerpt origin with a real zero start.
    decode_origin: Option<u64>,
}

/// What:
///     The `impl PendingFragment` block holds timing accumulation and decode-time validation for one pending fragment.
/// Why:
///     Both checks mutate the pending fragment and return an `io::Result<()>` so the fragment reader can reject bad data
///     before it touches the live clock or index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on PendingFragment
/// ```
impl PendingFragment {
    /// What:
    ///     `add_timing` appends `count` samples of `delta` media ticks to this fragment's timing list
    ///     and advances its next tick by `count * delta`.
    /// Why:
    ///     Adjacent runs with the same duration are merged into one pair to keep the timing list compact,
    ///     and the tick cursor must grow by the same amount the clock will grow later.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// addTiming(count: number, delta: number): void {
    ///   const last = this.timingRuns.at(-1);
    ///   if (last && last[1] === delta) last[0] += count;
    ///   else this.timingRuns.push([count, delta]);
    ///   this.nextTick += BigInt(count) * BigInt(delta);
    /// }
    /// ```
    fn add_timing(
        &mut self,
        count: u32,
        delta: u32,
    ) -> io::Result<()> {
        // What:
        //     `self.timing_runs.last_mut()` returns `Option<&mut (u32, u32)>` pointing at the last pair for editing.
        //     `if let Some((length, previous)) = ... && *previous == delta` enters only when a pair exists
        //     and its second field equals the new delta; `*previous` reads the value through the mutable borrow.
        // Why:
        //     Equal adjacent durations merge into one timing row, while a new duration needs a fresh pair.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const last = this.timingRuns[this.timingRuns.length - 1];
        // if (last && last[1] === delta) { last[0] = checkedAdd(last[0], count); }
        // else { this.timingRuns.push([count, delta]); }
        // ```
        if let Some((length, previous)) = self.timing_runs.last_mut()
            && *previous == delta
        {
            // `checked_add` returns `None` on overflow; `let ... else` returns the invalid error without wrapping the count.
            let Some(next_length) = length.checked_add(count) else {
                // Return the overflow error instead of wrapping the duration run count.
                return Err(invalid("MP4 run count overflow"));
            };
            *length = next_length;
        } else {
            // `try_reserve(1)` reserves one more pair and turns allocation failure into an `io::Error`.
            self.timing_runs.try_reserve(1).map_err(io::Error::other)?;
            // Append the new pair of count and duration.
            self.timing_runs.push((count, delta));
        }
        // Add the new duration in ticks to the pending cursor, checking for overflow.
        let Some(next_tick) = self
            .next_tick
            .checked_add(u64::from(count) * u64::from(delta))
        else {
            // Return the overflow error when the fragment timeline exceeds `u64`.
            return Err(invalid("MP4 fragment time overflow"));
        };
        self.next_tick = next_tick;
        // `Ok(())` reports the timing pair was recorded.
        return Ok(());
    }

    /// What:
    ///     `check_time` validates a `tfdt` decode-time box against the fragment timeline.
    ///     `bytes` is the box body starting at its FullBox version and flags word.
    ///     Version zero carries a 32-bit decode time after eight bytes of body,
    ///     and version one (`0x0100_0000` in the flags word) carries a 64-bit one after twelve bytes.
    ///     The first decode time can be nonzero for an excerpt,
    ///     and subsequent fragments must be continuous on that same time base.
    /// Why:
    ///     A discontinuity would place later packets at the wrong audible frame without any corrupt sample bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// checkTime(bytes: Uint8Array): void {
    ///   const time = decodeTfdt(bytes);
    ///   const origin = this.decodeOrigin ??= this.nextPacket === 0 ? time : 0n;
    ///   if (time - origin !== BigInt(this.nextTick)) throw unsupported("discontinuous MP4 fragment time");
    /// }
    /// ```
    fn check_time(
        &mut self,
        bytes: &[u8],
    ) -> io::Result<()> {
        // What:
        //     `match word(bytes, 0)?` reads the version-and-flags word and chooses the decode-time width by version.
        //     `0 if bytes.len() == 8` matches version zero with an eight-byte body and reads a 32-bit time at offset four.
        //     `0x0100_0000 if bytes.len() == 12` matches version one with a twelve-byte body and reads a 64-bit time.
        //     `_` is the remaining arm that returns the invalid error.
        // Why:
        //     A body of the wrong length or version would read bytes that belong to no decode time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let time: bigint;
        // const header = readU32(bytes, 0);
        // if (header === 0 && bytes.length === 8) time = BigInt(readU32(bytes, 4));
        // else if (header === 0x01000000 && bytes.length === 12) time = readU64(bytes, 4);
        // else throw invalid("invalid MP4 fragment decode time");
        // ```
        let time = match word(bytes, 0)? {
            // Version zero: one big-endian 32-bit decode time after the eight-byte header.
            0 if bytes.len() == 8 => u64::from(word(bytes, 4)?),
            // Version one: one big-endian 64-bit decode time after the twelve-byte header.
            0x0100_0000 if bytes.len() == 12 => u64::from_be_bytes(field(bytes, 4)?),
            // Any other version or body length cannot be a valid decode time.
            _ => return Err(invalid("invalid MP4 fragment decode time")),
        };
        // What:
        //     `self.decode_origin.get_or_insert(default)` returns `&mut u64` to the stored origin,
        //     inserting `default` when the option was `None`.
        //     The default is the first decode time when this is the first selected packet, otherwise zero.
        //     `*origin` reads the stored value through the borrowed reference.
        // Why:
        //     An excerpt's first decode time sets the origin once, and later fragments must stay relative to it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const origin = (this.decodeOrigin ??= this.nextPacket === 0 ? time : 0n);
        // ```
        let origin = self
            .decode_origin
            .get_or_insert(if self.next_packet == 0 { time } else { 0 });
        // Compare the time past the origin with the accumulated ticks, subtracting only when no underflow happens.
        if time.checked_sub(*origin) != Some(self.next_tick) {
            // Return the unsupported-discontinuity error when the fragment does not continue the timeline.
            return Err(unsupported("discontinuous MP4 fragment time"));
        }
        // `Ok(())` reports the decode time agrees with the fragment's accumulated duration.
        return Ok(());
    }
}

/// What:
///     `Fragments` is the streaming state for the selected audio track in a fragmented movie.
///     It owns the track default table,
///     the remaining top-level byte range,
///     the growing packet run index,
///     the largest packet bound,
///     the advertised duration hint and a pending seek target.
/// Why:
///     The reader creates one `Fragments` at open and calls `extend` whenever its packet cursor reaches the indexed end.
///     The state stays compact because each run stores one width and at most one cumulative offset per packet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Fragments {
///   private trackDefaults: Map<number, TrackDefaults>;
///   private packetRuns: TrackRun[];
///   largestPacket = 0;
///   durationHint?: bigint;
///   seekTarget?: bigint;
/// }
/// ```
pub(super) struct Fragments {
    /// What:
    ///     `track_defaults: HashMap<u32, TrackDefaults>` maps each track id in the movie's `mvex` box to its `trex` defaults.
    /// Why:
    ///     A `tfhd` names a track id and inherits unspecified fields from that track's defaults.
    ///     The hash map finds them by id without scanning every default entry for every track fragment.
    track_defaults: HashMap<u32, TrackDefaults>,
    /// What:
    ///     `selected: u32` is the track id chosen for audio.
    /// Why:
    ///     Only this track's runs and timing are retained,
    ///     while other tracks' fragments are parsed for offsets but discarded.
    ///     `u32` matches the `tkhd` and `tfhd` track id field.
    selected: u32,
    /// What:
    ///     `file_origin: u64` is the absolute source byte where the MP4 file starts,
    ///     usually zero and nonzero after a leading tag or padding.
    /// Why:
    ///     Explicit `tfhd` base offsets are relative to the beginning of the input file,
    ///     and this value converts them to absolute source offsets.
    ///     `u64` matches file offsets;
    ///     `u32` would wrap on large files and `usize` varies by platform.
    file_origin: u64,
    /// What:
    ///     `next_box: u64` is the absolute source byte where `extend` starts looking for the next top-level box.
    /// Why:
    ///     On construction it is the byte after the movie header or first fragment boundary,
    ///     and each accepted fragment moves it to the next unread box.
    ///     `u64` matches absolute source offsets.
    next_box: u64,
    /// What:
    ///     `source_limit: u64` is the absolute source byte where the top-level box walk must stop,
    ///     the file length for a complete source or `u64::MAX` for a held one.
    /// Why:
    ///     A held source has no known end,
    ///     and the reader must still stop at an invalid box or the file's declared boundary.
    ///     `u64` holds both finite file lengths and the unbounded sentinel.
    source_limit: u64,
    /// What:
    ///     `decode_origin: Option<u64>` is the saved decode time of this track's first sample,
    ///     or `None` until the first selected fragment supplies a `tfdt`.
    /// Why:
    ///     Each later fragment compares its decode time with this origin plus the clock's ticks,
    ///     so a discontinuity is caught across fragments.
    ///     `Option` separates an unfixed origin from a real zero start.
    decode_origin: Option<u64>,
    /// What:
    ///     `packet_limit: usize` is the largest packet byte size the caller will accept from a fragment.
    /// Why:
    ///     A malformed `trun` can declare a packet larger than the caller's allowance,
    ///     and the run parser rejects it before storing a range.
    ///     `usize` matches the metadata and slice size arithmetic in the reader.
    packet_limit: usize,
    /// What:
    ///     `allowance: usize` is the largest metadata payload this fragment reader may retain for one fragment.
    /// Why:
    ///     Reading a fragment's `moof` body into a temporary vector is bounded by the caller's metadata allowance,
    ///     so a large box cannot allocate without a cap.
    ///     `usize` matches the byte budget type used throughout the reader.
    allowance: usize,
    /// What:
    ///     `packet_runs: Vec<runs::TrackRun>` owns the accepted runs of selected packets in ascending packet order.
    /// Why:
    ///     `packet_range` binary-searches this list by the run's first packet,
    ///     and runs are appended as fragments are accepted.
    packet_runs: Vec<runs::TrackRun>,
    /// What:
    ///     `largest_packet: usize` is the largest selected packet byte length seen in accepted runs.
    /// Why:
    ///     The reader exposes it through `largest_packet_bytes` so playback can size its packet buffer.
    ///     `usize` matches slice length arithmetic.
    pub(super) largest_packet: usize,
    /// What:
    ///     `duration_hint: Option<u64>` is an advertised duration in output frames from `sidx`,
    ///     `mehd` or `mdhd`,
    ///     or `None` when the file advertises none.
    /// Why:
    ///     A fragmented movie may omit its duration until the final fragment,
    ///     and the player shows the hint while playback continues to read fragments on demand.
    ///     `u64` matches the clock's frame counts;
    ///     `Option` keeps an absent hint distinct from zero.
    pub(super) duration_hint: Option<u64>,
    /// What:
    ///     `seek_target: Option<u64>` is the output frame a seek requested before its fragment was indexed,
    ///     or `None` when no seek is waiting for more fragments.
    /// Why:
    ///     `extend` keeps reading fragments until the clock reaches this target,
    ///     then moves the packet cursor to the containing packet.
    ///     `u64` matches the clock's frame positions;
    ///     `Option` keeps an absent target distinct from frame zero.
    pub(super) seek_target: Option<u64>,
}

/// What:
///     The `impl Fragments` block holds construction,
///     packet lookup,
///     fragment parsing and on-demand streaming.
/// Why:
///     The reader calls these methods to open the fragment state and to extend its index one fragment at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Fragments
/// ```
impl Fragments {
    /// What:
    ///     `new` builds the fragment state from the movie metadata,
    ///     its `mvex` extension bytes and the selected track id.
    ///     It reads every `trex` default,
    ///     requires the selected track to have one,
    ///     and computes the initial duration hint.
    /// Why:
    ///     Opening validates the movie-level defaults before any fragment arrives,
    ///     so a bad or missing audio default is an open-time refusal rather than a delayed packet error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(movie: Movie, extensions: Uint8Array, selected: number, clock: Clock, mediaHeader: Uint8Array, packetLimit: number, allowance: number): Fragments
    /// ```
    pub(super) fn new(
        movie: &Movie,
        extensions: &[u8],
        selected: u32,
        clock: &Clock,
        media_header: &[u8],
        packet_limit: usize,
        allowance: usize,
    ) -> io::Result<Self> {
        // Create the empty default table before walking the `mvex` children.
        let mut track_defaults = HashMap::new();
        // `extensions` is the `mvex` body; copy its slice into a cursor that `next` advances over child boxes.
        let mut boxes = extensions;
        // What:
        //     `while let Some((tag, body)) = next(&mut boxes)?` loops while child boxes remain,
        //     binding the four-byte box type to `tag` and its body slice to `body`.
        //     The `?` returns a malformed-box error immediately.
        // Why:
        //     The `mvex` box can hold more boxes than just `trex`, and each `trex` default set must be read in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (boxes.length > 0) {
        //   const { tag, body } = nextBox(boxes);
        // }
        // ```
        while let Some((tag, body)) = next(&mut boxes)? {
            // Ignore every child box except the track defaults box.
            if &tag != b"trex" {
                continue;
            }
            // A `trex` body is a zero-version FullBox holding six 32-bit words, of which the first is the version-and-flags word.
            if body.len() != size_of::<[u32; 6]>() || word(body, 0)? != 0 {
                // Return the invalid-defaults error when the version, flags or body length is wrong.
                return Err(invalid("invalid MP4 track defaults"));
            }
            // The track id sits after the version-and-flags word.
            let id = word(body, 4)?;
            // Read the three retained defaults: description index at byte eight, duration at twelve and size at sixteen.
            let defaults = TrackDefaults {
                description: word(body, 8)?,
                duration: word(body, 12)?,
                size: word(body, 16)?,
            };
            // Reserve one more table entry, turning allocation failure into an `io::Error`.
            track_defaults.try_reserve(1).map_err(io::Error::other)?;
            // A zero track id or a repeated id cannot identify one track's defaults.
            if id == 0 || track_defaults.insert(id, defaults).is_some() {
                // Return the invalid-id error when the id is zero or already present.
                return Err(invalid("duplicate or zero MP4 track id"));
            }
        }
        // The selected audio track must have a default set so a later `tfhd` can inherit from it.
        if !track_defaults.contains_key(&selected) {
            // Return the invalid-defaults error when the audio id has no `trex` entry.
            return Err(invalid("missing MP4 audio track defaults"));
        }
        // Read the movie time scale from `mvhd` to convert an advertised `mehd` duration.
        let movie_rate = super::rate(required(&movie.metadata, b"mvhd")?)?;
        // Ask the duration helper for a sidx, mehd or mdhd estimate for the selected track.
        let hint = duration::hint(
            clock,
            selected,
            &movie.indices,
            movie.limit,
            extensions,
            movie_rate,
            media_header,
        )?;
        // Return the initialized fragment state with an empty run index and no pending seek.
        return Ok(Self {
            track_defaults,
            selected,
            file_origin: movie.origin,
            next_box: movie.at,
            source_limit: movie.limit,
            decode_origin: None,
            packet_limit,
            allowance,
            packet_runs: Vec::new(),
            largest_packet: 0,
            duration_hint: hint,
            seek_target: None,
        });
    }

    /// What:
    ///     `packet_range` returns the absolute source byte offset and byte length of selected packet `number`,
    ///     using the last accepted run whose first packet is at or before that number.
    ///     It returns `None` when no accepted run starts at or before the number.
    /// Why:
    ///     The reader asks this before reading a packet twice:
    ///     once before a fragment is indexed and again after the index grows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// packetRange(number: number): [bigint, number] | undefined {
    ///   const run = this.findRunAtOrBefore(number);
    ///   return run ? run.packetRange(number) : undefined;
    /// }
    /// ```
    pub(super) fn packet_range(
        &self,
        number: u32,
    ) -> Option<(u64, usize)> {
        // Find the first run whose first packet is greater than `number` by a manual binary search over the sorted runs.
        let mut low = 0;
        let mut high = self.packet_runs.len();
        while low < high {
            let middle = low + (high - low) / 2;
            if self.packet_runs[middle].first_packet <= number {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        // What:
        //     `low.checked_sub(1)?` subtracts one from the insertion point and, through the `?`
        //     operator on an `Option`, returns `None` from this function when `low` is zero.
        // Why:
        //     The run containing `number` is the one just before the insertion point;
        //     when the search point is zero, no run covers any packet yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (low === 0) return undefined;
        // const index = low - 1;
        // ```
        let index = low.checked_sub(1)?;
        // `Some(...)` wraps the run's `(offset, length)` pair as the present `Option` result.
        return Some(self.packet_runs[index].packet_range(number));
    }

    /// What:
    ///     `finished` reports whether the top-level box walk has reached the end of the source range.
    /// Why:
    ///     The reader stops extending at this point and reports the end of the track.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finished(): boolean { return this.nextBox >= this.sourceLimit; }
    /// ```
    pub(super) fn finished(&self) -> bool {
        // A next-box position at or past the source limit has no unread box left.
        return self.next_box >= self.source_limit;
    }

    /// What:
    ///     `parse_fragment` parses one `moof` body into a `PendingFragment`.
    ///     `boxes` is the `moof` body,
    ///     `at` is its absolute start and `clock` supplies the current packet count and tick.
    ///     It reads `mfhd`,
    ///     then every `traf` box,
    ///     its `tfhd` and its `trun` boxes,
    ///     rejecting encryption or discontinuous decode times on the selected track.
    /// Why:
    ///     Parsing before media verification keeps a bad fragment from changing the live index,
    ///     and the temporary state is published only after `extend` checks every run against `mdat`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// parseFragment(boxes: Uint8Array, at: bigint, clock: Clock): PendingFragment
    /// ```
    fn parse_fragment(
        &self,
        mut boxes: &[u8],
        at: u64,
        clock: &Clock,
    ) -> io::Result<PendingFragment> {
        // Start a pending fragment at the clock's current packet number and tick,
        // with an empty run and timing list and the saved decode origin.
        let mut pending = PendingFragment {
            next_packet: clock.packet_count(),
            largest_packet: 0,
            packet_runs: Vec::new(),
            timing_runs: Vec::new(),
            next_tick: clock.ticks(),
            decode_origin: self.decode_origin,
        };
        // A `moof` body must start with one `mfhd` movie fragment header box.
        let mfhd = required(boxes, b"mfhd")?;
        // The `mfhd` body is a zero-version FullBox holding two 32-bit words: version-and-flags and sequence number.
        if mfhd.len() != size_of::<[u32; 2]>() || word(mfhd, 0)? != 0 {
            // Return the invalid-header error for a wrong version, flags or length.
            return Err(invalid("invalid MP4 movie fragment header"));
        }
        // The first track fragment without a base offset continues from the start of this `moof` box.
        let mut implicit = at;
        // Remember whether at least one `traf` box exists in this fragment.
        let mut found = false;
        // Walk every child box of the `moof` body.
        while let Some((tag, body)) = next(&mut boxes)? {
            // Only track fragment boxes carry samples; other boxes are skipped.
            if &tag != b"traf" {
                continue;
            }
            // Mark that this fragment contains a track fragment.
            found = true;
            // Each `traf` must begin with one `tfhd` header box.
            let head = required(body, b"tfhd")?;
            // The track id sits at byte four of the `tfhd` body, after the version-and-flags word.
            let track = word(head, 4)?;
            // This fragment belongs to the selected audio track only when its id matches.
            let selected = track == self.selected;
            // Look up the movie defaults for this track id; an unknown id cannot be inherited safely.
            let Some(defaults) = self.track_defaults.get(&track) else {
                return Err(invalid("unknown MP4 track fragment"));
            };
            // Parse the header into this fragment's base offset, default duration and default size.
            let mut state = runs::TrackFragment::parse(
                head,
                defaults,
                selected,
                self.file_origin,
                at,
                implicit,
            )?;
            // Encryption would make the packet bytes undecodable raw, and decode times are checked only for the selected track.
            if selected {
                // A sample encryption box makes the selected track encrypted.
                if child(body, b"senc")?.is_some() {
                    // Return the unsupported-encryption error.
                    return Err(unsupported("encrypted MP4 track fragment"));
                }
                // A `tfdt` box gives the fragment's first decode time in media ticks.
                if let Some(time) = child(body, b"tfdt")? {
                    // Validate the decode time before accepting any run from this fragment.
                    pending.check_time(time)?;
                }
            }
            // Walk the remaining children of the `traf` body looking for track runs.
            let mut fields = body;
            while let Some((name, run)) = next(&mut fields)? {
                // Only `trun` boxes add packet runs and timing.
                if &name == b"trun" {
                    // Parse and validate this run against the pending fragment and per-packet allowance.
                    state.add_run(run, &mut pending, self.packet_limit)?;
                }
            }
            // The next track fragment's implicit base continues where this one's last run ended.
            implicit = state.next_offset;
        }
        // A `moof` box with no `traf` child has no track to read.
        if !found {
            // Return the invalid-fragment error when no track fragment was present.
            return Err(invalid("MP4 fragment contains no tracks"));
        }
        // Return the collected pending fragment for media verification.
        return Ok(pending);
    }

    /// What:
    ///     `extend` reads through the next audio fragment,
    ///     skipping unrelated payloads until a `moof` with selected runs is found,
    ///     verifies every selected run lies inside a declared `mdat` box,
    ///     and then publishes its runs and timing to the index and clock.
    ///     `input` is the seekable source and `clock` is the clock that grows with the fragments.
    /// Why:
    ///     The reader calls this only when it needs packets past the indexed end.
    ///     Video-only fragments may intervene.
    ///     Every selected byte must be backed by a declared media box,
    ///     even across multiple media boxes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// extend(input: ReadSeek, clock: Clock): void {
    ///   const pending = verifyMedia(parseFragment(await readNextMoof()));
    ///   clock.extend(pending.timingRuns);
    ///   this.packetRuns.push(...pending.packetRuns);
    /// }
    /// ```
    pub(super) fn extend<R: Read + Seek>(
        &mut self,
        input: &mut R,
        clock: &mut Clock,
    ) -> io::Result<()> {
        // Start the top-level scan where the previous accepted fragment or open left it.
        let mut at = self.next_box;
        // What:
        //     `while let Some(item) = root::next_box(input, at, &mut self.source_limit)?` reads one top-level box header at a time.
        //     `&mut self.source_limit` lends the limit for updating when a trailing tag ends the media;
        //     `input` is `&mut R`, a mutable borrow of the caller's seekable source.
        // Why:
        //     Top-level boxes can be skipped by seeking without reading payloads,
        //     and each iteration advances `at` to the next box.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (const item = nextBox(input, at, limit)) {
        //   ...
        // }
        // ```
        while let Some(item) = root::next_box(input, at, &mut self.source_limit)? {
            // Remember the start of this box before advancing `at` to its end.
            let start = at;
            at = item.body.end;
            // Classify the box by its four-byte type; only a movie fragment can supply audio runs.
            match &item.kind {
                // A `moof` box is parsed below.
                b"moof" => {}
                // A nested movie or file type after the first fragment would be a second movie.
                b"moov" | b"ftyp" => return Err(unsupported("chained MP4 movies")),
                // Every other top-level box, such as `mdat` between fragments, is skipped by the header walk.
                _ => continue,
            }
            // Read the `moof` body into a temporary byte list bounded by the metadata allowance.
            let mut bytes = Vec::new();
            // Compute the body size from the box end and where its body starts; `append` enforces the allowance.
            root::append(input, &mut bytes, at - item.body.start, self.allowance)?;
            // Parse the fragment into pending runs and timing without changing the live index.
            let pending = self.parse_fragment(&bytes, start, clock)?;
            // A fragment with no selected audio runs (for example video-only) is skipped.
            if pending.packet_runs.is_empty() {
                continue;
            }
            // Track the current declared media range while verifying each selected run.
            let mut floor = at;
            let mut end = at;
            // Check every selected run against declared media boxes.
            for run in &pending.packet_runs {
                // While a run starts past the current media end, read forward through top-level boxes until a later `mdat` covers it.
                while run.start_offset >= end {
                    // Read the next box header; a missing `mdat` before EOF is malformed.
                    let Some(data) = root::header(input, at, self.source_limit)? else {
                        return Err(invalid("missing MP4 fragment media"));
                    };
                    // Advance the box cursor to this box's end.
                    at = data.body.end;
                    // Classify the box found while searching for media data.
                    match &data.kind {
                        // A `mdat` box sets the current allowed media byte range.
                        b"mdat" => {
                            floor = data.body.start;
                            end = data.body.end;
                        }
                        // A new movie or fragment header before the packet data means the media was missing.
                        b"moof" | b"moov" | b"ftyp" => {
                            return Err(invalid("missing MP4 fragment data"));
                        }
                        // Other boxes between fragments are skipped.
                        _ => {}
                    }
                }
                // Every byte of the run must lie inside the current media box range.
                if run.start_offset < floor || run.end_offset > end {
                    // Return the invalid-bounds error when a packet starts before or ends past the declared media data.
                    return Err(invalid("MP4 fragment packet outside media data"));
                }
            }
            // Reserve space for the pending runs in the live index, turning allocation failure into an `io::Error`.
            self.packet_runs
                .try_reserve(pending.packet_runs.len())
                .map_err(io::Error::other)?;
            // Append the timing rows to the clock only after every run checked out.
            clock.extend(&pending.timing_runs)?;
            // Publish the new top-level position, decode origin, largest packet and packet runs.
            self.next_box = at;
            self.decode_origin = pending.decode_origin;
            self.largest_packet = self.largest_packet.max(pending.largest_packet);
            self.packet_runs.extend(pending.packet_runs);
            // `Ok(())` reports one audio fragment was added or the source ended cleanly.
            return Ok(());
        }
        // No fragment box remains, so mark the source range finished.
        self.next_box = self.source_limit;
        // `Ok(())` reports end of fragment streaming without error.
        return Ok(());
    }
}
