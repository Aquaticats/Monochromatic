//! Read only FLAC metadata blocks.
//! RFC 9639 sections 8.2 to 8.8 define the
//! stream description,
//! cues,
//! Vorbis comments and picture layout.

use crate::{
    chapter_facts::ChapterFacts,
    public_types::AudioFileFacts,
    reading::VISUAL_BYTES_LIMIT,
    vorbis_comments,
    wave_info::TAG_BYTES_LIMIT,
};
use monochromatic_audio_decode::flac::StreamInfo;
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// A cue sheet begins with a 128-byte catalog number,
/// eight-byte lead-in,
/// one flag byte,
/// 258 reserved bytes and a track count.
fn cues(
    data: &[u8],
    rate: u32,
    facts: &mut AudioFileFacts,
) {
    let Some((header, mut bytes)) = data.split_first_chunk::<396>() else {
        return;
    };
    for _ in 0..header[395] {
        let Some((track, indexes)) = bytes.split_first_chunk::<36>() else {
            return;
        };
        let count = usize::from(track[35]);
        let Some((entries, rest)) = indexes.split_at_checked(count * 12) else {
            return;
        };
        bytes = rest;
        // The lead-out is not a playable chapter and has no index points.
        if count == 0 {
            continue;
        }
        let offset = u64::from_be_bytes(track[..8].try_into().expect("track position"));
        let index = entries
            .as_chunks::<12>()
            .0
            .iter()
            .find(|point| return point[8] == 1);
        let extra = index.map_or(0, |point| {
            return u64::from_be_bytes(point[..8].try_into().expect("cue position"));
        });
        if let Some(sample) = offset.checked_add(extra) {
            facts.chapters.push(ChapterFacts {
                start_secs: sample as f64 / f64::from(rate),
                title: None,
            });
        }
    }
}

/// What:
/// Share the FLAC clock with the playback decoder and skip irrelevant blocks by length.
/// Why:
/// The tag dialog must work without decoding even one frame or reading through the song.
/// In TypeScript,
/// `while (!lastBlock) collectKnownMetadata(readBlock(input))`.
pub(crate) fn read(
    input: &mut (impl Read + Seek),
    facts: &mut AudioFileFacts,
) -> io::Result<()> {
    // Skip the signature already checked by the common dispatch.
    input.seek(SeekFrom::Current(4))?;
    let mut pending = None;
    let mut first = true;
    loop {
        let mut header = [0; 4];
        input.read_exact(&mut header)?;
        let kind = header[0] & 0x7f;
        let size = (u32::from_be_bytes(header) & 0x00ff_ffff) as usize;
        if first {
            if kind != 0 || size != 34 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "missing FLAC STREAMINFO",
                ));
            }
            let mut config = [0; 34];
            input.read_exact(&mut config)?;
            let info = StreamInfo::read(&config)?;
            facts.format_name = "FLAC".to_string();
            facts.sample_rate = Some(info.sample_rate);
            facts.channels = Some(usize::from(info.channels));
            facts.bits_per_sample = Some(u32::from(info.bits_per_sample));
            facts.duration_secs = info.duration_secs();
            if facts.duration_secs.is_none() {
                pending = Some(info);
            }
            first = false;
        } else if matches!(kind, 4..=6) && size <= VISUAL_BYTES_LIMIT {
            let mut body = vec![0; size];
            input.read_exact(&mut body)?;
            match kind {
                4 => vorbis_comments::read(&body, facts),
                5 if size <= TAG_BYTES_LIMIT => {
                    cues(&body, facts.sample_rate.expect("STREAMINFO"), facts)
                }
                6 => facts.pictures.extend(vorbis_comments::picture(&body)),
                _ => {}
            }
        } else {
            input.seek(SeekFrom::Current(size as i64))?;
        }
        if header[0] & 0x80 != 0 {
            if let Some(info) = pending {
                let start = input.stream_position()?;
                facts.duration_secs = info
                    .frames_in_file(input, start)?
                    .map(|frames| return frames as f64 / f64::from(info.sample_rate));
            }
            return Ok(());
        }
    }
}

#[cfg(test)]
#[test]
fn missing_sample_count_uses_the_final_frame_header() {
    let original = include_bytes!("../../../music-player/desktop-app/fixture/tone.flac");
    let mut bytes = original.to_vec();
    bytes[21] &= 0xf0;
    bytes[22..26].fill(0);
    let mut output = AudioFileFacts::default();
    read(&mut std::io::Cursor::new(bytes), &mut output).expect("complete FLAC");
    assert_eq!(output.duration_secs, Some(0.3));
}
