//! What:
//!     Read one local,
//!     unencrypted MP4 AudioSampleEntry.
//!     An audio sample entry names a codec and holds its decoder configuration:
//!     ISO/IEC 14496-1 descriptors carry AAC configuration,
//!     ALAC uses the Apple magic cookie,
//!     Opus uses a `dOps` payload and FLAC uses STREAMINFO in `dfLa`;
//!     Layer III and QuickTime PCM have no separate configuration bytes.
//! Why:
//!     File details and playback both need the output rate,
//!     channels and decoder records without reading compressed packets or creating an audio decoder yet.
//!     ISO/IEC 14496-12 defines the AudioSampleEntry layout this parser bounds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Codec = 'Aac' | 'HeAac' | 'Alac' | 'Opus' | 'MpegAudio' | { kind: 'Flac'; info: StreamInfo } | { kind: 'Pcm'; layout: Pcm };
//! export class Description {
//!   static parse(bytes: Uint8Array): Description;
//! }
//! ```

/// What:
///     `super` names the parent `mp4` module.
///     It supplies the parent `Codec` and `Pcm` types together with the box helpers `child`,
///     `field`,
///     `next`,
///     `required` and `word`,
///     and the `invalid` and `unsupported` error constructors.
/// Why:
///     The sample entry is a bounded box with child atoms,
///     and a malformed descriptor or unsupported codec uses the same error kinds as every MP4 parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Pcm } from './mp4_pcm.ts';
/// import { child, field, next, required, word } from './mp4_boxes.ts';
/// import { invalid, unsupported } from './mp4.ts';
/// ```
use super::{
    Pcm,
    boxes::{
        child,
        field,
        next,
        required,
        word,
    },
    invalid,
    unsupported,
};
/// What:
///     `crate::aac` and `crate::flac` are this crate's AAC and FLAC decoders/headers.
///     `aac::Layout::parse` reads the AudioSpecificConfig and reports HE-AAC spectral band replication,
///     and `flac::StreamInfo::read` parses a 34-byte FLAC STREAMINFO block.
/// Why:
///     This file identifies a codec by parsing its existing decoder's header format
///     rather than keeping a second parser for AAC or FLAC.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aac } from '../aac.ts';
/// import { flac } from '../flac.ts';
/// ```
use crate::{
    aac,
    flac,
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result` and `io::Error`.
/// Why:
///     Parsing a truncated or unsupported description returns an error through the same channel as the track reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: the parser throws an Error.
/// ```
use std::io;

/// What:
///     `Codec` names the output codec variants this reader can identify from one audio description.
///     `#[derive(Debug, Clone, Copy, PartialEq, Eq)]` lets the codec be copied,
///     printed and compared;
///     the FLAC and PCM variants carry their parsed header or layout by value.
/// Why:
///     The track builder chooses a playback path and packet size from this enum,
///     and tests compare a parsed description's codec against an expected variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Codec =
///   | { kind: 'Aac' } | { kind: 'HeAac' } | { kind: 'Alac' } | { kind: 'Opus' } | { kind: 'MpegAudio' }
///   | { kind: 'Flac'; info: StreamInfo } | { kind: 'Pcm'; layout: Pcm };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codec {
    /// AAC-LC access units with AudioSpecificConfig bytes.
    Aac,
    /// HE-AAC (spectral band replication signalled in the AudioSpecificConfig).
    HeAac,
    /// Apple Lossless in an `alac` sample entry.
    Alac,
    /// Opus in an `Opus` sample entry with `dOps` bytes.
    Opus,
    /// MPEG Layer I,
    /// II or III in an `mp4a` entry without AudioSpecificConfig,
    /// or in `.mp3`.
    MpegAudio,
    /// FLAC in an `fLaC` sample entry;
    /// the payload is the parsed STREAMINFO record.
    Flac(
        /// Parsed FLAC STREAMINFO fields from the `dfLa` metadata block.
        flac::StreamInfo,
    ),
    /// QuickTime uncompressed PCM in `twos`,
    /// `sowt`,
    /// `in24` or `fl32`;
    /// the payload is the layout.
    Pcm(
        /// Parsed QuickTime PCM byte order and sample width.
        Pcm,
    ),
}

/// What:
///     `Description` is one parsed audio sample description:
///     the selected codec,
///     its output rate and channel count,
///     the configuration bytes (`AudioSpecificConfig`,
///     ALAC magic cookie,
///     `dOps` or FLAC STREAMINFO),
///     the Opus pre-skip and the Opus output gain in Q8 fixed point.
/// Why:
///     Track setup needs all of these before building the clock and decoder,
///     and `config` is copied into a boxed byte slice so the description outlives the movie buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Description = {
///   codec: Codec; rate: number; channels: number; config: Uint8Array;
///   preSkip: number; gainQ8: number;
/// };
/// ```
pub struct Description {
    /// Selected codec and its inline parsed fields.
    pub codec: Codec,
    /// Output sample rate in frames per second;
    /// `u32` matches the player's rate type and a 16.16 rate field.
    pub rate: u32,
    /// Output channel count;
    /// `u16` matches SoundSampleDescription channel count and the player interface.
    pub channels: u16,
    /// Owned configuration bytes;
    /// `Box<[u8]>` keeps an immutable heap slice with its exact length.
    pub config: Box<[u8]>,
    /// Opus pre-skip in output frames;
    /// `u16` matches the `dOps` field,
    /// zero for other codecs.
    pub pre_skip: u16,
    /// Opus output gain in Q8 (1/256 dB) units;
    /// `i16` matches the signed `dOps` field.
    pub gain_q8: i16,
}

/// What:
///     `descriptor` reads one MPEG-4 descriptor with the given tag `kind` and returns its payload.
///     `bytes` borrows the descriptor stream,
///     `kind` is the one-byte tag and the returned `&[u8]` borrows the payload.
///     A descriptor length has up to four base-128 digits,
///     with the high bit meaning another digit follows.
/// Why:
///     The ES and decoder descriptors nest inside one another,
///     and each length must be checked
///     before slicing so a malformed configuration cannot read past its `esds` box.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function descriptor(bytes: Uint8Array, kind: number): Uint8Array {
///   if (bytes.length === 0) throw invalid('missing MP4 descriptor');
///   if (bytes[0] !== kind) throw unsupported('unexpected MP4 descriptor tag');
///   // decode up to four base-128 length digits and slice payload or throw invalid
/// }
/// ```
fn descriptor(
    bytes: &[u8],
    kind: u8,
) -> io::Result<&[u8]> {
    let Some((&tag, body)) = bytes.split_first() else {
        return Err(invalid("missing MP4 descriptor"));
    };
    if tag != kind {
        return Err(unsupported("unexpected MP4 descriptor tag"));
    }
    let mut size = 0_usize;
    for (i, &digit) in body.iter().take(size_of::<u32>()).enumerate() {
        // Each length digit contributes seven low bits; the high bit says another digit follows.
        size = (size << 7) | usize::from(digit & 0x7f);
        if digit & 0x80 == 0 {
            let Some(payload) = body[i + 1..].get(..size) else {
                return Err(invalid("short MP4 descriptor"));
            };
            return Ok(payload);
        }
    }
    return Err(invalid("unterminated MP4 descriptor length"));
}

/// What:
///     `aac_bytes` strips the four-byte ES FullBox version/flags word and parses its ES descriptor for AAC configuration.
/// Why:
///     An `esds` atom stores a version word before the ISO descriptor that carries the AudioSpecificConfig;
///     only a version-zero local audio elementary stream can be played here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aacBytes(bytes: Uint8Array): Uint8Array | undefined {
///   const body = bytes.subarray(4);
///   if (!startsWithZeroWord(bytes)) throw unsupported('unknown MP4 ES version');
///   return aacDescriptor(body);
/// }
/// ```
fn aac_bytes(bytes: &[u8]) -> io::Result<Option<&[u8]>> {
    let Some(body) = bytes.strip_prefix(&[0; 4]) else {
        return Err(unsupported("unknown MP4 ES version"));
    };
    return aac_descriptor(body);
}

/// What:
///     `aac_descriptor` parses an ES descriptor without the ISO FullBox word and returns
///     the AudioSpecificConfig bytes,
///     or `None` for MPEG-1/2 audio that carries no such config.
///     `CAF` uses the same descriptor inside an AAC cookie,
///     and MPEG audio carries no AudioSpecificConfig.
/// Why:
///     The ES descriptor starts with an identifier and flags for optional stream properties;
///     only an audio decoder configuration with a local elementary stream can be handed to the AAC decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aacDescriptor(body: Uint8Array): Uint8Array | undefined {
///   const stream = descriptor(body, 0x03); // ES_DescrTag
///   // inspect flags, decoder config tag 0x04, object type 0x40 (MPEG-4) or 0x69/0x6b (MPEG-2/1)
/// }
/// ```
pub(crate) fn aac_descriptor(body: &[u8]) -> io::Result<Option<&[u8]>> {
    let stream = descriptor(body, 0x03)?;
    // ES_ID (2 bytes), flags (1 byte), then any optional fields followed by the decoder descriptor.
    let [_, _, flags, rest @ ..] = stream else {
        return Err(invalid("short MP4 stream descriptor"));
    };
    if flags & 0xe0 != 0 {
        return Err(unsupported(
            "MP4 stream depends on another stream or external file",
        ));
    }
    let decoder = descriptor(rest, 0x04)?;
    // Object type, stream type, three-byte buffer size and two four-byte bit rates.
    let Some((head, specific)) = decoder.split_first_chunk::<13>() else {
        return Err(invalid("short MP4 decoder descriptor"));
    };
    // The top six bits of byte 1 are the stream type; 5 means audio.
    if head[1] >> 2 != 5 {
        return Err(unsupported("non-MPEG-4 audio descriptor"));
    }
    // The MP4 Registration Authority defines 0x69 and 0x6b for MPEG-2
    // and MPEG-1 audio. The packet header identifies the layer.
    return match head[0] {
        // 0x40 is MPEG-4 audio; tag 0x05 is the DecoderSpecificInfo carrying AudioSpecificConfig.
        0x40 => Ok(Some(descriptor(specific, 0x05)?)),
        0x69 | 0x6b => Ok(None),
        _ => Err(unsupported("unsupported MP4 audio object type")),
    };
}

/// What:
///     The `impl Description` block parses one audio sample description body.
/// Why:
///     File details and playback share this parse so HE-AAC output layout and Opus clock handling agree
///     without creating an audio decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // static parse method on Description
/// ```
impl Description {
    /// What:
    ///     `parse` identifies the output configuration independently of the MP4 track clock.
    ///     `bytes` is the body of an audio `stsd` box,
    ///     a FullBox with one sample entry.
    ///     It parses without reading compressed packets,
    ///     so File details and playback share one description.
    /// Why:
    ///     Each codec's sample entry has a different child atom layout;
    ///     reading its rate,
    ///     channels and configuration here lets the track builder reject unsupported layouts once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static parse(bytes: Uint8Array): Description {
    ///   // validate one entry, split 28-byte SoundDescription, version 0 or 1 extension, wave atoms
    ///   // match sample entry kind: Opus dOps, alac cookie, mp4a esds, .mp3, fLaC dfLa, twos/sowt/in24/fl32
    /// }
    /// ```
    pub fn parse(bytes: &[u8]) -> io::Result<Self> {
        if word(bytes, 0)? != 0 || word(bytes, 4)? != 1 {
            return Err(unsupported("MP4 requires one audio description"));
        }
        let mut entries = &bytes[8..];
        let Some((kind, entry)) = next(&mut entries)? else {
            return Err(invalid("missing MP4 audio entry"));
        };
        // SampleEntry is eight bytes. The version-zero sound description adds twenty.
        let Some((header, children)) = entry.split_first_chunk::<28>() else {
            return Err(invalid("truncated MP4 sound description"));
        };
        if !entries.is_empty() || field::<2>(header, 6)? != 1_u16.to_be_bytes() {
            return Err(unsupported(
                "multiple or nonstandard MP4 audio descriptions",
            ));
        }
        // Sound description version 1 adds four 32-bit fields (16 bytes) before codec atoms.
        let (extension, properties) = match u16::from_be_bytes(field(header, 8)?) {
            0 => (&[][..], children),
            1 => {
                let Some(pair) = children.split_at_checked(size_of::<[u32; 4]>()) else {
                    return Err(invalid("short QuickTime sound extension"));
                };
                pair
            }
            _ => return Err(unsupported("unsupported QuickTime sound description")),
        };
        // QuickTime embeds codec-specific atoms inside wave. Version-zero
        // MP4 normally places the same atoms directly below the sample entry.
        let atoms = child(properties, b"wave")?.unwrap_or(properties);
        let declared_channels = u16::from_be_bytes(field(header, 16)?);
        let declared_rate = word(header, 24)? >> 16;
        let (codec, rate, channels, config, pre_skip, gain_q8) = match &kind {
            b"Opus" => {
                let data = required(atoms, b"dOps")?;
                // Version zero and channel mapping family zero need eleven bytes.
                if data.len() != 11 || data[0] != 0 || data[10] != 0 || !matches!(data[1], 1 | 2) {
                    return Err(unsupported("unsupported MP4 Opus mapping"));
                }
                let delay = u16::from_be_bytes(field(data, 2)?);
                let gain = i16::from_be_bytes(field(data, 8)?);
                (
                    Codec::Opus,
                    crate::opus::RATE,
                    u16::from(data[1]),
                    data,
                    delay,
                    gain,
                )
            }
            b"alac" => {
                let atom = required(atoms, b"alac")?;
                let Some(cookie) = atom.strip_prefix(&[0; 4]) else {
                    return Err(unsupported("unknown ALAC version"));
                };
                // ALACSpecificConfig, optionally followed by ALACChannelLayout.
                if !matches!(cookie.len(), 24 | 48) {
                    return Err(invalid("invalid ALAC config size"));
                }
                (
                    Codec::Alac,
                    word(cookie, 20)?,
                    u16::from(cookie[9]),
                    cookie,
                    0,
                    0,
                )
            }
            b"mp4a" => {
                if let Some(data) = aac_bytes(required(atoms, b"esds")?)? {
                    let layout = aac::Layout::parse(data)?;
                    let flavor = if layout.sbr { Codec::HeAac } else { Codec::Aac };
                    (flavor, layout.rate, layout.channels, data, 0, 0)
                } else {
                    (
                        Codec::MpegAudio,
                        declared_rate,
                        declared_channels,
                        &[][..],
                        0,
                        0,
                    )
                }
            }
            b".mp3" => (
                Codec::MpegAudio,
                declared_rate,
                declared_channels,
                &[][..],
                0,
                0,
            ),
            b"fLaC" => {
                // FLAC in ISO BMFF puts STREAMINFO first in dfLa. Its 24-bit
                // length excludes the block header. Remaining blocks are optional.
                let atom = required(atoms, b"dfLa")?;
                let block = word(atom, 4)?;
                if word(atom, 0)? != 0 || block & 0x7fff_ffff != 34 {
                    return Err(invalid("invalid FLAC configuration in MP4"));
                }
                let Some(metadata) = atom[8..].get(..34) else {
                    return Err(invalid("short MP4 STREAMINFO"));
                };
                let info = flac::StreamInfo::read(metadata)?;
                (
                    Codec::Flac(info),
                    info.sample_rate,
                    info.channels,
                    metadata,
                    0,
                    0,
                )
            }
            b"twos" | b"sowt" | b"in24" | b"fl32" => {
                let bits = u16::from_be_bytes(field(header, 18)?);
                let layout = Pcm::parse(&kind, bits, declared_channels, extension, atoms)?;
                (
                    Codec::Pcm(layout),
                    declared_rate,
                    declared_channels,
                    &[][..],
                    0,
                    0,
                )
            }
            _ => return Err(unsupported("unsupported MP4 audio codec")),
        };
        if rate == 0 || channels == 0 {
            return Err(invalid("invalid MP4 output layout"));
        }
        // `config.into()` copies the borrowed configuration bytes into the owned `Box<[u8]>` field.
        return Ok(Self {
            codec,
            rate,
            channels,
            config: config.into(),
            pre_skip,
            gain_q8,
        });
    }
}
