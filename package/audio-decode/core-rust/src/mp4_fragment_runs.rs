//! What:
//!     Readers for the two ISO/IEC 14496-12 boxes inside a movie fragment:
//!     the track fragment header `tfhd` (section 8.8.7),
//!     and the track run `trun` (section 8.8.8).
//!     A `tfhd` gives one track fragment's base byte offset and its defaults;
//!     a `trun` gives the run's sample count,
//!     optional row fields and optional byte offset.
//! Why:
//!     A fragmented movie describes its audio as runs of packets inside media data boxes,
//!     and the reader must check every declared row before allocating packet tables.
//!     The base for an implicit offset follows the previous track fragment.
//!     A later `trun` without a data offset starts where the previous run finished.
//!     Compare FFmpeg n9.1 `libavformat/mov.c` `mov_read_tfhd` and `mov_read_trun`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function parseTrackFragmentHeader(head: Uint8Array, defaults: TrackDefaults): TrackFragment;
//! export function addRun(fragment: TrackFragment, body: Uint8Array, pending: PendingFragment): void;
//! ```

/// What:
///     `PendingFragment` is the not-yet-committed packet run and timing list of one movie fragment.
///     Its fields are written here as the `trun` box is read and published to the track only if the whole fragment checks out.
/// Why:
///     A malformed or interrupted fragment must not publish half its offsets into the seek index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PendingFragment } from './mp4_fragments.ts';
/// ```
use super::PendingFragment;
/// What:
///     `TrackDefaults` holds the `trex` default description index,
///     duration and size for one track.
///     A `tfhd` inherits these values when its own flag for a field is clear.
/// Why:
///     The movie-level `mvex` box defines one set of defaults per track,
///     and a track fragment can omit any value that already matches its default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TrackDefaults } from './mp4_fragments.ts';
/// ```
use super::TrackDefaults;
/// What:
///     `field` and `word` read fixed-width big-endian integer fields from a bounded MP4 box body.
///     `word` reads a 32-bit word at an offset and `field` reads any compile-time width array.
/// Why:
///     Both box readers here decode big-endian 16-,
///     32- and 64-bit fields from the bytes `mp4_fragments` handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { field, word } from './mp4_boxes.ts';
/// ```
use crate::mp4::boxes::{
    field,
    word,
};
/// What:
///     `invalid` builds the `InvalidData` error used when a box is malformed.
/// Why:
///     A wrong offset,
///     overlap or count is corrupt input,
///     and the player must tell it from a format it does not support.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { invalid } from './mp4.ts';
/// ```
use crate::mp4::invalid;
/// What:
///     `unsupported` builds the `Unsupported` error for valid but unhandled MP4 features.
/// Why:
///     An audio composition offset,
///     an encryption box or an oversized packet is a feature this reader declines,
///     and that answer lets playback fall back instead of treating the file as corrupt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { unsupported } from './mp4.ts';
/// ```
use crate::mp4::unsupported;
/// What:
///     `std::io` supplies `io::Result` and `io::Error` to these fallible parsers.
/// Why:
///     Every read can fail on a short box or a broken count,
///     and one error type keeps the parser composable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a function that throws an Error.
/// ```
use std::io;

/// What:
///     `BASE` is the `tfhd` flag bit `0x000001`,
///     base-data-offset-present:
///     the box carries an explicit 64-bit base byte offset.
/// Why:
///     When set,
///     the run's start is relative to the start of the whole input file,
///     so the parser consumes eight extra bytes for that offset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BASE = 0x000001;
/// ```
const BASE: u32 = 0x000001;
/// What:
///     `DESCRIPTION` is the `tfhd` flag bit `0x000002`,
///     sample-description-index-present:
///     the box carries the description index this fragment uses.
/// Why:
///     The parser reads that 32-bit field only when the bit is set;
///     audio accepts only description one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DESCRIPTION = 0x000002;
/// ```
const DESCRIPTION: u32 = 0x000002;
/// What:
///     `DURATION` is the `tfhd` flag bit `0x000008`,
///     default-sample-duration-present:
///     the box carries the default sample duration for this fragment.
/// Why:
///     A run without per-row durations takes its duration from here,
///     and the parser reads the 32-bit value only when this bit is set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DURATION = 0x000008;
/// ```
const DURATION: u32 = 0x000008;
/// What:
///     `SIZE` is the `tfhd` flag bit `0x000010`,
///     default-sample-size-present:
///     the box carries the default sample byte size for this fragment.
/// Why:
///     A run without per-row sizes takes its width from here,
///     and the parser reads the 32-bit value only when this bit is set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIZE = 0x000010;
/// ```
const SIZE: u32 = 0x000010;
/// What:
///     `FLAGS` is the `tfhd` flag bit `0x000020`,
///     default-sample-flags-present:
///     the box carries a default flags word for the fragment's samples.
/// Why:
///     The parser must skip that 32-bit word when present so later fields stay aligned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FLAGS = 0x000020;
/// ```
const FLAGS: u32 = 0x000020;
/// What:
///     `EMPTY` is the `tfhd` flag bit `0x010000`,
///     duration-is-empty:
///     the fragment declares a time gap with no samples.
/// Why:
///     An empty fragment must not claim any sample count,
///     so a `trun` with more than zero samples under it is rejected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EMPTY = 0x010000;
/// ```
const EMPTY: u32 = 0x010000;
/// What:
///     `MOOF` is the `tfhd` flag bit `0x020000`,
///     default-base-is-moof:
///     the track fragment's base offset is the first byte of its containing `moof` box.
/// Why:
///     The common fragmented layout uses this bit instead of carrying a 64-bit base offset on every fragment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOOF = 0x020000;
/// ```
const MOOF: u32 = 0x020000;
/// What:
///     `DATA_OFFSET` is the `trun` flag bit `0x000001`,
///     data-offset-present:
///     the run carries a signed 32-bit offset from its fragment base to its first sample.
/// Why:
///     The box parser consumes that word when set and starts the run at `base + offset` instead of the implicit next position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DATA_OFFSET = 0x000001;
/// ```
const DATA_OFFSET: u32 = 0x000001;
/// What:
///     `FIRST_FLAGS` is the `trun` flag bit `0x000004`,
///     first-sample-flags-present:
///     the run carries a flags word for its first sample only.
/// Why:
///     The parser skips the word when set and rejects it when per-row flags are also present.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_FLAGS = 0x000004;
/// ```
const FIRST_FLAGS: u32 = 0x000004;
/// What:
///     `DURATION_ROW` is the `trun` flag bit `0x000100`,
///     sample-duration-present:
///     every row of the run includes a 32-bit duration in media ticks.
/// Why:
///     When clear,
///     all samples in the run share the fragment's default duration;
///     when set,
///     the parser reads one duration per row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DURATION_ROW = 0x000100;
/// ```
const DURATION_ROW: u32 = 0x000100;
/// What:
///     `SIZE_ROW` is the `trun` flag bit `0x000200`,
///     sample-size-present:
///     every row includes a 32-bit sample byte size.
/// Why:
///     When set,
///     the run's samples may differ in width and the reader keeps a cumulative offset table;
///     when clear,
///     every sample uses the single fixed width from the defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIZE_ROW = 0x000200;
/// ```
const SIZE_ROW: u32 = 0x000200;
/// What:
///     `FLAGS_ROW` is the `trun` flag bit `0x000400`,
///     sample-flags-present:
///     every row includes a 32-bit sample-flags word.
/// Why:
///     The parser counts that word in the row width so the row boundary arithmetic stays exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FLAGS_ROW = 0x000400;
/// ```
const FLAGS_ROW: u32 = 0x000400;
/// What:
///     `COMPOSITION` is the `trun` flag bit `0x000800`,
///     sample-composition-time-offsets-present:
///     every row includes a 32-bit composition time offset.
/// Why:
///     Audio has no composition offsets,
///     so the reader checks the word is zero when present and rejects nonzero video-style offsets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMPOSITION = 0x000800;
/// ```
const COMPOSITION: u32 = 0x000800;
/// What:
///     `ROW` is the bitwise OR of the four per-row flag bits:
///     `DURATION_ROW | SIZE_ROW | FLAGS_ROW | COMPOSITION`.
///     `|` combines flags at the bit level,
///     so `flags & ROW` selects exactly the bits that add a word to each row.
/// Why:
///     One mask lets the parser compute the row width as the number of set row bits times four bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROW = DURATION_ROW | SIZE_ROW | FLAGS_ROW | COMPOSITION;
/// ```
const ROW: u32 = DURATION_ROW | SIZE_ROW | FLAGS_ROW | COMPOSITION;
/// What:
///     `VERSION_ONE` is the `trun` FullBox version-one bit,
///     `1 << 24`.
///     The version byte sits in the highest byte of the full 32-bit flags word,
///     and `<<` shifts 1 left by 24 bits to place it there.
/// Why:
///     The flag mask accepts version zero or version one,
///     while any other version byte is rejected as an unsupported run version.
///     Version one only changes the sign of composition offsets,
///     and audio rejects any nonzero offset anyway.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VERSION_ONE = 1 << 24;
/// ```
const VERSION_ONE: u32 = 1 << 24;

/// What:
///     `take` reads one big-endian 32-bit word from the front of a borrowed slice cursor and advances the cursor by four bytes.
///     `&mut &[u8]` is a mutable borrow of a slice view:
///     the outer `&mut` lets the function move the cursor,
///     and the inner `&[u8]` is the bytes it points at.
///     Calling `word(bytes, 0)` reads without moving,
///     then the slice is shortened.
/// Why:
///     Track run rows are sequences of 32-bit words,
///     and one helper keeps every field read from advancing the same cursor.
///     The result is `io::Result<u32>` because the body may end before a declared word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function take(cursor: { bytes: Uint8Array }): number {
///   const value = readU32(cursor.bytes, 0);
///   cursor.bytes = cursor.bytes.subarray(4);
///   return value;
/// }
/// ```
fn take(bytes: &mut &[u8]) -> io::Result<u32> {
    // Read the first 32-bit word without moving the cursor; `?` returns early on a short body.
    let value = word(bytes, 0)?;
    // What:
    //     `*bytes = &bytes[size_of::<u32>()..]` writes a shorter slice view into the caller's cursor.
    //     `size_of::<u32>()` is a compile-time turbofish computing four bytes;
    //     `..` is a range-from slice that borrows the rest of the bytes without copying.
    // Why:
    //     Each `take` call must leave the cursor at the next word.
    //     `&...` borrows the remainder; copying it into a new `Vec` would allocate on every field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cursor.bytes = cursor.bytes.subarray(4);
    // ```
    *bytes = &bytes[size_of::<u32>()..];
    // `Ok(value)` wraps the read word as the success variant of the result.
    return Ok(value);
}

/// What:
///     `TrackFragment` is the parsed current state of one `tfhd` and the runs read inside its `traf` box.
///     Its fields hold the base byte offset,
///     the implicit next offset and the inherited defaults.
///     The next implicit offset is local to one track fragment.
///     Decode times and byte locations are retained for the selected track only.
/// Why:
///     Several `trun` boxes in one track fragment continue after one another unless a later one gives its own offset,
///     so the previous run's end must be remembered while the fragment's boxes are parsed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TrackFragment = {
///   baseOffset: bigint;
///   nextOffset: bigint;
///   defaultDuration: number;
///   defaultSize: number;
///   emptySamples: boolean;
///   selected: boolean;
/// };
/// ```
pub(super) struct TrackFragment {
    /// What:
    ///     `base_offset: u64` is the byte position a run's data offset is measured from.
    ///     It is the absolute file start plus the explicit `tfhd` offset when that flag is set,
    ///     the containing `moof` box's start when default-base-is-moof is set,
    ///     or the previous fragment's next offset otherwise.
    /// Why:
    ///     Every run in this fragment resolves its `data_offset` relative to this one base.
    ///     `u64` matches absolute file offsets;
    ///     `u32` would wrap on large files,
    ///     `i64` is signed,
    ///     and `usize` varies by platform.
    base_offset: u64,
    /// What:
    ///     `next_offset: u64` is where the next `trun` starts when it has no explicit data offset,
    ///     initially equal to `base_offset` and moved to the end of each added run.
    /// Why:
    ///     Fragmented writers often omit the data offset on later runs and expect them to continue in order.
    ///     The fragment caller uses its final value as the implicit base for the next track fragment.
    ///     `u64` holds absolute byte positions that can exceed `u32::MAX`.
    pub(super) next_offset: u64,
    /// What:
    ///     `default_duration: u32` is the sample duration in media ticks used by runs that carry no per-row durations.
    ///     It starts from the `trex` or `tfhd` default.
    /// Why:
    ///     A compact run of equal-length packets stores that duration once here instead of in every row.
    ///     `u32` matches the 32-bit duration field;
    ///     `u64`,
    ///     `i32` and `usize` are wider or signed.
    default_duration: u32,
    /// What:
    ///     `default_size: u32` is the sample byte width used by runs that carry no per-row sizes.
    ///     It starts from the `trex` or `tfhd` default.
    /// Why:
    ///     A fixed-width run needs one `u32` per run rather than one per packet,
    ///     and packet ranges are computed from this width.
    ///     `u32` matches the sample size field in `stsz` and `tfhd`.
    default_size: u32,
    /// What:
    ///     `empty_samples: bool` is true when the `tfhd` has the duration-is-empty bit set.
    /// Why:
    ///     An empty track fragment must not claim samples,
    ///     so a run with a nonzero sample count under it is rejected.
    ///     A `bool` is Rust's one-byte `boolean` and holds the bit's meaning directly;
    ///     its siblings `u8` and `u32` would need masking back into a truth value.
    empty_samples: bool,
    /// What:
    ///     `selected: bool` is true when this fragment belongs to the selected audio track.
    /// Why:
    ///     The reader retains decode times and byte locations only for the selected track,
    ///     while still validating the headers of other tracks such as video.
    ///     A `bool` states the track-selection question directly.
    selected: bool,
}

/// What:
///     `TrackRun` is one `trun` box's packet index:
///     a range of packet numbers inside one run and the byte offsets of those packets.
///     A run with no explicit size field can represent billions of packets;
///     its index uses one fixed width and never allocates per packet.
/// Why:
///     The fragment reader looks up which packet a number belongs to by binary search over runs,
///     then asks that run for the packet's byte range without decoding the movie again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TrackRun = {
///   firstPacket: number;
///   startOffset: bigint;
///   endOffset: bigint;
///   fixedSize: number;
///   variableOffsets: bigint[];
/// };
/// ```
pub(super) struct TrackRun {
    /// What:
    ///     `first_packet: u32` is the zero-based packet number of this run's first sample in the whole track.
    /// Why:
    ///     A lookup subtracts this number from the requested packet to find the run-relative index,
    ///     and the fragment's run list is sorted by this value for binary search.
    ///     `u32` matches MP4 sample numbering and the clock's packet count.
    pub(super) first_packet: u32,
    /// What:
    ///     `start_offset: u64` is the absolute source byte where this run's first sample begins.
    /// Why:
    ///     The reader seeks to this offset to read packet data,
    ///     and the fragment validator checks this start is inside a declared `mdat` box.
    ///     `u64` matches file offsets and packet positions beyond `u32::MAX`.
    pub(super) start_offset: u64,
    /// What:
    ///     `end_offset: u64` is the absolute source byte just past this run's last sample.
    /// Why:
    ///     The validator checks every packet's end against the media box,
    ///     and the next implicit run starts here when it has no own data offset.
    ///     `u64` matches file offsets and `start_offset`.
    pub(super) end_offset: u64,
    /// What:
    ///     `fixed_size: u32` is the byte size each sample in this run has when no per-row sizes were present.
    /// Why:
    ///     Packet `n` then starts at `start_offset + (n - first_packet) * fixed_size`,
    ///     so the run needs no offset allocation at all.
    ///     `u32` matches the sample size field.
    fixed_size: u32,
    /// What:
    ///     `variable_offsets: Vec<u64>` is the cumulative byte offsets inside this run when rows carried explicit sizes,
    ///     with an initial zero so consecutive entries subtract to a packet's length.
    ///     `Vec<u64>` is a growable heap list of unsigned 64-bit integers.
    /// Why:
    ///     Variable-size rows need one cumulative value per packet to answer range lookups by index,
    ///     and the length is known only when the rows are read.
    ///     `Vec<u32>` could overflow a long run's cumulative bytes,
    ///     `&[u64]` could not own the table,
    ///     and `[u64; N]` needs a compile-time length.
    variable_offsets: Vec<u64>,
}

/// What:
///     The `impl TrackRun` block holds packet-range lookup for one parsed run.
/// Why:
///     The fragment index stores `TrackRun` values and calls this method with packet numbers in that run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on TrackRun.
/// ```
impl TrackRun {
    /// What:
    ///     `packet_range` returns the absolute source byte offset and byte length of packet `number` inside this run.
    /// Why:
    ///     The fragment reader needs those two numbers to seek and read one packet,
    ///     and the caller guarantees the number lies between `first_packet` and the run's end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// packetRange(number: number): [bigint, number] {
    ///   const relative = number - this.firstPacket;
    ///   if (this.variableOffsets.length === 0) return [this.startOffset + BigInt(relative) * BigInt(this.fixedSize), this.fixedSize];
    ///   return [this.startOffset + this.variableOffsets[relative], Number(this.variableOffsets[relative + 1] - this.variableOffsets[relative])];
    /// }
    /// ```
    pub(super) fn packet_range(
        &self,
        number: u32,
    ) -> (u64, usize) {
        // Offset of the packet inside the run, counted from zero.
        let relative = number - self.first_packet;
        // A run without explicit sizes uses the same width for every packet.
        if self.variable_offsets.is_empty() {
            // Compute the offset by multiplication and return the fixed width as a `usize` for slice arithmetic.
            return (
                self.start_offset + u64::from(relative) * u64::from(self.fixed_size),
                self.fixed_size as usize,
            );
        }
        // With explicit sizes, the index selects the cumulative offset of this packet.
        let index = relative as usize;
        // `variable_offsets[index]` is the cumulative bytes before this packet;
        // the next entry is the cumulative bytes after it, so their difference is this packet's length.
        let before = self.variable_offsets[index];
        // Return the absolute start and the length; `&` is not used because indexing returns a copied `u64`.
        return (
            self.start_offset + before,
            (self.variable_offsets[index + 1] - before) as usize,
        );
    }
}

/// What:
///     The `impl TrackFragment` block holds parsing of a `tfhd` box and adding of `trun` boxes to the pending fragment.
/// Why:
///     One fragment header owns the defaults and offset position that every track run in that fragment reads or updates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on TrackFragment.
/// ```
impl TrackFragment {
    /// What:
    ///     `parse` reads a `tfhd` body into a `TrackFragment`.
    ///     `head` is the whole `tfhd` body,
    ///     `defaults` are the movie's `trex` defaults for this track,
    ///     `selected` says whether this track is the chosen audio track,
    ///     `origin` is where the MP4 file starts in the caller's source,
    ///     `moof` is the absolute byte offset of the containing `moof` box,
    ///     and `implicit` is the offset the previous track fragment ended at.
    ///     Explicit base offsets are relative to the beginning of the input file.
    /// Why:
    ///     A track fragment may specify any of its base offset,
    ///     description index,
    ///     duration,
    ///     size and flags,
    ///     and must leave the rest to the defaults.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// parse(head: Uint8Array, defaults: TrackDefaults, selected: boolean, origin: bigint, moof: bigint, implicit: bigint): TrackFragment
    /// ```
    pub(super) fn parse(
        head: &[u8],
        defaults: &TrackDefaults,
        selected: bool,
        origin: u64,
        moof: u64,
        implicit: u64,
    ) -> io::Result<Self> {
        // Read the full 32-bit flags word, where the highest byte is the FullBox version.
        let flags = word(head, 0)?;
        // What:
        //     `flags & !(...)` takes the bits of `flags` not among the known `tfhd` flags;
        //     `!` here is bitwise NOT, and `&` is bitwise AND.
        //     The comparison against zero rejects any unknown bit.
        // Why:
        //     Unknown flags can change the box layout or resume behavior,
        //     so the reader declines them instead of reading later fields at wrong offsets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ((flags & ~(BASE | DESCRIPTION | DURATION | SIZE | FLAGS | EMPTY | MOOF)) !== 0) throw unsupported("unknown MP4 fragment header flags");
        // ```
        if flags & !(BASE | DESCRIPTION | DURATION | SIZE | FLAGS | EMPTY | MOOF) != 0 {
            // Return the unsupported-flags error for an unknown header feature.
            return Err(unsupported("unknown MP4 fragment header flags"));
        }
        // What:
        //     `head.get(8..)` returns the bytes after the four flag bytes and the four-byte track id,
        //     or `None` if the header is shorter than eight bytes.
        //     `let Some(mut fields) = ... else` binds that slice to a mutable cursor or returns early.
        // Why:
        //     The remaining header fields come after the track id and are consumed in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (head.length < 8) throw invalid("short MP4 fragment header");
        // let fields = head.subarray(8);
        // ```
        let Some(mut fields) = head.get(8..) else {
            // Return the short-header error when the track id itself is truncated.
            return Err(invalid("short MP4 fragment header"));
        };
        // What:
        //     `flags & BASE != 0` tests the base-data-offset-present bit.
        //     When set, `u64::from_be_bytes(field(fields, 0)?)` reads an eight-byte big-endian offset,
        //     and `fields = &fields[size_of::<u64>()..]` advances the cursor past it.
        //     When clear, default-base-is-moof selects `moof` and otherwise the implicit previous end is used.
        // Why:
        //     The base offset chooses where this fragment's runs start in the file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let baseOffset: bigint;
        // if ((flags & BASE) !== 0) { baseOffset = origin + readU64(fields); fields = fields.subarray(8); }
        // else if ((flags & MOOF) !== 0) baseOffset = moof;
        // else baseOffset = implicit;
        // ```
        let base_offset = if flags & BASE != 0 {
            // Read the explicit 64-bit base offset relative to the file start.
            let value = u64::from_be_bytes(field(fields, 0)?);
            // Advance the cursor past the eight bytes just read.
            fields = &fields[size_of::<u64>()..];
            // `checked_add` returns `None` on overflow; `let ... else` returns the invalid error.
            let Some(next) = origin.checked_add(value) else {
                // Return the overflow error rather than wrapping the absolute offset.
                return Err(invalid("MP4 fragment base overflow"));
            };
            // Use the checked absolute base offset.
            next
        } else if flags & MOOF != 0 {
            // The default-base-is-moof layout uses the containing `moof` box's absolute start.
            moof
        } else {
            // Without either flag the fragment continues where the previous track fragment ended.
            implicit
        };
        // What:
        //     `if flags & DESCRIPTION == 0 { defaults.description } else { take(&mut fields)? }`
        //     chooses the default when the bit is clear and otherwise reads the next 32-bit field.
        //     `take` receives `&mut fields`, a mutable borrow of the cursor, so it can advance it.
        // Why:
        //     A track fragment omits values that equal the movie defaults to save bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const description = (flags & DESCRIPTION) === 0 ? defaults.description : take(fields);
        // ```
        let description = if flags & DESCRIPTION == 0 {
            defaults.description
        } else {
            take(&mut fields)?
        };
        // Choose the default duration or read the explicit 32-bit duration from the cursor.
        let duration = if flags & DURATION == 0 {
            defaults.duration
        } else {
            take(&mut fields)?
        };
        // Choose the default sample size or read the explicit 32-bit size from the cursor.
        let size = if flags & SIZE == 0 {
            defaults.size
        } else {
            take(&mut fields)?
        };
        // A set default-sample-flags bit adds one 32-bit word to the header; it is validated for layout and then ignored.
        if flags & FLAGS != 0 {
            take(&mut fields)?;
        }
        // After all flagged fields, the body must end and, for the selected audio track, the description index must be one.
        if !fields.is_empty() || (selected && description != 1) {
            // Return the unsupported-description error when extra bytes or another description index remain.
            return Err(unsupported("unexpected MP4 fragment description"));
        }
        // What:
        //     `Ok(Self { ... })` wraps the new fragment header as a successful parse result.
        //     `Self` refers to `TrackFragment`, the type whose `parse` function this is.
        // Why:
        //     The caller adds the fragment's `trun` boxes to this state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { baseOffset, nextOffset: baseOffset, defaultDuration: duration, defaultSize: size, emptySamples: (flags & EMPTY) !== 0, selected };
        // ```
        return Ok(Self {
            base_offset,
            next_offset: base_offset,
            default_duration: duration,
            default_size: size,
            empty_samples: flags & EMPTY != 0,
            selected,
        });
    }

    /// What:
    ///     `add_run` reads one `trun` body,
    ///     checks every row's extent before allocating,
    ///     and appends a selected-track `TrackRun` plus its timing rows to `pending`.
    ///     It also advances the fragment's implicit next offset past the run.
    /// Why:
    ///     Every encoded row must be checked before allocating offset or timing tables.
    ///     A count with no explicit rows can legitimately be very large and takes constant work.
    ///     A count with rows must fit exactly inside the `trun` payload.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (count * rowBytes !== rest.length) throw badRun();
    /// ```
    pub(super) fn add_run(
        &mut self,
        mut body: &[u8],
        pending: &mut PendingFragment,
        packet_limit: usize,
    ) -> io::Result<()> {
        // Read the run's 32-bit flags and its sample count from the front of the body.
        let flags = take(&mut body)?;
        let count = take(&mut body)?;
        // What:
        //     The condition combines three checks with `||` (logical OR):
        //     unknown run bits,
        //     first-sample flags together with per-row flags (the ISO rule forbids both),
        //     and a nonzero count under an empty track fragment.
        //     `&` is bitwise AND and `&&` is short-circuit logical AND.
        // Why:
        //     Any of these means the run cannot be read as this reader expects or would contradict the header's empty declaration.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ((flags & ~(VERSION_ONE | DATA_OFFSET | FIRST_FLAGS | ROW)) !== 0 || ((flags & FIRST_FLAGS) && (flags & FLAGS_ROW)) || (this.emptySamples && count > 0))
        //   throw unsupported("unsupported MP4 track run flags");
        // ```
        if flags & !(VERSION_ONE | DATA_OFFSET | FIRST_FLAGS | ROW) != 0
            || flags & FIRST_FLAGS != 0 && flags & FLAGS_ROW != 0
            || self.empty_samples && count > 0
        {
            // Return the unsupported-flags error for a run layout this reader declines.
            return Err(unsupported("unsupported MP4 track run flags"));
        }
        // What:
        //     When the data-offset bit is set, the run reads a signed 32-bit relative offset and adds it to the base.
        //     `take(&mut body)? as i32` reinterprets the 32-bit bit pattern as signed two's complement,
        //     and `i64::from` widens it so negative offsets can be added with `checked_add_signed`.
        //     Without the bit, the run starts at `self.next_offset`.
        // Why:
        //     A writer chooses how to express where its run starts;
        //     the result is always an absolute file offset for the first sample.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const start = (flags & DATA_OFFSET) !== 0 ? checkedAddSigned(this.baseOffset, take(body) | 0) : this.nextOffset;
        // ```
        let start = if flags & DATA_OFFSET != 0 {
            // Read the raw 32-bit word, reinterpret it as a signed offset and widen it to 64 bits.
            let relative = i64::from(take(&mut body)? as i32);
            // Add the signed offset to the base, returning an overflow error on failure.
            let Some(start) = self.base_offset.checked_add_signed(relative) else {
                // Return the invalid-offset error rather than wrapping below zero or above the type range.
                return Err(invalid("MP4 fragment offset overflow"));
            };
            // Use the checked start offset.
            start
        } else {
            // Without an explicit offset the run begins where the previous run in this fragment ended.
            self.next_offset
        };
        // A set first-sample-flags bit adds one 32-bit word after the data offset; it is skipped here.
        if flags & FIRST_FLAGS != 0 {
            take(&mut body)?;
        }
        // What:
        //     `(flags & ROW).count_ones()` counts the row flags that are set,
        //     and each adds four bytes to one row;
        //     `as usize` converts that count for slice arithmetic.
        // Why:
        //     The declared row count must fit exactly in the remaining bytes,
        //     so the row width has to match the flags.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const width = popcount(flags & ROW) * 4;
        // ```
        let width = (flags & ROW).count_ones() as usize * size_of::<u32>();
        // `checked_mul` returns `None` on overflow; comparing with `Some(body.len())` checks exact fit.
        if (count as usize).checked_mul(width) != Some(body.len()) {
            // Return the invalid-count error when the declared rows do not fill the rest of the `trun` body exactly.
            return Err(invalid("MP4 fragment count does not fit its table"));
        }
        // A run with no samples advances the implicit offset to its start and contributes nothing else.
        if count == 0 {
            self.next_offset = start;
            // `Ok(())` is the unit success value, after the offset was updated.
            return Ok(());
        }
        // `flags & SIZE_ROW != 0` says the samples have different widths; otherwise every sample uses the default size.
        let variable = flags & SIZE_ROW != 0;
        // Start an empty cumulative-offset list; it grows only for the selected track with variable sizes.
        let mut offsets = Vec::new();
        // The largest sample size starts at zero for variable rows or the default width for fixed rows.
        let mut largest = if variable { 0 } else { self.default_size };
        // Total bytes of the run, which is the starting size times the sample count before variable rows add more.
        let mut bytes = u64::from(largest) * u64::from(count);
        // A fixed-size run with a zero default size gives no usable packet width.
        if !variable && largest == 0 {
            // Return the invalid-size error for a missing fixed sample size.
            return Err(invalid("missing MP4 fragment sample size"));
        }
        // Variable offsets need an entry for every sample plus one sentinel for the final end.
        if self.selected && variable {
            // `try_reserve_exact(count + 1)` reserves the entries and turns allocation failure into an error.
            offsets
                .try_reserve_exact(count as usize + 1)
                .map_err(io::Error::other)?;
            // The first entry is the zero offset of the run's first sample.
            offsets.push(0);
        }
        // When the rows carry no duration, the whole run shares the fragment's default duration.
        if self.selected && flags & DURATION_ROW == 0 {
            pending.add_timing(count, self.default_duration)?;
        }
        // With no row flags, `width` is zero and there are no row bytes to loop over.
        if width > 0 {
            // `body.chunks_exact(width)` yields one borrowed row slice at a time and never copies the bytes.
            for row in body.chunks_exact(width) {
                // Byte offset inside this row, advanced as fields are consumed.
                let mut at = 0;
                // A duration row starts with a 32-bit duration in media ticks.
                if flags & DURATION_ROW != 0 {
                    // Only the selected track's timing list needs the durations.
                    if self.selected {
                        pending.add_timing(1, word(row, at)?)?;
                    }
                    // Move past the 32-bit duration field.
                    at += size_of::<u32>();
                }
                // A variable-size row adds its 32-bit sample size to the largest and the cumulative total.
                if variable {
                    // Read the row's sample size.
                    let size = word(row, at)?;
                    // A zero-size sample would make a packet range empty.
                    if size == 0 {
                        // Return the invalid-size error for an empty sample.
                        return Err(invalid("empty MP4 fragment sample"));
                    }
                    largest = largest.max(size);
                    bytes += u64::from(size);
                    // The selected track records each cumulative end so consecutive offsets subtract to a length.
                    if self.selected {
                        offsets.push(bytes);
                    }
                }
                // Audio has no composition offsets;
                // when the flag is set, the last 32-bit field of the row must be zero.
                if self.selected
                    && flags & COMPOSITION != 0
                    && word(row, width - size_of::<u32>())? != 0
                {
                    // Return the unsupported error for a nonzero composition offset.
                    return Err(unsupported("nonzero MP4 audio composition offset"));
                }
            }
        }
        // Compute and store where the next implicit run starts, checking for byte overflow.
        let Some(next) = start.checked_add(bytes) else {
            // Return the invalid-overflow error when the run end exceeds `u64`.
            return Err(invalid("MP4 fragment data overflow"));
        };
        self.next_offset = next;
        // Only the selected track contributes packet runs, timing and largest-packet bounds.
        if self.selected {
            // Reject a packet wider than the caller's per-packet allowance.
            if largest as usize > packet_limit {
                // Return the unsupported-packet error before storing the run.
                return Err(unsupported("oversized MP4 fragment packet"));
            }
            // A new run must not start before the previous selected run's end.
            if let Some(last) = pending.packet_runs.last()
                && last.end_offset > start
            {
                // Return the invalid-overlap error for overlapping audio runs.
                return Err(invalid("overlapping MP4 audio runs"));
            }
            // Keep the largest selected packet bound across this fragment's runs.
            pending.largest_packet = pending.largest_packet.max(largest as usize);
            // Reserve one more run entry, turning allocation failure into an `io::Error`.
            pending
                .packet_runs
                .try_reserve(1)
                .map_err(io::Error::other)?;
            // Append this run's packet range and offsets to the pending fragment.
            pending.packet_runs.push(TrackRun {
                first_packet: pending.next_packet,
                start_offset: start,
                end_offset: self.next_offset,
                fixed_size: self.default_size,
                variable_offsets: offsets,
            });
            // Advance the pending packet count by this run's sample count, checking for overflow.
            let Some(number) = pending.next_packet.checked_add(count) else {
                // Return the invalid-count error when the track would exceed `u32` sample numbers.
                return Err(invalid("too many MP4 fragment samples"));
            };
            pending.next_packet = number;
        }
        // `Ok(())` reports the run was validated and added (or skipped for another track).
        return Ok(());
    }
}
