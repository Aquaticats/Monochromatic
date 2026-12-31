//! Select the movie's first audio track,
//! validate its local data reference
//! and set up progressive packet locations or fragment defaults.

use super::{
    Description,
    Index,
    Track,
    boxes::{
        self,
        child,
        required,
        word,
    },
    fragments,
    invalid,
    root,
    unsupported,
};
use crate::mp4_clock::Tables;
use std::io;

/// What:
/// Use the handler rather than codec spelling to select the first audio track.
/// Why:
/// Tracks can be interleaved,
/// and an unsupported first song must never silently
/// turn into another track.
/// In TypeScript,
/// `return tracks.find(track => track.handler === "soun")`.
fn select(movie: &[u8]) -> io::Result<(&[u8], bool)> {
    let mut audio = None;
    let mut video = false;
    let mut fields = movie;
    while let Some((kind, body)) = boxes::next(&mut fields)? {
        if &kind != b"trak" {
            continue;
        }
        let media = required(body, b"mdia")?;
        let handler = required(media, b"hdlr")?;
        match handler.get(8..12) {
            Some(b"soun") if audio.is_none() => audio = Some(body),
            Some(b"vide") if !video => {
                video = super::picture::moving(&mut io::Cursor::new(media), 0..media.len() as u64)?;
            }
            None => return Err(invalid("short MP4 handler")),
            _ => {}
        }
    }
    return Ok((
        audio.ok_or_else(|| return unsupported("no MP4 audio track"))?,
        video,
    ));
}

/// Movie and media headers both store creation and modification times
/// before the time scale.
/// In version one these fields are 64 bits.
pub(super) fn rate(bytes: &[u8]) -> io::Result<u32> {
    return match bytes.first() {
        Some(0) => word(bytes, size_of::<u32>() * 3),
        Some(1) => word(bytes, size_of::<u32>() + size_of::<u64>() * 2),
        _ => Err(unsupported("unrecognized MP4 header version")),
    };
}

impl Track {
    pub(super) fn parse(
        located: root::Movie,
        packet_limit: usize,
        metadata_limit: usize,
    ) -> io::Result<Self> {
        let movie = located.metadata.as_slice();
        let extensions = child(movie, b"mvex")?;
        let (audio, video) = select(movie)?;
        let media = required(audio, b"mdia")?;
        let information = required(media, b"minf")?;
        let references = required(required(information, b"dinf")?, b"dref")?;
        // ISO/IEC 14496-12 DataEntryUrlBox flag 1 denotes the enclosing file.
        // Never interpret a different source's offsets as local data.
        if word(references, 0)? != 0
            || word(references, 4)? != 1
            || required(&references[8..], b"url ")? != 1_u32.to_be_bytes()
        {
            return Err(unsupported("MP4 audio uses external media"));
        }
        let table = required(information, b"stbl")?;
        if child(table, b"ctts")?.is_some() || child(table, b"senc")?.is_some() {
            return Err(unsupported(
                "MP4 audio has composition offsets or encryption",
            ));
        }
        let description = Description::parse(required(table, b"stsd")?)?;
        let edits = match child(audio, b"edts")? {
            Some(bytes) => child(bytes, b"elst")?,
            None => None,
        };
        let media_header = required(media, b"mdhd")?;
        let clock = Tables {
            movie_rate: rate(required(movie, b"mvhd")?)?,
            media_rate: rate(media_header)?,
            output_rate: description.rate,
            time_to_sample: required(table, b"stts")?,
            edit_list: edits,
            itunes_gapless: boxes::gapless(movie)?,
            pre_skip: u32::from(description.pre_skip),
        }
        .build(extensions.is_some())?;
        let index = if clock.packet_count() == 0 {
            None
        } else {
            let data = located
                .data
                .as_ref()
                .ok_or_else(|| return invalid("missing MP4 media"))?;
            let range = data.start - located.origin..data.end - located.origin;
            Some(Index::build(
                table,
                range,
                clock.packet_count(),
                packet_limit,
            )?)
        };
        let group = if let super::Codec::Pcm(layout) = description.codec {
            let width = layout.frame_bytes(description.channels);
            if !clock.frame_clock()
                || extensions.is_some()
                || !index
                    .as_ref()
                    .is_some_and(|locations| return locations.matches_width(width))
            {
                return Err(unsupported("unsupported MP4 PCM sample layout"));
            }
            // FFmpeg PCM_DEMUX_TARGET_FPS and the shared WAVE reader target
            // ten blocks per second, rounding the frame count down to a power of two.
            let frames = 1_u32 << (description.rate / 10).max(1).ilog2();
            frames.min(u32::try_from(packet_limit / width as usize).unwrap_or(u32::MAX))
        } else {
            1
        };
        let fragments = if let Some(defaults) = extensions {
            // tkhd stores the track id immediately after the timestamps,
            // in the same position as the timescale in mdhd.
            let selected = rate(required(audio, b"tkhd")?)?;
            Some(Box::new(fragments::Fragments::new(
                &located,
                defaults,
                selected,
                &clock,
                media_header,
                packet_limit,
                metadata_limit,
            )?))
        } else {
            if located.at < located.limit && located.limit != u64::MAX {
                return Err(invalid("MP4 fragment without track defaults"));
            }
            None
        };
        return Ok(Self {
            description,
            clock,
            index,
            group,
            fragments,
            origin: located.origin,
            video,
        });
    }
}
