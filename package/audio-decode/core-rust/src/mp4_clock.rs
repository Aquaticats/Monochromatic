//! What:
//!     Audio timing for one MP4 track whose sound plays as one continuous presentation.
//!     A tick is one unit of an MP4 timescale:
//!     the movie header says how many ticks make a second for movie fields,
//!     and the media header says how many ticks make a second for sample times.
//!     A sample is one MP4 audio access unit,
//!     called a packet in the rest of this crate.
//! Why:
//!     A song needs a clock that converts compressed sample times into output frames,
//!     applies the edit list and an Opus pre-skip,
//!     and answers which packet contains a frame a listener seeks to.
//!     QuickTime File Format describes the time-to-sample and edit list atoms,
//!     and ISO/IEC 14496-12 sections 8.6.1.2 and 8.6.6 describe the same wire fields.
//!     The player's existing Symphonia fork supplies compatibility cases for rounding
//!     and for iTunes gapless tags.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Clock {
//!   constructor(private tables: Tables) {}
//!   packetCount(): number { return this.count; }
//!   frames(): number { return this.audible.end - this.audible.start; }
//!   packet(number: number, decoded: number): Packet { /* trim against the edit */ }
//!   packetAt(frame: number): number | undefined { /* binary search runs */ }
//! }
//! ```

/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path itself,
///     used as `io::Result` and `io::Error`.
/// Why:
///     The reader returns errors to the player through `io::Error`,
///     so a malformed file and a device failure share one error type.
///     In TS a function would throw an `Error`.
///
/// What:
///     `ErrorKind` is the enum of broad error categories behind an `io::Error`.
/// Why:
///     This file marks bad tables as `InvalidData`,
///     while an unsupported edit or version is `Unsupported`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a thrown Error with a `kind` of its own.
/// throw Object.assign(new Error('zero MP4 clock rate'), { kind: 'InvalidData' });
/// ```
use std::io::{
    self,
    ErrorKind,
};
/// What:
///     `Range<u64>` is a half-open numeric range with a `start` and an `end`,
///     like `{ start: bigint; end: bigint }` in TS.
///     Its siblings are `RangeInclusive<u64>` and a plain pair of numbers.
/// Why:
///     The audible part of a track is one start and one end in output frames,
///     and a half-open range lets the end be subtracted from the start directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Frames = { start: bigint; end: bigint };
/// ```
use std::ops::Range;

/// What:
///     `Tables<'a>` holds the remainders of the MP4 timing boxes and the rates needed to read them.
///     `'a` is a lifetime:
///     it says the byte slices below borrow the movie buffer and must be read before that buffer is freed.
///     The slices start at the FullBox version byte,
///     after the box size and type,
///     which is where the box parsers hand them over.
///     `#[derive(Clone, Copy)]` writes the code that copies all fields,
///     so passing a `Tables` value does not move the borrowed slices.
/// Why:
///     Everything in this file builds a `Clock` from borrowed table bytes without copying them.
///     A TypeScript reader would see a plain object of fields,
///     because TS has no borrowed slices and no lifetime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Tables = {
///   movieRate: number;
///   mediaRate: number;
///   outputRate: number;
///   timeToSample: Uint8Array;
///   editList?: Uint8Array;
///   itunesGapless?: string;
///   preSkip: number;
/// };
/// ```
#[derive(Clone, Copy)]
pub struct Tables<'a> {
    /// What:
    ///     `movie_rate: u32` is the movie time scale from the `mvhd` box,
    ///     the number of movie ticks in one second.
    ///     A movie tick measures presentation edits such as the edit list duration.
    /// Why:
    ///     The edit list states its duration in movie ticks,
    ///     so rescaling it needs this number.
    ///     `u32` matches the MP4 field width;
    ///     its siblings `u64`,
    ///     `i32` and `usize` would hold a wider or signed value,
    ///     which the wire format does not supply for a time scale.
    ///     A time scale is never stored in the file above `u32::MAX`.
    pub movie_rate: u32,
    /// What:
    ///     `media_rate: u32` is the media time scale from the `mdhd` box,
    ///     the number of media ticks in one second.
    ///     A media tick is the unit of the `stts` sample durations,
    ///     so a packet's sample time is measured in ticks divided by `media_rate`.
    /// Why:
    ///     The time-to-sample table counts ticks in the media time base,
    ///     and the clock divides those ticks by this number to get output frames.
    ///     `u32` matches the `mdhd` time scale field;
    ///     `u64`,
    ///     `i32` and `usize` would not match that 32-bit field.
    pub media_rate: u32,
    /// What:
    ///     `output_rate: u32` is the decoder's output sample rate in frames per second.
    ///     It can differ from `media_rate`:
    ///     HE-AAC for example signals a lower encoded rate and reconstructs a higher output rate.
    /// Why:
    ///     Packet times are stored in media ticks but the player counts decoded output frames,
    ///     so the clock rescales between `media_rate` and `output_rate`.
    ///     `u32` matches the sample rate stored in the audio description;
    ///     `u64`,
    ///     `i32` and `usize` would be wider or signed than that field.
    pub output_rate: u32,
    /// What:
    ///     `time_to_sample: &'a [u8]` borrows the `stts` box payload,
    ///     a byte slice beginning at its FullBox version byte.
    ///     The bytes hold a version byte,
    ///     three flag bytes,
    ///     a count of runs and then pairs of big-endian 32-bit numbers:
    ///     how many packets share a duration and that duration in media ticks.
    ///     A `&[u8]` is a borrowed byte slice;
    ///     its siblings are `Vec<u8>`,
    ///     an owned growable list,
    ///     and `[u8; N]`,
    ///     a fixed array.
    /// Why:
    ///     This is the compressed table this file parses,
    ///     and borrowing it avoids copying a table that may describe millions of samples.
    ///     `Vec<u8>` would own the bytes and require a copy;
    ///     `[u8; N]` is fixed size and cannot hold a table read at run time.
    pub time_to_sample: &'a [u8],
    /// What:
    ///     `edit_list: Option<&'a [u8]>` is the optional `elst` box payload,
    ///     also starting at its FullBox version byte.
    ///     `Option<T>` is Rust's `T | undefined`;
    ///     `Some` holds a value and `None` holds nothing.
    ///     The sibling `Result<T, E>` carries either a value or an error,
    ///     while this field has no error when an edit is absent.
    /// Why:
    ///     Many MP4 files have no edit list,
    ///     so absence needs a value of its own rather than an empty slice that looks like a broken table.
    ///     A `Result` would claim absence is a failure,
    ///     and a raw slice could not distinguish missing from malformed.
    pub edit_list: Option<&'a [u8]>,
    /// What:
    ///     `itunes_gapless: Option<&'a str>` is the optional `iTunSMPB` tag text.
    ///     `&'a str` is borrowed UTF-8 text;
    ///     its sibling `String` owns text on the heap.
    /// Why:
    ///     iTunes writes exact encoder delay and padding in this text tag,
    ///     and the edit reader uses it when it agrees with the whole track.
    ///     `String` would allocate a copy of text that lives in the movie metadata buffer.
    pub itunes_gapless: Option<&'a str>,
    /// What:
    ///     `pre_skip: u32` is the decoder pre-skip in decoded output frames,
    ///     read from the Opus `dOps` description and zero for codecs without one.
    ///     It counts frames of output,
    ///     not media ticks.
    /// Why:
    ///     An Opus pre-skip and an edit list can both cut the same encoder delay,
    ///     so the clock takes the larger start of the two.
    ///     `u32` matches the `dOps` field and the packet's frame counts;
    ///     its siblings `u64`,
    ///     `i32` and `usize` are wider or signed.
    pub pre_skip: u32,
}

/// What:
///     `Clock` is the indexed presentation clock for one track.
///     It stores one run per distinct packet duration and the audible output-frame range.
///     The numbers it returns are output frame numbers before removing encoder delay,
///     unless a method says it already clipped to the audible range.
/// Why:
///     The clock answers packet timing,
///     total audible frames and frame-to-packet seeks without expanding a sample table into one value per packet.
///     The player reads it while streaming and seeking a song.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Clock {
///   private runs: Run[];
///   private count: number;
///   private audible: { start: bigint; end: bigint };
/// }
/// ```
pub struct Clock {
    /// What:
    ///     `media_rate: u32` is the media timescale in ticks per second this clock was built with.
    /// Why:
    ///     Converting a packet number to a media tick and back to output frames needs the source rate,
    ///     so the clock keeps it after the borrowed `Tables` value is gone.
    ///     `u32` matches the `mdhd` field and needs no wider range.
    media_rate: u32,
    /// What:
    ///     `output_rate: u32` is the output sample rate in frames per second this clock converts into.
    /// Why:
    ///     Every returned timestamp,
    ///     trim and frame count is in output frames,
    ///     so rescaling needs the destination rate beside `media_rate`.
    ///     `u32` matches the audio description's rate field.
    output_rate: u32,
    /// What:
    ///     `runs: Vec<Run>` owns the compressed time-to-sample rows.
    ///     `Vec<T>` is a growable heap list,
    ///     like `T[]` in TS;
    ///     its siblings `&[T]` and `[T; N]` only borrow or fix the length.
    /// Why:
    ///     A song may have one run for every sample or one run for a million equal packets,
    ///     so the row count is known only at run time and must grow while the table is read.
    ///     `&[Run]` could not outlive the table bytes,
    ///     and `[Run; N]` needs a compile-time length.
    runs: Vec<Run>,
    /// What:
    ///     `count: u32` is the number of compressed packets in the indexed table,
    ///     including priming and padding packets.
    /// Why:
    ///     The last valid packet number is `count - 1`,
    ///     and the table's sample counts add up to this value.
    ///     `u32` matches the sample count fields in the MP4 tables and packet numbers in the decoder API.
    ///     Its siblings `u64`,
    ///     `i32` and `usize` would be wider or signed than those fields.
    count: u32,
    /// What:
    ///     `audible: Range<u64>` is the half-open range of output frames selected by the edit and pre-skip,
    ///     clamped to the media length known when the clock was built.
    ///     Its `start` is the first frame the listener should hear,
    ///     its `end` is one past the last audible frame,
    ///     and `limit` keeps the edit's declared end before that clamping.
    /// Why:
    ///     Packet clipping subtracts `start` from each packet's position and cuts anything outside the range,
    ///     and frame counts come from `end - start`.
    ///     `u64` holds frame positions of tracks far longer than `u32` can count;
    ///     `usize` depends on the machine's pointer width and `i64` is signed when frame positions here never are.
    audible: Range<u64>,
    /// What:
    ///     `limit: u64` is the highest frame boundary the edit list may reach,
    ///     in output frames before clamping to the media's known total.
    /// Why:
    ///     A fragmented movie declares its edit before its media length is known,
    ///     so each later fragment clamps `audible.end` back to `limit.min(total)`.
    ///     `u64` matches the frame positions in `audible`;
    ///     `u32` would truncate long tracks and `usize` varies by platform.
    limit: u64,
}

/// What:
///     `Run` is one time-to-sample row:
///     a count of consecutive packets that all have the same duration.
///     Its siblings are a per-packet duration list and a plain duration constant;
///     a run is chosen because a fixed-rate song can have a million identical packets.
/// Why:
///     Storing one row per distinct spacing keeps a long song's index small
///     and lets a binary search find the row that owns a packet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Run = { packet: number; tick: bigint; delta: number };
/// ```
struct Run {
    /// What:
    ///     `packet: u32` is the zero-based number of the first packet this run describes.
    /// Why:
    ///     A packet lookup compares the requested number against this start
    ///     and subtracts it to find how many packets into the run the request lies.
    ///     `u32` matches MP4 sample numbers and the packet count;
    ///     `u64`,
    ///     `i32` and `usize` are wider or signed than the count.
    packet: u32,
    /// What:
    ///     `tick: u64` is the media tick at the start of this run,
    ///     counted from the beginning of the media.
    /// Why:
    ///     A packet's tick is `tick + offset * delta`,
    ///     so each run records its base instead of recomputing all earlier runs.
    ///     `u64` holds a cumulative tick count that can exceed `u32` when many samples have large deltas;
    ///     `u32`,
    ///     `i32` and `usize` would overflow or vary by platform.
    tick: u64,
    /// What:
    ///     `delta: u32` is the number of media ticks one packet in this run lasts.
    /// Why:
    ///     The same value is the step used for every packet in the run and the next boundary's spacing.
    ///     `u32` matches the 32-bit duration field in `stts`;
    ///     `u64`,
    ///     `i32` and `usize` would be wider or signed.
    delta: u32,
}

/// What:
///     `Packet` is the timing of one compressed packet after applying the presentation range.
///     Positions are per output frame and per channel;
///     the decoder is told how many frames to drop at each end.
///     Packet zero can have a negative timestamp and still be needed to prime the decoder,
///     so its `frames` may be zero while `trim_end` drops the whole decoded block.
///     `#[derive(Debug, Clone, Copy, PartialEq, Eq)]` generates printing,
///     copying and equality for tests and callers.
/// Why:
///     The playback layer needs all four numbers in one value to decode,
///     trim and advance its frame target without recalculating the edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Packet = { timestamp: bigint; trimStart: number; frames: number; trimEnd: number };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Packet {
    /// What:
    ///     `timestamp: i128` is the packet's first output frame relative to the first audible frame.
    ///     It can be negative for priming packets before the edit start.
    ///     `i128` is a signed 128-bit integer;
    ///     its siblings are `i64`,
    ///     `u64`,
    ///     `isize` and `usize`.
    /// Why:
    ///     A frame target and a packet position are subtracted before comparing,
    ///     and an early packet's position is below the audible start,
    ///     so the value must be signed and wide enough for long tracks.
    ///     `i64` could overflow when long frame counts multiply by large rates,
    ///     while `u64` and `usize` cannot hold a negative priming timestamp.
    pub timestamp: i128,
    /// What:
    ///     `trim_start: u32` is the number of decoded output frames to drop from the front of this packet.
    /// Why:
    ///     The edit or pre-skip can begin inside a packet,
    ///     so the decoder still decodes the whole packet and the playback layer skips this many frames per channel.
    ///     `u32` matches the decoder's frame counts;
    ///     `u64`,
    ///     `i32` and `usize` are wider,
    ///     signed,
    ///     or platform-sized.
    pub trim_start: u32,
    /// What:
    ///     `frames: u32` is the number of audible output frames this packet contributes after both trims.
    /// Why:
    ///     The player counts audible frames and decides when the requested range overlaps the packet.
    ///     `u32` matches decoder block sizes such as one AAC block;
    ///     `u64`,
    ///     `i32` and `usize` are wider,
    ///     signed,
    ///     or platform-sized.
    pub frames: u32,
    /// What:
    ///     `trim_end: u32` is the number of decoded output frames to drop from the back of this packet.
    /// Why:
    ///     A short final `stts` duration or the edit end can cut the tail of a fixed-size decoder block.
    ///     `u32` matches the decoder's frame counts and the other trim field.
    pub trim_end: u32,
}

/// What:
///     `invalid` builds an `io::Error` whose kind is `InvalidData`.
///     Its argument is `&'static str`,
///     a borrowed string literal that lives for the whole program;
///     its sibling `String` would own a newly allocated message.
/// Why:
///     Every malformed MP4 table in this file has a fixed explanation,
///     so a static string needs no allocation and still gives the caller a clear reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function invalid(reason: string): Error {
///   return Object.assign(new Error(reason), { kind: 'InvalidData' });
/// }
/// ```
fn invalid(reason: &'static str) -> io::Error {
    // Build a new error value with the InvalidData category and the fixed reason.
    return io::Error::new(ErrorKind::InvalidData, reason);
}

/// What:
///     `unsupported` builds an `io::Error` whose kind is `Unsupported`.
///     Like `invalid`,
///     it takes a `&'static str` instead of allocating a `String`.
/// Why:
///     The player uses `Unsupported` to tell a well-formed file this reader cannot play
///     from a corrupt file that is `InvalidData`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unsupported(reason: string): Error {
///   return Object.assign(new Error(reason), { kind: 'Unsupported' });
/// }
/// ```
fn unsupported(reason: &'static str) -> io::Error {
    // Build a new error value whose category lets playback fall back to another reader.
    return io::Error::new(ErrorKind::Unsupported, reason);
}

/// What:
///     `take<const N: usize>` reads `N` bytes from the front of a borrowed slice cursor and returns them as an array.
///     `&mut &[u8]` is a mutable borrow of a borrowed byte slice:
///     the outer `&mut` lets this function move the cursor while the inner `&[u8]` is the bytes it points at.
///     `const N: usize` is a compile-time length,
///     so the returned `[u8; N]` has the size of the field being read.
///     Its siblings are runtime-sized `Vec<u8>`,
///     a slice `&[u8]` that borrows without copying,
///     and a fixed array `[u8; N]` that stores the bytes inline.
/// Why:
///     MP4 fields are fixed-width big-endian arrays such as `[u8; 4]` and `[u8; 8]`,
///     and advancing the cursor only after a complete field exists stops a bad count from eating the next box.
///     `Vec<u8>` would allocate for every field,
///     `&[u8]` could not return the bytes by value,
///     and `[u8; N]` is chosen here because the width is known from the field being read.
///     `io::Result<[u8; N]>` is `Result` with Rust's `io::Error` as the failure type:
///     `Ok` carries the array and `Err` carries the short-field error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function take<N extends number>(cursor: { bytes: Uint8Array; at: number }, width: N): Uint8Array {
///   if (cursor.at + width > cursor.bytes.length) throw invalid("truncated MP4 timing field");
///   const value = cursor.bytes.subarray(cursor.at, cursor.at + width);
///   cursor.at += width;
///   return value;
/// }
/// ```
fn take<const N: usize>(bytes: &mut &[u8]) -> io::Result<[u8; N]> {
    // What:
    //     `bytes.split_first_chunk::<N>()` returns `Some((array, rest))` when at least `N` bytes remain,
    //     and `None` otherwise.
    //     The `let ... else` pattern is an early return when the pattern does not match.
    // Why:
    //     Reading fewer than `N` bytes means the table is truncated;
    //     returning here leaves the caller's cursor untouched.
    //
    // What:
    //     `Err` constructs the failure variant of `io::Result`,
    //     the sibling of `Ok` that carries a value on success.
    // Why:
    //     `io::Result` must carry an error instead of returning a partial array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chunk = firstChunk(cursor.bytes, N);
    // if (chunk === undefined) throw invalid("truncated MP4 timing field");
    // ```
    let Some((value, tail)) = bytes.split_first_chunk::<N>() else {
        // Return the fixed InvalidData error before the cursor moves.
        return Err(invalid("truncated MP4 timing field"));
    };
    // What:
    //     `*bytes = tail` writes through the mutable borrow,
    //     moving the caller's slice view past the bytes just read.
    // Why:
    //     The next field starts at `tail`, so the cursor must advance only after the read succeeds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cursor.bytes = cursor.bytes.subarray(cursor.at);
    // ```
    *bytes = tail;
    // `Ok` wraps the copied array as the success value, and `*value` reads the array out of the shared borrow.
    return Ok(*value);
}

/// What:
///     `entries` reads one FullBox header from a timing payload and checks that the declared entry count fits the rest of the bytes.
///     It returns the version byte and entry count.
///     The payload starts at the FullBox version byte,
///     which is followed by three flag bytes and a big-endian count.
///     `version_one: Option<usize>` is the row width used by version-one edit entries,
///     or `None` for a table that has no version one.
///     `usize` is the machine's unsigned memory-sized integer;
///     its siblings `u32`,
///     `u64` and `isize` are fixed-width or signed,
///     and `usize` is chosen because the width is used in slice length arithmetic.
/// Why:
///     The count from the file decides how much memory to reserve,
///     so multiplying it by the row width must equal the remaining payload length before any allocation happens.
///     Only version one of the edit list has a different field width from the version-zero table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entries(cursor: Cursor, versionOne?: number): [number, number] {
///   const [version, a, b, c] = take(cursor, 4);
///   if (a | b | c) throw unsupported("unknown MP4 timing flags");
///   const width = version === 0 ? (versionOne === undefined ? 8 : 12) : versionOne;
///   const count = readU32(cursor);
///   if (count * width !== cursor.remaining()) throw invalid("MP4 timing entry count differs from payload length");
///   return [version, count];
/// }
/// ```
fn entries(
    bytes: &mut &[u8],
    version_one: Option<usize>,
) -> io::Result<(u8, usize)> {
    // What:
    //     `take(bytes)?` reads four bytes and the `?` operator returns early on `Err`,
    //     otherwise unwraps the `Ok` array.
    //     The array pattern destructures `[version, a, b, c]` into the version byte and its three flag bytes.
    // Why:
    //     Every FullBox starts with exactly these four bytes;
    //     a short header must fail before the code interprets a version or count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [version, a, b, c] = take(cursor, 4);
    // ```
    let [version, a, b, c] = take(bytes)?;
    // What:
    //     `a | b | c != 0` combines the three flag bytes with bitwise OR;
    //     `|` is bitwise OR, not TS's logical `||`, and is non-zero if any flag bit is set.
    // Why:
    //     This reader knows only flags that are zero,
    //     so any set flag needs an `Unsupported` answer rather than silently ignoring a version feature.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ((a | b | c) !== 0) throw unsupported("unknown MP4 timing flags");
    // ```
    if a | b | c != 0 {
        // Return the unsupported-flag error to the caller.
        return Err(unsupported("unknown MP4 timing flags"));
    }
    // What:
    //     `match (version, version_one)` compares a tuple of the version byte and the version-one width.
    //     `None` and `Some` are the two `Option` variants:
    //     `Some(wide)` extracts the inner `usize` and `Some(_)` ignores it.
    //     `size_of::<[u32; 2]>()` is a turbofish call asking the size in bytes of two 32-bit words.
    // Why:
    //     Each table has a row layout that depends on its version,
    //     and an unknown version must be rejected before reserving memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let width: number;
    // if (version === 0) width = versionOne === undefined ? 8 : 12;
    // else if (version === 1 && versionOne !== undefined) width = versionOne;
    // else throw unsupported("unknown MP4 timing version");
    // ```
    let width = match (version, version_one) {
        // Version zero `stts` rows hold a packet count and a duration, two 32-bit words.
        (0, None) => size_of::<[u32; 2]>(),
        // Version zero `elst` rows hold duration, start and rate, three 32-bit words.
        (0, Some(_)) => size_of::<[u32; 3]>(),
        // Version one `elst` rows use the caller's wider row width.
        (1, Some(wide)) => wide,
        // Any other version or a version-one width for a table without one is unsupported.
        _ => return Err(unsupported("unknown MP4 timing version")),
    };
    // `u32::from_be_bytes(take(bytes)?) as usize` reads a big-endian 32-bit count and widens it for slice arithmetic;
    // `as` casts without a range check because every `u32` fits `usize` on supported 64-bit targets.
    let count = u32::from_be_bytes(take(bytes)?) as usize;
    // `count.checked_mul(width)` returns `Some(product)` only when the multiplication does not overflow;
    // comparing with `Some(bytes.len())` checks both that it fits and that it matches the remaining bytes.
    if count.checked_mul(width) != Some(bytes.len()) {
        // Return the invalid-count error when the declared rows do not fill the payload exactly.
        return Err(invalid(
            "MP4 timing entry count differs from payload length",
        ));
    }
    // `Ok((version, count))` wraps the two values in a tuple as this function's success result.
    return Ok((version, count));
}

/// What:
///     `rescale` converts a count from one rate to another using integer division.
///     `u128` is an unsigned 128-bit integer;
///     its siblings are `u64`,
///     `i64` and `usize`.
/// Why:
///     The product `value * to` can exceed 64 bits when a long track has large rates,
///     so `u128` holds the intermediate before exact division.
///     `u64` could overflow the product,
///     `i64` is signed and cannot hold the full unsigned range,
///     and `usize` varies by machine width.
///     Converting absolute boundaries instead of rounding each packet separately
///     avoids accumulating fractional-frame drift when the two clocks differ.
///     The result is `io::Result<u64>` because the converted position must fit the frame type or report overflow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rescale(value: bigint, from: number, to: number): bigint {
///   if (from === to) return value;
///   const output = (value * BigInt(to)) / BigInt(from);
///   if (output > 0xFFFFFFFFFFFFFFFFn) throw invalid("MP4 frame position overflow");
///   return output;
/// }
/// ```
fn rescale(
    value: u64,
    from: u32,
    to: u32,
) -> io::Result<u64> {
    // A same-rate conversion returns the value unchanged and avoids any overflow check.
    if from == to {
        // `Ok(value)` wraps the unchanged position as a success result.
        return Ok(value);
    }
    // Multiply in 128-bit arithmetic before dividing, then keep the floor of the division.
    let output = u128::from(value) * u128::from(to) / u128::from(from);
    // What:
    //     `u64::try_from(output)` returns `Ok(scaled)` if the `u128` fits `u64`, or `Err` otherwise.
    //     The `match` extracts the two `Result` variants explicitly.
    // Why:
    //     A position that does not fit `u64` is an overflow with a fixed error rather than a panic or truncation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (output > 0xFFFFFFFFFFFFFFFFn) throw invalid("MP4 frame position overflow");
    // return output;
    // ```
    return match u64::try_from(output) {
        // `Ok(scaled)` is the success variant carrying the narrowed 64-bit position.
        Ok(scaled) => Ok(scaled),
        // `Err(_)` is the overflow variant; the conversion error carries no extra detail we need.
        Err(_) => Err(invalid("MP4 frame position overflow")),
    };
}

/// What:
///     The `edits` module reads QuickTime edit lists and iTunes gapless tags into a presentation range.
/// Why:
///     `Tables::presentation` needs the edit range and tag check,
///     and keeping them in a sibling file keeps this file's clock arithmetic easy to scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { presentation } from './mp4_edits.ts';
/// ```
#[path = "mp4_edits.rs"]
mod edits;
/// What:
///     The `fragments` module extends a fragmented clock as new movie fragments become readable.
/// Why:
///     The clock must grow without dropping the edit range or duplicating timing code in the fragment reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { extendClock, advertisedDuration } from './mp4_clock_fragments.ts';
/// ```
#[path = "mp4_clock_fragments.rs"]
mod fragments;

/// What:
///     The `impl Tables<'_>` block holds the methods that build a `Clock` from borrowed timing tables.
///     The `'_` lifetime means the methods work for any borrowed table lifetime.
/// Why:
///     Building the clock is a conversion of the table description,
///     and keeping it on `Tables` lets callers write `tables.clock()`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the Tables type.
/// ```
impl Tables<'_> {
    /// What:
    ///     `clock` builds a progressive track's clock from the borrowed tables.
    /// Why:
    ///     The player asks a complete or progressive MP4 track for its timing in one call.
    ///     The edit belongs to the complete media timeline,
    ///     including short final packets.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clock(): Clock { return this.build(false); }
    /// ```
    pub fn clock(self) -> io::Result<Clock> {
        // `false` means progressive: the sample table must already describe every packet.
        return self.build(false);
    }

    /// What:
    ///     `build` parses the time-to-sample rows,
    ///     applies the presentation edit and pre-skip,
    ///     and returns the finished `Clock`.
    ///     `fragmented` says the file may declare an open edit before any sample data exists.
    ///     ISO base media byte stream format,
    ///     initialization segments (section 3),
    ///     permits an open edit with zero duration.
    /// Why:
    ///     A fragmented movie can declare the edit before its fragments arrive,
    ///     while a progressive track must have at least one timing row now.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// build(fragmented: boolean): Clock {
    ///   // parse stts runs, rescale total, intersect edit and pre-skip
    /// }
    /// ```
    pub(crate) fn build(
        self,
        fragmented: bool,
    ) -> io::Result<Clock> {
        // A zero rate would divide by zero later, so reject every zero clock rate up front.
        if self.movie_rate == 0 || self.media_rate == 0 || self.output_rate == 0 {
            // Return the fixed zero-rate error before parsing any table bytes.
            return Err(invalid("zero MP4 clock rate"));
        }
        // Copy the borrowed `stts` bytes into a local cursor that `entries` and `take` can advance.
        let mut bytes = self.time_to_sample;
        // What:
        //     The `&mut bytes` argument loans the cursor to `entries` for mutation.
        //     `&mut` is a mutable borrow: only this call may advance the slice while it runs.
        //     The `?` returns any error immediately.
        // Why:
        //     `entries` must advance the cursor past the FullBox header so this function reads the first run at the right byte.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [version, count] = entries(cursor);
        // ```
        let (_, count) = entries(&mut bytes, None)?;
        // A progressive track with no timing rows has no sound to schedule; a fragmented one may fill its rows later.
        if count == 0 && !fragmented {
            // Return the unsupported-table error for a progressive file with an empty stts box.
            return Err(unsupported("MP4 track has no progressive sample times"));
        }
        // What:
        //     `Vec::new()` creates an empty owned vector;
        //     `Vec` is the growable list sibling of the borrowed slice and fixed array explained on `Clock::runs`.
        // Why:
        //     The number of runs is known only after reading the count, so the vector starts empty and reserves that exact count next.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const runs: Run[] = [];
        // ```
        let mut runs = Vec::new();
        // `try_reserve_exact(count)` reserves exactly `count` entries and returns an error instead of aborting when memory is short;
        // `map_err(io::Error::other)?` turns that allocation error into an `io::Error` and returns it on failure.
        runs.try_reserve_exact(count).map_err(io::Error::other)?;
        // `0_u32` and `0_u64` are typed integer literals: the suffix picks the width and signedness.
        let mut packet = 0_u32;
        let mut tick = 0_u64;
        // `0..count` is a half-open loop range; `_` discards the loop counter because only the table bytes matter.
        for _ in 0..count {
            // Read the run's packet count and its media-tick duration as big-endian 32-bit numbers.
            let length = u32::from_be_bytes(take(&mut bytes)?);
            let delta = u32::from_be_bytes(take(&mut bytes)?);
            // A zero count or zero duration would make the run index stall or divide by zero later.
            if length == 0 || delta == 0 {
                // Return the unsupported-run error for an empty timing row.
                return Err(unsupported("empty MP4 audio timing run"));
            }
            // Append one compressed run whose packet number and tick are the cumulative values so far.
            runs.push(Run {
                packet,
                tick,
                delta,
            });
            // `checked_add` returns `None` on overflow; `let ... else` returns the invalid-table error without wrapping.
            let Some(next_packet) = packet.checked_add(length) else {
                // Return the overflow error instead of wrapping the packet count.
                return Err(invalid("MP4 sample count overflow"));
            };
            packet = next_packet;
            // Both the cumulative packet count and the largest delta fit u32, so the product fits u64.
            tick += u64::from(length) * u64::from(delta);
        }
        // Convert the complete media tick total into output frames.
        let total = rescale(tick, self.media_rate, self.output_rate)?;
        // A fragmented movie asks `presentation` for an open upper bound until its fragments supply the total.
        let mut audible = self.presentation(if fragmented { u64::MAX } else { total })?;
        // An Opus dOps pre-skip and an edit can describe the same initial delay, so keep the later start.
        audible.start = audible.start.max(u64::from(self.pre_skip));
        // An edit or pre-skip that consumes the whole presentation leaves no sound to play.
        if audible.start >= audible.end {
            // Return the unsupported-presentation error when the audible range is empty.
            return Err(unsupported("no audible frames in MP4 presentation"));
        }
        // Save the declared edit limit before clamping the visible end to the media known now.
        let limit = audible.end;
        // A fragmented clock may have no samples yet, so its visible end is zero until fragments extend it.
        audible.end = limit.min(total);
        // Build the clock with the parsed runs, packet count, audible range and edit limit.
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

/// What:
///     The `impl Clock` block holds the queries and conversions a built clock offers.
/// Why:
///     Playback asks the clock for packet timing,
///     audible length and reverse frame lookup,
///     and the fragment code asks it to extend its table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the Clock type.
/// ```
impl Clock {
    /// What:
    ///     `uniform_duration` reports whether every indexed packet has the same declared duration equal to `frames`,
    ///     with the media and output rates equal.
    /// Why:
    ///     The MPEG bit reservoir needs a packet size in frames,
    ///     and only a table whose entries all equal one decoder frame lets the packet byte length size it safely.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// uniformDuration(frames: bigint): boolean {
    ///   return this.mediaRate === this.outputRate && this.runs.length === 1 && this.runs[0].delta === Number(frames);
    /// }
    /// ```
    pub(crate) fn uniform_duration(
        &self,
        frames: u64,
    ) -> bool {
        // Equal rates, one run and one duration equal to the decoder frame count prove the spacing.
        return self.media_rate == self.output_rate
            && self.runs.len() == 1
            && u64::from(self.runs[0].delta) == frames;
    }

    /// What:
    ///     `frame_clock` reports whether the media is one output frame per media tick and every run steps by one tick.
    /// Why:
    ///     QuickTime uncompressed PCM tracks use one media tick per interleaved frame,
    ///     so a checked one-tick table lets the PCM path group frames without dividing per packet.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// frameClock(): boolean {
    ///   if (this.mediaRate !== this.outputRate) return false;
    ///   return this.runs.every((row) => row.delta === 1);
    /// }
    /// ```
    pub(crate) fn frame_clock(&self) -> bool {
        // A different media rate would make one tick not equal one output frame.
        if self.media_rate != self.output_rate {
            return false;
        }
        // Borrow each run read-only in order; `&` means the loop does not copy or modify the vector.
        for row in &self.runs {
            // Any run with a non-unit delta means the track is not one tick per frame.
            if row.delta != 1 {
                return false;
            }
        }
        // Every run passed the one-tick check.
        return true;
    }

    /// What:
    ///     `pcm` builds the timing of `decoded` consecutive PCM frames starting at packet `number`.
    /// Why:
    ///     Uncompressed PCM playback groups several ISO samples into one read,
    ///     and a grouped block still needs the edit trim and the same timestamp arithmetic as one packet.
    ///     Only a validated one-tick table reaches this method,
    ///     so frame numbers and tick numbers match.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pcm(number: number, decoded: number): Packet {
    ///   if (decoded === 0 || decoded > this.count - number) throw invalid("PCM block beyond MP4 timing table");
    ///   return this.clipPacket(BigInt(number), BigInt(number + decoded), decoded);
    /// }
    /// ```
    pub(crate) fn pcm(
        &self,
        number: u32,
        decoded: u32,
    ) -> io::Result<Packet> {
        // `saturating_sub` stops the remaining count at zero instead of wrapping below it.
        if decoded == 0 || decoded > self.count.saturating_sub(number) {
            // Return the invalid-range error when the block asks for frames outside the table.
            return Err(invalid("PCM block beyond MP4 timing table"));
        }
        // The one-tick table makes packet `number` start at frame `number`, so the block is a simple frame range.
        return Ok(self.clip_packet(u64::from(number), u64::from(number + decoded), decoded));
    }
    /// What:
    ///     `packet_count` returns the total number of compressed packets,
    ///     including priming and padding.
    /// Why:
    ///     The reader stops at this count and a seek to the end resolves to it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// packetCount(): number { return this.count; }
    /// ```
    pub fn packet_count(&self) -> u32 {
        // Return the stored cumulative sample count as the last packet number plus one.
        return self.count;
    }

    /// What:
    ///     `frames` returns the number of indexed audible output frames.
    ///     A fragmented movie can grow this number as the caller requests packets from later fragments.
    /// Why:
    ///     The player displays and seeks by the audible payload length without the edit's lead-in or padding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// frames(): bigint { return this.audible.end - this.audible.start; }
    /// ```
    pub fn frames(&self) -> u64 {
        // Saturating subtraction keeps an empty not-yet-extended fragmented clock at zero.
        return self.audible.end.saturating_sub(self.audible.start);
    }

    /// What:
    ///     `packet` returns the timing of compressed packet `number` when the decoder produced `decoded` output frames.
    ///     It finds the run by a binary search over packet start numbers,
    ///     converts the packet's tick boundaries to output frames,
    ///     checks the declared length against the decoder's block,
    ///     and clips the result to the audible presentation.
    /// Why:
    ///     A fixed-size AAC block can decode more frames than the last `stts` entry promises,
    ///     and an ALAC packet can instead be genuinely shorter,
    ///     so the decoder's actual output count and the table's declared slot must be checked against each other.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// packet(number: number, decoded: number): Packet {
    ///   if (number >= this.count) throw invalid("MP4 packet index outside the timing table");
    ///   const run = this.runForPacket(number);
    ///   const first = rescale(run.tick + (number - run.packet) * run.delta, this.mediaRate, this.outputRate);
    ///   const next = rescale(/* same with one delta */);
    ///   checkDeclaredLength(next - first, decoded, number, this.count);
    ///   return this.clipPacket(first, next, decoded);
    /// }
    /// ```
    pub fn packet(
        &self,
        number: u32,
        decoded: u32,
    ) -> io::Result<Packet> {
        // A number at or past the sample count has no timing row.
        if number >= self.count {
            // Return the invalid-index error before searching the runs.
            return Err(invalid("MP4 packet index outside the timing table"));
        }
        // Find the first run whose start packet is greater than `number` by a manual binary search.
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
        // The run owning `number` is the entry just before the insertion point; `&` borrows it read-only.
        let run = &self.runs[low - 1];
        // The packet's start tick is the run's base plus its offset inside the run times the run's delta.
        let tick = run.tick + u64::from(number - run.packet) * u64::from(run.delta);
        // Convert the start tick and the next packet's tick to output frames before clipping.
        let first = rescale(tick, self.media_rate, self.output_rate)?;
        let next = rescale(
            tick + u64::from(run.delta),
            self.media_rate,
            self.output_rate,
        )?;
        // A non-final packet must match the decoder's block exactly;
        // the final packet may decode more frames than its table entry, because AAC decoders always produce a whole block.
        if next - first > u64::from(decoded)
            || (number + 1 < self.count && next - first != u64::from(decoded))
        {
            // Return the unsupported-length error when table and decoder disagree.
            return Err(unsupported("MP4 packet length disagrees with the decoder"));
        }
        // Clip the frame range to the audible interval and return its trims.
        return Ok(self.clip_packet(first, next, decoded));
    }

    /// What:
    ///     `clip_packet` turns one decoded packet's frame range into a `Packet` with its audible trims and relative timestamp.
    ///     `first` and `next` are the packet's start and end output frames in the unedited track;
    ///     `decoded` is how many frames the decoder actually produced.
    /// Why:
    ///     Every codec path needs the same subtraction of the audible start and the same trim arithmetic,
    ///     so the calculation lives in one helper called by `pcm` and `packet`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function clipPacket(first: bigint, next: bigint, decoded: number): Packet {
    ///   const start = Math.min(decoded, Math.max(0, this.audible.start - first));
    ///   const kept = Math.max(0, Math.min(next, this.audible.end) - Math.max(first, this.audible.start));
    ///   return { timestamp: first - this.audible.start, trimStart: start, frames: kept, trimEnd: decoded - start - kept };
    /// }
    /// ```
    fn clip_packet(
        &self,
        first: u64,
        next: u64,
        decoded: u32,
    ) -> Packet {
        // Frames from the packet start up to the audible start are dropped from its front, capped at the decoded count.
        let start = self
            .audible
            .start
            .saturating_sub(first)
            .min(u64::from(decoded)) as u32;
        // The kept frames are the overlap of the packet with the audible range.
        let kept = next
            .min(self.audible.end)
            .saturating_sub(first.max(self.audible.start)) as u32;
        // Return the timestamp relative to the first audible frame and both trims.
        return Packet {
            timestamp: i128::from(first) - i128::from(self.audible.start),
            trim_start: start,
            frames: kept,
            trim_end: decoded - start - kept,
        };
    }

    /// What:
    ///     `packet_at` finds the packet that contains output frame `frame` relative to the first audible sample.
    ///     It returns `Some(packet number)` inside the track and `None` at or past the end.
    /// Why:
    ///     Seeking by time needs to turn a frame position into the packet that decodes it,
    ///     and a decoder needing history seeks to an earlier frame before calling this.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// packetAt(frame: bigint): number | undefined {
    ///   if (frame >= this.frames()) return undefined;
    ///   const absolute = this.audible.start + frame;
    ///   const tick = invertFloorScale(absolute, this.mediaRate, this.outputRate);
    ///   const run = this.runForTick(tick);
    ///   return run.packet + Math.floor((tick - run.tick) / run.delta);
    /// }
    /// ```
    pub fn packet_at(
        &self,
        frame: u64,
    ) -> Option<u32> {
        // A frame at or past the audible end belongs to no packet.
        if frame >= self.frames() {
            // `None` is the absent `Option` variant returned for a seek past the end.
            return None;
        }
        // Convert the audible-relative frame to a position from the unedited start.
        let absolute = self.audible.start + frame;
        // Invert floor(tick * output / media) without rounding the target twice.
        let tick = if self.media_rate == self.output_rate {
            absolute
        } else {
            // The ceiling-like inversion finds the greatest tick whose floor-scaled position does not pass `absolute`.
            let scaled = ((u128::from(absolute) + 1) * u128::from(self.media_rate) - 1)
                / u128::from(self.output_rate);
            // The target is strictly inside the selected track, whose tick count fits the product of two u32 fields.
            scaled as u64
        };
        // Find the first run whose start tick is greater than `tick`, then take the run before it.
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
        // Borrow the run owning this tick read-only.
        let run = &self.runs[low - 1];
        // A whole number of packet deltas from the run's base gives the packet offset.
        let within = (tick - run.tick) / u64::from(run.delta);
        // `Some` wraps the resulting packet number as the present `Option` variant.
        return Some(run.packet + within as u32);
    }
}

/// What:
///     The `tests` module holds the clock's unit tests in a sidecar file.
/// Why:
///     Tests stay out of the shipped module while the package rule requires them beside their code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './mp4_clock_tests.ts';
/// ```
#[cfg(test)]
#[path = "mp4_clock_tests.rs"]
mod tests;
