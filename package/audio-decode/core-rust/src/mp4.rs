//! What:
//!     The MP4 audio reader:
//!     it opens a complete or partially available seekable byte source,
//!     finds the first local audio track,
//!     and returns its compressed packets in order or from a seek target.
//!     An `mdat` box holds the encoded audio bytes,
//!     and a `moov` box holds the sample tables that say where those bytes are and how long they last.
//! Why:
//!     This is the entry point the shared player probe uses for progressive MP4 and M4A files.
//!     It follows ISO/IEC 14496-12 sample tables and QuickTime File Format sample descriptions,
//!     and it also serves fragmented movies through a sibling module.
//!     The caller supplies a byte allowance for the movie metadata and for a single packet,
//!     so an untrusted file cannot make the reader allocate without a bound.
//!     An unsupported source is rewound and given back so the player's general reader can try it next.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Mp4Reader { tryOpen(source: ReadSeek, allowance: number): Mp4Reader | [ReadSeek, Error] }
//! export class Packet { number: number; bytes: Uint8Array }
//! ```
//! The lines of this file in dependency order:
//! `mp4.rs` (this file,
//! the public reader),
//! `mp4_boxes.rs` (box child and field readers),
//! `mp4_root.rs` (top-level box scan),
//! `mp4_description.rs` (audio sample description),
//! `mp4_pcm.rs` (QuickTime PCM layout),
//! `mp4_packet_locations.rs` (progressive sample index),
//! `mp4_track.rs` (track selection and setup),
//! `mp4_fragments.rs` (movie fragment streaming),
//! `mp4_fragment_runs.rs` (track fragment header and run),
//! `mp4_clock.rs` (presentation timing).

/// What:
///     `Clock` is the presentation clock built from the track's media rate,
///     output rate and edit list.
///     This file stores it and asks it to convert packet numbers into output frames.
/// Why:
///     The reader returns packet bytes and their numbers;
///     the player needs the clock to know the audible range and where each packet starts.
///     Its methods are `packet`,
///     `packet_at`,
///     `frames`,
///     `packet_count` and `pcm`,
///     defined in the sibling clock module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Clock } from './mp4_clock.ts';
/// ```
use crate::mp4_clock::Clock;
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path used as `io::Error` and `io::Result`;
///     `BufReader`,
///     `Read`,
///     `Seek` and `SeekFrom` are the buffering and cursor pieces imported alongside it.
/// Why:
///     The reader accepts any `Read + Seek` byte source and reports every malformed table through `io::Error`.
///     `BufReader` avoids one system or host call per tiny field when the end of the file is available.
///     `ErrorKind` names the broad failure category used by the MP4 error constructors.
///     `SeekFrom` names an absolute byte position for seeks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open, FileHandle } from 'node:fs/promises';
/// class BufReader { /* buffers small reads */ }
/// type SeekFrom = { kind: 'start'; offset: number };
/// ```
use std::io::{
    self,
    BufReader,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     The `boxes` module reads fields from a bounded MP4 box and finds child boxes by four-letter type.
/// Why:
///     The reader and its sibling modules walk the same box layout,
///     and the helper names `field`,
///     `word`,
///     `next`,
///     `child` and `required` live in one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as boxes from './mp4_boxes.ts';
/// ```
#[path = "mp4_boxes.rs"]
pub mod boxes;
/// What:
///     The `picture` module measures a picture track's duration so the reader can report video presence.
/// Why:
///     `has_video` tells the player's read-ahead policy whether the file carries a moving picture,
///     and the parser lives in its own file beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { movingPictureDuration } from './mp4_picture.ts';
/// ```
#[path = "mp4_picture.rs"]
mod picture;
/// What:
///     `moving_picture_duration` is the public function that scans a picture track for its display length.
/// Why:
///     File details and the previous player both ask how long the moving picture is,
///     and re-exporting it keeps that query reachable through the MP4 module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { movingPictureDuration } from './mp4_picture.ts';
/// ```
pub use picture::moving_picture_duration;
/// What:
///     The `description` module parses an audio sample description into a codec,
///     rate,
///     channels and configuration bytes.
/// Why:
///     The reader needs the decoder's configuration before it can hand the track to the playback layer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as description from './mp4_description.ts';
/// ```
#[path = "mp4_description.rs"]
mod description;
/// What:
///     The `fragments` module streams ISO movie fragments and indexes their packets on demand.
/// Why:
///     Teaching this reader to handle fragmented files keeps one public reader for both layouts;
///     the streaming state lives in the sibling file that owns it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fragments from './mp4_fragments.ts';
/// ```
#[path = "mp4_fragments.rs"]
mod fragments;
/// What:
///     The `locations` module maps progressive packet numbers to file byte ranges and reads chapter text samples.
/// Why:
///     The sample tables `stsz`,
///     `stsc` and `stco` or `co64` live there,
///     and the reader needs one byte range per packet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Index, TextSample, textSamples } from './mp4_packet_locations.ts';
/// ```
#[path = "mp4_packet_locations.rs"]
mod locations;
/// What:
///     The `root` module scans top-level boxes and reads the movie metadata and fragment bookkeeping.
/// Why:
///     `open` calls `root::locate` to find `moov` without reading the whole `mdat`,
///     and the fragment reader asks it for the next box header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as root from './mp4_root.ts';
/// ```
#[path = "mp4_root.rs"]
mod root;
/// What:
///     The `sound` module reads QuickTime PCM sound descriptions and decodes their raw samples.
/// Why:
///     QuickTime offers eight uncompressed sample layouts,
///     and keeping them in a sibling module keeps this file about container flow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Pcm } from './mp4_pcm.ts';
/// ```
#[path = "mp4_pcm.rs"]
mod sound;
/// What:
///     The `track` module selects the first audio track and builds its description,
///     clock and packet index.
/// Why:
///     Opening a track is a separate step from reading packets,
///     and its code stays in a sibling file that also picks an audio track next to a video track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as track from './mp4_track.ts';
/// ```
#[path = "mp4_track.rs"]
mod track;

/// What:
///     `aac_descriptor` is the shared MPEG-4 audio descriptor reader.
/// Why:
///     CAF and MP4 both parse the same AudioSpecificConfig bytes,
///     and this re-export keeps the one descriptor parser used by both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { aacDescriptor } from './mp4_description.ts';
/// ```
pub(crate) use description::aac_descriptor;
/// What:
///     `Codec` and `Description` are the public codec tag and audio sample description types.
/// Why:
///     File details and playback ask what codec,
///     rate and channel count the track declares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Codec, Description } from './mp4_description.ts';
/// ```
pub use description::{
    Codec,
    Description,
};
/// What:
///     `Index` is the progressive packet location table built from `stsz`,
///     `stsc` and `stco` or `co64`.
/// Why:
///     `Reader::next_group` asks the index for each packet's byte range,
///     so this file holds one optional index per track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Index } from './mp4_packet_locations.ts';
/// ```
use locations::Index;
/// What:
///     `TextSample` and `text_samples` are the public chapter sample record and reader.
/// Why:
///     Chapter metadata uses the same sample tables as audio,
///     and re-exporting the pair lets File details read chapter positions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { TextSample, textSamples } from './mp4_packet_locations.ts';
/// ```
pub use locations::{
    TextSample,
    text_samples,
};
/// What:
///     `Header`,
///     `header` and `top_level_box` are the root box header type and readers.
/// Why:
///     Fragment streaming and tests need the top-level box walker,
///     and the public names keep one representation of a box extent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Header, header, nextBox as topLevelBox } from './mp4_root.ts';
/// ```
pub use root::{
    Header,
    header,
    next_box as top_level_box,
};
/// What:
///     `Pcm` is the public QuickTime PCM layout tag.
/// Why:
///     Playback and File details ask which PCM byte order and width a track uses,
///     and the tag is read from the sample description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Pcm } from './mp4_pcm.ts';
/// ```
pub use sound::Pcm;
/// What:
///     `rate` reads a time scale from an `mvhd`,
///     `mdhd` or `tkhd` header payload.
/// Why:
///     The fragment reader asks for the movie rate and track id through the same header layout reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rate } from './mp4_track.ts';
/// ```
use track::rate;

/// What:
///     `invalid` builds an `io::Error` whose kind is `InvalidData`.
///     Its `reason` is `&'static str`,
///     a borrowed string literal that lives for the whole program;
///     its sibling `String` would own a newly allocated message.
/// Why:
///     A malformed MP4 box has a fixed explanation,
///     and `InvalidData` lets the player fall back from a broken file to its other readers.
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
///     A well-formed file this reader cannot play is distinct from corrupt data,
///     so the player can tell which failure happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unsupported(reason: string): Error {
///   return Object.assign(new Error(reason), { kind: 'Unsupported' });
/// }
/// ```
fn unsupported(reason: &'static str) -> io::Error {
    // Build a new error value with the Unsupported category and the fixed reason.
    return io::Error::new(ErrorKind::Unsupported, reason);
}

/// What:
///     `Track` is the configuration and packet tables of one selected local audio track.
///     Its fields hold what was parsed from the movie header before any packet is read.
/// Why:
///     The public `Reader` owns exactly one track,
///     so grouping the description,
///     clock and index here keeps the reader methods about byte movement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Track = {
///   description: Description;
///   clock: Clock;
///   index?: Index;
///   group: number;
///   fragments?: Fragments;
///   origin: bigint;
///   video: boolean;
/// };
/// ```
struct Track {
    /// What:
    ///     `description: Description` holds the parsed codec tag,
    ///     output rate,
    ///     channel count and codec configuration bytes.
    /// Why:
    ///     Playback needs the decoder settings before it can decode any packet,
    ///     and the file's `stsd` box is parsed once when the reader opens.
    description: Description,
    /// What:
    ///     `clock: Clock` holds the indexed presentation timing for this track.
    /// Why:
    ///     Packet trims,
    ///     audible duration and frame-to-packet seeks all come from the clock,
    ///     which can grow when a fragmented movie delivers more fragments.
    clock: Clock,
    /// What:
    ///     `index: Option<Index>` is the progressive packet location table,
    ///     or `None` for a fragmented track whose packets arrive in fragments instead.
    ///     `Option<T>` is Rust's `T | undefined`,
    ///     with `Some(value)` and `None` as its variants.
    /// Why:
    ///     Bleeding a progressive file needs the table built from `stsz`,
    ///     `stsc` and `stco`,
    ///     while a fragmented file has no complete progressive table at open.
    ///     A `Result` would treat a missing index as an error,
    ///     and a bare `Index` could not represent an empty or fragmented track.
    index: Option<Index>,
    /// What:
    ///     `group: u32` is how many consecutive PCM packets `next_group` reads as one block,
    ///     and one for every compressed codec.
    /// Why:
    ///     Uncompressed QuickTime PCM is grouped for playback to reduce host calls,
    ///     with a frame count derived from the sample rate and packet limit in `mp4_track`.
    ///     `u32` matches packet counts and the frame width arithmetic;
    ///     `u64`,
    ///     `i32` and `usize` are wider,
    ///     signed,
    ///     or platform-sized.
    group: u32,
    /// What:
    ///     `fragments: Option<Box<fragments::Fragments>>` holds the streaming fragment index when the file is fragmented.
    ///     `Box<T>` is a uniquely owned heap allocation pointing to a `T`;
    ///     its siblings `Rc<T>` and `Arc<T>` are shared reference-counted pointers.
    /// Why:
    ///     The fragment state is much larger than the rest of `Track` and only some files have it,
    ///     so the `Option` stays small and the state lives on the heap when present.
    ///     `Rc` and `Arc` add shared ownership this track never needs,
    ///     because the reader owns its fragments alone.
    fragments: Option<Box<fragments::Fragments>>,
    /// What:
    ///     `origin: u64` is the byte position where the MP4 file started inside the caller's source,
    ///     usually zero and nonzero when a leading tag or padding preceded the `ftyp` box.
    /// Why:
    ///     MP4 chunk offsets are relative to the beginning of the file,
    ///     so packet reads add this origin to convert them to absolute source offsets.
    ///     `u64` holds file offsets beyond `u32::MAX`;
    ///     `u32` would wrap on large files,
    ///     `i64` is signed,
    ///     and `usize` depends on machine width.
    origin: u64,
    /// What:
    ///     `video: bool` is true when the movie also contains a picture track.
    /// Why:
    ///     The player's read-ahead policy treats a moving picture differently from static cover art,
    ///     and `Reader::has_video` forwards this fact.
    video: bool,
}

/// What:
///     `Reader<R>` reads MP4 packets from an owned byte source `R`.
///     `R` is a generic type parameter:
///     the caller supplies any type that implements `Read + Seek`,
///     such as a file,
///     a memory cursor or a download-backed handle.
///     The timestamp and packet location are both indexed by the same sample number:
///     packet `n` is the `n`-th compressed access unit of the track.
/// Why:
///     Keeping the source and the parsed track together lets packet calls move the cursor,
///     reuse one packet buffer and later return the source unchanged to another reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Reader<R extends ReadSeek> {
///   private source: BufReader<R>;
///   private track: Track;
///   private nextNumber: number;
///   private packetEnd?: bigint;
///   private buffer: Uint8Array;
/// }
/// ```
pub struct Reader<R> {
    /// What:
    ///     `source: BufReader<R>` owns the caller's byte source wrapped in a small read buffer.
    /// Why:
    ///     Repeated small box reads during setup would otherwise become one host call each,
    ///     and packet reads still use the same handle through the buffer.
    source: BufReader<R>,
    /// What:
    ///     `track: Track` is the parsed audio track and its tables.
    /// Why:
    ///     Every public query on the reader answers from this one track,
    ///     which was chosen and validated during opening.
    track: Track,
    /// What:
    ///     `next_number: u32` is the number of the packet the next `next_packet` or `next_group` call will read.
    /// Why:
    ///     Packets are returned in ascending order,
    ///     and a seek sets this number to the first packet at the target.
    ///     `u32` matches the clock's packet count and numbering;
    ///     `u64`,
    ///     `i32` and `usize` are wider,
    ///     signed,
    ///     or platform-sized.
    next_number: u32,
    /// What:
    ///     `packet_end: Option<u64>` is the absolute source offset just past the last packet bytes read,
    ///     or `None` when the source position is not known to be contiguous with the next packet.
    /// Why:
    ///     Interleaved video can introduce gaps between chunks,
    ///     so a seek is skipped only when the next packet starts exactly at this stored end.
    ///     `u64` matches absolute source offsets;
    ///     `u32` would wrap on large files and `usize` varies by platform.
    packet_end: Option<u64>,
    /// What:
    ///     `buffer: Vec<u8>` owns the bytes of the most recently returned packet.
    ///     `Vec<u8>` is a growable heap byte array,
    ///     like `Uint8Array` in TS;
    ///     its siblings `&[u8]` borrow bytes and `[u8; N]` fixes the length at compile time.
    /// Why:
    ///     Reusing one allocation avoids allocating on every packet,
    ///     and the returned `Packet` borrows this buffer until the next read or seek.
    ///     A borrowed slice could not own storage across calls,
    ///     and a fixed array cannot grow to the packet's run-time size.
    buffer: Vec<u8>,
}

/// What:
///     `Packet<'a>` is one compressed audio packet borrowed from the reader's packet buffer.
///     `'a` is a lifetime connecting the borrowed bytes to the `Reader` that owns the buffer:
///     the packet is valid until the next read or seek on that reader.
/// Why:
///     Returning a borrowed slice avoids copying every packet's compressed bytes.
///     The packet decoder supplies the actual number of decoded frames to `Clock::packet` before applying trims,
///     so the decoder stays unaware of the edit list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Packet = { number: number; bytes: Uint8Array };
/// ```
pub struct Packet<'a> {
    /// What:
    ///     `number: u32` is the zero-based packet number this packet occupies in the track's timing tables.
    /// Why:
    ///     The decoder looks up the packet's timing by the same number,
    ///     and AAC-LC history or MPEG priming uses it to match the sequence.
    ///     `u32` matches the timing table's sample numbering.
    pub number: u32,
    /// What:
    ///     `bytes: &'a [u8]` borrows the packet's compressed audio bytes inside the reader's buffer.
    ///     Its siblings are `Vec<u8>`,
    ///     an owned copy,
    ///     and `[u8; N]`,
    ///     a compile-time fixed array.
    /// Why:
    ///     The decoder reads the packet immediately and the reader reuses the storage for the next packet,
    ///     so borrowing avoids an allocation per packet.
    ///     `Vec<u8>` would copy every packet and `[u8; N]` cannot hold variable packet lengths.
    pub bytes: &'a [u8],
}

/// What:
///     The `impl<R: Read + Seek> Reader<R>` block holds every operation on a reader over a readable,
///     seekable source.
///     `Read` supplies `read` and `read_exact`;
///     `Seek` supplies `stream_position`,
///     `seek` and end-relative seeks.
/// Why:
///     Every method moves the source cursor or reads from it,
///     so both traits are required at the type level rather than per method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on Mp4Reader<R>
/// ```
impl<R: Read + Seek> Reader<R> {
    /// What:
    ///     `try_open` opens a complete or tail-available source with one byte allowance for metadata and packets,
    ///     and returns the source back in the error tuple when opening fails.
    /// Why:
    ///     The player probe must be able to offer the same handle to another reader after a refusal.
    ///     A failed probe returns the same source with its original position restored.
    ///     Seek failures and device errors remain visible to the caller,
    ///     including cancellation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tryOpen(source: R, allowance: number): Reader<R> | [R, Error] {
    ///   return this.open(source, allowance, allowance, true);
    /// }
    /// ```
    pub fn try_open(
        source: R,
        allowance: usize,
    ) -> Result<Self, (R, io::Error)> {
        // `Result<Reader, (source, error)>` is a plain outcome union: `Ok` holds the reader, `Err` the pair.
        // Passing `true` tells `open` that an end seek is allowed to find the file length.
        return Self::open(source, allowance, allowance, true);
    }

    /// What:
    ///     `try_open_held` opens a partially available track using only the file type,
    ///     movie and media header,
    ///     without seeking to the end.
    /// Why:
    ///     An end seek moves the leading download window.
    ///     Speculatively filling a buffer can request bytes beyond the packet the listener needs.
    ///     A movie stored after the media still requires that specific range.
    ///
    /// # Errors
    /// On failure the input is returned with its original position restored
    /// unless repositioning itself failed.
    /// A cancelled read remains an error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// open(source, { readAhead: false });
    /// ```
    pub fn try_open_held(
        source: R,
        allowance: usize,
    ) -> Result<Self, (R, io::Error)> {
        // The last `false` means the source cannot answer an end seek, so no tail length is queried.
        return Self::open(source, allowance, allowance, false);
    }

    /// What:
    ///     `open` is the shared implementation of both public open functions.
    ///     `metadata_limit` bounds the retained movie tables,
    ///     `packet_limit` bounds one compressed packet,
    ///     and `tail_available` says whether an end seek can measure the source.
    /// Why:
    ///     Callers differ only in whether the source's end may be queried;
    ///     one implementation keeps rollback and error handling identical for both.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// open(source: R, metadataLimit: number, packetLimit: number, tailAvailable: boolean): Reader<R> | [R, Error]
    /// ```
    pub(crate) fn open(
        mut source: R,
        metadata_limit: usize,
        packet_limit: usize,
        tail_available: bool,
    ) -> Result<Self, (R, io::Error)> {
        // The reader may start at a nonzero position when a tag preceded the MP4 signature.
        let start = match source.stream_position() {
            Ok(value) => value,
            Err(error) => return Err((source, error)),
        };
        // Locate the movie metadata, then parse the selected track; either failure returns the same error.
        let parsed = match root::locate(&mut source, start, metadata_limit, tail_available) {
            Ok(movie) => Track::parse(movie, packet_limit, metadata_limit),
            Err(error) => Err(error),
        };
        // What:
        //     `match parsed` extracts `Ok(track)` or `Err(error)` from the parse `Result`.
        //     `Ok` carries the success value, `Err` the failure value.
        // Why:
        //     On failure the source must be rewound before it is handed back to the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!parsed.ok) { source.seekStart(start); return [source, parsed.error]; }
        // ```
        let track = match parsed {
            // Keep the successfully parsed track for the reader value below.
            Ok(value) => value,
            Err(error) => {
                // A seek failure takes precedence over the original parse error, because the source position is then unknown.
                let failure = source.seek(SeekFrom::Start(start)).err().unwrap_or(error);
                // `Err((source, failure))` returns ownership of the source and the chosen error in a tuple.
                return Err((source, failure));
            }
        };
        // `Ok(Self { ... })` wraps the newly built reader as a successful open result.
        return Ok(Self {
            // What:
            //     The source is wrapped in a reader buffer only when an end seek could find the length.
            //     A held source gets a zero-capacity reader so every read goes straight to the handle's own cancellation boundary.
            // Why:
            //     Buffering a held source can ask for bytes beyond the packet the listener needs,
            //     which a download-backed handle would answer with a wait or an error.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const buffered = tailAvailable ? new BufReader(source) : new BufReader(source, 0);
            // ```
            source: if tail_available {
                // `BufReader::new` wraps the source with the default buffer size.
                BufReader::new(source)
            } else {
                // `BufReader::with_capacity(0, ...)` wraps it with no read-ahead buffer.
                BufReader::with_capacity(0, source)
            },
            track,
            next_number: 0,
            packet_end: None,
            buffer: Vec::new(),
        });
    }

    /// What:
    ///     `into_inner` consumes the reader and returns the untouched callers' source,
    ///     rewound by the next caller.
    /// Why:
    ///     The playback probe and the player need the original handle back when a file was not claimed,
    ///     so another decoder can rewind and try it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// intoInner(): R { return this.source.inner(); }
    /// ```
    pub fn into_inner(self) -> R {
        // `BufReader::into_inner` unwraps the buffered source without losing bytes already read past the cursor.
        return self.source.into_inner();
    }

    /// What:
    ///     `clock` borrows the track's presentation clock.
    /// Why:
    ///     Callers check duration,
    ///     packet count and packet trims through the clock before decoding.
    ///     The returned `&Clock` borrows it read-only for as long as the caller holds it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clock(): Clock { return this.track.clock; }
    /// ```
    pub fn clock(&self) -> &Clock {
        // Borrow the clock field; the `&` means the caller only reads it.
        return &self.track.clock;
    }

    /// What:
    ///     `description` borrows the parsed audio sample description.
    /// Why:
    ///     Playback and File details read the codec tag,
    ///     output rate,
    ///     channel count and configuration bytes from it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// description(): Description { return this.track.description; }
    /// ```
    pub fn description(&self) -> &Description {
        // Borrow the description field read-only for the caller.
        return &self.track.description;
    }

    /// What:
    ///     `has_video` reports whether the movie also holds a picture track.
    /// Why:
    ///     The player treats a moving picture differently from static cover art when deciding read-ahead.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasVideo(): boolean { return this.track.video; }
    /// ```
    pub fn has_video(&self) -> bool {
        // Copy the boolean flag out of the track.
        return self.track.video;
    }

    /// What:
    ///     `largest_packet_bytes` returns the largest byte length any packet can have,
    ///     taken over the progressive index and every fragment seen so far.
    /// Why:
    ///     The playback layer uses this bound to size its packet read buffer and reserve memory once.
    ///     For a progressive PCM track the value is multiplied by the grouping count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// largestPacketBytes(): number {
    ///   const first = this.track.index ? this.track.index.largest * this.track.group : 0;
    ///   const fragments = this.track.fragments?.largest ?? 0;
    ///   return Math.max(first, fragments);
    /// }
    /// ```
    pub fn largest_packet_bytes(&self) -> usize {
        // Match both optional tables; `&self.track.index` borrows the field read-only.
        let first = match &self.track.index {
            // `Some(index)` extracts the present index and scales its largest packet by the PCM group count.
            Some(index) => index.largest * self.track.group as usize,
            // `None` means no progressive index exists, so its bound is zero.
            None => 0,
        };
        // Compare with the fragment bound when fragments exist.
        return match &self.track.fragments {
            // `Some(state)` extracts the fragment state and keeps the larger of the two bounds.
            Some(state) => first.max(state.largest_packet),
            // `None` leaves the progressive bound unchanged.
            None => first,
        };
    }

    /// What:
    ///     `duration_frames` returns the audible length in output frames for display,
    ///     or the advertised fragment hint when the movie is still unfinished.
    ///     It returns `None` when a fragmented movie has not advertised any duration.
    /// Why:
    ///     A fragmented movie may omit the duration until its final segment.
    ///     The display estimate never limits packet reads or seeks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// durationFrames(): bigint | undefined {
    ///   if (this.track.fragments && !this.track.fragments.finished()) return this.track.fragments.hint;
    ///   return this.clock().frames();
    /// }
    /// ```
    pub fn duration_frames(&self) -> Option<u64> {
        // A fragment state that is not finished may still lack its final duration.
        if let Some(state) = &self.track.fragments
            && !state.finished()
        {
            // Return the optional advertised hint, which may itself be absent.
            return state.duration_hint;
        }
        // What:
        //     `Some(self.clock().frames())` wraps the complete audible frame count as a present `Option`.
        //     `Some` is the present variant of `Option`, whose absent variant is `None`.
        // Why:
        //     A complete or fully indexed track always has an exact audible length,
        //     while an unfinished fragmented track may not know one yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.clock().frames();
        // ```
        return Some(self.clock().frames());
    }

    /// What:
    ///     `fully_indexed` reports whether every packet of the track is already described by a table.
    /// Why:
    ///     Seeking past the end can only skip straight to EOF when no later fragment remains to be read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fullyIndexed(): boolean {
    ///   return this.track.fragments === undefined || this.track.fragments.finished();
    /// }
    /// ```
    pub(crate) fn fully_indexed(&self) -> bool {
        // Both an absent fragment state and a finished one mean the index is complete.
        return match &self.track.fragments {
            // `Some(state)` extracts the fragment state and asks whether its source range is exhausted.
            Some(state) => state.finished(),
            // `None` means a progressive track whose table was complete at open.
            None => true,
        };
    }

    /// What:
    ///     `fixed_packet_bytes` returns the shared byte width of every packet when the track is progressive,
    ///     uniformly timed in `frames` output frames and fixed-width.
    /// Why:
    ///     The MPEG seek path sizes lost bytes from a fixed packet length,
    ///     and that is valid only when both the timing and location tables cover the whole track.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fixedPacketBytes(frames: bigint): number | undefined {
    ///   if (this.track.fragments || !this.track.clock.uniformDuration(frames)) return undefined;
    ///   return this.track.index?.fixedBytes();
    /// }
    /// ```
    pub(crate) fn fixed_packet_bytes(
        &self,
        frames: u64,
    ) -> Option<usize> {
        // A fragmented track has no fixed complete index, and a non-uniform clock cannot claim a fixed width.
        if self.track.fragments.is_some() || !self.track.clock.uniform_duration(frames) {
            // `None` is the absent `Option` variant returned when no safe fixed width exists.
            return None;
        }
        // What:
        //     `self.track.index.as_ref()?` borrows the optional index and returns `None` from this function when it is absent.
        //     The `?` operator propagates absence on an `Option`, like returning `undefined` early.
        // Why:
        //     Only a progressive track with an index can answer whether its packet sizes are all equal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.track.index?.fixedBytes();
        // ```
        return self.track.index.as_ref()?.fixed_bytes();
    }

    /// What:
    ///     `seek_to_frame` moves the packet cursor to the packet containing output frame `frame`,
    ///     or to the packet count at EOF,
    ///     and records a pending fragment read when the target lies beyond the fragments indexed so far.
    /// Why:
    ///     A zero target returns all priming packets;
    ///     other targets identify the containing packet or EOF.
    ///     The decoder chooses any extra history by asking for an earlier frame first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seekToFrame(frame: bigint): void {
    ///   if (this.track.fragments && frame !== 0 && frame >= this.clock().frames() && !finished) {
    ///     this.track.fragments.target = frame;
    ///   }
    ///   this.nextNumber = frame === 0 ? 0 : (this.clock().packetAt(frame) ?? this.clock().packetCount());
    /// }
    /// ```
    pub fn seek_to_frame(
        &mut self,
        frame: u64,
    ) {
        // A fragmented movie may not have indexed the target fragment yet.
        if let Some(state) = &mut self.track.fragments {
            // Only a nonzero target past the indexed end and an unfinished fragment source needs a stored seek.
            state.seek_target =
                (frame != 0 && frame >= self.track.clock.frames() && !state.finished())
                    .then_some(frame);
        }
        // Frame zero starts at packet zero to deliver the priming packets the decoder needs.
        self.next_number = if frame == 0 {
            0
        } else {
            // What:
            //     `match self.clock().packet_at(frame)` extracts the optional packet number as `Some(number)` or `None`.
            // Why:
            //     A target past the end has no packet, so the cursor goes to the packet count as EOF.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const found = this.clock().packetAt(frame);
            // this.nextNumber = found ?? this.clock().packetCount();
            // ```
            match self.clock().packet_at(frame) {
                // `Some(number)` is the present variant carrying the containing packet number.
                Some(number) => number,
                // `None` is the absent variant for a target at or past the end, resolved to EOF.
                None => self.clock().packet_count(),
            }
        };
    }

    /// What:
    ///     `next_packet` returns the next compressed packet as a borrowed `Packet`,
    ///     or `None` at the end of the track.
    ///     It reuses the packet buffer and issues a seek only for a noncontiguous packet.
    /// Why:
    ///     A caller decoding the container directly needs the exact ISO samples represented by the tables,
    ///     without PCM grouping.
    ///     Video interleaving and random access can introduce gaps between chunks;
    ///     a partial read leaves the same packet pending and forces a physical reposition.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextPacket(): Packet | undefined {
    ///   return this.nextGroup(false);
    /// }
    /// ```
    pub fn next_packet(&mut self) -> io::Result<Option<Packet<'_>>> {
        // `false` disables PCM grouping so each call returns one ISO sample.
        return self.next_group(false);
    }

    /// What:
    ///     `next_group` returns the next packet,
    ///     grouping consecutive PCM frames into one read when `group_pcm` is true.
    ///     It extends a fragmented index on demand,
    ///     seeks when the packet is not contiguous,
    ///     and reads exact bytes into the shared buffer.
    /// Why:
    ///     Group consecutive PCM frames only for playback.
    ///     Packet callers can still inspect the exact ISO samples represented by the tables.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextGroup(groupPcm: boolean): Packet | undefined {
    ///   while (no packet) { extendFragments(); readBuffer(); }
    ///   return { number, bytes: this.buffer };
    /// }
    /// ```
    pub(crate) fn next_group(
        &mut self,
        group_pcm: bool,
    ) -> io::Result<Option<Packet<'_>>> {
        // If the packet cursor reached the current end of a fragmented index, read forward until a new fragment arrives or the source ends.
        if self.next_number == self.track.clock.packet_count()
            && let Some(state) = &mut self.track.fragments
        {
            // `while !state.finished()` loops while unread source boxes remain in the fragmented file.
            while !state.finished() {
                // Dropping the stored contiguous end forces the next packet read to seek to its real offset.
                self.packet_end = None;
                // Ask the fragment reader to append the next selected fragment to the clock and index.
                state.extend(self.source.get_mut(), &mut self.track.clock)?;
                // A pending seek to a later fragment is resolved once the clock has grown far enough.
                if let Some(target) = state.seek_target {
                    // Find the packet containing the target; at EOF it becomes the packet count.
                    self.next_number = match self.track.clock.packet_at(target) {
                        // `Some(number)` is the present variant carrying the containing packet number.
                        Some(number) => number,
                        // `None` is the absent variant for a target still past the newly indexed end.
                        None => self.track.clock.packet_count(),
                    };
                    // If the target is still past the indexed end, read another fragment.
                    if self.next_number == self.track.clock.packet_count() {
                        continue;
                    }
                    // The seek is now resolved, so clear the pending target.
                    state.seek_target = None;
                }
                break;
            }
        }
        // At the packet count there are no more packets to return.
        if self.next_number == self.clock().packet_count() {
            // `Ok(None)` is a successful end of stream, distinct from an error.
            return Ok(None);
        }
        // Copy the packet number now; the clock lookup below borrows self and cannot be held across the mutable buffer read.
        let number = self.next_number;
        // `count` is how many ISO samples this call combines; `1` for compressed codecs.
        let mut count = 1;
        // Look in the fragment index first, then the progressive index.
        let fragment_range = match &self.track.fragments {
            // `Some(state)` extracts the fragment index and asks it for this packet's byte range.
            Some(state) => state.packet_range(number),
            // `None` means a progressive track with no fragment table.
            None => None,
        };
        // What:
        //     `if let Some(range) = fragment_range` takes the byte range when the fragment index found one,
        //     otherwise runs the `else` branch for the progressive index.
        //     `Some` and `None` are the present and absent `Option` variants.
        // Why:
        //     A fragmented packet's range is already absolute,
        //     while a progressive packet's offset is relative to the file origin and may be grouped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let start: bigint, size: number;
        // if (fragmentRange !== undefined) { [start, size] = fragmentRange; }
        // else { /* progressive lookup */ }
        // ```
        let (start, size) = if let Some(range) = fragment_range {
            // Use the fragment's absolute source range directly.
            range
        } else {
            // What:
            //     `let Some(index) = self.track.index.as_ref() else { ... }` borrows the progressive index or returns an error.
            //     `let ... else` is early return on the absent variant.
            // Why:
            //     A packet number below the clock count must have a location table;
            //     its absence is a broken file state turned into an `InvalidData` error.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!this.track.index) throw invalid("missing MP4 packet location");
            // const index = this.track.index;
            // ```
            let Some(index) = self.track.index.as_ref() else {
                // Return the invalid-state error when neither table can locate the packet.
                return Err(invalid("missing MP4 packet location"));
            };
            // The progressive index returns the offset inside the file and the byte length of one packet.
            let (offset, length) = index.get(number);
            // Group only when requested and when the track is a PCM track with a grouping width above one.
            if group_pcm && self.track.group > 1 {
                // Ask how many consecutive packets remain in this chunk before a video gap.
                count =
                    index.consecutive(number, self.track.clock.packet_count(), self.track.group);
            }
            // Add the file origin and multiply the one-packet length by the grouped count.
            (self.track.origin + offset, length * count as usize)
        };
        // Skip a physical seek when the source cursor already stands exactly at this packet's start.
        if self.packet_end.take() != Some(start) {
            // `SeekFrom::Start(start)` moves the source to that absolute byte; `?` propagates a seek failure.
            self.source.seek(SeekFrom::Start(start))?;
        }
        // Resize the shared buffer to the packet size and fill it exactly from the source.
        self.buffer.resize(size, 0);
        self.source.read_exact(&mut self.buffer)?;
        // Remember the end offset so a contiguous next packet avoids a seek.
        self.packet_end = Some(start + size as u64);
        // Advance the packet cursor past the ISO samples this call consumed.
        self.next_number += count;
        // What:
        //     `Ok(Some(Packet { number, bytes: &self.buffer }))` wraps a present packet in `Some`,
        //     then in `Ok` as a successful read result;
        //     `&self.buffer` borrows the shared buffer read-only for the returned packet's lifetime.
        // Why:
        //     The caller gets the packet number plus a view of the bytes without copying them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { number, bytes: this.buffer };
        // ```
        return Ok(Some(Packet {
            number,
            bytes: &self.buffer,
        }));
    }
}

/// What:
///     The `audio_tests` module holds the tests that compare decoded samples before and after ISO headers.
/// Why:
///     Tests live in sidecar files,
///     and this one checks PCM and other audio fixtures through the reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './mp4_audio_tests.ts';
/// ```
#[cfg(test)]
#[path = "mp4_audio_tests.rs"]
mod audio_tests;
/// What:
///     The `fragment_tests` module holds the tests that compare fragmented and progressive versions of a movie.
/// Why:
///     Fragment seeking and interruption behavior are separate from whole-track sample comparisons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './mp4_fragment_tests.ts';
/// ```
#[cfg(test)]
#[path = "mp4_fragment_tests.rs"]
mod fragment_tests;
/// What:
///     The `tests` module holds the byte addressing and rollback tests for the reader.
/// Why:
///     Those lower-level tests exercise exact packet offsets and input restoration through this module's private helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './mp4_reader_tests.ts';
/// ```
#[cfg(test)]
#[path = "mp4_reader_tests.rs"]
mod tests;
