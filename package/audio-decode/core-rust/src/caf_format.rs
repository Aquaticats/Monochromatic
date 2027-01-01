// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Interpret the Core Audio Format audio description and choose the sample decoder.
//!     A CAF `desc` chunk is a thirty-two-byte record:
//!     a sample rate,
//!     a four-byte format tag,
//!     flags,
//!     bytes per packet,
//!     frames per packet,
//!     channels and bits per sample,
//!     all big-endian.
//!     Compressed descriptions also need a magic cookie.
//! Why:
//!     Both players open CAF files holding PCM,
//!     G.711,
//!     IMA ADPCM,
//!     FLAC,
//!     ALAC and AAC,
//!     and this file turns the description into either a reported `Details` or a live decoder.
//!     The port follows FFmpeg n9.1 `libavformat/cafdec.c` `read_desc_chunk` and `read_kuki_chunk`,
//!     copyright 2007 Justin Ruggles and 2009 Peter Ross.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Format {
//!   static read(description: Uint8Array): Format;
//!   details(cookie: Uint8Array, firstFrame: Uint8Array, total: number): Details;
//!   open(cookie: Uint8Array, details: Details): Decoder;
//! }
//! ```

/// What:
///     `Details` is the public stream description the parent `caf` module defines,
///     and `invalid` builds its invalid-data error.
/// Why:
///     The format builds the details record and reports bad descriptions with the module's error shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Details, invalid } from './caf.ts';
/// ```
use super::{
    Details,
    invalid,
};
/// What:
///     `aac` is the AAC-LC and HE-AAC decoder module,
///     `alac` the Apple Lossless decoder,
///     `mp4` the shared AAC configuration parser (`aac_descriptor`),
///     `pcm` the shared PCM and G.711 converters,
///     and `wave` the QuickTime IMA block decoder.
/// Why:
///     The existing sample converters and packet decoders are reused across containers,
///     so a CAF packet sounds the same as the identical PCM,
///     ALAC or AAC in another file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aac, alac, mp4, pcm, wave } from './index.ts';
/// ```
use crate::{
    aac,
    alac,
    mp4,
    pcm,
    wave,
};
/// What:
///     `std::io` is Rust's standard input and output module,
///     used through `io::Result`.
/// Why:
///     Parsing a description and opening a decoder return `io::Result` so callers propagate with `?`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: throw an Error.
/// ```
use std::io;

/// What:
///     `Format` holds the fixed-width records of Apple's `AudioStreamBasicDescription`,
///     excluding its unused final reserved word.
///     Its fields are the description words in the order the file stores them.
/// Why:
///     Every validation and decoder choice reads these fields,
///     and keeping the raw words alongside the tag lets each check match the standard's layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Format = { rate: number; channels: number; frames: number; bytes: number; tag: Uint8Array; flags: number; bits: number };
/// ```
pub(super) struct Format {
    /// What:
    ///     `rate: u32` is the sample rate in frames per second,
    ///     read from the description's 64-bit float and checked to fit `u32`.
    ///     `u32` matches the player's rate fields (its siblings `u16` and `u64` are narrower or wider).
    /// Why:
    ///     Seeking and duration arithmetic divide and multiply by this rate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rate: number;
    /// ```
    pub rate: u32,
    /// What:
    ///     `channels: u16` is the number of interleaved samples per frame.
    ///     `u16` matches the description's channel field's usable range (its siblings `u8` and `u32` are narrower or wider).
    /// Why:
    ///     The frame width and the codec open checks use the channel count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels: number;
    /// ```
    pub channels: u16,
    /// What:
    ///     `frames: u32` is the number of audio frames in one packet.
    ///     `u32` matches the four-byte description field.
    /// Why:
    ///     Fixed-packet codecs index and size reads by this count,
    ///     and zero means the packet table lists each packet's frames.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// frames: number;
    /// ```
    pub frames: u32,
    /// What:
    ///     `bytes: u32` is the number of stored bytes in one packet.
    ///     `u32` matches the four-byte description field.
    /// Why:
    ///     A nonzero value means fixed-size packets,
    ///     and zero means the packet table stores each packet's length.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bytes: number;
    /// ```
    pub bytes: u32,
    /// What:
    ///     `tag: [u8; 4]` is the four-byte format identifier from the description.
    ///     A fixed-size array holds the four letters inline (its siblings `&[u8]` and `Vec<u8>` borrow or grow).
    /// Why:
    ///     The tag selects the codec and its allowed packet layout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tag: Uint8Array;
    /// ```
    pub tag: [u8; 4],
    /// What:
    ///     `flags: u32` holds the description's format flags:
    ///     bit 0 marks floating-point samples and bit 1 marks little-endian samples.
    /// Why:
    ///     The two low bits decide the sample representation and byte order for linear PCM.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// flags: number;
    /// ```
    flags: u32,
    /// What:
    ///     `bits: u32` is the number of bits per sample in the description.
    /// Why:
    ///     PCM layouts are checked against it and file details reports it as the stored precision.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bits: number;
    /// ```
    bits: u32,
}

/// What:
///     `Decoder` is the one sample decoder selected for a recording.
///     Exactly one representation is active for a recording.
/// Why:
///     Playback decodes each packet without re-checking the description,
///     and the boxed codecs keep their transform history between packets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Decoder = { kind: 'Pcm'; little: boolean; float: boolean; bits: number } | { kind: 'Ima' } | { kind: 'ALaw' } | { kind: 'MuLaw' } | { kind: 'Flac'; depth: number; rate: number } | { kind: 'Alac'; decoder: AlacDecoder } | { kind: 'Aac'; decoder: AacDecoder };
/// ```
pub(super) enum Decoder {
    /// What:
    ///     `Pcm { little, float, bits }` decodes uncompressed integer or float samples,
    ///     with the byte order in `little` and the sample width in `bits`.
    /// Why:
    ///     Linear PCM needs only its byte order and width to convert each block.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Pcm'; little: boolean; float: boolean; bits: number }
    /// ```
    Pcm {
        /// Whether the stored bytes are little-endian.
        little: bool,
        /// Whether the stored samples are IEEE floating point.
        float: bool,
        /// The stored bits per sample.
        bits: u32,
    },
    /// What:
    ///     `Ima` decodes QuickTime IMA ADPCM blocks through the shared WAVE decoder.
    /// Why:
    ///     A CAF `ima4` packet uses the same big-endian preamble and nibble order as QuickTime.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Ima' }
    /// ```
    Ima,
    /// What:
    ///     `ALaw` decodes G.711 A-law bytes through the shared table.
    /// Why:
    ///     A-law has a single fixed representation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'ALaw' }
    /// ```
    ALaw,
    /// What:
    ///     `MuLaw` decodes G.711 mu-law bytes through the shared table.
    /// Why:
    ///     Mu-law has a single fixed representation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'MuLaw' }
    /// ```
    MuLaw,
    /// What:
    ///     `Flac { depth, rate }` decodes FLAC frames with the checked bit depth and sample rate.
    /// Why:
    ///     Each FLAC packet is a frame whose header must agree with these values.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Flac'; depth: number; rate: number }
    /// ```
    Flac {
        /// The FLAC sample bit depth reported by the stream.
        depth: u8,
        /// The stream sample rate the frame header must agree with.
        rate: u32,
    },
    /// What:
    ///     `Alac(Box<alac::Decoder>)` decodes Apple Lossless packets.
    ///     `Box<T>` is an owning pointer to a heap value (its siblings `Rc<T>` and `Arc<T>` share ownership);
    ///     it keeps this enum small and owns the decoder's history for one stream.
    /// Why:
    ///     The ALAC decoder is large and stateful,
    ///     so it lives behind a box.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Alac'; decoder: AlacDecoder }
    /// ```
    Alac(
        /// The boxed ALAC decoder that keeps its predictor scratch planes.
        Box<alac::Decoder>,
    ),
    /// What:
    ///     `Aac(Box<aac::Decoder>)` decodes AAC-LC and HE-AAC packets.
    ///     The `Box` keeps the enum small and owns the transform history.
    /// Why:
    ///     The AAC decoder keeps overlap and spectral history between packets.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Aac'; decoder: AacDecoder }
    /// ```
    Aac(
        /// The boxed AAC decoder that keeps overlap and spectral history.
        Box<aac::Decoder>,
    ),
}

/// What:
///     `word` reads one big-endian 32-bit word at a byte index in a description slice.
///     `data: &[u8]` borrows the bytes and `index: usize` is the byte offset.
///     `usize` is the memory-sized unsigned integer that indexes slices;
///     its siblings `u32` and `u8` would need casts.
/// Why:
///     The CAF descriptor words are big-endian even for little-endian sample data,
///     and reading each word by name keeps the layout offsets readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function word(data: Uint8Array, index: number): number {
///   return new DataView(data.buffer, data.byteOffset).getUint32(index, false);
/// }
/// ```
fn word(
    data: &[u8],
    index: usize,
) -> u32 {
    // What:
    //     `u32::from_be_bytes(data[index..index + 4].try_into().expect("fixed description field"))`
    //     takes the four bytes at `index`,
    //     converts the slice into a four-byte array with `try_into`,
    //     and reads them big-endian.
    //     `index..index + 4` is a half-open slice range,
    //     `.try_into()` converts into the fixed array type,
    //     and `.expect(...)` states the caller passed a fixed description with four bytes there.
    // Why:
    //     Every fixed CAF word is four big-endian bytes at a known offset.
    return u32::from_be_bytes(
        data[index..index + 4]
            .try_into()
            .expect("fixed description field"),
    );
}

/// What:
///     The `impl Format` block holds description parsing,
///     the details report and decoder construction.
/// Why:
///     All three read the same description fields,
///     so they live next to the type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Format
/// ```
impl Format {
    /// What:
    ///     `read` parses the thirty-two-byte audio description from the `desc` chunk payload
    ///     and validates its channel count and sample clock before they are used as divisors.
    ///     `data: &[u8; 32]` borrows exactly the thirty-two description bytes.
    /// Why:
    ///     The description's words decide packet sizes and sample conversion,
    ///     so each supported format tag has its allowed layout checked here.
    ///
    /// # Errors
    /// Returns invalid-data errors for a zero or non-integer rate,
    /// a zero or oversized channel count or an unsupported packet layout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static read(data: Uint8Array): Format {
    ///   // read rate, channels and words, then validate per tag
    /// }
    /// ```
    pub fn read(data: &[u8; 32]) -> io::Result<Self> {
        // What:
        //     `f64::from_be_bytes(*data.first_chunk().expect("sample rate"))` reads the first eight bytes
        //     as a big-endian double-precision sample rate.
        //     `first_chunk()` gives the first eight bytes and `*` copies the array out of the borrow.
        // Why:
        //     CAF stores the sample rate as a 64-bit float even though the player uses whole hertz.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rate = new DataView(data.buffer).getFloat64(0, false);
        // ```
        let rate = f64::from_be_bytes(*data.first_chunk().expect("sample rate"));
        // What:
        //     `match u16::try_from(word(data, 24))` narrows the 32-bit channel word to `u16`,
        //     returning the channel count or the invalid-data error when it does not fit.
        // Why:
        //     The player's channel counts are 16-bit,
        //     and a wider count must be refused rather than truncated.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const channels = word(data, 24);
        // if (channels > 0xffff) throw invalid("CAF channel count overflow");
        // ```
        let channels = match u16::try_from(word(data, 24)) {
            Ok(channels) => channels,
            Err(_) => return Err(invalid("CAF channel count overflow")),
        };
        // What:
        //     The condition accepts only a positive whole rate that fits `u32` and a nonzero channel count.
        //     `rate <= 0.0` rejects zero and negatives,
        //     `rate != f64::from(rate as u32)` rejects fractions and values that overflow `u32`,
        //     and `channels == 0` rejects an empty frame.
        // Why:
        //     The rate and channel count are divisors and buffer strides later,
        //     so they must be positive whole numbers now.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (rate <= 0 || rate !== Math.trunc(rate) || rate > 0xffffffff || channels === 0) throw invalid("invalid CAF audio clock or channel count");
        // ```
        if rate <= 0.0 || rate != f64::from(rate as u32) || channels == 0 {
            return Err(invalid("invalid CAF audio clock or channel count"));
        }
        // What:
        //     `let format = Self { ... };` builds the description record from the remaining words.
        //     `rate: rate as u32` narrows the checked rate,
        //     `data[8..12].try_into().expect("codec tag")` copies the four format tag bytes,
        //     and `word(data, 12/16/20/28)` read flags,
        //     bytes per packet,
        //     frames per packet and bits per sample.
        // Why:
        //     Every validation arm below reads these fields by name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const format = { rate: Math.trunc(rate), channels, tag: data.subarray(8, 12), flags: word(data, 12), bytes: word(data, 16), frames: word(data, 20), bits: word(data, 28) };
        // ```
        let format = Self {
            rate: rate as u32,
            channels,
            tag: data[8..12].try_into().expect("codec tag"),
            flags: word(data, 12),
            bytes: word(data, 16),
            frames: word(data, 20),
            bits: word(data, 28),
        };
        // Widen the channel count to 32 bits for the packet-width checks.
        let width = u32::from(channels);
        // What:
        //     `let valid = match &format.tag { ... };` checks the layout allowed for this format tag.
        //     Each arm tests the packet geometry and flags the tag allows:
        //     `lpcm` one frame per packet with valid flags,
        //     matching bit depth,
        //     frame width and a bounded PCM packet,
        //     `alaw`/`ulaw` one frame per packet of one byte per channel,
        //     `flac` variable packets with at most eight channels,
        //     `ima4` 64-frame packets of 34 bytes per channel for mono or stereo,
        //     and `alac`/`aac ` fixed frames with variable bytes.
        //     `&format.tag` borrows the tag for byte-string matching,
        //     `matches!` tests alternatives,
        //     `& !3 == 0` requires the two low flag bits only (no unknown flags),
        //     and the multiplications are widened to `u64` against the shared packet allowance.
        // Why:
        //     A supported tag with an impossible packet geometry would later divide by zero or read the wrong byte count,
        //     so each layout is accepted only when every field agrees.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const valid = tag === 'lpcm' ? ... : tag === 'alaw' || tag === 'ulaw' ? ... : ...;
        // ```
        let valid = match &format.tag {
            // Linear PCM: one frame per packet, little-endian and float flags, matching width and bits.
            b"lpcm" => {
                format.frames == 1
                    && format.flags & !3 == 0
                    && (if format.flags & 1 == 0 {
                        matches!(format.bits, 16 | 24 | 32)
                    } else {
                        matches!(format.bits, 32 | 64)
                    })
                    && format.bytes == width * (format.bits / 8)
                    && u64::from(format.bytes) * u64::from(pcm::PACKET_FRAMES)
                        <= crate::mp4_playback::PACKET_LIMIT as u64
            }
            // G.711 laws: one frame per packet and one stored byte per channel.
            b"alaw" | b"ulaw" => {
                format.frames == 1
                    && format.bytes == width
                    && matches!(format.bits, 0 | 8)
                    && u64::from(width) * u64::from(pcm::PACKET_FRAMES)
                        <= crate::mp4_playback::PACKET_LIMIT as u64
            }
            // FLAC: variable packet sizes and at most eight channels.
            b"flac" => format.bytes == 0 && channels <= 8,
            // QuickTime IMA: 64 frames per 34-byte block per channel for mono or stereo.
            b"ima4" => channels <= 2 && format.frames == 64 && format.bytes == 34 * width,
            // ALAC and AAC: fixed frame count with per-packet byte lengths in the table.
            b"alac" | b"aac " => format.frames != 0 && format.bytes == 0,
            // Every other tag needs a decoder this reader does not have.
            _ => false,
        };
        // Reject a description whose layout failed its tag's checks.
        if !valid {
            return Err(invalid("unsupported CAF packet layout"));
        }
        // What:
        //     `Ok(format)` wraps the checked description as the success value.
        // Why:
        //     Every field a later read needs is now known to be consistent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return format;
        // ```
        return Ok(format);
    }

    /// What:
    ///     `block` returns the number of audio frames in one playback packet.
    /// Why:
    ///     The previous player groups uncompressed sample frames into identical PCM packets of 1152 frames,
    ///     so a one-frame description reports that shared packet size while every fixed multi-frame description reports its own frame count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// block(): number { return this.frames === 1 ? PACKET_FRAMES : this.frames; }
    /// ```
    pub fn block(&self) -> u32 {
        // What:
        //     `if self.frames == 1 { pcm::PACKET_FRAMES } else { self.frames }` picks the playback packet frame count.
        //     An `if`/`else` expression yields its arm's value as the return.
        // Why:
        //     One-frame formats are grouped, while a multi-frame codec keeps its own packet size.
        return if self.frames == 1 {
            pcm::PACKET_FRAMES
        } else {
            self.frames
        };
    }

    /// What:
    ///     `details` builds the stream description for file details without creating an audio decoder,
    ///     transform history or packet sizes.
    ///     `cookie` is the optional magic cookie bytes,
    ///     `first_frame` the first FLAC frame header bytes when there is no cookie,
    ///     and `total` the audible frame count.
    /// Why:
    ///     File details must report codec,
    ///     rate,
    ///     channels and duration without allocating playback state,
    ///     and FLAC without a cookie and ALAC keep some fields in their bytes.
    ///
    /// # Errors
    /// Returns invalid-data errors for a malformed cookie or a FLAC header disagreeing with the description.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// details(cookie: Uint8Array, firstFrame: Uint8Array, total: number): Details {
    ///   // select codec name and precision, validating FLAC/ALAC cookies
    /// }
    /// ```
    pub fn details(
        &self,
        cookie: &[u8],
        first_frame: &[u8],
        total: u64,
    ) -> io::Result<Details> {
        // What:
        //     `let (codec, precision) = match &self.tag { ... };` picks the codec name and stored precision.
        //     `Option<u32>` is Rust's `u32 | undefined`:
        //     `Some(self.bits)` reports a precision and `None` reports that the codec has none (AAC).
        //     Most arms need no cookie,
        //     while `flac` and `alac` parse their configuration bytes and can fail.
        // Why:
        //     The codec name and precision come from the format tag,
        //     and the two compressed formats keep their precision in the cookie.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let codec: string, precision: number | undefined;
        // // switch on tag, parsing FLAC and ALAC configuration
        // ```
        let (codec, precision) = match &self.tag {
            // Linear PCM reports its stored bit depth.
            b"lpcm" => ("PCM", Some(self.bits)),
            // G.711 laws store eight-bit codes.
            b"alaw" => ("A-law", Some(8)),
            b"ulaw" => ("µ-law", Some(8)),
            // IMA ADPCM stores four-bit codes.
            b"ima4" => ("IMA ADPCM", Some(4)),
            // AAC has no fixed linear precision.
            b"aac " => ("AAC", None),
            // FLAC keeps its precision in its cookie or, when absent, in the first frame header.
            b"flac" => {
                // What:
                //     `let fallback = if cookie.is_empty() { 0 } else { ... };` finds the FLAC bit depth.
                //     Apple's FLAC cookie starts with a version byte,
                //     the `dfLa` type,
                //     a STREAMINFO block and the thirty-four-byte STREAMINFO body;
                //     the checks require that fixed shape and matching rate and channels.
                //     `cookie.is_empty()` tests for a missing cookie,
                //     `&cookie[4..8] != b"dfLa"` compares its type,
                //     `word(cookie, 12) & 0x7fff_ffff != 34` checks the STREAMINFO length with the last-metadata flag masked off,
                //     and `StreamInfo::read(&cookie[16..50])?` parses the block.
                //     A missing cookie falls back to zero,
                //     meaning the first frame header must supply the depth.
                // Why:
                //     FFmpeg can omit the cookie when the frame itself supplies an explicit bit depth.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const fallback = cookie.length === 0 ? 0 : readStreamInfo(cookie);
                // ```
                let fallback = if cookie.is_empty() {
                    0
                } else {
                    if cookie.len() < 50
                        || cookie[0] != 0
                        || &cookie[4..8] != b"dfLa"
                        || cookie[8] != 0
                        || word(cookie, 12) & 0x7fff_ffff != 34
                    {
                        return Err(invalid("invalid CAF FLAC configuration"));
                    }
                    // Parse the STREAMINFO body and require its rate and channels to match the description.
                    let info = crate::flac::StreamInfo::read(&cookie[16..50])?;
                    if info.sample_rate != self.rate || info.channels != self.channels {
                        return Err(invalid("CAF FLAC STREAMINFO differs from its description"));
                    }
                    // Use the STREAMINFO bit depth as the fallback.
                    info.bits_per_sample
                };
                // What:
                //     `let header = crate::flac::frame_header(first_frame, fallback)?;` reads the first frame header.
                //     `?` returns a header error early,
                //     and the header carries the frame's channels,
                //     sample rate and bit depth.
                // Why:
                //     The frame header must agree with the description,
                //     and supplies the depth when no cookie was present.
                let header = crate::flac::frame_header(first_frame, fallback)?;
                // What:
                //     The condition rejects a frame with different channels,
                //     or with an explicit sample rate different from the description.
                //     `!matches!(header.sample_rate, 0) && header.sample_rate != self.rate`
                //     treats a zero header rate as "not stated" and compares any other value.
                // Why:
                //     A CAF FLAC stream must describe one consistent layout.
                if u16::from(header.channels) != self.channels
                    || !matches!(header.sample_rate, 0) && header.sample_rate != self.rate
                {
                    return Err(invalid("CAF FLAC frame has a different layout"));
                }
                // Report the codec name and the header's bit depth.
                ("FLAC", Some(u32::from(header.bits_per_sample)))
            }
            // ALAC keeps its bit depth inside the cookie.
            b"alac" => {
                // What:
                //     `let config = if cookie.get(4..8) == Some(b"frma") { 24 } else if ... { 12 } else { 0 };`
                //     finds where the ALAC configuration starts inside the cookie.
                //     The legacy cookie adds a twelve-byte `frma` atom and an `alac` full atom (24 bytes total before the configuration);
                //     an `alac` atom alone puts it at byte 12;
                //     a raw configuration starts at zero.
                //     `cookie.get(4..8)` returns `Some(slice)` only when those bytes exist.
                // Why:
                //     MP4,
                //     CAF and legacy Apple files wrap the same configuration differently.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const config = equalsBytes(cookie, 4, 8, 'frma') ? 24 : equalsBytes(cookie, 4, 8, 'alac') ? 12 : 0;
                // ```
                let config = if cookie.get(4..8) == Some(b"frma") {
                    24
                } else if cookie.get(4..8) == Some(b"alac") {
                    12
                } else {
                    0
                };
                // What:
                //     `let Some(&depth) = cookie.get(config + 5) else { ... };` reads the bit depth byte
                //     at offset five in the configuration,
                //     returning an invalid-data error when the cookie is too short.
                //     `cookie.get(...)` returns `Some(&u8)` when the byte exists and `None` otherwise.
                // Why:
                //     The depth byte's presence also guarantees the frame-length word below is inside the cookie.
                let Some(&depth) = cookie.get(config + 5) else {
                    return Err(invalid("missing CAF ALAC depth"));
                };
                // What:
                //     `if word(cookie, config) != self.frames` checks that the cookie's frame length matches the description's.
                //     `word` reads the four big-endian bytes at the configuration start.
                // Why:
                //     The cookie and the description must agree on the packet's frame count.
                if word(cookie, config) != self.frames {
                    return Err(invalid("CAF ALAC frame length mismatch"));
                }
                // Report the codec name and the cookie's bit depth.
                ("ALAC", Some(u32::from(depth)))
            }
            // Any other tag is unsupported (already rejected by `read`).
            _ => return Err(invalid("unsupported CAF codec")),
        };
        // What:
        //     `Ok(Details { ... })` wraps the reported stream details.
        //     `is_float: self.tag == *b"lpcm" && self.flags & 1 != 0` marks floating-point linear PCM;
        //     `duration_secs: total as f64 / f64::from(self.rate)` converts the audible frames to seconds.
        // Why:
        //     File details and playback both read the same reported fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { codec, rate: this.rate, channels: this.channels, bitsPerSample: precision, isFloat: isLpcm && (flags & 1) !== 0, durationSecs: total / this.rate };
        // ```
        return Ok(Details {
            codec,
            rate: self.rate,
            channels: self.channels,
            bits_per_sample: precision,
            is_float: self.tag == *b"lpcm" && self.flags & 1 != 0,
            duration_secs: total as f64 / f64::from(self.rate),
        });
    }

    /// What:
    ///     `open` constructs only the decoder the description selected for playback.
    ///     `cookie` is the magic cookie bytes and `details` the already reported stream details.
    /// Why:
    ///     Opening a decoder is separate from reporting details,
    ///     so file details never allocates decoders and playback builds exactly one.
    ///
    /// # Errors
    /// Returns errors from the codec open functions or when the codec's configuration disagrees with the description.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// open(cookie: Uint8Array, details: Details): Decoder {
    ///   // pick the decoder for the tag and check its rate and channels
    /// }
    /// ```
    pub fn open(
        &self,
        cookie: &[u8],
        details: &Details,
    ) -> io::Result<Decoder> {
        // What:
        //     `match &self.tag { ... }` builds the decoder for the format tag.
        //     The PCM arm records the little-endian and float flag bits,
        //     G.711 and IMA need no configuration,
        //     FLAC takes its checked depth and the stream rate,
        //     and ALAC and AAC open their configured decoders and check them against the description.
        //     `alac.rate() != self.rate || alac.channels() != self.channels` and the AAC rate,
        //     channel and frame checks reject a configuration that disagrees with the stream.
        //     `Box::new(...)` puts each stateful decoder on the heap,
        //     and `mp4::aac_descriptor(cookie)?` parses the AAC configuration.
        // Why:
        //     Each codec has its own configuration source and checks,
        //     and playback needs the right decoder for one consistent stream.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (tag) {
        //   case 'lpcm': return { kind: 'Pcm', little: (flags & 2) !== 0, float: (flags & 1) !== 0, bits };
        //   // ...
        // }
        // ```
        return match &self.tag {
            // Linear PCM carries its byte order and float flag in the description flags.
            b"lpcm" => Ok(Decoder::Pcm {
                little: self.flags & 2 != 0,
                float: self.flags & 1 != 0,
                bits: self.bits,
            }),
            // G.711 laws and IMA need no cookie.
            b"alaw" => Ok(Decoder::ALaw),
            b"ulaw" => Ok(Decoder::MuLaw),
            b"ima4" => Ok(Decoder::Ima),
            // FLAC uses the checked depth and the stream rate.
            b"flac" => Ok(Decoder::Flac {
                depth: details.bits_per_sample.expect("checked FLAC depth") as u8,
                rate: self.rate,
            }),
            // ALAC opens from its cookie and must agree with the stream rate and channels.
            b"alac" => {
                // What:
                //     `let alac = alac::Decoder::open(cookie)?;` opens the ALAC decoder from the cookie.
                //     `?` returns its error early,
                //     and the checks below ensure the cookie and the CAF description agree.
                // Why:
                //     Two different streams behind one decoder would play at the wrong rate or channel count.
                let alac = alac::Decoder::open(cookie)?;
                if alac.rate() != self.rate || alac.channels() != self.channels {
                    return Err(invalid("CAF ALAC cookie disagrees with the stream"));
                }
                // What:
                //     `Ok(Decoder::Alac(Box::new(alac)))` wraps the boxed ALAC decoder as the chosen decoder.
                // Why:
                //     The box keeps the `Decoder` enum small and owns the decoder's state.
                Ok(Decoder::Alac(Box::new(alac)))
            }
            // AAC opens from its configuration and must agree with the rate, channels and frame count.
            b"aac " => {
                // What:
                //     `let Some(config) = mp4::aac_descriptor(cookie)? else { ... };` parses the AAC configuration from the cookie.
                //     `?` returns a parse error,
                //     and a missing configuration returns an invalid-data error.
                // Why:
                //     AAC needs its AudioSpecificConfig to size transforms and reconstruct HE-AAC.
                let Some(config) = mp4::aac_descriptor(cookie)? else {
                    return Err(invalid("missing CAF AAC configuration"));
                };
                // Open the AAC decoder from the configuration.
                let decoder = aac::Decoder::open(config)?;
                // Reject a configuration whose rate, channels or packet frames differ from the description.
                if decoder.rate() != self.rate
                    || decoder.channels() != self.channels
                    || decoder.packet_frames() != self.frames
                {
                    return Err(invalid("CAF AAC configuration disagrees with the stream"));
                }
                // Wrap the boxed AAC decoder as the chosen decoder.
                Ok(Decoder::Aac(Box::new(decoder)))
            }
            // Any other tag is unsupported (already rejected by `read`).
            _ => Err(invalid("unsupported CAF codec")),
        };
    }
}

/// What:
///     The `impl Decoder` block holds decoding one packet with the selected decoder.
/// Why:
///     Playback calls `decode` once per packet without knowing which codec runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Decoder
/// ```
impl Decoder {
    /// What:
    ///     `decode` decodes one complete compressed packet or a bounded set of PCM sample frames.
    ///     `data: &[u8]` borrows the packet bytes and `channels: u16` is the stream's channel count
    ///     (needed to check FLAC frame headers).
    /// Why:
    ///     All codecs return interleaved floats from one call,
    ///     and the channel count lets the FLAC path refuse a frame whose layout changed mid-stream.
    ///
    /// # Errors
    /// Returns invalid-data errors for a FLAC frame whose layout changed and the selected codec's decoding errors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decode(data: Uint8Array, channels: number): Float32Array {
    ///   switch (this.kind) { ... }
    /// }
    /// ```
    pub fn decode(
        &mut self,
        data: &[u8],
        channels: u16,
    ) -> io::Result<Vec<f32>> {
        // What:
        //     `match self { ... }` decodes with the active codec.
        //     G.711 and IMA use the shared tables and block decoder,
        //     FLAC re-checks its frame header's channels and rate before decoding,
        //     ALAC and AAC call their stateful decoders,
        //     and linear PCM matches the float flag, bit depth and byte order together
        //     to select the matching converter.
        //     The tuple pattern `(*float, *bits, *little)` copies the three fields out of the borrow,
        //     and `_` rejects any combination the description check did not allow.
        // Why:
        //     Playback needs one decode call per packet regardless of codec,
        //     and PCM's ten layouts each have a fixed converter.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (this.kind) {
        //   case 'ALaw': return pcm.alaw(data);
        //   // ...
        // }
        // ```
        return match self {
            // Expand G.711 through the shared tables.
            Self::ALaw => Ok(pcm::alaw(data)),
            Self::MuLaw => Ok(pcm::mulaw(data)),
            // FLAC: verify the frame header still matches the stream, then decode the frame.
            Self::Flac {
                depth,
                rate,
            } => {
                // What:
                //     `let header = crate::flac::frame_header(data, *depth)?;` reads the frame header.
                //     `*depth` copies the depth field out of the `&mut` borrow,
                //     and `?` returns a header error early.
                // Why:
                //     Each FLAC packet is a complete frame whose header states its layout.
                let header = crate::flac::frame_header(data, *depth)?;
                // What:
                //     The condition rejects a frame whose channel count or explicit rate differs from the stream.
                //     `*rate` copies the stream's rate out of the borrow.
                // Why:
                //     A frame with another layout would decode to the wrong speaker order or pitch.
                if u16::from(header.channels) != channels
                    || (header.sample_rate != 0 && header.sample_rate != *rate)
                {
                    return Err(invalid("CAF FLAC format changed between packets"));
                }
                // Decode the frame to interleaved floats.
                crate::flac::decode_frame(data, *depth)
            }
            // QuickTime IMA uses the shared WAVE block decoder.
            Self::Ima => wave::quicktime(data, channels),
            // ALAC and AAC call their decoder modules.
            Self::Alac(decoder) => decoder.decode(data),
            Self::Aac(decoder) => decoder.decode(data, 0, 0),
            // Linear PCM selects the converter for its float flag, bit depth and byte order.
            Self::Pcm {
                little,
                float,
                bits,
            } => match (*float, *bits, *little) {
                (false, 16, false) => Ok(pcm::signed16(data, -1, i16::from_be_bytes)),
                (false, 16, true) => Ok(pcm::signed16(data, -1, i16::from_le_bytes)),
                (false, 24, false) => Ok(pcm::integers(data, -1, signed24_big)),
                (false, 24, true) => Ok(pcm::integers(data, -1, signed24_little)),
                (false, 32, false) => Ok(pcm::integers(data, -1, signed32_big)),
                (false, 32, true) => Ok(pcm::integers(data, -1, signed32_little)),
                (true, 32, false) => pcm::floats(data, f32::from_be_bytes),
                (true, 32, true) => pcm::floats(data, f32::from_le_bytes),
                (true, 64, false) => pcm::floats(data, float64_big),
                (true, 64, true) => pcm::floats(data, float64_little),
                // A combination the description check did not allow cannot be decoded.
                _ => Err(invalid("invalid CAF sample representation")),
            },
        };
    }
}

/// What:
///     `signed24_big` reads one three-byte big-endian integer and sign-extends it by its high byte.
/// Why:
///     `pcm::integers` takes a named unpacking function,
///     and CAF's 24-bit big-endian layout needs this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed24Big([a, b, c]: Uint8Array): bigint {
///   return BigInt((a << 24 | b << 16 | c << 8) >> 8);
/// }
/// ```
fn signed24_big([a, b, c]: [u8; 3]) -> i64 {
    // Put the three bytes in the top of a 32-bit word, then shift right eight bits with sign extension.
    return i64::from(i32::from_be_bytes([a, b, c, 0]) >> 8);
}

/// What:
///     `signed24_little` reads one three-byte little-endian integer and sign-extends it by its high byte.
/// Why:
///     CAF stores little-endian 24-bit samples least-significant byte first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed24Little([a, b, c]: Uint8Array): bigint {
///   return BigInt((a | b << 8 | c << 16 | 0 << 24) >> 8);
/// }
/// ```
fn signed24_little([a, b, c]: [u8; 3]) -> i64 {
    // Put the three bytes in the low three bytes of a 32-bit word, shift right eight bits, and widen.
    return i64::from(i32::from_le_bytes([0, a, b, c]) >> 8);
}

/// What:
///     `signed32_big` reads one four-byte big-endian integer as signed 64-bit.
/// Why:
///     `pcm::integers` expects a named unpacking function of this shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed32Big(word: Uint8Array): bigint { return BigInt(new DataView(word.buffer).getInt32(0, false)); }
/// ```
fn signed32_big(word: [u8; 4]) -> i64 {
    // Read four bytes big-endian as signed 32-bit, then widen to signed 64-bit.
    return i64::from(i32::from_be_bytes(word));
}

/// What:
///     `signed32_little` reads one four-byte little-endian integer as signed 64-bit.
/// Why:
///     CAF stores little-endian 32-bit samples least-significant byte first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed32Little(word: Uint8Array): bigint { return BigInt(new DataView(word.buffer).getInt32(0, true)); }
/// ```
fn signed32_little(word: [u8; 4]) -> i64 {
    // Read four bytes little-endian as signed 32-bit, then widen to signed 64-bit.
    return i64::from(i32::from_le_bytes(word));
}

/// What:
///     `float64_big` reads one big-endian double-precision sample and narrows it to the player's single precision.
/// Why:
///     `pcm::floats` works in 32-bit floats,
///     and a double must lose its excess precision through this named function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function float64Big(word: Uint8Array): number { return Math.fround(new DataView(word.buffer).getFloat64(0, false)); }
/// ```
fn float64_big(word: [u8; 8]) -> f32 {
    // Read the eight bytes as a big-endian double and narrow to single precision.
    return f64::from_be_bytes(word) as f32;
}

/// What:
///     `float64_little` reads one little-endian double-precision sample and narrows it to the player's single precision.
/// Why:
///     CAF stores little-endian 64-bit floats least-significant byte first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function float64Little(word: Uint8Array): number { return Math.fround(new DataView(word.buffer).getFloat64(0, true)); }
/// ```
fn float64_little(word: [u8; 8]) -> f32 {
    // Read the eight bytes as a little-endian double and narrow to single precision.
    return f64::from_le_bytes(word) as f32;
}
