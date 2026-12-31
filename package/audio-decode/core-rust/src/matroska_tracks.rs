// SPDX-License-Identifier: LGPL-3.0-or-later
//! Locate the first audio TrackEntry in Matroska and WebM.
//! Rust adaptation of FFmpeg n9.1 matroska_read_header and matroska_parse_tracks
//! in libavformat/matroskadec.c,
//! copyright 2003 to 2008 The FFmpeg Project,
//! LGPL 2.1 or later.
//! Element IDs are from libavformat/matroska.h and RFC 9559 section 5.

/// Read metadata and seek past fields unrelated to this audio track.
use std::io::{
    self,
    Read,
    Seek,
};

/// The codec mapping interprets the bounded private record.
use super::codec::Codec;
/// All fields use the same checked EBML reader and error classification.
use super::elements::{
    Input,
    invalid,
    unsupported,
};
/// Cap setup data at the same single read-ahead piece used for index searches.
use super::seeking::WINDOW;
/// Convert CodecDelay from nanoseconds at the decoder's output rate.
use super::timing::frames;

/// One track description.
const TRACK_ENTRY: u32 = 0xae;
/// The identifier used by blocks belonging to this track.
const NUMBER: u32 = 0xd7;
/// Audio,
/// video and subtitle tracks use different type codes.
const KIND: u32 = 0x83;
/// The audio track type in RFC 9559 section 5.1.4.
const AUDIO: u64 = 2;
/// A video track may require a smaller read-ahead allocation.
const VIDEO: u64 = 1;
/// Codec name,
/// such as A_OPUS.
const CODEC_ID: u32 = 0x86;
/// Codec-specific initialization records.
const PRIVATE: u32 = 0x63a2;
/// Number of nanoseconds of initial decoded audio to discard.
const CODEC_DELAY: u32 = 0x56aa;
/// Time multiplier applied to block timestamps on this track.
const TRACK_SCALE: u32 = 0x23_31_4f;
/// Header removal,
/// compression and encryption require other decoders.
const ENCODINGS: u32 = 0x6d80;
/// Track combinations cannot be decoded as one independent audio stream.
const OPERATION: u32 = 0xe2;
/// A decoder reset is required when codec state comes from earlier tracks.
const DECODE_ALL: u32 = 0xaa;
/// The longest supported identifier from the Matroska codec mappings.
const IDENTIFIER: usize = b"A_PCM/FLOAT/IEEE".len();
/// A FLAC signature,
/// a metadata header and STREAMINFO (RFC 9639 sections 7 and 8.2).
/// This also covers OpusHead and the small AAC configuration records.
const INLINE: usize = b"fLaC".len() + size_of::<u32>() + 34;

/// What:
///     Track parameters used when filtering blocks and trimming decoded packets.
/// Why:
///     Video and secondary audio tracks may interleave their blocks with this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Track = { number: bigint, codec: Codec, delay: number };
/// ```
pub(super) struct Track {
    /// Matroska track numbers start at one and need not be consecutive.
    pub(super) number: u64,
    /// Validated decoder configuration and packet layout.
    pub(super) codec: Codec,
    /// CodecDelay converted to output frames,
    /// applied only once.
    pub(super) delay: u32,
}

/// Inspect only the bounded fields needed to identify the codec and its clock.
fn entry(
    input: &mut Input<impl Read + Seek>,
    end: u64,
    selected: bool,
    summary: &mut Summary,
) -> io::Result<Option<Track>> {
    let mut number = 0;
    let mut kind = 0;
    let mut id = [0; IDENTIFIER];
    let mut used = 0;
    let mut audio = None;
    let mut fixed = [0; INLINE];
    let mut fixed_size = 0;
    let mut setup = Vec::new();
    let mut delay_ns = None;
    let mut encoded = false;
    let mut unit_scale = true;
    while let Some(element) = input.next(Some(end))? {
        let limit = element.limit()?;
        let size = limit - input.at;
        match element.id {
            0xe1 => audio = Some((input.at, limit)),
            NUMBER => number = input.integer(limit, false)?,
            KIND => kind = input.integer(limit, false)?,
            CODEC_ID if size <= IDENTIFIER as u64 => {
                used = size as usize;
                input.fill(&mut id[..used], Some(limit))?;
            }
            PRIVATE if !selected && kind != VIDEO => {
                if fixed_size != 0 || !setup.is_empty() {
                    return Err(invalid("Duplicate Matroska CodecPrivate records"));
                }
                // Read only the required FLAC metadata, skipping any attached picture.
                if size <= INLINE as u64 || &id[..used] == b"A_FLAC" {
                    fixed_size = size.min(INLINE as u64) as usize;
                    input.fill(&mut fixed[..fixed_size], Some(limit))?;
                } else if size <= WINDOW {
                    setup.resize(size as usize, 0);
                    input.fill(&mut setup, Some(limit))?;
                }
            }
            CODEC_DELAY => delay_ns = Some(input.integer(limit, false)?),
            ENCODINGS | OPERATION => encoded = true,
            DECODE_ALL => encoded |= input.integer(limit, false)? == 0,
            TRACK_SCALE => {
                // Support explicit unity as well as the implicit default.
                unit_scale = match size {
                    4 => f32::from_be_bytes(input.field(limit)?) == 1.0,
                    8 => f64::from_be_bytes(input.field(limit)?) == 1.0,
                    _ => false,
                };
            }
            _ => {}
        }
        input.skip(limit)?;
    }
    let codec_id = &id[..used];
    summary.audio |= kind == AUDIO;
    summary.video |=
        kind == VIDEO && !matches!(codec_id, b"V_MJPEG" | b"V_PNG" | b"V_WEBP" | b"V_GIF");
    if kind != AUDIO || selected {
        return Ok(None);
    }
    if number == 0 {
        return Err(invalid("Audio TrackEntry has no track number"));
    }
    if encoded || !unit_scale {
        return Err(unsupported(
            "First Matroska audio track needs a different reader",
        ));
    }
    let bytes = if setup.is_empty() {
        &fixed[..fixed_size]
    } else {
        setup.as_slice()
    };
    let codec = if codec_id.starts_with(b"A_PCM/") {
        if !bytes.is_empty() {
            return Err(unsupported("unexpected Matroska PCM private data"));
        }
        Codec::Pcm(super::pcm::Pcm::read(input, audio, codec_id)?)
    } else if matches!(codec_id, b"A_MPEG/L1" | b"A_MPEG/L2" | b"A_MPEG/L3") {
        let (rate, channels, _) = super::pcm::audio_layout(input, audio)?;
        // ISO/IEC 11172-3 and 13818-3 frame sizes. MPEG-2 and 2.5 halve
        // the Layer III granule count relative to MPEG-1.
        let step = match codec_id {
            b"A_MPEG/L1" => 384,
            b"A_MPEG/L3" if rate < 32_000 => 576,
            _ => 1152,
        };
        let mpeg = crate::mp3::PacketDecoder::new(rate, channels)?;
        Codec::Mpeg(Box::new(mpeg), step)
    } else {
        if bytes.is_empty() {
            return Err(unsupported("Matroska CodecPrivate is missing or too large"));
        }
        Codec::open(codec_id, bytes)?
    };
    if codec.rate() == 0 || codec.channels() == 0 {
        return Err(invalid(
            "Matroska track has no output rate or channel count",
        ));
    }
    // Both representations describe the same skip. Never add them together.
    let delay = match (delay_ns, &codec) {
        (Some(nanos), _) => frames(nanos, codec.rate())?,
        (None, Codec::Opus(header)) => u32::from(header.pre_skip),
        _ => 0,
    };
    return Ok(Some(Track {
        number,
        codec,
        delay,
    }));
}

/// Track kinds alone suffice to size the read-ahead window.
#[derive(Default)]
struct Summary {
    audio: bool,
    video: bool,
}

/// The background header probe skips every CodecPrivate and never constructs a decoder.
fn scan(
    input: &mut Input<impl Read + Seek>,
    end: u64,
    select: bool,
) -> io::Result<(Option<Track>, Summary)> {
    let mut audio = None;
    let mut summary = Summary::default();
    while let Some(element) = input.next(Some(end))? {
        let limit = element.limit()?;
        if element.id == TRACK_ENTRY
            && let Some(track) = entry(input, limit, !select || audio.is_some(), &mut summary)?
        {
            audio = Some(track);
        }
        input.skip(limit)?;
    }
    return Ok((audio, summary));
}

/// A picture-only file has no playable sound for the music player to hold.
pub(super) fn has_sound_and_video(
    input: &mut Input<impl Read + Seek>,
    end: u64,
) -> io::Result<bool> {
    let (_, summary) = scan(input, end, false)?;
    return Ok(summary.audio && summary.video);
}

/// Preserve first-audio selection even if a later track is easier to decode.
pub(super) fn first_audio(
    input: &mut Input<impl Read + Seek>,
    end: u64,
) -> io::Result<(Track, bool)> {
    let (audio, summary) = scan(input, end, true)?;
    let Some(track) = audio else {
        return Err(unsupported("No Matroska audio track"));
    };
    return Ok((track, summary.video));
}
