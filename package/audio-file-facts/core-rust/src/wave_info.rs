//! Walks a seekable WAV file's RIFF chunks before the probe and reads the tags Symphonia drops.
//! Symphonia's WavReader reads LIST/INFO into a local log and then discards it,
//! keeping only external metadata,
//! it skips the "id3 " chunk entirely.
//! Symphonia's WavReader has no RF64 reader,
//! so RF64 files are not read here either.

/// Prepare the same display rows as the general metadata reader.
use crate::ordering::finalize_facts;
/// A native WAVE header fills the shared file facts if the general reader rejects it.
use crate::public_types::AudioFileFacts;
/// Import the tag record type and collector.
use crate::tags::{
    TagRecord,
    collect_tags,
};
/// Use the same WAVE spelling as the general metadata reader.
use crate::words::format_display_name;
/// The player's PCM reader accepts integer samples wider than Symphonia's 32-bit limit.
use monochromatic_audio_decode::wave::WaveReader;
/// Import read and seek traits for the media source.
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};
/// Import Symphonia's byte reader for the ID3 chunk.
use symphonia::core::io::BufReader;
/// Import the media source trait.
use symphonia::core::io::MediaSource;
/// Import the well-known WAV metadata id.
use symphonia::core::meta::well_known::METADATA_ID_WAVE;
/// Import the metadata builder and info types.
use symphonia::core::meta::{
    MetadataBuilder,
    MetadataInfo,
};
/// Import Symphonia's RIFF INFO chunk parser.
use symphonia::default::meta::embedded::riff::parse_riff_info_chunk;
/// Import Symphonia's RIFF ID3 chunk reader.
use symphonia::default::meta::embedded::riff::read_riff_id3_chunk;

/// Largest tag chunk body read;
/// 256 KiB matches the tag cap in the metadata options.
pub(crate) const TAG_BYTES_LIMIT: usize = 256 * 1024;
/// Most RIFF chunks the walk looks at;
/// 1024 chunk headers of at least 8 bytes each bound the walk to a small read
/// while still reaching tags written after the sound.
const MAX_WAVE_CHUNKS: usize = 1024;
/// Metadata description used for the recovered RIFF INFO revision.
const WAVE_INFO: MetadataInfo = MetadataInfo {
    metadata: METADATA_ID_WAVE,
    short_name: "wave",
    long_name: "Waveform Audio File Format",
};

/// Reads RIFF LIST/INFO and id3 chunks when the source starts as a WAV,
/// then seeks the source back to the start.
/// Report whether a WAVE fallback is possible.
pub(crate) fn collect_wave_tags(
    source: &mut dyn MediaSource,
    records: &mut Vec<TagRecord>,
) -> bool {
    if !source.is_seekable() {
        return false;
    }
    let wave = walk_wave_chunks(source, records).unwrap_or(false);
    return source.seek(SeekFrom::Start(0)).is_ok() && wave;
}

/// Reads the first header and walks chunks until a broken length or the chunk bound ends it.
fn walk_wave_chunks(
    source: &mut dyn MediaSource,
    records: &mut Vec<TagRecord>,
) -> std::io::Result<bool> {
    let mut header = [0u8; 12];
    source.read_exact(&mut header)?;
    if &header[..4] != b"RIFF" || &header[8..12] != b"WAVE" {
        return Ok(false);
    }
    let file_len = source.byte_len();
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
                    parse_wave_info_body(&body[4..], records);
                }
            } else {
                parse_id3_body(&body, records);
            }
        }
        if source.seek(SeekFrom::Start(next_offset)).is_err() {
            break;
        }
        offset = next_offset;
    }
    return Ok(true);
}

/// What:
///     Wrap a temporary borrow of the source for Symphonia's boxed MediaSource interface.
/// Why:
///     The failed probe drops its stream.
///     The original handle must remain available
///     for the WAVE reader without reopening it or copying the entire file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Borrowed { constructor(readonly source: MediaSource) {} }
/// ```
pub(crate) struct Borrowed<'a>(pub(crate) &'a mut dyn MediaSource);

/// The probe reads from the existing player source.
impl Read for Borrowed<'_> {
    /// Preserve partial reads and errors from the original source.
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> io::Result<usize> {
        return self.0.read(buffer);
    }
}

/// Metadata inspection can jump past the audio data.
impl Seek for Borrowed<'_> {
    /// Keep the same byte offsets as the underlying file.
    fn seek(
        &mut self,
        position: SeekFrom,
    ) -> io::Result<u64> {
        return self.0.seek(position);
    }
}

/// Preserve the same capabilities the general reader would see when owning the source.
impl MediaSource for Borrowed<'_> {
    /// The underlying reader determines whether seeking is supported.
    fn is_seekable(&self) -> bool {
        return self.0.is_seekable();
    }

    /// Pass along the file's reported length,
    /// including an unknown length.
    fn byte_len(&self) -> Option<u64> {
        return self.0.byte_len();
    }
}

/// Preserve the recovered LIST and id3 tags on PCM files the general probe rejected.
/// The native reader validates the same header layout used for playback without decoding audio.
pub(crate) fn fallback(
    mut source: Box<dyn MediaSource>,
    tag_records: Vec<TagRecord>,
) -> Option<AudioFileFacts> {
    source.rewind().ok()?;
    let wave = WaveReader::open(source).ok()?;
    let mut facts = AudioFileFacts {
        format_name: format_display_name(WAVE_INFO.short_name, None),
        bits_per_sample: Some(wave.bits_per_sample()),
        float_bits: wave.is_float(),
        sound_bit_rate_bps: Some(wave.bit_rate_bps()),
        sample_rate: Some(wave.rate()),
        channels: Some(usize::from(wave.channels())),
        duration_secs: Some(wave.frames() as f64 / f64::from(wave.rate())),
        tag_records,
        ..AudioFileFacts::default()
    };
    finalize_facts(&mut facts);
    return Some(facts);
}

/// Parses one INFO list body into tag records.
fn parse_wave_info_body(
    body: &[u8],
    records: &mut Vec<TagRecord>,
) {
    let mut builder = MetadataBuilder::new(WAVE_INFO);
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
        let _ = parse_riff_info_chunk(chunk_id, &body[value_start..value_end], &mut builder);
        offset = value_end + (length & 1);
    }
    let revision = builder.build();
    collect_tags(&revision.media.tags, false, records);
}

/// Reads one RIFF "id3 " chunk body with Symphonia's ID3v2 reader.
fn parse_id3_body(
    body: &[u8],
    records: &mut Vec<TagRecord>,
) {
    let mut reader = BufReader::new(body);
    let mut side_data = Vec::new();
    let Ok(revision) = read_riff_id3_chunk(&mut reader, &mut side_data) else {
        return;
    };
    collect_tags(&revision.media.tags, false, records);
}
