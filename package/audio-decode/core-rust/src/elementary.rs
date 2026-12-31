// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Play a sequence of self-describing audio packets without a separate container.
//!     The first packet establishes the clock.
//!     A seek walks actual packet lengths,
//!     so bitrate changes and slot padding never affect the requested audio position.
//!     The packet reader follows FFmpeg n9.1 `libavformat/aacdec.c` and `mp3dec.c`,
//!     copyright 2003 Fabrice Bellard,
//!     2008 Michael Niedermayer and 2009 Robert Swain.
//! Why:
//!     Raw ADTS AAC files and MPEG Layer I and II audio files have no container index.
//!     This module reads their headers,
//!     builds a sparse seek index while playback observes packet boundaries,
//!     and reuses the shared AAC and subband decoders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Playback<R> {
//!   codec(): Codec {}
//!   rate(): number {}
//!   channels(): number {}
//!   nextChunk(): Float32Array {}
//!   seekSeconds(seconds: number): void {}
//! }
//! export function details(input: FileHandle): Details | undefined {}
//! ```

/// What:
///     `packet` is the side module that validates fixed packet headers,
///     frame boundaries and output layout for ADTS and MPEG Layers I and II.
///     `Encoding` is the parsed header variant and `Header` is the packet header record.
/// Why:
///     Metadata reading and playback must parse header bytes and packet lengths identically,
///     so both call this side module.
///     The sidecar name matches `elementary_packet.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Encoding, Header } from "./elementary_packet.ts";
/// ```
#[path = "elementary_packet.rs"]
mod packet;

/// What:
///     `crate::aac` is the repository’s AAC wrapper module,
///     supplying `Decoder` with layout checks,
///     packet trimming and reset.
///     `super`/`crate` paths name other modules in this same crate,
///     not external packages.
/// Why:
///     ADTS carries raw AAC access units and uses the same overlap history and raw access unit handling as AAC in MP4.
///     Importing the crate module keeps this file from duplicating AAC layout and trim rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Decoder } from "./aac.ts";
/// ```
use crate::aac;

/// What:
///     The parent module’s `packet` child module exports `Encoding` and `Header`,
///     the parsed packet header types this transport reads and compares.
/// Why:
///     The codec selection and details estimate need the parsed encoding fields,
///     and `Playback` stores one `Header` per file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Encoding, Header } from "./elementary_packet.ts";
/// ```
use packet::{
    Encoding,
    Header,
};

/// What:
///     `rusty_mp3::layer12::Layer12Decode` is the imported subband decoder for MPEG Layers I and II.
///     Its sibling `rusty_mp3::Mp3Decode` is the Layer III decoder used by the raw MP3 reader.
/// Why:
///     Both MPEG subband layers share one synthesis filter bank,
///     and this transport decodes them without a bit reservoir.
///     Importing the decoder type lets `Decoder::Layer` own it directly behind a box.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node module decodes MPEG audio; the Rust crate in src/vendor/rusty-mp3-decoder supplies it.
/// type Layer12Decode = { tryDecodeFrame(header: Layer12Header, frame: Uint8Array): Float32Array; reset(): void };
/// ```
use rusty_mp3::layer12::Layer12Decode;

/// What:
///     `std::io` is Rust’s standard input and output module.
///     `io` is the module itself,
///     used as `io::Result` and `io::Error`;
///     `BufReader` buffers a source for header scanning and exact packet reads;
///     `ErrorKind` classifies declined versus storage errors;
///     `Read` and `Seek` are the source traits callers supply;
///     `SeekFrom` names an absolute seek position.
/// Why:
///     Complete files and held sources both reach this transport through `Read + Seek`,
///     and a failed read must return its original error kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: FileHandle supplies read, seek and position.
/// // A thrown Error carries a `kind` such as "UnexpectedEof".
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
///     `Codec` names a raw AAC transport packet or one of the two MPEG subband coding layers:
///     `Adts` for Audio Data Transport Stream carrying AAC-LC,
///     `Layer1` for MPEG audio Layer I and `Layer2` for Layer II.
///     Its sibling `rusty_mp3::Layer` carries the same layer distinction for container packets.
///     `#[derive(Clone, Copy, Debug, PartialEq, Eq)]` generates copying,
///     debug printing and equality for public details and tests.
/// Why:
///     The playback API exposes which syntax opened the file,
///     and seek history differs between ADTS and the two subband layers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Codec = "Adts" | "Layer1" | "Layer2";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Codec {
    /// What:
    ///     `Adts` marks an Audio Data Transport Stream carrying AAC-LC packets.
    /// Why:
    ///     ADTS has its own header and overlap history different from the MPEG subband layers.
    Adts,
    /// What:
    ///     `Layer1` marks MPEG audio Layer I,
    ///     whose packets output 384 samples per channel.
    /// Why:
    ///     Layer I needs two packets of synthesis history after a seek.
    Layer1,
    /// What:
    ///     `Layer2` marks MPEG audio Layer II,
    ///     whose packets output 1152 samples per channel.
    /// Why:
    ///     Layer II needs one packet of synthesis history after a seek.
    Layer2,
}

/// What:
///     `Details` is the output layout and timing read from the first buffered packet headers.
///     `codec` is the syntax,
///     `rate` is output frames per second,
///     `channels` is interleaved samples per frame for the audio clock,
///     and `duration_secs` is an estimate from the buffered packets for variable-rate streams.
///     `#[derive(Clone, Copy, Debug)]` generates copying and debug printing for this small record.
/// Why:
///     File details and playback opening need the same header summary,
///     and returning a plain copy lets metadata reading pass it to the app without keeping the source alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Details = { codec: Codec; rate: number; channels: number; durationSecs: number };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Details {
    /// What:
    ///     `codec: Codec` is the audio coding syntax detected from the bytes,
    ///     independent of the filename.
    /// Why:
    ///     The app labels the format and playback chooses the matching decoder and seek history.
    pub codec: Codec,
    /// What:
    ///     `rate: u32` is output sample frames per second.
    ///     `u32` matches the MPEG sample-rate field;
    ///     its siblings `u64`,
    ///     `i32` and `usize` are wider,
    ///     signed or platform-sized.
    /// Why:
    ///     The device opens at this rate and seek times convert to sample positions with it.
    pub rate: u32,
    /// What:
    ///     `channels: u16` is the interleaved sample count per frame.
    ///     `u16` matches the public playback channel API;
    ///     its siblings `u8`,
    ///     `u32` and `usize` are narrower or need casts.
    /// Why:
    ///     Mixer setup and interleaved sample offsets use this width.
    pub channels: u16,
    /// What:
    ///     `duration_secs: f64` is the presentation duration in seconds estimated from the buffered packets for variable-rate streams.
    /// Why:
    ///     File details can show a duration before full playback,
    ///     and the public playback duration becomes exact after physical EOF.
    pub duration_secs: f64,
}

/// What:
///     `Probe<R>` is the open result for an elementary transport attempt:
///     either a ready playback object or the input source returned to the next reader.
///     `R` is the caller’s source type and stays the same in both variants.
/// Why:
///     A nonclaim restores the exact starting position,
///     including any ID3 tags,
///     so another format reader can examine the same bytes without reopening the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Probe<R> = { ready: Playback<R> } | { other: R };
/// ```
pub enum Probe<R> {
    /// What:
    ///     `Ready(Box<Playback<R>>)` is the variant whose first packet decoded successfully.
    ///     `Box<T>` owns the playback state on the heap;
    ///     its siblings `Rc<T>` and `Arc<T>` add sharing this single owner does not need.
    /// Why:
    ///     Only a verified decoder is handed to playback,
    ///     and boxing keeps the enum small for the dispatcher.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { ready: Playback<R> }
    /// ```
    Ready(
        /// Heap-owned ready playback state handed to the caller.
        Box<Playback<R>>,
    ),
    /// What:
    ///     `Other(R)` is the variant returning the untouched input to the next reader.
    /// Why:
    ///     The next reader owns every input byte when this transport cannot claim the file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { other: R }
    /// ```
    Other(
        /// Original input restored to its starting byte for the next reader.
        R,
    ),
}

/// What:
///     `Decoder` is the one active decoder for an open elementary file:
///     either an AAC wrapper or the shared MPEG subband decoder.
///     Its siblings are the container decoders in other modules;
///     this enum keeps the elementary transport on one of the two.
/// Why:
///     ADTS and MPEG Layers I and II require different decoder state,
///     and playback selects one when the first header names the syntax.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Decoder = { kind: "Aac"; decoder: AacDecoder } | { kind: "Layer"; decoder: Layer12Decode };
/// ```
enum Decoder {
    /// What:
    ///     `Aac(Box<aac::Decoder>)` owns the AAC wrapper with the same overlap history and raw access unit handling as AAC in MP4.
    ///     `Box<T>` keeps the wrapper on the heap and owns it;
    ///     its siblings `Rc<T>` and `Arc<T>` add reference counting not needed here.
    /// Why:
    ///     ADTS transport headers are stripped before the raw packet reaches this decoder,
    ///     and seeking resets its transform state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "Aac"; decoder: AacDecoder }
    /// ```
    Aac(
        /// Heap-owned AAC decoder wrapper for raw access units.
        Box<aac::Decoder>,
    ),
    /// What:
    ///     `Layer(Box<Layer12Decode>)` owns the MPEG Layer I and II subband decoder.
    ///     `Box<T>` places the large transform on the heap;
    ///     its siblings `Rc<T>` and `Arc<T>` would add sharing this decoder does not use.
    /// Why:
    ///     Both MPEG layers share a subband synthesis filter bank,
    ///     and a seek resets this filter state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "Layer"; decoder: Layer12Decode }
    /// ```
    Layer(
        /// Heap-owned subband decoder shared by Layers I and II.
        Box<Layer12Decode>,
    ),
}

/// What:
///     `Playback<R>` is the state for the open recording and its next physical packet.
///     `input`,
///     `header`,
///     `details` and `decoder` hold the source and chosen format,
///     `data` reuses packet storage,
///     `first` saves the probed block,
///     `index`,
///     `dense` and `stride` form the sparse seek index,
///     `offset` and `next` locate the next unread header,
///     `history`,
///     `target` and `retry` track seeking and interrupted reads,
///     and `ended` remembers physical EOF.
/// Why:
///     A failed read can leave the byte cursor inside a header or payload.
///     Only a complete packet advances the offset and sample count,
///     while the same state supports complete files and held sources through `R`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Playback<R> {
///   private input: BufReader<R>;
///   private header: Header;
///   private details: Details;
///   private decoder: Decoder;
///   private data: Uint8Array;
///   private first?: Float32Array;
///   private index: bigint[];
///   // ...
/// }
/// ```
pub struct Playback<R> {
    /// What:
    ///     `input: BufReader<R>` is the buffered caller source.
    ///     Complete files buffer input for header scanning,
    ///     while held files use zero capacity and read only each requested packet.
    ///     Its sibling `R` has no buffer and would read every field separately.
    /// Why:
    ///     One buffered source serves probing,
    ///     packet reads and seeking without reopening the file.
    input: BufReader<R>,
    /// What:
    ///     `header: Header` is the first successfully decoded header that fixes coding and layout for the track.
    /// Why:
    ///     Later packets are compared against this header and its output sample count and trim rules.
    header: Header,
    /// What:
    ///     `details: Details` is the copy shared with File details and returned by the public metadata methods.
    /// Why:
    ///     The app reads codec,
    ///     rate,
    ///     channels and duration from one place while playback refines the duration at EOF.
    details: Details,
    /// What:
    ///     `decoder: Decoder` owns the active AAC or subband decoder and its cross-packet state.
    /// Why:
    ///     A seek resets this state and each packet decodes through it.
    decoder: Decoder,
    /// What:
    ///     `data: Vec<u8>` owns the input storage reused for all subsequent packets.
    ///     `Vec<u8>` is the growable byte list sibling of `&[u8]` and `[u8; N]`.
    /// Why:
    ///     `finish` resizes it to each packet length and reuses its allocation across packets.
    data: Vec<u8>,
    /// What:
    ///     `first: Option<Vec<f32>>` is the first decoded output waiting for the caller.
    ///     `Option<T>` is `T | undefined`;
    ///     `Some` holds the block and `None` means it was delivered.
    ///     `Vec<f32>` owns the interleaved float samples.
    /// Why:
    ///     Probing decodes the first packet to prove playability,
    ///     and playback delivers those samples once without decoding twice.
    first: Option<Vec<f32>>,
    /// What:
    ///     `index: Vec<u64>` stores every offset seen during the duration estimate,
    ///     then one per second during playback.
    /// Why:
    ///     The sparse index lets a seek start from a remembered packet near the target instead of walking from packet zero.
    index: Vec<u64>,
    /// What:
    ///     `dense: u64` is the number of the last packet in the initial contiguous section.
    /// Why:
    ///     Entries before `dense` cover every packet;
    ///     later entries are sparse checkpoints every `stride` packets.
    dense: u64,
    /// What:
    ///     `stride: u64` is the number of packets between index entries after the dense section.
    /// Why:
    ///     It keeps seek memory near one entry per second on long recordings.
    stride: u64,
    /// What:
    ///     `offset: u64` is the absolute byte offset of the next unread header.
    /// Why:
    ///     Seek anchors and interrupted-read retries reposition the source to this byte.
    offset: u64,
    /// What:
    ///     `next: u64` is the packet number at `offset`.
    /// Why:
    ///     Packet numbers index the sparse list and compute the output sample position `next * samples`.
    next: u64,
    /// What:
    ///     `history: u64` is the earliest packet that contributes to the synthesis history after a seek.
    /// Why:
    ///     Packets before this warm-up boundary advance the reader but need not be decoded into output.
    history: u64,
    /// What:
    ///     `target: u64` is the earliest requested frame in the output clock.
    /// Why:
    ///     Decoding trims samples before this frame and returns the requested position.
    target: u64,
    /// What:
    ///     `retry: bool` records that an interrupted read must restore the last committed offset before trying again.
    /// Why:
    ///     Held sources can return partial reads and errors;
    ///     rewinding to `offset` keeps the next attempt at a packet boundary.
    retry: bool,
    /// What:
    ///     `ended: bool` remembers physical EOF independently of the duration estimate.
    /// Why:
    ///     Repeated reads after EOF return an empty chunk without reading the source again until a new seek.
    ended: bool,
}

/// What:
///     `declined` reports whether `error` is a header failure that leaves the input for another reader:
///     `InvalidData`,
///     `Unsupported` or `UnexpectedEof`.
///     `&io::Error` borrows the error read-only so callers can still return it after asking.
/// Why:
///     Header failures mean "this transport does not claim the file",
///     while storage errors remain visible to the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function declined(error: { kind: string }): boolean {
///   return ["InvalidData", "Unsupported", "UnexpectedEof"].includes(error.kind);
/// }
/// ```
fn declined(error: &io::Error) -> bool {
    // What:
    //     `matches!` compares the error’s `kind` against the three included categories;
    //     the `|` separates pattern alternatives.
    // Why:
    //     Only these three categories allow returning `Other(original)`;
    //     every other error is a storage or caller failure that must propagate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ["InvalidData", "Unsupported", "UnexpectedEof"].includes(error.kind);
    // ```
    return matches!(
        error.kind(),
        ErrorKind::InvalidData | ErrorKind::Unsupported | ErrorKind::UnexpectedEof
    );
}

/// What:
///     `remaining_bytes` returns `file_end` minus `audio_start` with saturation at zero when the file end is known.
///     `file_end: Option<u64>` is `Some(total)` for a complete source or `None` for a held one;
///     its sibling `u64` cannot represent the unknown-length held case.
///     `audio_start: u64` is the absolute offset of the first audio byte.
///     The returned `Option<u64>` is `Some(remaining)` or `None` when the length is unknown.
/// Why:
///     `Header::details` uses a known remaining length to estimate duration,
///     and held sources must keep the estimate unknown without reading the tail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remainingBytes(fileEnd: bigint | undefined, audioStart: bigint): bigint | undefined {
///   return fileEnd === undefined ? undefined : Math.max(0n, fileEnd - audioStart);
/// }
/// ```
fn remaining_bytes(
    file_end: Option<u64>,
    audio_start: u64,
) -> Option<u64> {
    // What:
    //     `let end = file_end?;` propagates the absent `Option` early and unwraps the present file length.
    //     `Some(end.saturating_sub(audio_start))` wraps the non-negative difference in the present `Option` variant.
    // Why:
    //     Held sources must get `None` instead of a made-up length,
    //     while complete files subtract the tag-skipped start offset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fileEnd === undefined) return undefined;
    // return Math.max(0n, fileEnd - audioStart);
    // ```
    let end = file_end?;
    return Some(end.saturating_sub(audio_start));
}

/// What:
///     `inspect` reads the leading header and counts packets in the initial buffer,
///     which may be larger for File details than for playback.
///     `input: &mut BufReader<R>` borrows the buffered source,
///     `origin: u64` is the probe starting byte,
///     `complete: bool` says whether the source length can be read,
///     and `index: Option<&mut Vec<u64>>` optionally receives packet byte offsets.
///     `Option<&mut Vec<u64>>` is `bigint[] | undefined`;
///     `Some` records offsets and `None` skips recording for File details.
/// Why:
///     The details window and playback window share this header scan but File details needs no index allocation.
///     When `complete` is true the function seeks to the file end and back to `origin`,
///     so the source is positioned at `origin` before the header read even if the caller already read a signature.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inspect(input: BufReader<R>, origin: bigint, complete: boolean, index?: bigint[]): [bigint, Header, Details] | undefined {
///   const end = complete ? input.seekEndAndRestore(origin) : undefined;
///   const found = Header.read(input, origin);
///   if (found === undefined) return undefined;
///   // count the header's buffered packets and push their offsets when index is present
/// }
/// ```
fn inspect<R: Read + Seek>(
    input: &mut BufReader<R>,
    origin: u64,
    complete: bool,
    mut index: Option<&mut Vec<u64>>,
) -> io::Result<Option<(u64, Header, Details)>> {
    // What:
    //     `end` is the file’s total byte length when `complete` is true,
    //     read by seeking to `End(0)` and then back to `Start(origin)`.
    //     When `complete` is false, `end` is `None` because a held source must not probe the tail.
    // Why:
    //     Knowing the length lets the duration estimate use bytes from the first header to the end,
    //     and restoring to `origin` undoes any preliminary signature read before `Header::read` scans again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const end = complete ? await input.seekEndAndRestore(origin) : undefined;
    // ```
    let end = if complete {
        let size = input.seek(SeekFrom::End(0))?;
        input.seek(SeekFrom::Start(origin))?;
        Some(size)
    } else {
        None
    };
    // What:
    //     `Header::read(input, origin)?` skips tags and parses the fixed header at `origin`,
    //     returning `Some((start, header))` for a claimed stream or `None` for another format.
    //     `let Some((start, header)) = ... else` returns `Ok(None)` when the pattern is absent.
    // Why:
    //     No valid leading header means this transport does not claim the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = Header.read(input, origin);
    // if (found === undefined) return undefined;
    // ```
    let Some((start, header)) = Header::read(input, origin)? else {
        // `Ok(None)` reports an unclaimed file.
        return Ok(None);
    };
    // What:
    //     `length` is the remaining byte count from the audio start to the file end when known,
    //     computed by `remaining_bytes(end, start)`, or `None` for a held source.
    // Why:
    //     `Header::details` uses this length to estimate duration from the buffered sample.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const length = end === undefined ? undefined : end - start;
    // ```
    let length = remaining_bytes(end, start);
    // What:
    //     `matches!(length, Some(bytes) if bytes < header.bytes as u64)` checks whether the known remaining bytes
    //     are shorter than the first complete packet.
    //     `as u64` widens the small packet byte count for comparison.
    // Why:
    //     A file truncated inside its first packet cannot be claimed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (length !== undefined && length < header.bytes) return undefined;
    // ```
    if matches!(length, Some(bytes) if bytes < header.bytes as u64) {
        return Ok(None);
    }
    // What:
    //     When `index` is `Some(entries)`, `entries.push(start)` records the first packet’s byte offset;
    //     `if let Some(entries) = &mut index` borrows the optional mutable vector for that push only.
    // Why:
    //     Playback uses the sparse seek index and File details deliberately records no offsets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (index !== undefined) index.push(start);
    // ```
    if let Some(entries) = &mut index {
        entries.push(start);
    }
    // What:
    //     `details = header.details(input, length, start, index)` counts buffered packet headers
    //     and returns the estimated details; when `index` is `Some`, it appends offsets for every discovered packet.
    // Why:
    //     The same buffered scan serves duration estimation and initial index seeding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const details = header.details(input, length, start, index);
    // ```
    let details = header.details(input, length, start, index);
    // `Ok(Some((start, header, details)))` returns the three discovered values wrapped as present.
    return Ok(Some((start, header, details)));
}

/// What:
///     `details` reads a complete file’s initial headers and returns its public metadata without decoding or changing the final cursor.
///     File details can sample more AAC headers than playback.
///     A three-second 48 kHz variable-rate control had 142 packets,
///     of which the first 8 KiB predicted 137 and the first 64 KiB predicted 142.
///     Longer files still have an estimate.
///     The 64 KiB limit matches the previous player’s MediaSourceStreamOptions buffer.
/// Why:
///     The app’s File details view needs codec,
///     rate,
///     channels and an estimated duration without creating a decoder or losing the stream position.
///     The function tries a two-byte ADTS signature first so AAC gets the wider window while MPEG Layers I and II keep the smaller default buffer.
///
/// # Errors
///
/// Returns failures reading or restoring the source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function details(input: FileHandle): Details | undefined {
///   const origin = await input.position;
///   const signature = readExactly(input, 2);
///   const source = isAdts(signature) ? new BufReader(input, 64 * 1024) : new BufReader(input);
///   const found = inspect(source, origin, true, undefined);
///   await input.seek(origin);
///   if (!found.ok) return declined(found.error) ? undefined : throw found.error;
///   return found.value?.[2];
/// }
/// ```
pub fn details(input: &mut (impl Read + Seek)) -> io::Result<Option<Details>> {
    // What:
    //     `origin` is the caller’s current byte position, saved so probing can restore it.
    // Why:
    //     Metadata reading must not move the handle even for an unrecognized file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const origin = await input.position;
    // ```
    let origin = input.stream_position()?;
    /// What:
    ///     `AAC_WINDOW: usize` is the 64 KiB look-ahead buffer used for File details on ADTS AAC.
    ///     `usize` sizes a buffer allocation;
    ///     its siblings `u32`,
    ///     `u64` and `isize` would need casts or are signed.
    /// Why:
    ///     `AAC_WINDOW` is `64 * 1024` bytes so a variable-rate AAC file can sample enough packet headers for an accurate duration estimate.
    ///     The value is a measured buffer limit that matches the previous player’s options,
    ///     not a format field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const AAC_WINDOW = 64 * 1024;
    /// ```
    const AAC_WINDOW: usize = 64 * 1024;
    // `signature` is a two-byte array that receives the leading bytes to detect an ADTS sync word.
    let mut signature = [0; 2];
    // What:
    //     `result` is the outcome of reading the two signature bytes and then inspecting the stream.
    //     The `match` on `input.read_exact(&mut signature)` handles the read error or builds the appropriately sized buffered source
    //     and calls `inspect(..., true, None)`.
    //     A complete inspection always seeks to the file end and then to `origin` before reading the header,
    //     so the preliminary signature read is undone.
    // Why:
    //     The signature chooses between the larger AAC window and the default buffer for other MPEG layers,
    //     while a short file returns a declined error that becomes `Ok(None)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = (() => {
    //   try { input.readExactly(signature); } catch (error) { return { ok: false, error }; }
    //   const source = isAdts(signature) ? new BufReader(input, AAC_WINDOW) : new BufReader(input);
    //   return inspect(source, origin, true, undefined);
    // })();
    // ```
    let result = match input.read_exact(&mut signature) {
        // `Ok(())` means both signature bytes arrived, so build the source and inspect it.
        Ok(()) => {
            // `source` is the buffered reader over a mutable borrow of the caller’s source with the chosen window.
            let mut source = if rusty_aac_decoder::is_adts(&signature) {
                BufReader::with_capacity(AAC_WINDOW, &mut *input)
            } else {
                BufReader::new(&mut *input)
            };
            // `inspect(&mut source, origin, true, None)` borrows the buffered source mutably and requests no index recording.
            inspect(&mut source, origin, true, None)
        }
        // `Err(error)` carries a failed signature read unchanged to the final match.
        Err(error) => Err(error),
    };
    // What:
    //     `input.seek(SeekFrom::Start(origin))?` restores the caller’s source to its exact starting byte.
    // Why:
    //     The caller continues using the handle after metadata probing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await input.seek(origin);
    // ```
    input.seek(SeekFrom::Start(origin))?;
    // What:
    //     The final `match result` returns the metadata from a successful tuple,
    //     converts declined header errors to `Ok(None)`,
    //     and propagates storage errors.
    // Why:
    //     Only a recognized stream has details; another format is simply absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!result.ok) return declined(result.error) ? undefined : throw result.error;
    // return result.value ? result.value[2] : undefined;
    // ```
    return match result {
        // `Ok(Some((_, _, metadata)))` ignores the start and header and returns the metadata record.
        Ok(Some((_, _, metadata))) => Ok(Some(metadata)),
        // `Ok(None)` means the bytes do not belong to this transport.
        Ok(None) => Ok(None),
        // `Err(error) if declined(&error)` turns a header failure into absent metadata.
        Err(error) if declined(&error) => Ok(None),
        // Every storage or seek error is returned unchanged.
        Err(error) => Err(error),
    };
}

/// What:
///     The `impl Probe<R>` block opens an elementary transport candidate and establishes a decoder before committing to it.
/// Why:
///     A held recording has no reliable file end and must never probe the tail,
///     while complete files can use read-ahead and length checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the Probe type.
/// ```
impl<R: Read + Seek> Probe<R> {
    /// What:
    ///     `open` probes a source as raw AAC or MPEG Layers I and II,
    ///     decodes only the first packet,
    ///     and returns `Ready(playback)` or the original input at its starting byte.
    ///     `complete` says whether the source can report its length without waiting for data.
    /// Why:
    ///     Establishing a decoder and first nonempty block before claiming the input avoids returning
    ///     a reader that fails later,
    ///     and restoring the handle lets another codec try after a nonclaim.
    ///     A storage error or failed rewind propagates to the caller.
    ///
    /// # Errors
    ///
    /// A storage error or failed rewind propagates to the caller.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static open(input: R, complete: boolean): Probe<R> {
    ///   const origin = input.position;
    ///   const source = complete ? new BufReader(input) : new BufReader(input, 0);
    ///   const index = [];
    ///   const prepared = prepare(source, origin, complete, index);
    ///   if (prepared.ok && prepared.value) return { ready: new Playback(..., index, ...) };
    ///   if (!prepared.ok && !declined(prepared.error)) throw prepared.error;
    ///   return { other: seek(source, origin) };
    /// }
    /// ```
    pub fn open(
        mut input: R,
        complete: bool,
    ) -> io::Result<Self> {
        // `origin` is the caller’s starting byte offset so a nonclaim can return to it exactly.
        let origin = input.stream_position()?;
        // What:
        //     `source` wraps the input in a buffered reader with default capacity for complete files
        //     or zero capacity for held files.
        // Why:
        //     Read-ahead helps header scanning on complete files,
        //     while zero capacity keeps held reads exact and avoids consuming not-yet-needed bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const source = complete ? new BufReader(input) : new BufReader(input, 0);
        // ```
        let mut source = if complete {
            BufReader::new(input)
        } else {
            BufReader::with_capacity(0, input)
        };
        // What:
        //     `index` is an empty vector that `prepare` fills with initially observed packet offsets.
        // Why:
        //     A successful open seeds the playback sparse index from the headers read during probing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const index = [];
        // ```
        let mut index = Vec::new();
        // What:
        //     `prepared` is the result of probing and decoding the first packet,
        //     borrowing `source`, the origin, completeness flag and mutable index.
        // Why:
        //     The outcome decides between a ready player, propagating a storage error or returning Other.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const prepared = prepare(source, origin, complete, index);
        // ```
        let prepared = prepare(&mut source, origin, complete, &mut index);
        // What:
        //     `match prepared` selects the success tuple,
        //     propagates a non-declined error,
        //     or restores the original source and returns `Other`.
        // Why:
        //     Only a decoded first block claims the file,
        //     and a nonclaim must return the exact source position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (prepared.ok && prepared.value) { ... }
        // else if (!prepared.ok && !declined(prepared.error)) throw prepared.error;
        // else return Other(rewound);
        // ```
        match prepared {
            // `Ok(Some((start, header, details, decoder, data, first)))` builds the ready playback object.
            Ok(Some((start, header, details, decoder, data, first))) => {
                // What:
                //     `stride` is the packet count covering one second at this rate, rounded up.
                //     `u64::from(details.rate)` widens the rate before `div_ceil(header.samples())`.
                // Why:
                //     The sparse seek index stores one entry per this many packets.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const stride = Math.ceil(details.rate / header.samples());
                // ```
                let stride = u64::from(details.rate).div_ceil(header.samples());
                // What:
                //     `offset` is the byte position after the first packet:
                //     `start` plus the first packet’s `data.len() as u64`.
                //     `checked_add` returns `None` on overflow and the let-else returns the fixed error.
                // Why:
                //     The next packet header begins immediately after this packet’s bytes.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const offset = start + BigInt(data.length);
                // if (offset > 0xFFFFFFFFFFFFFFFFn) throw invalid("first packet end overflow");
                // ```
                let Some(offset) = start.checked_add(data.len() as u64) else {
                    // `Err(...)` returns the fixed invalid-data error for an overflowing packet end.
                    return Err(io::Error::new(
                        ErrorKind::InvalidData,
                        "first packet end overflow",
                    ));
                };
                // What:
                //     `Ok(Self::Ready(Box::new(Playback { .. })))` constructs the playback state
                //     with the buffered source,
                //     first header and details,
                //     decoder,
                //     first packet data and saved first block,
                //     dense index end equal to `index.len() - 1`,
                //     and initial packet number one,
                //     no history or target,
                //     no pending retry and not ended.
                // Why:
                //     The first packet has already been decoded and stored in `first`,
                //     so playback continues from packet one at `offset`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { ready: new Playback(source, header, details, decoder, data, first, index, index.length - 1, stride, offset, 1, 0, 0, false, false) };
                // ```
                return Ok(Self::Ready(Box::new(Playback {
                    input: source,
                    header,
                    details,
                    decoder,
                    offset,
                    data,
                    first: Some(first),
                    dense: index.len() as u64 - 1,
                    index,
                    stride,
                    next: 1,
                    history: 0,
                    target: 0,
                    retry: false,
                    ended: false,
                })));
            }
            // `Err(error) if !declined(&error)` returns storage failures unchanged for the caller.
            Err(error) if !declined(&error) => return Err(error),
            // Every other outcome means another format owns the bytes, so restore and return Other.
            _ => {
                // What:
                //     `source.into_inner()` unwraps the buffered source and discards lookahead,
                //     and `original.seek(SeekFrom::Start(origin))?` returns it to its starting byte.
                // Why:
                //     The next reader must see the original bytes from the exact starting position.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const original = source.intoInner();
                // original.seek(origin);
                // return { other: original };
                // ```
                let mut original = source.into_inner();
                original.seek(SeekFrom::Start(origin))?;
                // `Ok(Self::Other(original))` returns the untouched source in the declined variant.
                return Ok(Self::Other(original));
            }
        }
    }
}

/// What:
///     `prepare` decodes only one packet during probing and returns its samples plus the open state.
///     Its returned tuple is `(start, header, metadata, decoder, data, first)`,
///     or `Ok(None)` when no playable first packet exists.
///     Its samples are delivered exactly once through the saved `first` block.
/// Why:
///     Probing must prove that the first packet decodes to real sound,
///     and saving that block prevents decoding it twice when playback begins.
///     `input: &mut BufReader<R>` shares the buffered source with the caller;
///     `index: &mut Vec<u64>` receives offsets discovered during header inspection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepare(input: BufReader<R>, origin: bigint, complete: boolean, index: bigint[]): [bigint, Header, Details, Decoder, Uint8Array, Float32Array] | undefined {
///   const found = inspect(input, origin, complete, index);
///   if (found === undefined) return undefined;
///   const data = header.finish(input);
///   const decoder = makeDecoder(header.encoding);
///   const first = decoder.decode(header, data, 0);
///   return first.length ? [start, header, metadata, decoder, data, first] : undefined;
/// }
/// ```
fn prepare<R: Read + Seek>(
    input: &mut BufReader<R>,
    origin: u64,
    complete: bool,
    index: &mut Vec<u64>,
) -> io::Result<Option<(u64, Header, Details, Decoder, Vec<u8>, Vec<f32>)>> {
    // What:
    //     `inspect(input, origin, complete, Some(index))?` scans the leading header and details,
    //     recording discovered offsets into the borrowed index.
    //     `let Some((start, header, metadata)) = ... else` returns `Ok(None)` when no header was claimed.
    // Why:
    //     The header and details are needed to read the first packet and choose a decoder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = inspect(input, origin, complete, index);
    // if (found === undefined) return undefined;
    // const [start, header, metadata] = found;
    // ```
    let Some((start, header, metadata)) = inspect(input, origin, complete, Some(index))? else {
        // `Ok(None)` returns the absent result for an unclaimed file.
        return Ok(None);
    };
    // What:
    //     `data` is a reused vector that `header.finish` resizes to the first packet length and fills.
    // Why:
    //     The decoder needs the complete packet bytes,
    //     and `finish` reuses this allocation for later packets during playback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const data = new Uint8Array(header.bytes);
    // header.finish(input, data);
    // ```
    let mut data = Vec::new();
    header.finish(input, &mut data)?;
    // What:
    //     `decoder` chooses between `Decoder::Aac(Box::new(aac::Decoder::open(asc)?))` for an ADTS header
    //     and `Decoder::Layer(Box::new(Layer12Decode::new()))` for a Layer I or II header.
    //     The `match &header.encoding` matches `Encoding::Adts { asc, .. }` and ignores the other ADTS fields with `..`.
    // Why:
    //     ADTS carries raw AAC and needs the AudioSpecificConfig bytes from the header,
    //     while the MPEG subband layers create a plain subband decoder.
    //     Boxing each variant keeps the two large state types behind one enum.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decoder = header.encoding.kind === "Adts"
    //   ? new AacDecoder(header.encoding.asc)
    //   : new Layer12Decode();
    // ```
    let mut decoder = match &header.encoding {
        // `Encoding::Adts { asc, .. }` borrows the two-byte AudioSpecificConfig and ignores the transport fields.
        Encoding::Adts {
            asc,
            ..
        } => Decoder::Aac(Box::new(aac::Decoder::open(asc)?)),
        // `Encoding::Layer(_)` selects the shared MPEG subband decoder for Layers I and II.
        Encoding::Layer(_) => Decoder::Layer(Box::new(Layer12Decode::new())),
    };
    // What:
    //     `first` is the first decoded block from `decoder.decode(&header, &data, 0)?` with zero trim.
    // Why:
    //     A valid header alone does not prove the packet decodes to sound,
    //     so the probe decodes once and keeps the samples for playback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = decoder.decode(header, data, 0);
    // ```
    let first = decoder.decode(&header, &data, 0)?;
    // What:
    //     `first.is_empty()` checks whether the first packet produced no audible samples.
    // Why:
    //     An empty first decode means the input is not playable through this transport and should be declined.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (first.length === 0) return undefined;
    // ```
    if first.is_empty() {
        return Ok(None);
    }
    // `Ok(Some((start, header, metadata, decoder, data, first)))` returns all six pieces needed to build Playback.
    return Ok(Some((start, header, metadata, decoder, data, first)));
}

/// What:
///     The `impl Decoder` block decodes transport payloads with their original framing conventions.
/// Why:
///     ADTS headers must be stripped before the raw AAC decoder sees the packet,
///     while Layer I and II pass the whole frame and apply trims to the returned subband samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the Decoder type.
/// ```
impl Decoder {
    /// What:
    ///     `decode` decodes one packet with its transport trim and returns interleaved floats.
    ///     `header: &Header` describes the packet encoding,
    ///     `bytes: &[u8]` borrows the complete packet bytes,
    ///     and `trim: u64` is how many output frames per channel to drop from the front.
    /// Why:
    ///     The ADTS branch passes only the raw access unit after `skip` bytes and lets the AAC wrapper apply trim,
    ///     while the Layer branch decodes the complete frame and then drops `trim` frames from the front.
    ///     A coding change between header and decoder is reported as invalid data.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decode(header: Header, bytes: Uint8Array, trim: bigint): Float32Array {
    ///   if (this.kind === "Aac" && header.encoding.kind === "Adts") return this.aac.decode(bytes.subarray(header.encoding.skip), trim, 0n);
    ///   if (this.kind === "Layer" && header.encoding.kind === "Layer") {
    ///     const samples = this.layer.tryDecodeFrame(header.encoding.header, bytes);
    ///     if (trim >= header.samples()) samples.length = 0;
    ///     else if (trim !== 0n) samples.splice(0, Number(trim) * header.encoding.header.channels());
    ///     return samples;
    ///   }
    ///   throw invalid("audio coding changed inside a stream");
    /// }
    /// ```
    fn decode(
        &mut self,
        header: &Header,
        bytes: &[u8],
        trim: u64,
    ) -> io::Result<Vec<f32>> {
        // What:
        //     `match (self, &header.encoding)` pairs the active decoder mutable borrow with the borrowed packet encoding.
        //     The first arm destructures `Encoding::Adts { skip, .. }` and calls `decoder.decode(&bytes[*skip..], trim, 0)`:
        //     `*skip` dereferences the borrowed skip count, and `&bytes[*skip..]` borrows the payload after the ADTS header.
        //     The second arm borrows the Layer header and decodes the complete frame through `try_decode_frame`.
        // Why:
        //     Each decoder expects the packet framing it was built for,
        //     and pairing decoder with encoding catches a coding change instead of feeding raw AAC an MPEG header.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.kind === "Aac" && header.encoding.kind === "Adts") return decoder.decode(bytes.subarray(skip), trim, 0n);
        // if (self.kind === "Layer" && header.encoding.kind === "Layer") { ... }
        // throw invalid("audio coding changed inside a stream");
        // ```
        return match (self, &header.encoding) {
            // `Self::Aac(decoder)` with an ADTS header strips the transport header and passes trim to the AAC wrapper.
            (
                Self::Aac(decoder),
                Encoding::Adts {
                    skip,
                    ..
                },
            ) => decoder.decode(&bytes[*skip..], trim, 0),
            // `Self::Layer(decoder)` with a Layer header decodes the frame, converts its crate error and applies front trim.
            (Self::Layer(decoder), Encoding::Layer(mpeg)) => {
                // What:
                //     `decoder.try_decode_frame(mpeg, bytes)` decodes the complete MPEG frame,
                //     `.map_err(decoding_error)?` converts a crate error to invalid data and returns it early,
                //     and the `?` unwraps the owned sample vector on success.
                // Why:
                //     The subband decoder takes the whole frame including its header,
                //     and a malformed frame must be an error rather than silence.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // let samples = decoder.tryDecodeFrame(mpeg, bytes);
                // ```
                let mut samples = decoder
                    .try_decode_frame(mpeg, bytes)
                    .map_err(decoding_error)?;
                // What:
                //     This `if` clears all samples when `trim >= header.samples()`,
                //     otherwise when `trim != 0` it drains `trim as usize * mpeg.channels()` leading interleaved floats.
                // Why:
                //     A trim covering the whole packet discards its output while still advancing filter history,
                //     and a partial trim must remove whole frames across every channel.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (trim >= header.samples()) samples.length = 0;
                // else if (trim !== 0n) samples.splice(0, Number(trim) * mpeg.channels());
                // ```
                if trim >= header.samples() {
                    samples.clear();
                } else if trim != 0 {
                    samples.drain(..trim as usize * mpeg.channels());
                }
                // `Ok(samples)` returns the subband output after snapping off the requested front frames.
                Ok(samples)
            }
            // Any other decoder and encoding pairing means a coding change occurred inside one stream.
            _ => Err(io::Error::new(
                ErrorKind::InvalidData,
                "audio coding changed inside a stream",
            )),
        };
    }
}

/// What:
///     `decoding_error` converts one imported `rusty_mp3::Error` from the subband decoder into an `io::Error` marked `InvalidData`.
/// Why:
///     The public playback API returns `io::Result`,
///     so a malformed subband frame must reach the caller with the invalid-data category and its original message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodingError(error: Error): Error {
///   return Object.assign(new Error(String(error)), { kind: "InvalidData" });
/// }
/// ```
fn decoding_error(error: rusty_mp3::Error) -> io::Error {
    // `io::Error::new(ErrorKind::InvalidData, error)` wraps the imported decoder error as the source message.
    return io::Error::new(ErrorKind::InvalidData, error);
}

/// What:
///     `playback` is the side module that implements packet consumption and sample-accurate repositioning on `Playback<R>`.
/// Why:
///     Packet reading and seeking share header and index fields with `Playback`
///     but live in `elementary_playback.rs` so this file keeps format selection and probing together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./elementary_playback.ts";
/// ```
#[path = "elementary_playback.rs"]
mod playback;

/// What:
///     The `tests` module holds elementary transport checks in a sidecar file.
/// Why:
///     Tests stay beside the code without counting toward this file’s code line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./elementary_tests.ts";
/// ```
#[cfg(test)]
#[path = "elementary_tests.rs"]
mod tests;
