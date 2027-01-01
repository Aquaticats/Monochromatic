// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Interpret Matroska audio CodecPrivate records and packet lengths.
//!     The codec identifier selects Opus,
//!     ALAC,
//!     FLAC,
//!     Vorbis or AAC,
//!     and each `CodecPrivate` record initializes the matching in-process decoder.
//!     PCM is constructed by `matroska_pcm` from the codec identifier and Audio element.
//! Why:
//!     Matroska stores codec-specific initialization bytes in the TrackEntry,
//!     and the packet clock needs each format's frame count before it can assign timestamps.
//!     The Matroska codec mappings define the A_FLAC,
//!     A_AAC,
//!     A_VORBIS and A_OPUS records.
//!     The FLAC metadata offset follows FFmpeg n9.1 `libavformat/matroskadec.c` `matroska_parse_flac`,
//!     copyright 2003 to 2008 The FFmpeg Project,
//!     LGPL 2.1 or later.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Codec = { kind: 'Opus', header: OpusHeader } | /* ... */;
//! export function open(id: string, privateBytes: Uint8Array): Codec;
//! export function frames(codec: Codec, data: Uint8Array): number;
//! ```

/// What:
///     `super` names the parent `matroska` module,
///     whose `elements` module supplies
///     `invalid` (a malformed record error) and `unsupported` (a valid codec this reader declines).
/// Why:
///     Malformed private data is distinct from a valid codec requiring another reader,
///     so the player can fall back only for the latter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { invalid, unsupported } from './matroska_elements.ts';
/// ```
use super::elements::{
    invalid,
    unsupported,
};
/// What:
///     This crate's existing decoders and shared packet type:
///     `aac` for AAC and HE-AAC,
///     `flac` for FLAC stream info and frame headers,
///     `ogg::{OpusHeader, Packet}` for the Opus header and compressed packet type,
///     `opus` for the 48 kHz Opus output rate,
///     and `vorbis` for Vorbis headers and windows.
/// Why:
///     All supported formats share an existing in-process decoder,
///     so the Matroska reader only parses each record and delegates decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aac } from '../aac.ts';
/// import { flac } from '../flac.ts';
/// import { opus } from '../opus.ts';
/// import { vorbis } from '../vorbis.ts';
/// import { OpusHeader, Packet } from '../ogg.ts';
/// ```
use crate::{
    aac,
    flac,
    ogg::{
        OpusHeader,
        Packet,
    },
    opus,
    vorbis,
};
/// What:
///     `oxideav_opus` is the standalone Opus header and framing validation crate.
///     `MAX_AUDIO_PACKET_BYTES_PER_STREAM` bounds one Opus packet,
///     and `OPUS_HEAD_MIN_LEN` is the shortest valid OpusHead record.
/// Why:
///     ID bytes and packet bounds come from the same Opus parser used by Ogg,
///     so the Matroska reader agrees with the Opus decoder about valid packets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_AUDIO_PACKET_BYTES_PER_STREAM, OPUS_HEAD_MIN_LEN } from 'oxideav-opus';
/// ```
use oxideav_opus::{
    MAX_AUDIO_PACKET_BYTES_PER_STREAM,
    OPUS_HEAD_MIN_LEN,
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io::Result` is `Result` with an `io::Error` failure type.
/// Why:
///     Every header parser and packet frame check returns the same error type to the reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: the functions throw an Error.
/// ```
use std::io;

/// What:
///     `Codec` is the decoder configuration of one selected Matroska audio track.
///     A track owns exactly one decoder configuration,
///     and stateful decoders stay on the heap.
///     `Box<T>` is an owning pointer to a heap-allocated value;
///     its siblings `Rc<T>` and `Arc<T>` share ownership,
///     which a decoder must not do because its synthesis state is mutated by one track.
/// Why:
///     A Matroska file can interleave tracks in any order,
///     and no packet from a secondary track may enter the first track's synthesis overlap.
///     `Box` keeps the variant value small on the stack and gives each track its own decoder state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Codec =
///   | { kind: 'Opus'; header: OpusHeader }
///   | { kind: 'Pcm'; pcm: Pcm }
///   | { kind: 'Alac'; decoder: AlacDecoder }
///   | { kind: 'Mpeg'; decoder: Mp3PacketDecoder; step: number }
///   | { kind: 'Flac'; info: FlacStreamInfo }
///   | { kind: 'Aac'; decoder: AacDecoder }
///   | { kind: 'Vorbis'; decoder: VorbisDecoder };
/// ```
pub(super) enum Codec {
    /// The existing Opus playback path constructs the decoder from this header.
    Opus(
        /// The validated 19-byte OpusHead record,
        /// including channel count and pre-skip.
        OpusHeader,
    ),
    /// Matroska PCM stores a whole number of sample frames in each lace.
    Pcm(
        /// The fixed PCM sample layout parsed from the Audio element and codec identifier.
        super::pcm::Pcm,
    ),
    /// Apple Lossless packets carry an explicit final packet length,
    /// held in this decoder.
    Alac(
        /// The ALAC decoder owning its magic cookie and packet-length state.
        Box<crate::alac::Decoder>,
    ),
    /// MPEG layers can use several frames per Matroska packet,
    /// with this fixed granule step.
    Mpeg(
        /// The MPEG frame decoder owning its bit-reservoir state.
        Box<crate::mp3::PacketDecoder>,
        /// The fixed packet frame count (granule step) for this MPEG layer and rate.
        u32,
    ),
    /// FLAC frames include their own block length and either a block or sample number.
    Flac(
        /// The parsed FLAC STREAMINFO fields,
        /// including output rate and channel count.
        flac::StreamInfo,
    ),
    /// AAC access units have a constant number of output frames at the declared rate.
    Aac(
        /// The AAC decoder initialized from the AudioSpecificConfig bytes.
        Box<aac::Decoder>,
    ),
    /// Vorbis output depends on the current and preceding transform windows.
    Vorbis(
        /// The Vorbis decoder initialized from its three CodecPrivate header packets.
        Box<vorbis::Decoder>,
    ),
}

/// What:
///     `length` reads one Xiph-coded length from the front of `bytes`,
///     advancing the borrowed slice past its bytes and returning the decoded value.
///     `&mut &[u8]` is a mutable borrow of a borrowed byte slice:
///     the outer `&mut` lets the function move the cursor while the inner `[u8]` is the bytes it reads.
///     `usize` is used because the value is a byte count used in slice lengths;
///     its siblings `u32` and `u64` would need casts,
///     and `u16` could not hold a header size.
/// Why:
///     Xiph length coding emits a `255` for every complete group of 255 bytes and a final byte below 255,
///     and a header whose length runs past the record must be rejected before slicing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function length(cursor: { bytes: Uint8Array }): number {
///   let total = 0;
///   for (const value of cursor.bytes) {
///     cursor.bytes = cursor.bytes.subarray(1);
///     total += value;
///     if (total > cursor.bytes.length) throw invalid('Vorbis private header runs past CodecPrivate');
///     if (value !== 255) return total;
///   }
///   throw invalid('Unterminated Vorbis private header length');
/// }
/// ```
fn length(bytes: &mut &[u8]) -> io::Result<usize> {
    let mut total = 0;
    // `split_first` peels the next length byte; `None` means the record ended without a terminator.
    while let Some((&value, rest)) = bytes.split_first() {
        // Advance the caller's borrowed cursor past the byte just read.
        *bytes = rest;
        total += usize::from(value);
        if total > rest.len() {
            return Err(invalid("Vorbis private header runs past CodecPrivate"));
        }
        // Any byte below 255 ends the length.
        if value != u8::MAX {
            return Ok(total);
        }
    }
    return Err(invalid("Unterminated Vorbis private header length"));
}

/// What:
///     `open_vorbis` splits the three Vorbis header packets stored in an `A_VORBIS` CodecPrivate record
///     and constructs a Vorbis decoder from them.
///     `bytes: &[u8]` borrows the private record read from the TrackEntry.
/// Why:
///     Vorbis needs its identification,
///     comment and setup packets together before it can decode a block,
///     and a truncated record must fail as malformed input instead of reaching the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openVorbis(bytes: Uint8Array): VorbisDecoder {
///   if (bytes[0] !== 2) throw invalid('Expected three Vorbis headers in CodecPrivate');
///   // read two Xiph lengths and slice the three packets before constructing the decoder
/// }
/// ```
fn open_vorbis(bytes: &[u8]) -> io::Result<vorbis::Decoder> {
    // As with block lacing, the count byte stores one less than the number of packets.
    let [2, payload @ ..] = bytes else {
        return Err(invalid("Expected three Vorbis headers in CodecPrivate"));
    };
    let mut body = payload;
    let identification = length(&mut body)?;
    let comment = length(&mut body)?;
    // `split_at_checked` returns the first packet and the rest, or `None` if the record is too short.
    let Some((first, following)) = body.split_at_checked(identification) else {
        return Err(invalid("Truncated Vorbis identification packet"));
    };
    let Some((second, setup)) = following.split_at_checked(comment) else {
        return Err(invalid("Truncated Vorbis comment packet"));
    };
    return vorbis::Decoder::new(first, second, setup);
}

/// What:
///     `open_flac` reads the `fLaC` signature and mandatory STREAMINFO metadata block from an `A_FLAC` CodecPrivate record.
///     It returns the parsed FLAC stream info,
///     which carries the sample rate,
///     channels and bit depth.
/// Why:
///     RFC 9639 sections 7 and 8.2 require the signature and a 34-byte STREAMINFO block first;
///     later metadata blocks are optional and can be ignored here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openFlac(bytes: Uint8Array): FlacStreamInfo {
///   const signature = bytes.subarray(0, 4);
///   if (signature !== 'fLaC') throw invalid('Missing Matroska FLAC signature');
///   // check first metadata block type is STREAMINFO with length 34, parse its 34 bytes
/// }
/// ```
fn open_flac(bytes: &[u8]) -> io::Result<flac::StreamInfo> {
    // RFC 9639 sections 7 and 8.2 give the signature, block type and 34-byte size.
    let Some((signature, blocks)) = bytes.split_at_checked(b"fLaC".len()) else {
        return Err(invalid("Missing Matroska FLAC signature"));
    };
    let [kind, 0, 0, 34, metadata @ ..] = blocks else {
        return Err(invalid("Expected FLAC STREAMINFO in CodecPrivate"));
    };
    if signature != b"fLaC" || kind & 0x7f != 0 {
        return Err(invalid("Matroska FLAC does not start with STREAMINFO"));
    }
    let Some(info) = metadata.get(..34) else {
        return Err(invalid("Truncated Matroska FLAC STREAMINFO"));
    };
    return flac::StreamInfo::read(info);
}

/// What:
///     The `impl Codec` block selects a decoder and answers the clock and frame questions it needs.
/// Why:
///     Codec selection and timing both derive from the same validated header,
///     so the methods stay on `Codec` and every call site matches the same variants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // functions that take a Codec
/// ```
impl Codec {
    /// What:
    ///     `open` selects a supported codec from its Matroska identifier and CodecPrivate bytes.
    ///     `id` borrows the identifier bytes and `private` borrows the initialization record.
    /// Why:
    ///     A recognized name alone is insufficient to claim an unsupported profile;
    ///     the private record must also parse for the codec before this reader claims the track.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// open(id: string, privateBytes: Uint8Array): Codec {
    ///   switch (id) { /* parse each supported record or throw unsupported */ }
    /// }
    /// ```
    pub(super) fn open(
        id: &[u8],
        private: &[u8],
    ) -> io::Result<Self> {
        return match id {
            b"A_OPUS" if private.len() == OPUS_HEAD_MIN_LEN => {
                // `OpusHeader::parse` validates the 19-byte OpusHead record and its pre-skip.
                Ok(Self::Opus(OpusHeader::parse(private)?))
            }
            // `Box::new` moves the decoder state to the heap so the enum stays small.
            b"A_ALAC" => Ok(Self::Alac(Box::new(crate::alac::Decoder::open(private)?))),
            b"A_FLAC" => Ok(Self::Flac(open_flac(private)?)),
            b"A_VORBIS" => Ok(Self::Vorbis(Box::new(open_vorbis(private)?))),
            b"A_AAC" => {
                // A_AAC stores an AudioSpecificConfig, not an ADTS transport header.
                Ok(Self::Aac(Box::new(aac::Decoder::open(private)?)))
            }
            _ => Err(unsupported(
                "Unsupported Matroska audio codec or private data",
            )),
        };
    }

    /// What:
    ///     `rate` returns the decoded output sample rate in frames per second.
    /// Why:
    ///     The container clock converts segment ticks using the output rate,
    ///     and HE-AAC can have a different output rate from its media rate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rate(): number { /* switch on codec kind */ }
    /// ```
    pub(super) fn rate(&self) -> u32 {
        return match self {
            // Opus always outputs at 48 kHz regardless of its input clock.
            Self::Opus(_) => opus::RATE,
            Self::Pcm(pcm) => pcm.rate,
            Self::Alac(decoder) => decoder.rate(),
            Self::Mpeg(decoder, _) => decoder.rate(),
            Self::Flac(info) => info.sample_rate,
            Self::Aac(decoder) => decoder.rate(),
            Self::Vorbis(decoder) => decoder.rate(),
        };
    }

    /// What:
    ///     `channels` returns the number of interleaved samples in one output frame.
    ///     `u16` matches the player track's channel count;
    ///     its siblings `u32` and `u8` are wider or too small for surround layouts.
    /// Why:
    ///     The player mixes by channel count and a packet's sample count depends on it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels(): number { /* switch on codec kind */ }
    /// ```
    pub(super) fn channels(&self) -> u16 {
        return match self {
            Self::Opus(header) => u16::from(header.channels),
            Self::Pcm(pcm) => pcm.channels,
            Self::Alac(decoder) => decoder.channels(),
            Self::Mpeg(decoder, _) => decoder.channels(),
            Self::Flac(info) => info.channels,
            Self::Aac(decoder) => decoder.channels(),
            // `as u16` narrows the Vorbis decoder's channel count to the player's type.
            Self::Vorbis(decoder) => decoder.channels() as u16,
        };
    }

    /// What:
    ///     `quantum` is the sample spacing used to undo container tick rounding after a cluster jump.
    ///     Zero means the codec has no fixed packet spacing to snap to.
    /// Why:
    ///     A millisecond timestamp can fall between frames of a fixed-grid codec,
    ///     and this spacing lets the clock choose the nearest real frame boundary.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// quantum(): number { /* switch on codec kind */ }
    /// ```
    pub(super) fn quantum(&self) -> u32 {
        return match self {
            // Opus uses 2.5 ms frames at 48 kHz (19,200 / 400 = 48 samples).
            Self::Opus(_) => opus::RATE / 400,
            Self::Pcm(pcm) => pcm.step,
            Self::Vorbis(decoder) => decoder.frame_grid(),
            Self::Alac(decoder) => decoder.max_packet_frames(),
            // `*step` copies the fixed MPEG granule step out of the shared reference.
            Self::Mpeg(_, step) => *step,
            // Only fixed-block FLAC streams have one fixed spacing; variable blocks return 0 below.
            Self::Flac(info) if info.fixed_blocks => u32::from(info.max_block),
            Self::Aac(decoder) => decoder.packet_frames(),
            _ => 0,
        };
    }

    /// What:
    ///     `packet_limit` returns the largest compressed packet size this codec accepts.
    ///     A FLAC frame can exceed the maximum Opus packet,
    ///     so its own format's three-byte STREAMINFO frame-size field is the bound.
    /// Why:
    ///     The block reader uses this limit to reject an oversized packet
    ///     before allocating its buffer,
    ///     and a bounded value keeps memory use predictable.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// packetLimit(): number { /* switch on codec kind */ }
    /// ```
    pub(super) fn packet_limit(&self) -> usize {
        return match self {
            Self::Opus(_) => MAX_AUDIO_PACKET_BYTES_PER_STREAM,
            // A single stereo f64 packet from FFmpeg n9.1 resampling to 96 kHz
            // occupied 142,112 bytes. Use the already bounded payload budget for
            // a fully laced Matroska block. Seeking still reads only the header.
            Self::Pcm(_) => MAX_AUDIO_PACKET_BYTES_PER_STREAM * (u8::MAX as usize + 1),
            // FLAC frame size is a 24-bit field, so the largest possible frame is one less than 2^24.
            Self::Flac(_) => (1 << 24) - 1,
            // Other codecs use the seek window as their packet bound.
            _ => super::seeking::WINDOW as usize,
        };
    }

    /// What:
    ///     `frames` returns how many output frames a packet of `data` bytes contributes.
    ///     For Vorbis this initially reports the current window size,
    ///     and only the packet clock knows the previous window and computes the actual overlap.
    /// Why:
    ///     The packet clock must know each packet's length before trimming or timestamps,
    ///     and corrupt per-packet headers must fail before any samples are queued.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// frames(data: Uint8Array): number { /* switch on codec kind */ }
    /// ```
    pub(super) fn frames(
        &self,
        data: &[u8],
    ) -> io::Result<u32> {
        return match self {
            Self::Opus(_) => Packet::frames(data),
            Self::Pcm(pcm) => pcm.frames(data.len()),
            Self::Alac(decoder) => decoder.packet_frames(data),
            Self::Mpeg(decoder, _) => {
                let frames = decoder.frames(data)?;
                // `try_from` rejects a packet count above the 32-bit packet counter.
                match u32::try_from(frames) {
                    Ok(count) => Ok(count),
                    Err(_) => Err(invalid("Matroska MPEG packet exceeds frame counter")),
                }
            }
            Self::Aac(..) if data.is_empty() => Err(invalid("Empty Matroska AAC access unit")),
            Self::Aac(decoder) => Ok(decoder.packet_frames()),
            Self::Vorbis(decoder) => decoder.block_size(data),
            Self::Flac(info) => Ok(flac::frame_header(data, info.bits_per_sample)?.samples),
        };
    }

    /// What:
    ///     `packet` wraps `data` with its decoded frame count and zeroed timing fields.
    ///     `data: Vec<u8>` takes ownership of the compressed bytes;
    ///     its sibling `&[u8]` would borrow bytes that cannot outlive the read buffer.
    /// Why:
    ///     A packet keeps its original compressed bytes until the decoder consumes it,
    ///     and the clock fills the start and trim fields once it sees the packet.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// packet(data: Uint8Array): Packet {
    ///   return { data, decodedFrames: this.frames(data), startFrame: 0, trimStart: 0, trimEnd: 0 };
    /// }
    /// ```
    pub(super) fn packet(
        &self,
        data: Vec<u8>,
    ) -> io::Result<Packet> {
        let decoded_frames = self.frames(&data)?;
        return Ok(Packet {
            data,
            decoded_frames,
            start_frame: 0,
            trim_start: 0,
            trim_end: 0,
        });
    }
}
