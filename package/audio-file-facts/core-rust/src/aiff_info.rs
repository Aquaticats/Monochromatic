//! Walk AIFF and AIFF-C chunks by declared extent.
//! The COMM reader is shared with playback.
//! SSND can be skipped even when
//! the recording carries an embedded ID3 tag after all of the sound.

use crate::{
    id3v2,
    public_types::AudioFileFacts,
    reading::VISUAL_BYTES_LIMIT,
    tags::add_text,
    wave_info::TAG_BYTES_LIMIT,
};
use monochromatic_audio_decode::aiff::Description;
use std::io::{
    self,
    Cursor,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
/// Gather text and the audio clock without traversing the sample bytes.
/// Why:
/// FORM counts the type and each even-aligned chunk,
/// including padding.
/// In TypeScript,
/// `if (chunk.id === "SSND") seekTo(chunk.end + chunk.padding)`.
pub(crate) fn read(
    input: &mut (impl Read + Seek),
    signature: &[u8; 12],
    facts: &mut AudioFileFacts,
) -> io::Result<()> {
    let kind = &signature[8..];
    let compressed = kind == b"AIFC";
    if !compressed && kind != b"AIFF" {
        return Err(io::Error::new(
            ErrorKind::Unsupported,
            "unknown FORM content",
        ));
    }
    let mut remaining = u64::from(u32::from_be_bytes(
        signature[4..8].try_into().expect("FORM size"),
    ))
    .saturating_sub(4);
    input.seek(SeekFrom::Current(signature.len() as i64))?;
    while remaining >= 8 {
        let mut header = [0; 8];
        input.read_exact(&mut header)?;
        let length = u32::from_be_bytes(header[4..].try_into().expect("chunk size")) as usize;
        let padded = length as u64 + (length & 1) as u64;
        let Some(after) = remaining.checked_sub(8 + padded) else {
            break;
        };
        remaining = after;
        let code = &header[..4];
        let count = match code {
            b"COMM" => length.min(if compressed { 22 } else { 18 }),
            b"ID3 " if length <= VISUAL_BYTES_LIMIT + TAG_BYTES_LIMIT => length,
            b"NAME" | b"AUTH" | b"ANNO" | b"(c) " if length <= TAG_BYTES_LIMIT => length,
            _ => 0,
        };
        if count > 0 {
            let mut data = vec![0; count];
            input.read_exact(&mut data)?;
            if code == b"COMM" {
                let audio = Description::from_comm(&data, compressed)?;
                facts.format_name = "AIFF".to_owned();
                facts.duration_secs = Some(audio.duration_secs());
                facts.sample_rate = Some(audio.rate());
                facts.channels = Some(usize::from(audio.channels()));
                facts.bits_per_sample = audio.bits_per_sample();
                facts.sound_bit_rate_bps = Some(audio.bit_rate_bps());
                facts.float_bits = audio.is_float();
            } else if code == b"ID3 " {
                id3v2::read(&mut Cursor::new(&data), facts)?;
            } else {
                let key = match code {
                    b"NAME" => "TITLE",
                    b"AUTH" => "ARTIST",
                    b"(c) " => "COPYRIGHT",
                    _ => "COMMENT",
                };
                add_text(&mut facts.tag_records, key, &String::from_utf8_lossy(&data));
            }
        }
        if padded > count as u64 {
            input.seek(SeekFrom::Current((padded - count as u64) as i64))?;
        }
    }
    if facts.sample_rate.is_none() {
        return Err(io::Error::new(ErrorKind::InvalidData, "missing AIFF COMM"));
    }
    return Ok(());
}
