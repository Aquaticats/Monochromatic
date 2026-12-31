// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Identify packet boundaries for AAC in the Audio Data Transport Stream (ADTS) and for MPEG Layers I and II.
//!     Rust adaptation of FFmpeg n9.1 `libavformat/aacdec.c`,
//!     copyright 2008 Michael Niedermayer and 2009 Robert Swain,
//!     and `libavcodec/adts_header.c`,
//!     copyright 2003 Fabrice Bellard and Michael Niedermayer,
//!     2009 Alex Converse.
//!     The imported decoders supply the bit field parsers.
//! Why:
//!     ADTS and MPEG audio packets describe their own lengths in repeated headers,
//!     so the elementary transport can walk them without a container index.
//!     This file validates header fields before allocating packet storage,
//!     rejects unsupported layouts,
//!     and estimates duration from the headers already buffered.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Header = { prefix: Uint8Array; bytes: number; encoding: Encoding };
//! function parseHeader(prefix: Uint8Array): Header | undefined {}
//! ```

/// What:
///     `rusty_aac_decoder` is the repository’s adapted AAC decoder crate.
///     `adts_raw_blocks` returns the header’s raw-data-block count field,
///     `config` holds the AudioSpecificConfig parser and constants,
///     `is_adts` tests the two-byte ADTS sync word,
///     and `parse_adts` parses the seven or nine byte ADTS header into its fields.
///     Its sibling `rusty_mp3` supplies the Layer I and II header parser imported below.
/// Why:
///     The transport must validate each repeated ADTS header before reading its payload,
///     and the parsed fields give frame length,
///     header length,
///     sample rate,
///     channels and object type.
///     Using the decoder’s own parser keeps recognition and decoding consistent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node module parses ADTS; the Rust crate in src/vendor/rusty-aac-decoder supplies it.
/// type AdtsHeader = { objectType: number; sampleRate: number; channels: number; frameLength: number; headerLen: number };
/// ```
use rusty_aac_decoder::{
    adts_raw_blocks,
    config,
    is_adts,
    parse_adts,
};

/// What:
///     `rusty_mp3::layer12` holds the shared MPEG Layer I and II header parser and layer enum.
///     `Layer` tells Layer I from Layer II,
///     and `Layer12Header` is the parsed header fields.
///     Its sibling `rusty_mp3::header::FrameHeader` describes Layer III elsewhere in the crate.
/// Why:
///     The elementary transport handles Layers I and II,
///     so it needs their header parser to find frame sizes and output layouts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node module parses MPEG headers; the Rust crate in src/vendor/rusty-mp3-decoder supplies it.
/// type Layer = "I" | "II";
/// type Layer12Header = { layer: Layer; sampleRate: number; channels(): number; samplesPerFrame(): number; frameSize(): number | undefined; sameStream(other: Layer12Header): boolean };
/// ```
use rusty_mp3::layer12::{
    Layer,
    Layer12Header,
};

/// What:
///     `super` is the parent `elementary` module,
///     which defines the public `Codec` enum and `Details` record.
/// Why:
///     The header parser produces the shared `Details` type and maps the layer to a public `Codec` variant,
///     so metadata reading returns the same types as playback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Codec, Details } from "./elementary.ts";
/// ```
use super::{
    Codec,
    Details,
};

/// What:
///     `crate::aac` is the AAC wrapper module whose `CORE_FRAMES` constant is the 1024-frame AAC-LC block size.
///     `crate::mp3` supplies `first_after_id3`,
///     the shared tag skipper that returns the next offset and four prefix bytes.
/// Why:
///     A raw recording can start with an ID3v2 tag even without a file extension,
///     and ADTS packets output the same AAC core frame count as AAC in MP4.
///     Sharing both avoids duplicating ID3 skipping and the constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CORE_FRAMES } from "./aac.ts";
/// import { firstAfterId3 } from "./mp3.ts";
/// ```
use crate::{
    aac,
    mp3,
};

/// What:
///     `std::io` is Rust’s standard input and output module.
///     `io` is the module itself,
///     used as `io::Result`;
///     `BufReader` gives access to already buffered bytes during the duration scan;
///     `Read` and `Seek` are the source traits header reading requires.
/// Why:
///     Header reading works over the caller’s buffered source and needs lookahead without consuming bytes
///     so playback can read the same packet afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: FileHandle supplies read, seek and a readable buffer.
/// ```
use std::io::{
    self,
    BufReader,
    Read,
    Seek,
};

/// What:
///     `MPEG_PREFIX: usize` is the four-byte prefix that ends after the sync word and two descriptor bytes of a Layer I or II header.
///     `usize` sizes and offsets arrays;
///     its siblings `u32`,
///     `u64` and `isize` would need casts or are signed.
/// Why:
///     The first four bytes are enough to validate an MPEG header,
///     and they are also the first four bytes stored in `Header::prefix`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MPEG_PREFIX = 4;
/// ```
const MPEG_PREFIX: usize = 4;

/// What:
///     `ADTS_PREFIX: usize` is the seven-byte fixed ADTS header length before any optional checksum.
///     `usize` sizes the header’s prefix array and offsets;
///     its siblings `u32`,
///     `u64` and `isize` would need casts or are signed.
/// Why:
///     ADTS adds frame length,
///     buffer fullness and block count after the first four bytes,
///     so the transport must read seven bytes before parsing a complete header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ADTS_PREFIX = 7;
/// ```
const ADTS_PREFIX: usize = 7;

/// What:
///     `MAX_BYTES: usize` is the largest ADTS frame length,
///     8191 bytes,
///     from its thirteen-bit length field.
///     The MPEG audio bitrate tables never exceed this limit.
///     `usize` sizes and bounds packet byte counts;
///     its siblings `u32`,
///     `u64` and `isize` would need casts or are signed.
/// Why:
///     The shared playback API reports this maximum packet size,
///     and the buffered ADTS scanner rejects lengths outside its valid range.
///     It is public within the parent module so playback can return it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const MAX_BYTES = (1 << 13) - 1;
/// ```
pub(super) const MAX_BYTES: usize = (1 << 13) - 1;

/// What:
///     `Header` is one compressed packet’s header,
///     bounded byte length and decoding parameters.
///     `prefix: [u8; ADTS_PREFIX]` stores the bytes already consumed while inspecting the header:
///     seven bytes for ADTS and four for MPEG layers,
///     with the rest unused for Layer I and II.
///     `bytes: usize` is the packet length from the sync word to the next frame,
///     and `encoding: Encoding` holds decoder parameters parsed before the body is read.
/// Why:
///     MPEG decoders take the complete packet including its header,
///     while the AAC decoder takes only the payload after the ADTS header.
///     Keeping the prefix and parsed encoding lets `finish` reuse packet storage and lets playback
///     validate later headers against the first one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Header = { prefix: Uint8Array; bytes: number; encoding: Encoding };
/// ```
pub(super) struct Header {
    /// What:
    ///     `prefix: [u8; ADTS_PREFIX]` is the fixed-size array of bytes consumed while inspecting this packet.
    ///     Its siblings `Vec<u8>` and `&[u8]` are a growable list and a borrowed slice.
    /// Why:
    ///     `finish` copies these already-read bytes into the packet buffer so only the remaining body is read.
    ///     A fixed array matches the maximum seven-byte header and needs no allocation.
    ///     `Vec<u8>` would allocate per header and `&[u8]` cannot own bytes after inspection.
    prefix: [u8; ADTS_PREFIX],
    /// What:
    ///     `bytes: usize` is the packet length from its sync word to the next frame,
    ///     including header and any optional checksum.
    ///     `usize` sizes the packet buffer and bounds slices;
    ///     its siblings `u32`,
    ///     `u64` and `isize` would need casts or are signed.
    /// Why:
    ///     `finish` resizes the shared packet vector to this length and playback advances the byte offset by it.
    pub bytes: usize,
    /// What:
    ///     `encoding: Encoding` holds the decoder parameters parsed once before reading the body.
    /// Why:
    ///     `finish`,
    ///     `compatible`,
    ///     `samples` and the decoder all read these fields without reparsing the prefix.
    pub encoding: Encoding,
}

/// What:
///     `Encoding` describes what decoder and framing a packet uses:
///     `Adts { asc, skip, rate, channels }` for raw AAC in an ADTS transport header,
///     or `Layer(Layer12Header)` for one MPEG Layers I or II frame.
///     Only ADTS has separate raw AAC configuration bytes and a transport header;
///     `asc` is the two-byte AudioSpecificConfig,
///     `skip` the payload offset after the ADTS header,
///     and `rate` and `channels` the parsed output layout.
/// Why:
///     Passing the ADTS header to the raw AAC decoder would let it interpret transport bytes as audio data,
///     so the encoding records how much to skip and which configuration to use.
///     The Layer variant keeps its own header because the subband decoder consumes the complete frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Encoding =
///   | { kind: "Adts"; asc: Uint8Array; skip: number; rate: number; channels: number }
///   | { kind: "Layer"; header: Layer12Header };
/// ```
pub(super) enum Encoding {
    /// What:
    ///     `Adts` carries a two-byte `asc: [u8; 2]` AudioSpecificConfig,
    ///     a `skip: usize` payload offset,
    ///     a `rate: u32` output clock and a `channels: u16` output width for one raw AAC access unit.
    ///     Its siblings are the single `Layer` variant and the parent’s separate decoder types.
    /// Why:
    ///     `aac::Decoder::open` needs the config bytes,
    ///     and playback needs the skip offset and output layout without rechecking the ADTS header.
    Adts {
        /// What:
        ///     `asc: [u8; 2]` is the two-byte AudioSpecificConfig built from the ADTS profile,
        ///     frequency index and channel configuration.
        ///     `[u8; 2]` is a fixed byte array sibling of `Vec<u8>` and `&[u8]`.
        /// Why:
        ///     The AAC decoder takes configuration bytes;
        ///     this encoded form avoids keeping the whole ADTS header.
        ///     A fixed array matches the standard two-byte form and needs no allocation.
        asc: [u8; 2],
        /// What:
        ///     `skip: usize` is the number of bytes from the packet start to its raw AAC payload,
        ///     seven without a checksum and nine with one.
        ///     `usize` is used directly to slice the packet bytes;
        ///     its siblings `u32`,
        ///     `u64` and `isize` would need casts or are signed.
        /// Why:
        ///     The decoder receives `&bytes[skip..]` without the ADTS transport header.
        skip: usize,
        /// What:
        ///     `rate: u32` is the ADTS sample rate in frames per second.
        ///     `u32` matches the parsed header field;
        ///     its siblings `u64`,
        ///     `i32` and `usize` are wider,
        ///     signed or platform-sized.
        /// Why:
        ///     File details reads the rate without opening a decoder.
        rate: u32,
        /// What:
        ///     `channels: u16` is the output channel count expanded from the ADTS channel configuration.
        ///     `u16` matches the public playback channel type;
        ///     its siblings `u8`,
        ///     `u32` and `usize` are narrower or need casts.
        /// Why:
        ///     File details and playback need the channel width before decoding.
        channels: u16,
    },
    /// What:
    ///     `Layer(Layer12Header)` owns the parsed MPEG Layer I or II frame header.
    ///     Its sibling `Adts` is the transport-headed AAC variant above.
    /// Why:
    ///     The subband decoder needs this complete header to know its layer,
    ///     bitrate and frame size when decoding the packet.
    Layer(
        /// Parsed Layer I or II header kept until decode.
        Layer12Header,
    ),
}

/// What:
///     The `impl Header` block reads,
///     validates,
///     compares and finishes packets,
///     and estimates details from adjacent buffered headers.
/// Why:
///     Both metadata and playback share these header rules,
///     and the type keeps packet bytes and parsed fields together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the Header type.
/// ```
impl Header {
    /// What:
    ///     `read` skips any leading ID3 tags and reads only the fixed header part at `offset`.
    ///     `input: &mut R` borrows the source for reading and seeking,
    ///     and `offset: u64` is the candidate start byte.
    ///     The returned `Option<(u64, Self)>` is `[bigint, Header] | undefined`;
    ///     `Some` holds the audio start offset and parsed header,
    ///     while `None` means the prefix is not a supported ADTS or MPEG header.
    /// Why:
    ///     A caller may reopen an unrecognized payload elsewhere,
    ///     so the fixed part is read and validated without reading or allocating the body.
    ///     `start` is the offset after any skipped tags so packet addresses and index entries are absolute.
    ///
    /// # Errors
    ///
    /// Returns storage errors or an unexpected end while reading the fixed header bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// read(input: FileHandle, offset: bigint): [bigint, Header] | undefined {
    ///   const [start, first] = firstAfterId3(input, offset);
    ///   let prefix = new Uint8Array(7);
    ///   prefix.set(first, 0);
    ///   if (isAdts(first)) readExactly(input, prefix.subarray(4));
    ///   const header = Header.parse(prefix);
    ///   return header ? [start, header] : undefined;
    /// }
    /// ```
    pub fn read<R: Read + Seek>(
        input: &mut R,
        offset: u64,
    ) -> io::Result<Option<(u64, Self)>> {
        // What:
        //     `mp3::first_after_id3(input, offset)?` skips any ID3v2 tags and returns the next offset
        //     plus its four leading bytes, or propagates a storage error.
        // Why:
        //     A raw recording can start with a metadata tag even without a file extension,
        //     and `?` returns the error early before interpreting prefix bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [start, first] = firstAfterId3(input, offset);
        // ```
        let (start, first) = mp3::first_after_id3(input, offset)?;
        // What:
        //     `prefix` is a seven-byte zero-initialised array for the fixed header bytes.
        //     `prefix[..MPEG_PREFIX].copy_from_slice(&first)` copies the first four bytes into its start.
        //     `&first` borrows the returned array read-only for copying.
        // Why:
        //     Four bytes are enough for an MPEG header,
        //     while ADTS needs seven bytes before parsing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let prefix = new Uint8Array(7);
        // prefix.set(first, 0);
        // ```
        let mut prefix = [0; ADTS_PREFIX];
        prefix[..MPEG_PREFIX].copy_from_slice(&first);
        // What:
        //     `is_adts(&first)` tests whether the four bytes begin with the two-byte ADTS sync word.
        //     When true, `input.read_exact(&mut prefix[MPEG_PREFIX..])?` fills the last three bytes
        //     and propagates a short-read or storage error.
        // Why:
        //     ADTS headers are seven bytes long,
        //     so the remaining three bytes must arrive before parsing a complete header.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isAdts(first)) readExactly(input, prefix.subarray(4));
        // ```
        if is_adts(&first) {
            input.read_exact(&mut prefix[MPEG_PREFIX..])?;
        }
        // What:
        //     `Self::parse(&prefix)` validates the collected bytes and returns `Option<Header>`.
        //     `match` maps `Some(header)` to `Some((start, header))` and leaves `None` as `None`.
        // Why:
        //     The caller needs both the absolute audio start and the parsed header for a claimed packet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const header = Header.parse(prefix);
        // return header ? [start, header] : undefined;
        // ```
        // What:
        //     `let Some(header) = Self::parse(&prefix) else` parses the collected bytes
        //     or returns `Ok(None)` early when the prefix is not a supported elementary header.
        // Why:
        //     The caller receives both the absolute audio start and the parsed header for a claimed packet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const header = Header.parse(prefix);
        // if (header === undefined) return undefined;
        // return [start, header];
        // ```
        let Some(header) = Self::parse(&prefix) else {
            // `Ok(None)` reports that this prefix is not a supported elementary header.
            return Ok(None);
        };
        // `Ok(Some((start, header)))` pairs the tag-skipped audio start with the parsed header.
        return Ok(Some((start, header)));
    }

    /// What:
    ///     `parse` validates a seven-byte prefix as an ADTS header or a four-byte prefix as a Layer I/II header
    ///     and returns the parsed `Header`.
    ///     `prefix: &[u8]` borrows the candidate bytes read-only.
    ///     The returned `Option<Self>` is `Header | undefined`;
    ///     `None` means this transport does not claim the bytes.
    /// Why:
    ///     Validation happens before packet storage is allocated or any checksum offset is indexed,
    ///     and only AAC-LC with one raw data block is accepted for ADTS here.
    ///     An escape layout needs a program configuration element and cannot be represented by this two-byte AudioSpecificConfig.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static parse(prefix: Uint8Array): Header | undefined {
    ///   if (prefix.length < 4) return undefined;
    ///   const first = prefix.subarray(0, 4);
    ///   if (isAdts(first)) {
    ///     if (prefix.length < 7) return undefined;
    ///     const parsed = parseAdts(prefix.subarray(0, 7));
    ///     if (!parsed || parsed.objectType !== AAC_LC || rawBlocks(prefix) !== 0 || parsed.channels === 0 || parsed.frameLength <= parsed.headerLen) return undefined;
    ///     // build two-byte AudioSpecificConfig and Header
    ///   }
    ///   const parsed = Layer12Header.parse(first);
    ///   if (!parsed) return undefined;
    ///   const bytes = parsed.frameSize();
    ///   if (bytes === undefined || bytes < 5 || bytes > MAX_BYTES) return undefined;
    ///   return { prefix, bytes, encoding: { kind: "Layer", header: parsed } };
    /// }
    /// ```
    fn parse(prefix: &[u8]) -> Option<Self> {
        // What:
        //     `prefix.first_chunk::<MPEG_PREFIX>()?` borrows the first four bytes as a fixed array,
        //     or returns `None` early when the prefix is shorter.
        //     `&first = ...` copies those four bytes into a local array.
        // Why:
        //     Both ADTS detection and the MPEG header parser need the four leading bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (prefix.length < 4) return undefined;
        // const first = prefix.subarray(0, 4);
        // ```
        let &first = prefix.first_chunk::<MPEG_PREFIX>()?;
        // What:
        //     `is_adts(&first)` decides whether this is an ADTS transport header rather than an MPEG audio header.
        // Why:
        //     The two header layouts share a sync word prefix but have different field positions and decoders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isAdts(first)) {
        // ```
        if is_adts(&first) {
            // What:
            //     `prefix.first_chunk::<ADTS_PREFIX>()?` borrows all seven ADTS header bytes or returns `None` when short.
            //     `&fixed = ...` copies the seven-byte fixed array for parsing and prefix storage.
            // Why:
            //     The ADTS bit fields span the full seven-byte header.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (prefix.length < 7) return undefined;
            // const fixed = prefix.subarray(0, 7);
            // ```
            let &fixed = prefix.first_chunk::<ADTS_PREFIX>()?;
            // What:
            //     `parse_adts(&fixed).ok()?` parses the seven-byte header with the imported decoder
            //     and converts a crate error to `None` with `.ok()?` so malformed headers decline the file.
            // Why:
            //     The decoder’s parser is the authority on ADTS field validity,
            //     and this transport only claims headers that parser accepts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const parsed = parseAdts(fixed);
            // if (!parsed) return undefined;
            // ```
            let parsed = parse_adts(&fixed).ok()?;
            // What:
            //     This guard rejects anything except AAC-LC with a single raw data block,
            //     a nonzero channel configuration and a frame longer than its header.
            //     `adts_raw_blocks(&fixed)` reads the block-count field,
            //     `parsed.frame_length <= parsed.header_len` rejects empty payload frames,
            //     and `config::aot::AAC_LC` is the supported object type.
            // Why:
            //     The previous transport reader handles one AAC block per header,
            //     and an escape layout would need a program configuration element that the two-byte AudioSpecificConfig cannot carry.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (parsed.objectType !== AAC_LC || rawBlocks(fixed) !== 0 || parsed.channels === 0 || parsed.frameLength <= parsed.headerLen) return undefined;
            // ```
            if parsed.object_type != config::aot::AAC_LC
                || adts_raw_blocks(&fixed) != 0
                || parsed.channels == 0
                || parsed.frame_length <= parsed.header_len
            {
                return None;
            }
            // What:
            //     `channels` expands the three-bit ADTS channel configuration into the actual output channel count
            //     with `config::channels_for_config`, widened from `usize` to `u16` by `as u16`.
            // Why:
            //     Playback and file details need the output width,
            //     while the AudioSpecificConfig stores the configuration index.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const channels = channelsForConfig(parsed.channels);
            // ```
            let channels = config::channels_for_config(parsed.channels as u8) as u16;
            // What:
            //     `frequency` extracts the four-bit sampling-frequency index from byte 2 of the ADTS header,
            //     shifted right two bits and masked with 15.
            // Why:
            //     This index is the same 4-bit field an AudioSpecificConfig carries after the object type.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const frequency = (fixed[2] >>> 2) & 15;
            // ```
            let frequency = u16::from((fixed[2] >> 2) & 15);
            // What:
            //     `asc` packs the five-bit object type,
            //     four-bit frequency index and three-bit channel configuration into the standard two-byte AudioSpecificConfig:
            //     `(object_type << 11) | (frequency << 7) | (channels << 3)`,
            //     with `to_be_bytes()` turning the `u16` into two bytes.
            // Why:
            //     `aac::Decoder::open` expects those two configuration bytes,
            //     and rebuilding them avoids retaining the whole ADTS header.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const asc = new Uint8Array([(objectType << 3) | (frequency >>> 1), ((frequency & 1) << 7) | (channels << 3)]);
            // ```
            let asc =
                ((u16::from(parsed.object_type) << 11) | (frequency << 7) | (parsed.channels << 3))
                    .to_be_bytes();
            // What:
            //     `Some(Self { .. })` wraps the parsed ADTS header with its fixed prefix,
            //     declared frame length and `Encoding::Adts` fields,
            //     including the rebuilt `asc`,
            //     payload `skip` equal to `parsed.header_len`,
            //     `rate` and `channels`.
            // Why:
            //     `finish` and playback can then read the payload and construct the AAC decoder from these fields.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { prefix: fixed, bytes: parsed.frameLength, encoding: { kind: "Adts", asc, skip: parsed.headerLen, rate: parsed.sampleRate, channels } };
            // ```
            return Some(Self {
                prefix: fixed,
                bytes: parsed.frame_length,
                encoding: Encoding::Adts {
                    asc,
                    skip: parsed.header_len,
                    rate: parsed.sample_rate,
                    channels,
                },
            });
        }
        // What:
        //     `Layer12Header::parse(first).ok()?` tries the Layer I/II parser on the four-byte prefix,
        //     returning `None` early when the header is invalid or belongs to another layer.
        // Why:
        //     If the bytes are not ADTS and not a valid Layer I or II header, this transport declines them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parsed = parseLayer12(first);
        // if (!parsed) return undefined;
        // ```
        let parsed = Layer12Header::parse(first).ok()?;
        // What:
        //     `parsed.frame_size()?` returns `Some(bytes)` for a bitrate-coded frame or `None` for free-format,
        //     propagating `None` with `?`.
        // Why:
        //     A free-format frame has no size in its header, so this transport leaves those inputs unclaimed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = parsed.frameSize();
        // if (bytes === undefined) return undefined;
        // ```
        let bytes = parsed.frame_size()?;
        // What:
        //     This range check rejects frame sizes outside `MPEG_PREFIX + 1` through `MAX_BYTES`,
        //     inclusive.
        //     `(MPEG_PREFIX + 1..=MAX_BYTES).contains(&bytes)` tests membership in that half-open-opened range.
        // Why:
        //     A frame must hold at least one payload byte after its four-byte header,
        //     and the transport’s bounded packet allocation only supports lengths up to `MAX_BYTES`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (bytes < 5 || bytes > MAX_BYTES) return undefined;
        // ```
        if !(MPEG_PREFIX + 1..=MAX_BYTES).contains(&bytes) {
            return None;
        }
        // What:
        //     `fixed` is a seven-byte zero array that receives the first four header bytes for storage.
        // Why:
        //     `finish` copies `prefix_len` bytes back into the packet,
        //     and Layer I/II packets have only four header bytes to restore.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fixed = new Uint8Array(7);
        // fixed.set(first, 0);
        // ```
        let mut fixed = [0; ADTS_PREFIX];
        fixed[..MPEG_PREFIX].copy_from_slice(&first);
        // What:
        //     `Some(Self { .. })` returns the parsed Layer header with `bytes` and its stored prefix.
        // Why:
        //     Playback then completes the packet and passes it to the subband decoder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { prefix: fixed, bytes, encoding: { kind: "Layer", header: parsed } };
        // ```
        return Some(Self {
            prefix: fixed,
            bytes,
            encoding: Encoding::Layer(parsed),
        });
    }

    /// What:
    ///     `compatible` reports whether `other` may follow this header in one stream:
    ///     two ADTS headers match when their AudioSpecificConfig bytes are equal,
    ///     and two Layer headers match when they share version,
    ///     layer,
    ///     sample rate and channel count.
    ///     Packet length and joint stereo mode may vary.
    /// Why:
    ///     A stream may change bitrate,
    ///     padding or joint stereo mode between packets,
    ///     but a change of codec,
    ///     rate or output layout would invalidate the decoder and seek clock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// compatible(other: Header): boolean {
    ///   if (this.encoding.kind === "Adts" && other.encoding.kind === "Adts") return bytesEqual(this.encoding.asc, other.encoding.asc);
    ///   if (this.encoding.kind === "Layer" && other.encoding.kind === "Layer") return this.encoding.header.sameStream(other.encoding.header) && this.encoding.header.channels() === other.encoding.header.channels();
    ///   return false;
    /// }
    /// ```
    pub fn compatible(
        &self,
        other: &Self,
    ) -> bool {
        // What:
        //     `match (&self.encoding, &other.encoding)` borrows both encodings and pairs matching variants.
        //     The ADTS arm compares the two borrowed `asc` byte arrays;
        //     the Layer arm calls `same_stream` and compares channel counts.
        //     The wildcard returns false for mismatched coding families.
        // Why:
        //     A coding change inside a stream is invalid, while bitrate and padding changes are allowed within the same layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.encoding.kind === "Adts" && other.encoding.kind === "Adts") return bytesEqual(a, b);
        // if (this.encoding.kind === "Layer" && other.encoding.kind === "Layer") return a.sameStream(b) && a.channels() === b.channels();
        // return false;
        // ```
        return match (&self.encoding, &other.encoding) {
            // Two ADTS headers are compatible when their rebuilt AudioSpecificConfigs match.
            (
                Encoding::Adts {
                    asc: a,
                    ..
                },
                Encoding::Adts {
                    asc: b,
                    ..
                },
            ) => a == b,
            // Two Layer headers are compatible when version, layer and rate match and channel counts agree.
            (Encoding::Layer(a), Encoding::Layer(b)) => {
                a.same_stream(b) && a.channels() == b.channels()
            }
            // Any ADTS/Layer pairing is a coding change and is not compatible.
            _ => false,
        };
    }

    /// What:
    ///     `samples` returns one packet’s decoded output size counted per channel:
    ///     `aac::CORE_FRAMES` for ADTS and the layer header’s samples-per-frame for Layer I or II.
    /// Why:
    ///     The playback clock advances its sample position by this count,
    ///     and the AAC-LC fixed core frame count comes from the shared AAC constant.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// samples(): bigint {
    ///   return this.encoding.kind === "Adts" ? BigInt(CORE_FRAMES) : BigInt(this.encoding.header.samplesPerFrame());
    /// }
    /// ```
    pub fn samples(&self) -> u64 {
        // What:
        //     `match &self.encoding` borrows the encoding.
        //     The ADTS arm returns `aac::CORE_FRAMES as u64`;
        //     the Layer arm returns `header.samples_per_frame() as u64`.
        //     `as u64` widens the small counts to the public 64-bit size.
        // Why:
        //     Both clock arithmetic and trim checks use the 64-bit output sample count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.encoding.kind === "Adts" ? BigInt(CORE_FRAMES) : BigInt(this.encoding.header.samplesPerFrame());
        // ```
        return match &self.encoding {
            // ADTS AAC-LC always outputs the standard 1024 core frames per packet.
            Encoding::Adts {
                ..
            } => aac::CORE_FRAMES as u64,
            // A Layer I or II header states its own samples per frame.
            Encoding::Layer(header) => header.samples_per_frame() as u64,
        };
    }

    /// What:
    ///     `prefix_len` returns how many leading bytes are stored in `Header::prefix` and already read:
    ///     seven for ADTS and four for Layer I or II.
    /// Why:
    ///     `finish` copies exactly these bytes into the packet buffer and reads only the remaining bytes,
    ///     and `details` indexes the buffered bytes after the already-read header prefix.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// prefixLen(): number { return this.encoding.kind === "Adts" ? ADTS_PREFIX : MPEG_PREFIX; }
    /// ```
    fn prefix_len(&self) -> usize {
        // What:
        //     `matches!(self.encoding, Encoding::Adts { .. })` tests whether this header is ADTS.
        //     The `if` expression returns `ADTS_PREFIX` or `MPEG_PREFIX`.
        // Why:
        //     ADTS headers carry seven prefix bytes while MPEG layer headers carry four.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.encoding.kind === "Adts" ? ADTS_PREFIX : MPEG_PREFIX;
        // ```
        return if matches!(self.encoding, Encoding::Adts { .. }) {
            ADTS_PREFIX
        } else {
            MPEG_PREFIX
        };
    }

    /// What:
    ///     `finish` fills `data` with the complete packet bytes,
    ///     resizing the reused vector to `self.bytes`,
    ///     copying the already-read prefix into its front and reading the remaining bytes from `input`.
    ///     `data: &mut Vec<u8>` lends the packet allocation for mutation,
    ///     and `input: &mut impl Read` borrows any reader for the body.
    /// Why:
    ///     The header read consumed the prefix already,
    ///     so only the body needs a read;
    ///     reusing one vector avoids an allocation for every packet regardless of bitrate changes.
    ///
    /// # Errors
    ///
    /// Returns storage or unexpected-end errors while reading the remaining bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finish(input: Readable, data: Uint8Array): void {
    ///   const filled = this.prefixLen();
    ///   data.length = this.bytes;
    ///   data.set(this.prefix.subarray(0, filled), 0);
    ///   readExactly(input, data.subarray(filled));
    /// }
    /// ```
    pub fn finish(
        &self,
        input: &mut impl Read,
        data: &mut Vec<u8>,
    ) -> io::Result<()> {
        // `filled` is the number of already-read prefix bytes to copy into the front of the packet buffer.
        let filled = self.prefix_len();
        // What:
        //     `data.resize(self.bytes, 0)` makes the owned vector exactly one packet long,
        //     filling any new bytes with zero before the body read overwrites them.
        // Why:
        //     The vector is reused between packets, and resizing to the new bounded length keeps its storage
        //     while ensuring the complete packet bytes can be read contiguously.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // data.length = this.bytes;
        // ```
        data.resize(self.bytes, 0);
        // What:
        //     `data[..filled].copy_from_slice(&self.prefix[..filled])` copies the saved four or seven prefix bytes into the packet front.
        // Why:
        //     The decoder needs the complete packet including its header,
        //     while `read_exact` below supplies only the body after those bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // data.set(this.prefix.subarray(0, filled), 0);
        // ```
        data[..filled].copy_from_slice(&self.prefix[..filled]);
        // What:
        //     `input.read_exact(&mut data[filled..])?` fills every remaining byte of the packet,
        //     borrowing the tail of the vector for mutation and returning early on a short read or storage error.
        // Why:
        //     Only a complete packet reaches the decoder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // readExactly(input, data.subarray(filled));
        // ```
        return input.read_exact(&mut data[filled..]);
    }

    /// What:
    ///     `next_length` checks one candidate next header in the buffered bytes and returns its packet length
    ///     when it is compatible with this header.
    ///     `prefix: &[u8]` borrows at least the fixed header bytes at the next packet position.
    ///     The returned `Option<usize>` is `number | undefined`;
    ///     `None` means the next header is absent,
    ///     incompatible or unsupported.
    /// Why:
    ///     The first ADTS header has already passed the decoder’s full parser.
    ///     Comparing the repeated fixed fields in one 32-bit word counts buffered packets
    ///     without building another AudioSpecificConfig for each one.
    ///     MPEG Layers I and II fall back to the full `parse` and `compatible` path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextLength(prefix: Uint8Array): number | undefined {
    ///   if (this.encoding.kind === "Adts") {
    ///     if (prefix.length < 7) return undefined;
    ///     if (differentStreamFields(this.prefix, prefix) || rawBlocks(prefix) !== 0) return undefined;
    ///     const bytes = readFrameLength(prefix);
    ///     const crc = protectionAbsent(prefix) ? 0 : 2;
    ///     return bytes > 7 + crc ? bytes : undefined;
    ///   }
    ///   const next = Header.parse(prefix);
    ///   return next && this.compatible(next) ? next.bytes : undefined;
    /// }
    /// ```
    fn next_length(
        &self,
        prefix: &[u8],
    ) -> Option<usize> {
        // What:
        //     `matches!(self.encoding, Encoding::Adts { .. })` checks whether the current track is ADTS.
        // Why:
        //     ADTS has a fast fixed-field comparison, while Layer I/II needs the full header parser.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.encoding.kind === "Adts") {
        // ```
        if matches!(self.encoding, Encoding::Adts { .. }) {
            // What:
            //     `prefix.first_chunk::<ADTS_PREFIX>()?` borrows the seven candidate header bytes,
            //     returning `None` early when fewer are buffered.
            // Why:
            //     The ADTS stream-field comparison and frame length need all seven bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (prefix.length < 7) return undefined;
            // const header = prefix.subarray(0, 7);
            // ```
            let header = prefix.first_chunk::<ADTS_PREFIX>()?;
            /// What:
            ///     `STREAM_FIELDS: u32` is the bit mask selecting the ADTS header fields that must stay equal across a stream:
            ///     sync word,
            ///     layer,
            ///     profile,
            ///     sample rate and channel configuration,
            ///     while ignoring MPEG version,
            ///     CRC presence,
            ///     the private bit and copyright flags.
            ///     `u32` holds the first four header bytes as one big-endian word;
            ///     its siblings `u16`,
            ///     `u64` and `usize` are narrower or need casts.
            /// Why:
            ///     Comparing `(first ^ next) & STREAM_FIELDS` checks all fixed stream fields in one operation.
            ///     The mask bytes are `0xff`,
            ///     `0xf6`,
            ///     `0xfd`,
            ///     `0xc0`,
            ///     matching the ADTS bit layout in `parse_adts`.
            ///
            /// In TS you'd write (pseudocode):
            /// ```ts
            /// const STREAM_FIELDS = 0xfff6fdc0;
            /// ```
            const STREAM_FIELDS: u32 = u32::from_be_bytes([0xff, 0xf6, 0xfd, 0xc0]);
            // What:
            //     `first` reads the stored first header’s leading four bytes as a big-endian `u32`,
            //     and `next` reads the candidate header’s leading four bytes the same way.
            //     Both arrays are indexed directly without a fallible call because their fixed sizes are known.
            // Why:
            //     XORing two four-byte words and masking with `STREAM_FIELDS` compares every fixed stream field at once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const first = readU32(this.prefix, 0);
            // const next = readU32(header, 0);
            // ```
            let first = u32::from_be_bytes([
                self.prefix[0],
                self.prefix[1],
                self.prefix[2],
                self.prefix[3],
            ]);
            let next = u32::from_be_bytes([header[0], header[1], header[2], header[3]]);
            // What:
            //     This guard rejects a candidate whose fixed stream fields differ from the first header,
            //     or whose raw-data-block count is nonzero.
            //     `(first ^ next) & STREAM_FIELDS` is nonzero when any masked bit differs.
            // Why:
            //     A changed profile,
            //     rate or channel configuration ends compatibility,
            //     and this transport accepts only one block per ADTS packet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (((first ^ next) & STREAM_FIELDS) !== 0 || rawBlocks(header) !== 0) return undefined;
            // ```
            if (first ^ next) & STREAM_FIELDS != 0 || adts_raw_blocks(header) != 0 {
                return None;
            }
            // What:
            //     `word` builds a four-byte word from zero followed by header bytes 3,
            //     4 and 5;
            //     `bytes` extracts the thirteen-bit frame length by shifting right five and masking `MAX_BYTES`.
            //     `usize` conversion widens the word before shifting.
            // Why:
            //     The thirteen-bit frame length begins at the last two bits of byte 3 and continues through bytes 4 and 5.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const word = (header[3] << 16) | (header[4] << 8) | header[5];
            // const bytes = (word >>> 5) & MAX_BYTES;
            // ```
            let word = u32::from_be_bytes([0, header[3], header[4], header[5]]);
            let bytes = (word as usize >> 5) & MAX_BYTES;
            // What:
            //     `crc` is `size_of::<u16>()` (two bytes) when the protection-absent bit (bit 0 of byte 1) is zero,
            //     or zero when protection is absent.
            // Why:
            //     The declared frame length includes the header and any CRC,
            //     and the check below keeps frames longer than the header plus checksum so they have payload.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const crc = (header[1] & 1) === 0 ? 2 : 0;
            // ```
            let crc = if header[1] & 1 == 0 {
                size_of::<u16>()
            } else {
                0
            };
            // What:
            //     `(bytes > ADTS_PREFIX + crc).then_some(bytes)` returns `Some(bytes)` when the frame length
            //     exceeds the fixed header plus checksum, or `None` when no payload remains.
            // Why:
            //     A header shorter or equal to its own overhead carries no AAC payload and is not a valid packet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return bytes > ADTS_PREFIX + crc ? bytes : undefined;
            // ```
            return (bytes > ADTS_PREFIX + crc).then_some(bytes);
        }
        // What:
        //     `Self::parse(prefix)?` runs the full header parser for Layer I/II candidates,
        //     returning `None` early when the header is invalid.
        // Why:
        //     Layer headers have no fixed-field fast path here,
        //     so validation and compatibility use the ordinary parser.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = Header.parse(prefix);
        // if (!next) return undefined;
        // ```
        let next = Self::parse(prefix)?;
        // What:
        //     `self.compatible(&next).then_some(next.bytes)` returns `Some(next.bytes)` only when the parsed
        //     candidate belongs to the same stream, otherwise `None`.
        // Why:
        //     A changed layer, rate or channel count stops the buffered packet scan.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.compatible(next) ? next.bytes : undefined;
        // ```
        return self.compatible(&next).then_some(next.bytes);
    }

    /// What:
    ///     `details` builds the public `Details` from this header and the adjacent headers already buffered
    ///     when `input` is an initial read-ahead buffer.
    ///     `input: &BufReader<R>` borrows the buffered source without consuming bytes,
    ///     `length: Option<u64>` is the total byte length from the audio start when the source is complete,
    ///     `start: u64` is the absolute audio start offset for index entries,
    ///     and `index: Option<&mut Vec<u64>>` optionally records packet byte offsets.
    ///     The returned `Details` holds codec,
    ///     rate,
    ///     channels and an estimated duration.
    /// Why:
    ///     This is exact for the buffered file and an estimate,
    ///     never a decode boundary,
    ///     for longer files.
    ///     The estimate uses the ratio of total available bytes to covered bytes and rounds to whole packets,
    ///     because a raw access unit cannot contribute a fraction of a packet and EOF supplies the exact count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// details<R>(input: BufReader<R>, length: bigint | undefined, start: bigint, index?: bigint[]): Details {
    ///   let packets = 1n;
    ///   let covered = this.bytes;
    ///   let available = length ?? 0n;
    ///   while (prefix = input.buffer.subarray(covered - this.prefixLen())) {
    ///     if (!prefix.length || startsTag(prefix)) break;
    ///     const next = this.nextLength(prefix);
    ///     if (next === undefined || next > prefix.length) break;
    ///     if (index) index.push(start + BigInt(covered));
    ///     covered += BigInt(next);
    ///     packets += 1n;
    ///   }
    ///   const estimatedPackets = Math.round(Number(available) / Number(covered) * Number(packets));
    ///   return { codec, rate, channels, durationSecs: estimatedPackets * Number(this.samples()) / rate };
    /// }
    /// ```
    pub fn details<R>(
        &self,
        input: &BufReader<R>,
        length: Option<u64>,
        start: u64,
        mut index: Option<&mut Vec<u64>>,
    ) -> Details {
        // What:
        //     `(codec, rate, channels)` is taken from the stored encoding:
        //     for ADTS it copies the stored `rate` and `channels` with `Codec::Adts`;
        //     for Layer it chooses `Codec::Layer1` or `Codec::Layer2` from `header.layer`,
        //     and takes `header.sample_rate` and `header.channels() as u16`.
        // Why:
        //     These three fields are fixed for the whole stream and returned in the public details record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [codec, rate, channels] = this.encoding.kind === "Adts"
        //   ? ["Adts", this.encoding.rate, this.encoding.channels]
        //   : [this.encoding.header.layer === "I" ? "Layer1" : "Layer2", this.encoding.header.sampleRate, this.encoding.header.channels()];
        // ```
        let (codec, rate, channels) = match &self.encoding {
            // `Encoding::Adts { rate, channels, .. }` copies the stored ADTS layout fields and selects the ADTS codec.
            Encoding::Adts {
                rate,
                channels,
                ..
            } => (Codec::Adts, *rate, *channels),
            // `Encoding::Layer(header)` maps Layer I or II to its public codec and reads its rate and channel count.
            Encoding::Layer(header) => {
                // `layer` becomes `Codec::Layer1` only when `header.layer == Layer::I`, otherwise `Codec::Layer2`.
                let layer = if header.layer == Layer::I {
                    Codec::Layer1
                } else {
                    Codec::Layer2
                };
                // The tuple groups the mapped codec with the header’s rate and widened channel count.
                (layer, header.sample_rate, header.channels() as u16)
            }
        };
        // What:
        //     `packets: u64 = 1` counts the first header plus every complete compatible header found in the buffer.
        // Why:
        //     The ratio estimate multiplies the file-to-covered ratio by this observed packet count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let packets = 1n;
        // ```
        let mut packets = 1_u64;
        // What:
        //     `covered` is the byte length from the audio start through the last complete header counted,
        //     starting with this first packet’s declared length.
        //     `available` is the total bytes from the audio start when known, or zero for a held source.
        // Why:
        //     `covered` and `packets` describe the sample of the stream used to extrapolate the full duration.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let covered = this.bytes;
        // let available = length ?? 0n;
        // ```
        let mut covered = self.bytes;
        let mut available = length.unwrap_or_default();
        // What:
        //     `input.buffer().get(covered - self.prefix_len()..)` borrows the unread buffered bytes
        //     starting at the candidate next header:
        //     `covered` counts from the audio start and `prefix_len` bytes were consumed from the first header.
        //     `while let Some(prefix) = ...` loops while enough buffered bytes remain.
        // Why:
        //     The buffered scan never consumes source bytes,
        //     so playback or another reader can reread those same packets unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) {
        //   const prefix = input.buffer.subarray(covered - this.prefixLen());
        //   if (!prefix) break;
        // ```
        while let Some(prefix) = input.buffer().get(covered - self.prefix_len()..) {
            // What:
            //     An empty `prefix` means the buffer ended exactly at the last counted packet.
            // Why:
            //     No further header bytes are available to inspect.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (prefix.length === 0) break;
            // ```
            if prefix.is_empty() {
                break;
            }
            // What:
            //     `prefix.starts_with(b"TAG") || prefix.starts_with(b"APETAGEX")` detects trailing ID3v1 or APEv2 tags.
            //     When either starts, `available = covered as u64` sets the usable audio byte total to the bytes before the tag and breaks.
            // Why:
            //     Trailing tags are not audio packets and must not inflate the estimated duration.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (prefix.startsWith("TAG") || prefix.startsWith("APETAGEX")) { available = covered; break; }
            // ```
            if prefix.starts_with(b"TAG") || prefix.starts_with(b"APETAGEX") {
                available = covered as u64;
                break;
            }
            // What:
            //     `let Some(next) = self.next_length(prefix) else` asks for the candidate packet length,
            //     breaking the scan when `None` means invalid or incompatible bytes.
            // Why:
            //     The buffered sample is a contiguous run of valid packets from the same stream.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const next = this.nextLength(prefix);
            // if (next === undefined) break;
            // ```
            let Some(next) = self.next_length(prefix) else {
                break;
            };
            // What:
            //     This guard breaks when `next > prefix.len()`,
            //     meaning the complete next packet is not present in the buffered bytes.
            // Why:
            //     Counting an incomplete packet would overstate the sample’s covered bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (next > prefix.length) break;
            // ```
            if next > prefix.len() {
                break;
            }
            // What:
            //     When `index` is `Some(entries)`, `start.checked_add(covered as u64)` computes the next packet’s absolute offset
            //     and pushes it if the addition does not overflow.
            //     `if let Some(entries) = &mut index` borrows the optional index vector mutably.
            // Why:
            //     Playback uses these offsets to seed its sparse seek index from the initial buffer;
            //     File details passes `None` and records nothing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (index) index.push(start + BigInt(covered));
            // ```
            if let Some(entries) = &mut index
                && let Some(at) = start.checked_add(covered as u64)
            {
                entries.push(at);
            }
            // What:
            //     `covered += next` advances the covered byte count by the next packet’s length,
            //     and `packets += 1` counts that packet.
            // Why:
            //     The next loop iteration looks for the header after this packet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // covered += next;
            // packets += 1;
            // ```
            covered += next;
            packets += 1;
        }
        // What:
        //     `estimated_packets` multiplies the ratio `available / covered` by the observed `packets`,
        //     converting all three to `f64` with `as f64` and rounding with `.round()`.
        // Why:
        //     A raw access unit cannot contribute a fraction of a packet,
        //     and this estimate never truncates playback because EOF supplies the exact count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const estimatedPackets = Math.round(available / covered * packets);
        // ```
        let estimated_packets = (available as f64 / covered as f64 * packets as f64).round();
        // What:
        //     `duration_secs` multiplies the estimated packet count by `self.samples() as f64`
        //     and divides by the widened sample rate `f64::from(rate)`.
        // Why:
        //     This gives seconds of audio for the buffered sample estimate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const durationSecs = estimatedPackets * Number(this.samples()) / rate;
        // ```
        let duration_secs = estimated_packets * self.samples() as f64 / f64::from(rate);
        // What:
        //     `Details { codec, channels, rate, duration_secs }` assembles the returned metadata record.
        // Why:
        //     File details and playback both need the same public field values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { codec, channels, rate, durationSecs };
        // ```
        return Details {
            codec,
            channels,
            rate,
            duration_secs,
        };
    }
}

/// What:
///     The `tests` module holds this file’s buffered ADTS header scan check in a sidecar file.
/// Why:
///     Tests stay beside the code without counting toward this file’s code line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./elementary_packet_tests.ts";
/// ```
#[cfg(test)]
#[path = "elementary_packet_tests.rs"]
mod tests;
