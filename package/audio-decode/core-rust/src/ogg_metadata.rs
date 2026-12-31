// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Read Ogg File details,
//!     the codec name,
//!     sample rate,
//!     channel count,
//!     bit depth and original duration,
//!     from the identification packet,
//!     the comment packet and the final granule position.
//!     RFC 7845 sections 4 and 5 define the Opus identification,
//!     comment and granule fields;
//!     Vorbis I sections 4.2 and 5 and appendix A.2 define the Vorbis packets;
//!     RFC 9639 section 10.1 defines the FLAC-in-Ogg mapping.
//! Why:
//!     File details must describe a recording without building an audio decoder,
//!     and an Ogg stream with no audible samples can still have a title,
//!     a rate and a duration.
//!     Playback separately handles pre-skip,
//!     cropping and end trimming.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Description = {
//!   codec: string;
//!   rate: number;
//!   channels: number;
//!   bitsPerSample?: number;
//!   frames?: bigint;
//! };
//! function describe(input: ReadSeek): Description { /* identify, read comments, probe tail */ }
//! ```

/// What:
///     `super::header` is the sibling module `ogg_header.rs`,
///     providing `header_ends`,
///     which checks whether an Opus header page finishes its packet.
///     `super::page` is the sibling page module `ogg_page.rs`,
///     providing `MAX_PAGE` (the largest valid page size),
///     `PACKET_LIMIT` (the 16 MiB partial-packet cap kept from the previous player),
///     `Page` (one verified page),
///     `Pages` (the owning page reader) and `invalid` (the `InvalidData` error constructor).
/// Why:
///     File details reads the same verified pages as playback,
///     must accept the Opus header layout playback accepts,
///     and bounds both the comment packet and the chain prefix probe with those shared limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { headerEnds } from './ogg_header.ts';
/// import { MAX_PAGE, PACKET_LIMIT, Page, Pages, invalid } from './ogg_page.ts';
/// ```
use super::{
    header::header_ends,
    page::{
        MAX_PAGE,
        PACKET_LIMIT,
        Page,
        Pages,
        invalid,
    },
};
/// What:
///     `crate::opus::RATE` is the crate's Opus output sample rate constant,
///     48,000 frames per second.
/// Why:
///     RFC 7845 requires Opus to decode at 48 kHz regardless of the original input rate,
///     and File details reports that fixed output clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RATE } from './opus.ts';
/// ```
use crate::opus::RATE;
/// What:
///     `oxideav_opus` is a pure-Rust implementation of Opus from RFC 6716 and RFC 7845.
///     `OPUS_TAGS_MAGIC` is the eight-byte comment header signature `OpusTags`,
///     and `OpusHead` parses the identification header fields.
/// Why:
///     File details uses the same signature and identification parser as playback,
///     so both agree on which packet marks the comments and what the channel count is,
///     including streams whose channel layout playback declines.
///     In TypeScript the same fields come from a small local parser or another Opus package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// // const OPUS_TAGS_MAGIC = new TextEncoder().encode('OpusTags');
/// // opusHeadParse(bytes) reads the identification fields with a DataView.
/// ```
use oxideav_opus::{
    OPUS_TAGS_MAGIC,
    OpusHead,
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result` and `io::Error`,
///     `BufReader` wraps a reader with buffered reads,
///     `Error` and `ErrorKind` are the I/O error type and its category enum,
///     and `Read`,
///     `Seek` and `SeekFrom` are the traits and enum for reading and moving a source cursor.
/// Why:
///     File details works on any seekable source,
///     buffers small metadata reads,
///     builds an `Unsupported` error for an unknown Ogg codec,
///     and treats an unavailable or bad tail as "duration unknown" while still propagating device errors.
///     In TypeScript a byte source is an object with `read` and `seek` methods and errors are thrown `Error`s.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// // const reader = new BufferedReader(input);
/// // throw Object.assign(new Error("unsupported Ogg stream"), { kind: "Unsupported" });
/// ```
use std::io::{
    self,
    BufReader,
    Error,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `VORBIS_ID` is the six-byte marker at the start of a Vorbis identification packet:
///     packet type byte 1 followed by the ASCII text `vorbis`.
///     `&[u8]` is a borrowed byte slice into static bytes,
///     sibling to owned `Vec<u8>` and fixed `[u8; N]`;
///     a byte-string literal already lives for the whole program,
///     so borrowing costs nothing.
/// Why:
///     The shared Ogg probe dispatches by the first packet's signature,
///     and File details must recognize Vorbis without a synthesis decoder.
///     `Vec<u8>` would copy six constant bytes,
///     and `[u8; 6]` would need an explicit length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VORBIS_ID = new Uint8Array([1, 0x76, 0x6f, 0x72, 0x62, 0x69, 0x73]); // "\x01vorbis"
/// ```
const VORBIS_ID: &[u8] = b"\x01vorbis";
/// What:
///     `VORBIS_COMMENT` is the seven-byte marker at the start of a Vorbis comment packet:
///     packet type byte 3 followed by `vorbis`.
/// Why:
///     The comment packet's signature check uses this marker,
///     and its length tells where the comment fields begin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VORBIS_COMMENT = new Uint8Array([3, 0x76, 0x6f, 0x72, 0x62, 0x69, 0x73]); // "\x03vorbis"
/// ```
const VORBIS_COMMENT: &[u8] = b"\x03vorbis";

/// What:
///     `Description` is the File details record for one Ogg Opus,
///     Vorbis or FLAC stream.
/// Why:
///     The shared File details formatter needs codec,
///     rate,
///     channel count,
///     bit depth and duration in one plain record,
///     and the raw Vorbis-comment packet for tag display.
///     The private `packet` and `signature` fields keep the comment packet bytes
///     so callers can read tags without re-opening the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Description = {
///   codec: string;
///   rate: number;
///   channels: number;
///   bitsPerSample?: number;
///   frames?: bigint;
///   packet: Uint8Array;
///   signature: number;
/// };
/// ```
pub struct Description {
    /// What:
    ///     `codec: &'static str` is the codec's display name,
    ///     one of `"Opus"`,
    ///     `"Vorbis"` or `"FLAC"`.
    ///     `&'static str` is a borrowed UTF-8 string that lives for the whole program,
    ///     sibling of owned `String`;
    ///     the names are constants,
    ///     so no allocation is needed.
    /// Why:
    ///     The shared File details formatter shows the codec name beside the format name
    ///     (`"Opus"`,
    ///     `"Vorbis"`,
    ///     `"FLAC"` in Ogg).
    pub codec: &'static str,
    /// What:
    ///     `rate: u32` is the decoded sample rate in frames per second:
    ///     48,000 for Opus,
    ///     or the identification header's rate for Vorbis and FLAC.
    ///     `u32` is an unsigned 32-bit integer,
    ///     sibling of `u16`,
    ///     `u64` and `i32`;
    ///     it matches the four-byte rate field in the identification packets,
    ///     and `u64` or `usize` would be wider than that field.
    /// Why:
    ///     File details reports the duration in seconds as frames divided by this rate.
    pub rate: u32,
    /// What:
    ///     `channels: u8` is the number of channels in one decoded frame.
    ///     `u8` matches the one-byte channel fields in Opus and Vorbis headers;
    ///     `u16` in `StreamInfo` is narrowed to it because headers store at most 255.
    /// Why:
    ///     File details shows the channel count without building a decoder.
    pub channels: u8,
    /// What:
    ///     `bits_per_sample: Option<u8>` is the original signed PCM precision for lossless FLAC recordings,
    ///     or `None` for lossy Opus and Vorbis.
    ///     `Option<u8>` is Rust's "byte or nothing",
    ///     sibling of `Result<u8, E>`
    ///     which carries an error instead of absence;
    ///     byte is the unit FLAC stores the depth in.
    /// Why:
    ///     Only FLAC has a meaningful integer sample depth,
    ///     and the File details display shows it as the lossless bucket detail.
    pub bits_per_sample: Option<u8>,
    /// What:
    ///     `frames: Option<u64>` is the final granule position on the original timeline,
    ///     meaning the decoded sample frames including any initial offset and pre-skip,
    ///     and `None` when the tail is unfinished or unavailable.
    ///     `u64` is an unsigned 64-bit integer,
    ///     sibling of `u32`,
    ///     `i64` and `usize`;
    ///     it holds frame counts beyond 32 bits and matches granule arithmetic,
    ///     while `i64` is signed and `usize` varies by platform.
    /// Why:
    ///     File details divides this by `rate` for duration and shows the original container clock,
    ///     and `Option` distinguishes a real zero-length stream from an unknown tail.
    pub frames: Option<u64>,
    /// What:
    ///     `packet: Vec<u8>` owns one complete comment packet,
    ///     including its codec signature
    ///     and trailing padding,
    ///     so `comments()` can return the fields.
    ///     `Vec<u8>` is a growable heap byte list,
    ///     sibling of `&[u8]` and `[u8; N]`;
    ///     the packet length is known only at run time and the record outlives the read function.
    /// Why:
    ///     The File details tag reader needs the raw packet after the file source is released,
    ///     so the bytes must be owned.
    packet: Vec<u8>,
    /// What:
    ///     `signature: usize` is the number of leading bytes of `packet` that are the codec marker:
    ///     eight for Opus `OpusTags`,
    ///     seven for Vorbis `\x03vorbis`,
    ///     and four for FLAC's metadata type and three-byte size.
    ///     `usize` matches slice indexing and `packet.len()`,
    ///     sibling of `u32` and `u64`.
    /// Why:
    ///     `comments()` returns the packet after this offset,
    ///     so the tag reader receives length fields without the codec-specific header.
    signature: usize,
}

/// What:
///     `impl Description` adds reading and viewing methods to the File details record.
/// Why:
///     Constructing the record and extracting its comment fields belong with the type,
///     so callers write `Description::read(input)` and `description.comments()`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the Description type.
/// ```
impl Description {
    /// What:
    ///     `read` reads the identification and comment packets,
    ///     then probes the bounded tail for the final granule.
    ///     For a chained file,
    ///     it also checks whether the first stream ended within a bounded prefix.
    ///     The caller supplies `input` positioned at the first Ogg page;
    ///     `R` is a generic source that can read and seek.
    /// Why:
    ///     File details can report the first stream's metadata and duration without a decoder,
    ///     and an Opus stream whose pre-skip leaves no audible sample still has a duration.
    ///     A missing tail should still leave the identification and comments useful,
    ///     except when the source itself fails or is cancelled.
    ///     `BufReader` avoids one tiny read per page header while only holding a fixed buffer.
    ///
    /// # Errors
    /// Returns `Unsupported` when the first packet is not Opus,
    /// Vorbis or FLAC in Ogg,
    /// `InvalidData` when the headers or comment packet are malformed,
    /// and propagates device and seek errors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static read<R extends ReadSeek>(input: R): Description {
    ///   const pages = new Pages(new BufReader(input));
    ///   const id = pages.next();
    ///   if (startsWith(id.body, FLAC_MARKER)) {
    ///     const [info, packet] = flacHeaders(pages, id);
    ///     const frames = duration(pages, id.serial) ?? (info.total !== 0n ? info.total : undefined);
    ///     return { codec: "FLAC", rate: info.sampleRate, channels: info.channels, bitsPerSample: info.bitsPerSample, frames, packet, signature: 4 };
    ///   }
    ///   const opus = startsWith(id.body, "OpusHead");
    ///   const [codec, rate, channels, marker] = opus
    ///     ? ["Opus", RATE, parseOpusHead(id).channelCount, OPUS_TAGS_MAGIC]
    ///     : startsWith(id.body, VORBIS_ID) ? ["Vorbis", ...vorbis(id), VORBIS_COMMENT]
    ///     : throw unsupported("unsupported Ogg stream");
    ///   const packet = comment(pages, opus);
    ///   if (!startsWith(packet, marker)) throw invalid("missing Ogg comment signature");
    ///   const frames = duration(pages, id.serial);
    ///   return { codec, rate, channels, bitsPerSample: undefined, frames, packet, signature: marker.length };
    /// }
    /// ```
    pub fn read<R: Read + Seek>(input: &mut R) -> io::Result<Self> {
        // What:
        //     `Pages::new(BufReader::new(input))` wraps the caller's source in a buffered reader
        //     and then in the page parser; `let mut pages` makes the parser writable for `next()`.
        // Why:
        //     Buffering keeps small header reads cheap even on a file source,
        //     and `Pages` tracks checksums, serial and sequence for every page read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pages = new Pages(new BufReader(input));
        // ```
        let mut pages = Pages::new(BufReader::new(input));
        // What:
        //     `pages.next()?` reads the first verified page from the source.
        // Why:
        //     The first packet's signature decides which codec reader handles this file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const id = pages.next();
        // ```
        let id = pages.next()?;
        // What:
        //     `id.body.starts_with(crate::ogg_flac::MARKER)` checks the page payload begins with
        //     the five-byte Ogg FLAC mapping marker `\x7fFLAC` from RFC 9639 section 10.1.
        //     `crate::ogg_flac::MARKER` is the public(crate) constant holding that marker.
        // Why:
        //     Ogg FLAC has its own fixed identification and metadata layout,
        //     so it takes a separate header reader and gets the native sample depth.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (startsWith(id.body, FLAC_MARKER)) {
        // ```
        if id.body.starts_with(crate::ogg_flac::MARKER) {
            // What:
            //     `crate::ogg_flac::headers(&mut pages, &id)?` parses the FLAC mapping header page
            //     and reads the metadata blocks through the comment block,
            //     returning `(StreamInfo, comment_packet)`.
            //     `&mut pages` lends the reader to consume the metadata pages;
            //     `&id` lends the already-read identification page read-only.
            // Why:
            //     FLAC playback and File details must accept the same metadata layouts,
            //     so both call the one header parser in `ogg_flac.rs`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [info, packet] = flacHeaders(pages, id);
            // ```
            let (info, packet) = crate::ogg_flac::headers(&mut pages, &id)?;
            // What:
            //     `duration(&mut pages, id.serial)?` probes the tail for the first stream's final granule,
            //     returning `None` when unavailable;
            //     `.or((info.total != 0).then_some(info.total))` falls back to a nonzero STREAMINFO total
            //     only when the tail probe returned `None`.
            //     `bool.then_some(value)` is `value` in `Some` when the boolean is true and `None` otherwise.
            // Why:
            //     A FLAC stream declares its total sample count in STREAMINFO when known,
            //     so File details can still show a duration for an incomplete or truncated file;
            //     a verified final granule takes precedence because it describes the container timeline.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const frames = duration(pages, id.serial) ?? (info.total !== 0n ? info.total : undefined);
            // ```
            let frames =
                duration(&mut pages, id.serial)?.or((info.total != 0).then_some(info.total));
            // What:
            //     `return Ok(Self { ... })` builds the File details record and wraps it as the success value;
            //     `info.channels as u8` narrows the `u16` channel count because header fields hold one byte.
            // Why:
            //     The record needs the codec name, rate, channel count, lossless bit depth,
            //     duration and raw comment packet for File details display.
            //     `signature: 4` because the FLAC comment packet begins with a type byte and three size bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { codec: "FLAC", rate: info.sampleRate, channels: Number(info.channels), bitsPerSample: info.bitsPerSample, frames, packet, signature: 4 };
            // ```
            return Ok(Self {
                codec: "FLAC",
                rate: info.sample_rate,
                channels: info.channels as u8,
                bits_per_sample: Some(info.bits_per_sample),
                frames,
                packet,
                // FLAC comments follow the metadata type byte and its three-byte size.
                signature: 4,
            });
        }
        // What:
        //     `let opus = id.body.starts_with(b"OpusHead");` tests whether the first packet
        //     starts with the eight-byte Opus identification magic from RFC 7845 section 5.1.
        //     `b"OpusHead"` is a borrow of static bytes compared as a `&[u8]` slice.
        // Why:
        //     The codec branch below needs to know whether this is Opus when it reads comments
        //     and checks the identification layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const opus = startsWith(id.body, "OpusHead");
        // ```
        let opus = id.body.starts_with(b"OpusHead");
        // What:
        //     The block chooses `(codec, rate, channels, marker)`:
        //     for Opus it checks `header_ends(&id)?`, rejects an incomplete ID packet,
        //     parses `OpusHead` into a channel count and uses the fixed `RATE` and `OPUS_TAGS_MAGIC`;
        //     for Vorbis it calls `vorbis(&id)?` and uses `VORBIS_COMMENT`;
        //     otherwise it returns an `Unsupported` error built with `Error::new(ErrorKind::Unsupported, ...)`.
        //     The `match OpusHead::parse` turns a parse failure into the fixed invalid error;
        //     metadata still reads channel layouts playback declines, so no mapping-family check is made here.
        // Why:
        //     Each codec has its own signature, sample rate source and comment marker,
        //     and these four values drive both the comment check and the returned record.
        //     File details should still describe a six-channel Opus file whose playback the player declines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let codec: string, rate: number, channels: number, marker: Uint8Array;
        // if (opus) {
        //   if (!headerEnds(id)) throw invalid("incomplete Ogg Opus identification");
        //   let head; try { head = OpusHead.parse(id.body); } catch { throw invalid("invalid OpusHead"); }
        //   [codec, rate, channels, marker] = ["Opus", RATE, head.channelCount, OPUS_TAGS_MAGIC];
        // } else if (startsWith(id.body, VORBIS_ID)) {
        //   [codec, rate, channels] = ["Vorbis", ...vorbis(id)];
        //   marker = VORBIS_COMMENT;
        // } else {
        //   throw unsupported("unsupported Ogg stream");
        // }
        // ```
        let (codec, rate, channels, marker) = if opus {
            // What:
            //     `!header_ends(&id)?` rejects an identification page that ends inside the packet
            //     or has the wrong header granule; `?` propagates its layout error.
            // Why:
            //     An Opus identification packet must fit its first page before comments can begin.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!headerEnds(id)) throw invalid("incomplete Ogg Opus identification");
            // ```
            if !header_ends(&id)? {
                return Err(invalid("incomplete Ogg Opus identification"));
            }
            // What:
            //     The match parses the page payload with `OpusHead::parse(&id.body)`
            //     and maps any parse failure to the fixed invalid error;
            //     it deliberately skips `OpusHeader::parse` because File details needs channel counts
            //     outside the stereo playback layout.
            // Why:
            //     File details is meaningful even for channel layouts outside stereo playback,
            //     so only the packet's validity is required here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let head; try { head = OpusHead.parse(id.body); } catch { throw invalid("invalid OpusHead"); }
            // ```
            let head = match OpusHead::parse(&id.body) {
                // `Ok(head)` is the parsed identification fields.
                Ok(head) => head,
                // Any parse error becomes the fixed invalid identification error.
                Err(_) => return Err(invalid("invalid OpusHead")),
            };
            // What:
            //     `("Opus", RATE, head.channel_count, OPUS_TAGS_MAGIC.as_slice())` is a tuple
            //     holding the codec name, 48 kHz fixed rate, one-byte channel count,
            //     and the borrowed comment signature.
            //     `.as_slice()` borrows the eight-byte array as a slice so all branches share one type.
            // Why:
            //     These four values feed the comment packet check and the returned record.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return ["Opus", RATE, head.channelCount, OPUS_TAGS_MAGIC];
            // ```
            ("Opus", RATE, head.channel_count, OPUS_TAGS_MAGIC.as_slice())
        } else if id.body.starts_with(VORBIS_ID) {
            // What:
            //     `vorbis(&id)?` reads the Vorbis identification page and returns `(rate, channels)`.
            // Why:
            //     Vorbis declares its own sample rate and channel count in the identification packet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [hz, count] = vorbis(id);
            // return ["Vorbis", hz, count, VORBIS_COMMENT];
            // ```
            let (hz, count) = vorbis(&id)?;
            ("Vorbis", hz, count, VORBIS_COMMENT)
        } else {
            // What:
            //     `Error::new(ErrorKind::Unsupported, "unsupported Ogg stream")` builds the
            //     format-refusal error for a first packet that is not a codec this reader knows.
            // Why:
            //     Another reader may handle this Ogg stream (for example Theora or Speex),
            //     and `Unsupported` tells the player to fall back rather than report corruption.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw unsupported("unsupported Ogg stream");
            // ```
            return Err(Error::new(ErrorKind::Unsupported, "unsupported Ogg stream"));
        };
        // What:
        //     `comment(&mut pages, opus)?` reads the comment packet pages for this codec
        //     into one owned vector and returns it.
        // Why:
        //     The comment packet's length fields are needed by File details,
        //     and reading it advances the page reader to the first audio page for the tail probe.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const packet = comment(pages, opus);
        // ```
        let packet = comment(&mut pages, opus)?;
        // What:
        //     `!packet.starts_with(marker)` checks that the assembled packet begins with
        //     the codec's comment signature chosen above.
        // Why:
        //     A stream whose second packet is not the expected comment header has a malformed Ogg layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!startsWith(packet, marker)) throw invalid("missing Ogg comment signature");
        // ```
        if !packet.starts_with(marker) {
            return Err(invalid("missing Ogg comment signature"));
        }
        // What:
        //     `duration(&mut pages, id.serial)?` probes the tail for the first stream's final granule.
        // Why:
        //     Opus and Vorbis carry no total sample count in their headers,
        //     so the final page's granule is the only source of their original duration.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const frames = duration(pages, id.serial);
        // ```
        let frames = duration(&mut pages, id.serial)?;
        // What:
        //     `return Ok(Self { ... })` builds the record for Opus or Vorbis with `bits_per_sample: None`
        //     and `signature: marker.len()`, the number of signature bytes to skip in `comments()`.
        // Why:
        //     Lossy Opus and Vorbis have no integer sample depth,
        //     and each codec's marker length tells the tag reader where its length fields begin.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { codec, rate, channels, bitsPerSample: undefined, frames, packet, signature: marker.length };
        // ```
        return Ok(Self {
            codec,
            rate,
            channels,
            bits_per_sample: None,
            frames,
            packet,
            signature: marker.len(),
        });
    }

    /// What:
    ///     `comments` returns the original Vorbis comment fields of this stream,
    ///     excluding the codec signature and any Vorbis setup packet or trailing padding.
    ///     `&self` borrows `self` read-only and `&[u8]` borrows the returned bytes from `self.packet`,
    ///     so no copy is made.
    /// Why:
    ///     The File details tag reader parses count and length fields from these bytes;
    ///     excluding the signature gives it the exact start of the comment data.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// comments(): Uint8Array {
    ///   return this.packet.subarray(this.signature);
    /// }
    /// ```
    pub fn comments(&self) -> &[u8] {
        // What:
        //     `&self.packet[self.signature..]` borrows the packet slice from the signature length to the end.
        //     The `..` range syntax is like `array.slice(signature)` in TypeScript.
        // Why:
        //     Callers need the raw comment fields without the codec marker prefix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.packet.subarray(this.signature);
        // ```
        return &self.packet[self.signature..];
    }
}

/// What:
///     `duration` turns a tail-probe answer into the optional final granule for File details,
///     treating a missing or malformed tail as "duration unknown".
///     `pages` is the page reader positioned after the headers,
///     and `serial` is the stream to match.
/// Why:
///     The identification and comments remain useful if the tail is incomplete,
///     structurally invalid or unavailable on a source without end seeks.
///     Device errors and cancellation must still propagate so the player can react,
///     unlike a mere malformed tail which only hides the duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function duration(pages: Pages, serial: number): bigint | undefined {
///   try { return firstLinkEnd(pages, serial); }
///   catch (e) {
///     if (e.kind === 'Unsupported' || e.kind === 'InvalidData' || e.kind === 'UnexpectedEof') return undefined;
///     throw e;
///   }
/// }
/// ```
fn duration<R: Read + Seek>(
    pages: &mut Pages<R>,
    serial: u32,
) -> io::Result<Option<u64>> {
    // What:
    //     `match first_link_end(pages, serial)` inspects the probe result;
    //     the `Err(error) if matches!(error.kind(), Unsupported | InvalidData | UnexpectedEof)` arm
    //     converts a format-shaped failure or short read into `Ok(None)`;
    //     `answer => answer` returns every other result, including device errors, unchanged.
    // Why:
    //     A file whose tail is cut off or damaged should still show its title and rate,
    //     but a cancelled or failing device must reach the caller as an error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return firstLinkEnd(pages, serial); }
    // catch (e) {
    //   if (e.kind === 'Unsupported' || e.kind === 'InvalidData' || e.kind === 'UnexpectedEof') return undefined;
    //   throw e;
    // }
    // ```
    return match first_link_end(pages, serial) {
        // A format refusal, damaged tail or truncation means the duration is simply unknown.
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::Unsupported | ErrorKind::InvalidData | ErrorKind::UnexpectedEof
            ) =>
        {
            Ok(None)
        }
        // Any successful answer or other error (device, cancellation) is returned unchanged.
        answer => answer,
    };
}

/// What:
///     `first_link_end` preserves the first logical stream's granule clock in a chained Ogg file.
///     It tries the bounded tail probe first,
///     and when the tail belongs to another stream
///     it scans the first `MAX_PAGE` bytes after the headers for the first stream's end page.
/// Why:
///     File details can show the first stream's duration if its verified end is nearby,
///     even if subsequent audio is incomplete or belongs to another recording.
///     RFC 3533 section 4 defines chaining as concatenating complete logical streams.
///     Reusing the tail probe's one-page byte bound keeps a chain from triggering
///     a linear search through the entire recording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstLinkEnd(pages: Pages, serial: number): bigint | undefined {
///   const start = pages.input.position();
///   const end = pages.input.seekEnd();
///   try {
///     const last = pages.tailGranule(serial, start, end);
///     if (last === undefined) return undefined;
///     return last.granule;
///   } catch (e) {
///     if (e.kind !== 'Unsupported' && e.kind !== 'InvalidData') throw e;
///   }
///   pages.input.seekStart(start);
///   const prefix = new Pages(pages.input.take(MAX_PAGE));
///   prefix.expected = pages.expected;
///   while (prefix.input.limit() > 0) {
///     const page = prefix.next();
///     if (page.last) {
///       const lastLace = page.laces.at(-1);
///       if (lastLace === undefined || lastLace === 255) return undefined;
///       return page.granule >= 0n ? page.granule : undefined;
///     }
///   }
///   return undefined;
/// }
/// ```
fn first_link_end<R: Read + Seek>(
    pages: &mut Pages<R>,
    serial: u32,
) -> io::Result<Option<u64>> {
    // What:
    //     `pages.input.stream_position()?` asks the source for its current absolute byte offset
    //     without moving it; this is the start of the first audio page after the headers.
    //     `pages.input.seek(SeekFrom::End(0))?` then moves to the file end and returns that offset.
    // Why:
    //     The tail probe needs the byte range from the end of the headers to the end of the file,
    //     and the recorded start lets it restore and rescan if the tail belongs to a chain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = pages.input.position();
    // const end = pages.input.seekEnd();
    // ```
    let start = pages.input.stream_position()?;
    let end = pages.input.seek(SeekFrom::End(0))?;
    // What:
    //     `match pages.tail_granule(serial, start, end)` handles the ordinary bounded tail:
    //     a found boundary returns its granule, `None` returns `None`,
    //     `Unsupported` or `InvalidData` fall through to the prefix scan below,
    //     and any other error is returned unchanged.
    // Why:
    //     Most files are single streams and answer from the tail probe;
    //     a chained or damaged tail is the only case that needs the smaller prefix search.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { ... } catch (e) { if (e.kind !== 'Unsupported' && e.kind !== 'InvalidData') throw e; }
    // ```
    match pages.tail_granule(serial, start, end) {
        // A verified final page gives the first stream's final granule directly.
        Ok(Some(last)) => return Ok(Some(last.granule)),
        // No final page within the bounded tail leaves the duration unknown.
        Ok(None) => return Ok(None),
        // A chain or damaged tail continues below to the bounded prefix scan.
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::Unsupported | ErrorKind::InvalidData
            ) => {}
        // Any other error, such as cancellation, is propagated to the caller.
        Err(error) => return Err(error),
    }
    // What:
    //     `pages.input.seek(SeekFrom::Start(start))?` returns the cursor to the start of the audio
    //     before building the limited prefix reader.
    // Why:
    //     The tail probe may have moved the source near the end; the prefix scan must begin at the headers' end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pages.input.seekStart(start);
    // ```
    pages.input.seek(SeekFrom::Start(start))?;
    // What:
    //     `Pages::new((&mut pages.input).take(MAX_PAGE as u64))` wraps a limited adapter around a
    //     mutable borrow of the source, so this prefix reader can read at most one maximum page's bytes
    //     and stops at the limit; `prefix.expected = pages.expected` copies the stream serial and
    //     next sequence number so the scan checks the first stream's sequence continuity.
    // Why:
    //     The bound guarantees a chained file never triggers a linear scan through the whole recording,
    //     and carrying `expected` keeps a page from another stream from being mistaken for the first stream's end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefix = new Pages(limited(pages.input, MAX_PAGE));
    // prefix.expected = pages.expected;
    // ```
    let mut prefix = Pages::new((&mut pages.input).take(MAX_PAGE as u64));
    prefix.expected = pages.expected;
    // What:
    //     `while prefix.input.limit() > 0` loops while the limited reader still has bytes left under its cap.
    //     `prefix.input` is the `Take` adapter, and `.limit()` is its remaining-byte allowance.
    // Why:
    //     The scan inspects at most the bounded prefix and stops as soon as the end page is found
    //     or the allowance is used up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (prefix.input.limit() > 0) {
    // ```
    while prefix.input.limit() > 0 {
        // What:
        //     `prefix.next()?` reads one verified page within the prefix limit or returns its error.
        // Why:
        //     The first stream's end page is the first page carrying the end-of-stream flag.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const page = prefix.next();
        // ```
        let page = prefix.next()?;
        // What:
        //     `if page.last` tests the end-of-stream flag on this page.
        // Why:
        //     That page supplies the first recording's final granule and byte bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (page.last) {
        // ```
        if page.last {
            // What:
            //     `let Some(&last_lace) = page.laces.last() else { return Ok(None); }` returns
            //     "unknown" for an empty segment table, and the next check returns "unknown"
            //     when the last lace is 255 (an unfinished final packet).
            // Why:
            //     A final page whose last packet is incomplete has no usable final granule;
            //     File details must report the duration as absent rather than trust a partial page.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const lastLace = page.laces.at(-1);
            // if (lastLace === undefined || lastLace === 255) return undefined;
            // ```
            let Some(&last_lace) = page.laces.last() else {
                return Ok(None);
            };
            if last_lace == u8::MAX {
                return Ok(None);
            }
            // What:
            //     `Ok(u64::try_from(page.granule).ok())` converts the signed granule to `u64` and then
            //     to an `Option<u64>`, where `.ok()` maps `Ok(n)` to `Some(n)` and a negative conversion
            //     error to `None`.
            // Why:
            //     A final page with the `-1` sentinel or a negative granule has no sample position,
            //     so the duration stays unknown instead of becoming a huge number.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return page.granule >= 0n ? page.granule : undefined;
            // ```
            return Ok(u64::try_from(page.granule).ok());
        }
    }
    // What:
    //     `Ok(None)` is the success value meaning no end page was found inside the prefix bound.
    // Why:
    //     The stream may be unfinished or its first recording longer than the bound,
    //     so File details reports the frames as unknown.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return Ok(None);
}

/// What:
///     `vorbis` validates a Vorbis identification page and extracts its sample rate and channel count.
///     Vorbis I section 4.2.2 fixes the identification header at 30 bytes,
///     with version zero,
///     a channel count byte,
///     a little-endian 32-bit rate
///     and a framing bit as the least significant bit of the last byte.
/// Why:
///     File details must show Vorbis's own rate and channels without creating a synthesis decoder,
///     and checking the fixed layout refuses a page that cannot be a Vorbis identification packet.
///
/// # Errors
/// Returns `InvalidData` when the page has the wrong length or granule or end flag,
/// or when the version,
/// channel count,
/// rate or framing bit is invalid.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function vorbis(id: Page): [number, number] {
///   if (id.laces.length !== 1 || id.laces[0] !== 30 || id.granule !== 0n || id.last)
///     throw invalid("invalid Vorbis identification page");
///   const bytes = id.body;
///   const channels = bytes[11];
///   const rate = readU32LE(bytes, 12);
///   if (readU32LE(bytes, 7) !== 0 || channels === 0 || rate === 0 || (bytes[29] & 1) === 0)
///     throw invalid("invalid Vorbis version, channel count, rate or framing bit");
///   return [rate, channels];
/// }
/// ```
fn vorbis(id: &Page) -> io::Result<(u32, u8)> {
    // What:
    //     `id.laces != [30]` compares the page's vector of segment lengths with a one-element array
    //     holding 30, which also proves the body length is exactly 30;
    //     `id.granule != 0` checks the header page's granule is zero,
    //     and `id.last` rejects an end-of-stream flag on the identification page.
    // Why:
    //     Vorbis I section 4.2.2 fixes the identification header at 30 bytes and requires it to be
    //     a single complete page at stream position zero that precedes the rest of the stream.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (id.laces.length !== 1 || id.laces[0] !== 30 || id.granule !== 0n || id.last)
    //   throw invalid("invalid Vorbis identification page");
    // ```
    if id.laces != [30] || id.granule != 0 || id.last {
        return Err(invalid("invalid Vorbis identification page"));
    }
    // What:
    //     `let bytes = &id.body;` borrows the page payload as a byte slice for indexed reads.
    // Why:
    //     The fixed field positions below read bytes of this payload without copying it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = id.body;
    // ```
    let bytes = &id.body;
    // What:
    //     `bytes[11]` is the channel count byte at offset 11 of the identification header,
    //     and `u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]])` reads the
    //     little-endian sample rate from the next four bytes into an unsigned 32-bit integer.
    //     The array literal collects the bytes in order; no intermediate slice or return code is needed.
    // Why:
    //     Vorbis I section 4.2.2 places channels at byte 11 and the 32-bit sample rate at bytes 12 to 15.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const channels = bytes[11];
    // const rate = new DataView(bytes.buffer, bytes.byteOffset + 12, 4).getUint32(0, true);
    // ```
    let channels = bytes[11];
    let rate = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);
    // What:
    //     `bytes[7..11] != [0; 4]` checks the four-byte version field is zero;
    //     `channels == 0` and `rate == 0` reject impossible stream parameters;
    //     `bytes[29] & 1 == 0` checks the framing bit, bit zero of byte 29, is set.
    //     `&` is bitwise AND on bytes, and `!=`/`==` are comparisons, not assignment.
    // Why:
    //     Version zero is the only defined Vorbis format, and Vorbis I section 4.2.2 requires
    //     at least one channel, a nonzero rate and framing bit one so the packet cannot be random data.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (readU32LE(bytes, 7) !== 0 || channels === 0 || rate === 0 || (bytes[29] & 1) === 0)
    //   throw invalid("invalid Vorbis version, channel count, rate or framing bit");
    // ```
    if bytes[7..11] != [0; 4] || channels == 0 || rate == 0 || bytes[29] & 1 == 0 {
        return Err(invalid(
            "invalid Vorbis version, channel count, rate or framing bit",
        ));
    }
    // What:
    //     `Ok((rate, channels))` wraps the pair of sample rate and channel count
    //     in the success variant of `io::Result`.
    // Why:
    //     The caller needs both numbers for the returned File details record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [rate, channels];
    // ```
    return Ok((rate, channels));
}

/// What:
///     `comment` reads the first complete comment packet from the page reader and returns its bytes.
///     It stops at the first completed packet even when the Vorbis setup packet shares that page.
///     `opus` selects the Opus header layout check;
///     false selects the Vorbis page position check.
/// Why:
///     A picture can split a comment across many pages,
///     so only complete laces from this stream belong to the packet,
///     and the stored `PACKET_LIMIT` applies across all fragments.
///     For Vorbis the setup packet follows the comment on the same page,
///     so the returned vector is truncated at the comment's terminating lace.
///
/// # Errors
/// Returns `InvalidData` for an empty,
/// ended or inconsistently continued comment page,
/// a bad Opus header page layout,
/// an invalid Vorbis comment granule,
/// or a comment packet exceeding `PACKET_LIMIT`,
/// and propagates page and read errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function comment(pages: Pages, opus: boolean): Uint8Array {
///   let bytes = new Uint8Array(0);
///   while (true) {
///     const page = pages.next();
///     if (page.laces.length === 0 || page.last || page.continued === (bytes.length === 0))
///       throw invalid("inconsistent Ogg comment continuation");
///     let size = 0, complete = false;
///     for (const length of page.laces) { size += length; if (length !== 255) { complete = true; break; } }
///     if (opus) headerEnds(page);
///     else if (page.granule !== 0n && (complete || page.granule !== -1n))
///       throw invalid("invalid Vorbis comment position");
///     if (bytes.length + size > PACKET_LIMIT) throw invalid("Ogg comment exceeds the metadata packet limit");
///     if (bytes.length === 0) bytes = page.body.subarray(0, size);
///     else bytes = concat(bytes, page.body.subarray(0, size));
///     if (complete) return bytes;
///   }
/// }
/// ```
fn comment<R: Read>(
    pages: &mut Pages<R>,
    opus: bool,
) -> io::Result<Vec<u8>> {
    // What:
    //     `let mut bytes = Vec::new();` creates an empty growable byte vector for the assembled packet.
    //     `Vec<u8>` is chosen over a fixed array because the packet length is only known while reading,
    //     and over `&[u8]` because the bytes arrive page by page and must outlive each page.
    // Why:
    //     Comment fragments from several pages are joined into one owned packet returned to File details.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let bytes = new Uint8Array(0);
    // ```
    let mut bytes = Vec::new();
    // What:
    //     `loop { ... }` repeats the body until a `return` exits, which is Rust's unconditional loop.
    // Why:
    //     The number of pages in a comment packet is only known from the data as pages are read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) {
    // ```
    loop {
        // What:
        //     `pages.next()?` reads the next verified page, and `let mut page` makes it writable
        //     so its body can be truncated or moved below.
        // Why:
        //     Each page contributes a fragment of the comment packet, and page parsing verifies checksum and sequence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let page = pages.next();
        // ```
        let mut page = pages.next()?;
        // What:
        //     `page.laces.is_empty()` rejects a page with no segments;
        //     `page.last` rejects a page carrying the end-of-stream flag;
        //     `page.continued == bytes.is_empty()` is true when the continuation flag disagrees with
        //     whether this is the first page (empty `bytes` means first page, which must not be continued).
        // Why:
        //     A comment packet is an ordinary interior Ogg packet before the setup or audio pages;
        //     the first page must not claim continuation and later pages must.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (page.laces.length === 0 || page.last || page.continued === (bytes.length === 0))
        //   throw invalid("inconsistent Ogg comment continuation");
        // ```
        if page.laces.is_empty() || page.last || page.continued == bytes.is_empty() {
            return Err(invalid("inconsistent Ogg comment continuation"));
        }
        // What:
        //     `let mut size = 0;` sums the segment lengths belonging to the first completed packet,
        //     and `let mut complete = false;` records whether this page contains its terminating short lace.
        //     The loop adds each lace until one shorter than 255, which ends that packet.
        //     `size += usize::from(length)` widens the one-byte lace to an index width.
        // Why:
        //     Only bytes up to the first terminating lace belong to the comment packet;
        //     any later laces on the same page belong to the Vorbis setup packet and must be left out.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let size = 0;
        // let complete = false;
        // for (const length of page.laces) {
        //   size += length;
        //   if (length !== 255) { complete = true; break; }
        // }
        // ```
        let mut size = 0;
        let mut complete = false;
        for &length in &page.laces {
            size += usize::from(length);
            if length != u8::MAX {
                complete = true;
                break;
            }
        }
        // What:
        //     `if opus` runs `header_ends(&page)?`, which enforces the Opus separate-header-page layout;
        //     the `else if page.granule != 0 && (complete || page.granule != -1)` checks Vorbis:
        //     a completing comment page must have granule zero, and a fragment page must be `-1`.
        // Why:
        //     Vorbis I appendix A.2 places comment headers at position zero and fragments at `-1`;
        //     Opus RFC 7845 requires its header pages to end one packet each at position zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (opus) headerEnds(page);
        // else if (page.granule !== 0n && (complete || page.granule !== -1n))
        //   throw invalid("invalid Vorbis comment position");
        // ```
        if opus {
            header_ends(&page)?;
        } else if page.granule != 0 && (complete || page.granule != -1) {
            return Err(invalid("invalid Vorbis comment position"));
        }
        // What:
        //     `bytes.len() + size > PACKET_LIMIT` checks the accumulated packet against the 16 MiB cap
        //     before appending this fragment.
        // Why:
        //     A declared or continued comment must not make the metadata reader allocate past the stored limit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (bytes.length + size > PACKET_LIMIT) throw invalid("Ogg comment exceeds the metadata packet limit");
        // ```
        if bytes.len() + size > PACKET_LIMIT {
            return Err(invalid("Ogg comment exceeds the metadata packet limit"));
        }
        // What:
        //     On the first page (`bytes.is_empty()`), `page.body.truncate(size)` keeps only the comment
        //     bytes and `bytes = page.body` moves that owned vector into `bytes` without copying;
        //     later pages append a borrowed slice `&page.body[..size]` with `extend_from_slice`,
        //     which copies only the packet bytes and not any setup bytes after them.
        // Why:
        //     Moving the first page's vector avoids a copy for the common single-page comment,
        //     and truncating drops the sharing Vorbis setup packet from the returned bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (bytes.length === 0) bytes = page.body.subarray(0, size);
        // else bytes = concat(bytes, page.body.subarray(0, size));
        // ```
        if bytes.is_empty() {
            page.body.truncate(size);
            bytes = page.body;
        } else {
            bytes.extend_from_slice(&page.body[..size]);
        }
        // What:
        //     `if complete` checks whether this page contained the packet's terminating short lace.
        // Why:
        //     That ends the comment packet, so the reader should stop before any setup or audio page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (complete) return bytes;
        // ```
        if complete {
            // What:
            //     `Ok(bytes)` wraps the assembled owned packet as the success value.
            // Why:
            //     The caller needs the complete comment packet bytes, including the signature.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return bytes;
            // ```
            return Ok(bytes);
        }
    }
}
