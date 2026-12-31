//! Read RIFF INFO and ID3 chunks without crossing the sample payload.
//! The audio reader owns the WAVE format and clock.

/// Prepare the same display rows as the general metadata reader.
use crate::ordering::finalize_facts;
/// Construct the rows from the playback header.
use crate::public_types::AudioFileFacts;
/// Import the tag record type and collector.
use crate::tags::{
    TagRecord,
    add_text,
};
/// Use the same WAVE spelling as the general metadata reader.
use crate::words::format_display_name;
/// Share sample sizes,
/// valid bits and block compression with playback.
use monochromatic_audio_decode::wave::WaveReader;
/// Import read and seek traits for the media source.
use std::io::{
    Read,
    Seek,
    SeekFrom,
};
/// Largest tag chunk body read;
/// 256 KiB matches the tag cap in the metadata options.
pub(crate) const TAG_BYTES_LIMIT: usize = 256 * 1024;
/// Most RIFF chunks the walk looks at;
/// 1024 chunk headers of at least 8 bytes each bound the walk to a small read
/// while still reaching tags written after the sound.
const MAX_WAVE_CHUNKS: usize = 1024;
/// Reads RIFF LIST/INFO and id3 chunks when the source starts as a WAV,
/// then seeks the source back to the start.
/// Report whether a WAVE fallback is possible.
#[cfg(test)]
pub(crate) fn collect_wave_tags(
    source: &mut (impl Read + Seek + ?Sized),
    records: &mut Vec<TagRecord>,
) -> bool {
    let mut facts = AudioFileFacts::default();
    let wave = walk_wave_chunks(source, 0, &mut facts).unwrap_or(false);
    records.append(&mut facts.tag_records);
    return source.seek(SeekFrom::Start(0)).is_ok() && wave;
}

/// Reads the first header and walks chunks until a broken length or the chunk bound ends it.
fn walk_wave_chunks(
    source: &mut (impl Read + Seek + ?Sized),
    origin: u64,
    facts: &mut AudioFileFacts,
) -> std::io::Result<bool> {
    let mut header = [0u8; 12];
    source.read_exact(&mut header)?;
    if &header[..4] != b"RIFF" || &header[8..12] != b"WAVE" {
        return Ok(false);
    }
    // Reject metadata outside the declared RIFF extent. Unfinalised files
    // sometimes leave that extent zero, so keep the bounded chunk walk there.
    let extent = u32::from_le_bytes(header[4..8].try_into().expect("RIFF extent"));
    let file_len = (extent != 0).then_some(u64::from(extent) + 8);
    let mut offset: u64 = 12;
    let mut chunks_seen: usize = 0;
    while chunks_seen < MAX_WAVE_CHUNKS {
        chunks_seen += 1;
        let mut chunk_header = [0u8; 8];
        if source.read_exact(&mut chunk_header).is_err() {
            break;
        }
        let chunk_id = [
            chunk_header[0],
            chunk_header[1],
            chunk_header[2],
            chunk_header[3],
        ];
        let length = u32::from_le_bytes([
            chunk_header[4],
            chunk_header[5],
            chunk_header[6],
            chunk_header[7],
        ]);
        let Some(body_start) = offset.checked_add(8) else {
            break;
        };
        let Some(body_end) = body_start.checked_add(u64::from(length)) else {
            break;
        };
        if let Some(end) = file_len
            && body_end > end
        {
            break;
        }
        let next_offset = body_end.saturating_add(u64::from(length & 1));
        if (chunk_id == *b"LIST" || chunk_id == *b"id3 ") && length as usize <= TAG_BYTES_LIMIT {
            let mut body = vec![0u8; length as usize];
            if source.read_exact(&mut body).is_err() {
                break;
            }
            if chunk_id == *b"LIST" {
                if length >= 4 && &body[..4] == b"INFO" {
                    parse_wave_info_body(&body[4..], &mut facts.tag_records);
                }
            } else {
                crate::id3v2::read(&mut std::io::Cursor::new(&body), facts)?;
            }
        }
        let Some(absolute) = origin.checked_add(next_offset) else {
            break;
        };
        if source.seek(SeekFrom::Start(absolute)).is_err() {
            break;
        }
        offset = next_offset;
    }
    return Ok(true);
}

/// Construct the file rows from the same header as the playback path.
pub(crate) fn read(
    mut source: impl Read + Seek,
    mut fields: AudioFileFacts,
) -> Option<AudioFileFacts> {
    let origin = source.stream_position().ok()?;
    walk_wave_chunks(&mut source, origin, &mut fields).ok()?;
    source.seek(SeekFrom::Start(origin)).ok()?;
    let wave = WaveReader::open(source).ok()?;
    let mut facts = AudioFileFacts {
        format_name: format_display_name("wave", None),
        bits_per_sample: wave.linear_bits(),
        float_bits: wave.is_float(),
        sound_bit_rate_bps: wave
            .has_fixed_frame_size()
            .then(|| return wave.bit_rate_bps()),
        sample_rate: Some(wave.rate()),
        channels: Some(usize::from(wave.channels())),
        duration_secs: Some(wave.frames() as f64 / f64::from(wave.rate())),
        ..fields
    };
    finalize_facts(&mut facts);
    return Some(facts);
}

/// Parses one INFO list body into tag records.
fn parse_wave_info_body(
    body: &[u8],
    records: &mut Vec<TagRecord>,
) {
    let mut offset = 0;
    while offset + 8 <= body.len() {
        let chunk_id = [
            body[offset],
            body[offset + 1],
            body[offset + 2],
            body[offset + 3],
        ];
        let length = u32::from_le_bytes([
            body[offset + 4],
            body[offset + 5],
            body[offset + 6],
            body[offset + 7],
        ]) as usize;
        let value_start = offset + 8;
        let Some(value_end) = value_start.checked_add(length) else {
            return;
        };
        if value_end > body.len() {
            return;
        }
        if let Ok(key) = std::str::from_utf8(&chunk_id) {
            let value = String::from_utf8_lossy(&body[value_start..value_end]);
            add_text(records, key, value.trim_end_matches('\0'));
        }
        offset = value_end + (length & 1);
    }
}
