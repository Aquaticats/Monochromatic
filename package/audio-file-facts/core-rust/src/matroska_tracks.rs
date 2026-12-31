// SPDX-License-Identifier: LGPL-3.0-or-later
//! Matroska Segment Info and TrackEntry audio properties.
//! The Matroska codec mappings define CodecID names.
//! RFC 9559 sections 5.1.2 and 5.1.4 define the clock,
//! defaults and element identifiers.

use super::{
    AudioFileFacts,
    Input,
    Span,
    invalid,
    walk,
};
use crate::tags::MAX_TAG_TEXT_BYTES;
/// Reuse playback's STREAMINFO validation when Matroska omits the FLAC precision.
use monochromatic_audio_decode::flac::StreamInfo;
use std::io::{
    self,
    Read,
    Seek,
};

/// Ignore oversized text,
/// preserving the other fields and the existing tag size policy.
pub(super) fn text<R: Read + Seek>(
    input: &mut Input<R>,
    span: Span,
) -> io::Result<String> {
    let size = span.end - span.start;
    if size > MAX_TAG_TEXT_BYTES as u64 {
        return Ok(String::new());
    }
    let mut bytes = vec![0; size as usize];
    input.fill(&mut bytes, Some(span.end))?;
    if let Some(end) = bytes.iter().position(|&byte| return byte == 0) {
        bytes.truncate(end);
    }
    return Ok(match String::from_utf8(bytes) {
        Ok(value) => value,
        Err(error) => String::from_utf8_lossy(error.as_bytes()).into_owned(),
    });
}

/// Both big-endian float widths occur in real Matroska headers.
fn number<R: Read + Seek>(
    input: &mut Input<R>,
    span: Span,
) -> io::Result<f64> {
    let value = match span.end - span.start {
        4 => {
            let mut bytes = [0; size_of::<f32>()];
            input.fill(&mut bytes, Some(span.end))?;
            f64::from(f32::from_be_bytes(bytes))
        }
        8 => {
            let mut bytes = [0; size_of::<f64>()];
            input.fill(&mut bytes, Some(span.end))?;
            f64::from_be_bytes(bytes)
        }
        _ => return Err(invalid("invalid Matroska floating-point width")),
    };
    if !value.is_finite() || value <= 0.0 {
        return Err(invalid("invalid Matroska duration or rate"));
    }
    return Ok(value);
}

/// Duration counts Segment Ticks.
/// Match the previous player's rounding to whole ticks.
/// An unfinished recording can omit Duration,
/// even if the playback reader can count frames.
pub(super) fn info<R: Read + Seek>(
    input: &mut Input<R>,
    span: Span,
    facts: &mut AudioFileFacts,
) -> io::Result<String> {
    let mut nanos = 1_000_000;
    let mut ticks = None;
    let mut title = String::new();
    walk(input, span, |source, id, field| {
        match id {
            0x002a_d7b1 => nanos = source.integer(field.end, false)?,
            0x4489 => ticks = Some(number(source, field)?),
            0x7ba9 => title = text(source, field)?,
            _ => {}
        }
        return Ok(());
    })?;
    if nanos == 0 {
        return Err(invalid("zero Matroska TimestampScale"));
    }
    facts.duration_secs = ticks
        .map(|value| return value.round() * (nanos as f64 / 1_000_000_000.0))
        .filter(|value| return value.is_finite());
    return Ok(title);
}

/// File details follows the first audio track.
/// Tags use its unique ID.
#[derive(Default)]
pub(super) struct Selected {
    pub(super) uid: Option<u64>,
    pub(super) codec: Option<&'static str>,
}

/// Decode the public audio fields without initializing a decoder or reading codec packets.
#[derive(Default)]
struct Entry {
    kind: u64,
    uid: Option<u64>,
    identifier: String,
    audio: Option<Span>,
    private: Option<Span>,
}

impl Entry {
    /// Preserve the player-facing codec names formerly provided by codec_display_name.
    fn name(&self) -> Option<&'static str> {
        return match self.identifier.as_str() {
            "A_PCM/INT/BIG" | "A_PCM/INT/LIT" | "A_PCM/FLOAT/IEEE" => Some("PCM"),
            "A_OPUS" => Some("Opus"),
            "A_VORBIS" => Some("Vorbis"),
            "A_FLAC" => Some("FLAC"),
            "A_ALAC" => Some("ALAC"),
            "A_MPEG/L1" => Some("MP1"),
            "A_MPEG/L2" => Some("MP2"),
            "A_MPEG/L3" => Some("MP3"),
            "A_EAC3" => Some("E-AC-3"),
            "A_AC3" | "A_AC3/BSID9" | "A_AC3/BSID10" => Some("AC-3"),
            "A_AAC" => Some("AAC"),
            other if other.starts_with("A_AAC/") => Some("AAC"),
            _ => None,
        };
    }

    /// Matroska FLAC includes the signature and first metadata block in CodecPrivate.
    /// RFC 9639 section 8.2 packs the five bits of precision across two adjacent bytes.
    fn flac_depth<R: Read + Seek>(
        &self,
        input: &mut Input<R>,
    ) -> io::Result<Option<u32>> {
        let Some(span) = self.private else {
            return Ok(None);
        };
        // RFC 9639 sections 7 and 8.2. Signature, block header and STREAMINFO.
        const HEADER: usize = b"fLaC".len() + 4;
        const STREAMINFO: usize = 34;
        let mut prefix = [0; HEADER + STREAMINFO];
        if span.end - span.start < prefix.len() as u64 {
            return Ok(None);
        }
        input.jump(span.start)?;
        input.fill(&mut prefix, Some(span.end))?;
        if &prefix[..4] != b"fLaC" || prefix[4] & 0x7f != 0 || prefix[5..8] != [0, 0, 34] {
            return Ok(None);
        }
        let info = StreamInfo::read(&prefix[HEADER..]).ok();
        return Ok(info.map(|stream| return u32::from(stream.bits_per_sample)));
    }

    /// Sample rate and channel defaults come from the Audio element in RFC 9559.
    fn describe<R: Read + Seek>(
        &self,
        input: &mut Input<R>,
        facts: &mut AudioFileFacts,
    ) -> io::Result<Selected> {
        let codec = self.name();
        let mut rate = 8000.0;
        let mut output_rate = None;
        let mut channels = 1;
        let mut bits = None;
        if let Some(audio) = self.audio {
            walk(input, audio, |source, id, field| {
                match id {
                    0xb5 => rate = number(source, field)?,
                    0x78b5 => output_rate = Some(number(source, field)?),
                    0x9f => channels = source.integer(field.end, false)?,
                    0x6264 => {
                        bits = u32::try_from(source.integer(field.end, false)?)
                            .ok()
                            .filter(|&value| return value != 0)
                    }
                    _ => {}
                }
                return Ok(());
            })?;
        }
        let hz = if codec == Some("Opus") {
            f64::from(monochromatic_audio_decode::opus::RATE)
        } else {
            output_rate.unwrap_or(rate).round()
        };
        if hz < 1.0 || hz > f64::from(u32::MAX) || channels == 0 || channels > u64::from(u16::MAX) {
            return Err(invalid("invalid Matroska audio layout"));
        }
        facts.sample_rate = Some(hz as u32);
        facts.channels = Some(channels as usize);
        if codec == Some("PCM") {
            facts.float_bits = self.identifier == "A_PCM/FLOAT/IEEE";
            facts.bits_per_sample = bits;
            facts.sound_bit_rate_bps = bits.and_then(|precision| {
                return (hz as u64 * channels).checked_mul(u64::from(precision));
            });
        } else if codec == Some("FLAC") && bits.is_none() {
            facts.bits_per_sample = self.flac_depth(input)?;
        } else if matches!(codec, Some("FLAC" | "ALAC")) {
            facts.bits_per_sample = bits;
        }
        return Ok(Selected {
            uid: self.uid,
            codec,
        });
    }
}

/// Inspect every TrackEntry for video even after choosing the audio.
pub(super) fn read<R: Read + Seek>(
    input: &mut Input<R>,
    span: Span,
    facts: &mut AudioFileFacts,
) -> io::Result<Selected> {
    let mut selected = None;
    let mut found = false;
    walk(input, span, |master, id, entry| {
        if id != 0xae {
            return Ok(());
        }
        found = true;
        let mut track = Entry::default();
        walk(master, entry, |source, kind, field| {
            match kind {
                0x83 => track.kind = source.integer(field.end, false)?,
                0x73c5 => track.uid = Some(source.integer(field.end, false)?),
                0x86 => track.identifier = text(source, field)?,
                0xe1 => track.audio = Some(field),
                0x63a2 => track.private = Some(field),
                _ => {}
            }
            return Ok(());
        })?;
        match track.kind {
            1 => facts.has_moving_picture = true,
            2 if selected.is_none() => selected = Some(track),
            _ => {}
        }
        return Ok(());
    })?;
    if !found {
        return Err(invalid("empty Matroska Tracks"));
    }
    return match selected {
        Some(audio) => audio.describe(input, facts),
        None => Ok(Selected::default()),
    };
}
