//! MPEG-1 and MPEG-2 audio in an MP4 sample entry.
//! Interpret only the header bits that identify a layer,
//! without decoding audio.

use super::body::Body;
use monochromatic_audio_decode::mp4::boxes::{
    field,
    word,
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

/// ISO mp4a object types 0x69 and 0x6b include multiple MPEG audio layers.
/// Read only the first frame header,
/// using the audio track's own chunk
/// offset and rejecting any address outside the declared media data.
pub(super) fn mpeg_name<R: Read + Seek>(
    source: &mut R,
    table: &Body<'_>,
    data: Option<&Range<u64>>,
) -> io::Result<&'static str> {
    const GENERIC: &str = "MPEG audio";
    let Some(media) = data else {
        return Ok(GENERIC);
    };
    let (offsets, width) = if let Some(narrow) = table.child(source, b"stco")? {
        (narrow, size_of::<u32>())
    } else if let Some(wide) = table.child(source, b"co64")? {
        (wide, size_of::<u64>())
    } else {
        return Ok(GENERIC);
    };
    let length = size_of::<[u32; 2]>() + width;
    if offsets.len() < length as u64 {
        return Ok(GENERIC);
    }
    let part = match offsets {
        Body::Memory(bytes) => Body::Memory(&bytes[..length]),
        Body::File(range) => Body::File(range.start..range.start + length as u64),
    };
    let prefix = part.data(source, length)?;
    if word(&prefix, 4)? == 0 {
        return Ok(GENERIC);
    }
    let at = if width == size_of::<u64>() {
        u64::from_be_bytes(field(&prefix, 8)?)
    } else {
        u64::from(word(&prefix, 8)?)
    };
    let mut header = [0; size_of::<u32>()];
    if !media.contains(&at) || media.end - at < header.len() as u64 {
        return Ok(GENERIC);
    }
    source.seek(SeekFrom::Start(at))?;
    source.read_exact(&mut header)?;
    if header[0] != 0xff || header[1] & 0xe0 != 0xe0 {
        return Ok(GENERIC);
    }
    return Ok(match (header[1] >> 1) & 3 {
        1 => "MP3",
        2 => "MP2",
        3 => "MP1",
        _ => GENERIC,
    });
}
