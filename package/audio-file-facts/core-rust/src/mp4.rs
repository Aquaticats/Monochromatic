//! MP4 File details.
//! Follow the first sound track and every movie metadata
//! list.
//! Do not decode sound or retain picture bytes after reading dimensions.
//! The playback library supplies ISO box bounds and the codec description.

#[path = "mp4_body.rs"]
mod body;
#[path = "mp4_chapters.rs"]
mod chapters;
#[path = "mp4_mpeg.rs"]
mod mpeg;
#[path = "mp4_other_descriptions.rs"]
mod other;
#[path = "mp4_tags.rs"]
mod tags;
#[cfg(test)]
#[path = "mp4_tests.rs"]
mod tests;

use crate::{
    AudioFileFacts,
    tags::{
        MAX_TAG_RECORDS,
        MAX_TAG_TEXT_BYTES,
    },
    words::format_name_for,
};
use body::Body;
use monochromatic_audio_decode::mp4::{
    Codec,
    Description,
    boxes::{
        field,
        word,
    },
};
use std::{
    io::{
        self,
        Read,
        Seek,
        SeekFrom,
    },
    ops::Range,
};

fn invalid(message: &'static str) -> io::Error {
    return io::Error::new(io::ErrorKind::InvalidData, message);
}

/// The track id and the timescales occupy equivalent fields after the
/// creation and modification timestamps.
/// Version one uses wide timestamps.
fn position(header: &[u8]) -> io::Result<usize> {
    return match header.first() {
        Some(0) => Ok(size_of::<[u32; 3]>()),
        Some(1) => Ok(size_of::<u32>() + size_of::<[u64; 2]>()),
        _ => Err(invalid("unknown MP4 clock version")),
    };
}

fn duration(header: &[u8]) -> io::Result<Option<f64>> {
    let at = position(header)?;
    let rate = word(header, at)?;
    if rate == 0 {
        return Ok(None);
    }
    let after = at + size_of::<u32>();
    let ticks = if header[0] == 0 {
        let short = word(header, after)?;
        if short == u32::MAX {
            return Ok(None);
        }
        u64::from(short)
    } else {
        u64::from_be_bytes(field(header, after)?)
    };
    return Ok((ticks != u64::MAX).then_some(ticks as f64 / f64::from(rate)));
}

fn sound<R: Read + Seek>(
    facts: &mut AudioFileFacts,
    description: &[u8],
    source: &mut R,
    table: &Body<'_>,
    data: Option<&Range<u64>>,
) -> io::Result<Option<&'static str>> {
    match Description::parse(description) {
        Ok(info) => {
            facts.sample_rate = Some(info.rate);
            facts.channels = Some(usize::from(info.channels));
            return Ok(Some(match info.codec {
                Codec::MpegAudio if description.get(12..16) == Some(b".mp3") => "MP3",
                Codec::MpegAudio => mpeg::mpeg_name(source, table, data)?,
                Codec::Flac(stream) => {
                    facts.bits_per_sample = Some(u32::from(stream.bits_per_sample));
                    "FLAC"
                }
                Codec::Pcm(layout) => {
                    let bits = layout.bits();
                    facts.bits_per_sample = Some(bits);
                    facts.float_bits = layout.floating();
                    facts.sound_bit_rate_bps =
                        Some(u64::from(info.rate) * u64::from(info.channels) * u64::from(bits));
                    "PCM"
                }
                Codec::Opus => "Opus",
                Codec::Aac | Codec::HeAac => "AAC",
                Codec::Alac => {
                    // ALACSpecificConfig follows frameLength and compatibleVersion
                    // with bitDepth. Parsing has already validated the cookie length.
                    facts.bits_per_sample = Some(u32::from(info.config[5]));
                    "ALAC"
                }
            }));
        }
        Err(error) if error.kind() == io::ErrorKind::Unsupported => {}
        Err(error) => return Err(error),
    }
    return other::read(facts, description);
}

fn user_data<R: Read + Seek>(
    source: &mut R,
    mut fields: Body<'_>,
    facts: &mut AudioFileFacts,
) -> io::Result<()> {
    while let Some((name, body)) = fields.next(source)? {
        match &name {
            b"meta" => tags::read(source, body, facts)?,
            b"chpl" => {
                chapters::list(&body.data(source, MAX_TAG_TEXT_BYTES)?, &mut facts.chapters)?
            }
            _ => {}
        }
    }
    return Ok(());
}

/// What:
/// Read one movie header and its track descriptions.
/// Why:
/// The movie clock is the File details duration even for a film whose
/// first audio track is shorter.
/// Static cover art is not a video track.
/// In TypeScript,
/// `return { ...movie, audio: firstSoundTrack(), hasVideo }`.
fn movie<R: Read + Seek>(
    source: &mut R,
    mut fields: Body<'_>,
    data: Option<Range<u64>>,
    facts: &mut AudioFileFacts,
    extension: Option<&str>,
) -> io::Result<()> {
    let mut codec = None;
    let mut audio = false;
    let mut chapter_id = None;
    let mut texts = Vec::new();
    let mut found_header = false;
    while let Some((kind, track)) = fields.next(source)? {
        match &kind {
            b"mvhd" => {
                found_header = true;
                facts.duration_secs = duration(&track.data(source, MAX_TAG_TEXT_BYTES)?)?;
            }
            b"udta" => user_data(source, track, facts)?,
            b"meta" => tags::read(source, track, facts)?,
            b"trak" => {
                let Some(media) = track.child(source, b"mdia")? else {
                    continue;
                };
                let Some(handler) = media.child(source, b"hdlr")? else {
                    continue;
                };
                let bytes = handler.data(source, MAX_TAG_TEXT_BYTES)?;
                match bytes.get(8..12) {
                    Some(b"vide") => facts.has_moving_picture = true,
                    Some(b"soun") if !audio => {
                        audio = true;
                        if let Some(info) = media.child(source, b"minf")?
                            && let Some(table) = info.child(source, b"stbl")?
                            && let Some(stsd) = table.child(source, b"stsd")?
                        {
                            codec = sound(
                                facts,
                                &stsd.data(source, MAX_TAG_TEXT_BYTES)?,
                                source,
                                &table,
                                data.as_ref(),
                            )?;
                        }
                        if let Some(tags) = track.child(source, b"udta")? {
                            user_data(source, tags, facts)?;
                        }
                        if let Some(meta) = track.child(source, b"meta")? {
                            tags::read(source, meta, facts)?;
                        }
                        if let Some(references) = track.child(source, b"tref")?
                            && let Some(chapters) = references.child(source, b"chap")?
                        {
                            chapter_id =
                                Some(word(&chapters.data(source, MAX_TAG_TEXT_BYTES)?, 0)?);
                        }
                    }
                    Some(b"text" | b"sbtl") if texts.len() < MAX_TAG_RECORDS => {
                        if let Some(tkhd) = track.child(source, b"tkhd")?
                            && let Some(mdhd) = media.child(source, b"mdhd")?
                            && let Some(info) = media.child(source, b"minf")?
                        {
                            let head = tkhd.data(source, MAX_TAG_TEXT_BYTES)?;
                            let clock = mdhd.data(source, MAX_TAG_TEXT_BYTES)?;
                            let id = word(&head, position(&head)?)?;
                            let rate = word(&clock, position(&clock)?)?;
                            texts.push((id, rate, info));
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    if !found_header {
        return Err(invalid("missing MP4 movie header"));
    }
    // FFmpeg writes both chpl and a text track by default.
    if facts.chapters.is_empty()
        && let Some(index) = chapter_id
        && let Some(media) = data
        && let Some((_, rate, info)) = texts.into_iter().find(|(id, _, _)| return *id == index)
    {
        chapters::text_track(source, info, rate, media, &mut facts.chapters)?;
    }
    facts.format_name = format_name_for("mp4", codec, extension);
    return Ok(());
}

/// A tag-only movie has no mdat.
/// A normal movie can appear on either side
/// of the media data.
/// Skip payloads by their validated absolute extents.
pub(crate) fn read<R: Read + Seek>(
    input: &mut R,
    extension: Option<&str>,
) -> io::Result<AudioFileFacts> {
    let origin = input.stream_position()?;
    let source = &mut body::Relative {
        source: input,
        origin,
    };
    let mut end = source.seek(SeekFrom::End(0))?;
    let Some(brand) = monochromatic_audio_decode::mp4::header(source, 0, end)? else {
        return Err(invalid("empty MP4 file"));
    };
    if &brand.kind != b"ftyp" {
        return Err(invalid("missing MP4 file type"));
    }
    let mut facts = AudioFileFacts::default();
    let mut payload = None;
    let mut metadata = None;
    let mut at = brand.body.end;
    while let Some(item) = monochromatic_audio_decode::mp4::top_level_box(source, at, &mut end)? {
        at = item.body.end;
        match &item.kind {
            b"moov" => metadata = Some(Body::File(item.body)),
            b"mdat" => payload = Some(item.body),
            b"meta" => tags::read(source, Body::File(item.body), &mut facts)?,
            b"moof" if metadata.is_some() => break,
            _ => {}
        }
        if metadata.is_some() && payload.is_some() {
            break;
        }
    }
    let header = metadata.ok_or_else(|| return invalid("missing MP4 movie"))?;
    if header.len() <= MAX_TAG_TEXT_BYTES as u64 {
        // One bounded read for a small movie. Larger movies stay on disk
        // so that a video sample table cannot consume the artwork budget.
        let bytes = header.data(source, MAX_TAG_TEXT_BYTES)?;
        movie(source, Body::Memory(&bytes), payload, &mut facts, extension)?;
    } else {
        movie(source, header, payload, &mut facts, extension)?;
    }
    return Ok(facts);
}
