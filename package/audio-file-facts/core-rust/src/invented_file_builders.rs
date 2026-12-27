//! Small invented sound file builders for the package tests.

/// Import the cursor that holds the invented bytes.
use std::io::Cursor;
/// Import the byte counter used by the read-once test.
use std::io::{
    Read,
    Seek,
    SeekFrom,
};
/// Import the shared atomic counter.
use std::sync::Arc;
/// Import the atomic load and store orderings.
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
/// Import the media source trait.
use symphonia::core::io::MediaSource;

/// A cursor that counts every byte read and every seek through it.
pub(crate) struct CountingSource {
    /// The bytes being read.
    pub(crate) inner: Cursor<Vec<u8>>,
    /// Count of bytes read.
    pub(crate) read_bytes: Arc<AtomicUsize>,
    /// Count of seek calls.
    pub(crate) seek_count: Arc<AtomicUsize>,
}

/// Reading and seeking the counted cursor.
impl Read for CountingSource {
    /// Reads bytes and adds the count to the shared total.
    fn read(
        &mut self,
        buf: &mut [u8],
    ) -> std::io::Result<usize> {
        let count = self.inner.read(buf)?;
        self.read_bytes.fetch_add(count, Ordering::Relaxed);
        return Ok(count);
    }
}

/// Seeking within the counted cursor.
impl Seek for CountingSource {
    /// Moves the cursor and counts the seek call.
    fn seek(
        &mut self,
        position: SeekFrom,
    ) -> std::io::Result<u64> {
        self.seek_count.fetch_add(1, Ordering::Relaxed);
        return self.inner.seek(position);
    }
}

/// Telling symphonia the counted cursor is a seekable in-memory source.
impl MediaSource for CountingSource {
    /// Always seekable.
    fn is_seekable(&self) -> bool {
        return true;
    }

    /// Length of the bytes held.
    fn byte_len(&self) -> Option<u64> {
        return Some(self.inner.get_ref().len() as u64);
    }
}

/// Appends a 24-bit big-endian number.
pub(crate) fn push_u24(
    out: &mut Vec<u8>,
    value: u32,
) {
    out.push(((value >> 16) & 0xff) as u8);
    out.push(((value >> 8) & 0xff) as u8);
    out.push((value & 0xff) as u8);
}

/// Computes the FLAC CRC-8 of some header bytes.
pub(crate) fn flac_crc8(bytes: &[u8]) -> u8 {
    let mut crc: u8 = 0;
    for byte in bytes.iter() {
        crc ^= *byte;
        for _ in 0..8 {
            if crc & 0x80 != 0 {
                crc = (crc << 1) ^ 0x07;
            } else {
                crc <<= 1;
            }
        }
    }
    return crc;
}

/// Builds a small FLAC file with Vorbis comments,
/// an optional picture and one frame header.
pub(crate) fn flac_file(
    comments: &[String],
    with_picture: bool,
) -> Vec<u8> {
    let mut out = b"fLaC".to_vec();
    let mut info: Vec<u8> = Vec::new();
    info.extend_from_slice(&4096u16.to_be_bytes());
    info.extend_from_slice(&4096u16.to_be_bytes());
    push_u24(&mut info, 0);
    push_u24(&mut info, 0);
    let packed: u64 = (48_000u64 << 44) | (1u64 << 41) | (15u64 << 36) | 96_000u64;
    info.extend_from_slice(&packed.to_be_bytes());
    info.extend_from_slice(&[0u8; 16]);
    out.push(0x00);
    push_u24(&mut out, 34);
    out.extend_from_slice(&info);
    let mut comments_payload: Vec<u8> = Vec::new();
    let vendor = b"invented";
    comments_payload.extend_from_slice(&(vendor.len() as u32).to_le_bytes());
    comments_payload.extend_from_slice(vendor);
    comments_payload.extend_from_slice(&(comments.len() as u32).to_le_bytes());
    for comment in comments.iter() {
        comments_payload.extend_from_slice(&(comment.len() as u32).to_le_bytes());
        comments_payload.extend_from_slice(comment.as_bytes());
    }
    out.push(if with_picture { 0x04 } else { 0x84 });
    push_u24(&mut out, comments_payload.len() as u32);
    out.extend_from_slice(&comments_payload);
    if with_picture {
        let mut picture: Vec<u8> = Vec::new();
        picture.extend_from_slice(&3u32.to_be_bytes());
        let mime = b"image/jpeg";
        picture.extend_from_slice(&(mime.len() as u32).to_be_bytes());
        picture.extend_from_slice(mime);
        picture.extend_from_slice(&0u32.to_be_bytes());
        picture.extend_from_slice(&1000u32.to_be_bytes());
        picture.extend_from_slice(&1000u32.to_be_bytes());
        picture.extend_from_slice(&24u32.to_be_bytes());
        picture.extend_from_slice(&0u32.to_be_bytes());
        picture.extend_from_slice(&300u32.to_be_bytes());
        picture.extend_from_slice(&vec![0u8; 300]);
        out.push(0x86);
        push_u24(&mut out, picture.len() as u32);
        out.extend_from_slice(&picture);
    }
    let mut frame = vec![0xFF, 0xF8, 0xCA, 0x18, 0x00];
    let crc = flac_crc8(&frame);
    frame.push(crc);
    out.extend_from_slice(&frame);
    out.extend_from_slice(&[0u8; 6]);
    return out;
}

/// Builds a WAV file with PCM format,
/// a RIFF INFO list before the sound and a small data chunk.
pub(crate) fn wav_file(infos: &[(&str, &str)]) -> Vec<u8> {
    return wav_file_layout(infos, false, false, None);
}

/// Builds a WAV file whose RIFF INFO list follows the sound.
pub(crate) fn wav_file_info_after_sound(infos: &[(&str, &str)]) -> Vec<u8> {
    return wav_file_layout(infos, true, false, None);
}

/// Builds a WAV file whose INFO chunk after the sound claims more bytes than the file holds.
pub(crate) fn wav_file_broken_info_length_after_sound(infos: &[(&str, &str)]) -> Vec<u8> {
    return wav_file_layout(infos, true, true, None);
}

/// Builds a WAV file carrying one RIFF "id3 " chunk.
pub(crate) fn wav_file_with_id3(id3: &[u8]) -> Vec<u8> {
    return wav_file_layout(&[], false, false, Some(id3));
}

/// Adds one RIFF chunk with its declared length,
/// padding an odd body to an even boundary.
fn push_wav_chunk(
    out: &mut Vec<u8>,
    kind: &[u8; 4],
    body: &[u8],
    declared: u32,
) {
    out.extend_from_slice(kind);
    out.extend_from_slice(&declared.to_le_bytes());
    out.extend_from_slice(body);
    if body.len() % 2 == 1 {
        out.push(0);
    }
}

/// Builds a WAV file from the layout flags and optional id3 chunk.
fn wav_file_layout(
    infos: &[(&str, &str)],
    info_after_sound: bool,
    broken_length: bool,
    id3: Option<&[u8]>,
) -> Vec<u8> {
    let mut fmt: Vec<u8> = Vec::new();
    fmt.extend_from_slice(&1u16.to_le_bytes());
    fmt.extend_from_slice(&2u16.to_le_bytes());
    fmt.extend_from_slice(&44_100u32.to_le_bytes());
    fmt.extend_from_slice(&(44_100u32 * 4).to_le_bytes());
    fmt.extend_from_slice(&4u16.to_le_bytes());
    fmt.extend_from_slice(&16u16.to_le_bytes());
    let mut list_body = b"INFO".to_vec();
    for info in infos.iter() {
        let mut value = info.1.as_bytes().to_vec();
        value.push(0);
        list_body.extend_from_slice(info.0.as_bytes());
        list_body.extend_from_slice(&(value.len() as u32).to_le_bytes());
        list_body.extend_from_slice(&value);
        if value.len() % 2 == 1 {
            list_body.push(0);
        }
    }
    let declared_list = if broken_length {
        (list_body.len() + 1_000_000) as u32
    } else {
        list_body.len() as u32
    };
    let mut chunks: Vec<u8> = Vec::new();
    push_wav_chunk(&mut chunks, b"fmt ", &fmt, fmt.len() as u32);
    if !info_after_sound {
        push_wav_chunk(&mut chunks, b"LIST", &list_body, declared_list);
    }
    if let Some(tag) = id3 {
        push_wav_chunk(&mut chunks, b"id3 ", tag, tag.len() as u32);
    }
    let data = vec![0u8; 1764];
    push_wav_chunk(&mut chunks, b"data", &data, data.len() as u32);
    if info_after_sound {
        push_wav_chunk(&mut chunks, b"LIST", &list_body, declared_list);
    }
    let total = 4 + chunks.len();
    let mut out = b"RIFF".to_vec();
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(&chunks);
    return out;
}

/// Builds an ID3v2.3 tag with the given text frames.
pub(crate) fn id3v2_file(frames: &[(&str, &str)]) -> Vec<u8> {
    let mut body: Vec<u8> = Vec::new();
    for frame in frames.iter() {
        let mut payload = vec![0u8];
        payload.extend_from_slice(frame.1.as_bytes());
        body.extend_from_slice(frame.0.as_bytes());
        body.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        body.extend_from_slice(&[0u8, 0u8]);
        body.extend_from_slice(&payload);
    }
    let size = body.len() as u32;
    let mut tag = b"ID3".to_vec();
    tag.push(3);
    tag.push(0);
    tag.push(0);
    tag.push(((size >> 21) & 0x7f) as u8);
    tag.push(((size >> 14) & 0x7f) as u8);
    tag.push(((size >> 7) & 0x7f) as u8);
    tag.push((size & 0x7f) as u8);
    tag.extend_from_slice(&body);
    return tag;
}

/// Builds an ID3v1 tag of 128 bytes with a track number.
pub(crate) fn id3v1_tag(
    title: &str,
    artist: &str,
    album: &str,
    year: &str,
    track: u8,
) -> Vec<u8> {
    let mut buf = vec![0u8; 128];
    buf[..3].copy_from_slice(b"TAG");
    buf[3..3 + title.len()].copy_from_slice(title.as_bytes());
    buf[33..33 + artist.len()].copy_from_slice(artist.as_bytes());
    buf[63..63 + album.len()].copy_from_slice(album.as_bytes());
    buf[93..93 + year.len()].copy_from_slice(year.as_bytes());
    buf[126] = track;
    buf[127] = 13;
    return buf;
}

/// Builds a footer-only APEv2 tag with text items.
pub(crate) fn ape_tag(items: &[(&str, &str)]) -> Vec<u8> {
    let mut payload: Vec<u8> = Vec::new();
    for item in items.iter() {
        payload.extend_from_slice(&(item.1.len() as u32).to_le_bytes());
        payload.extend_from_slice(&0u32.to_le_bytes());
        payload.extend_from_slice(item.0.as_bytes());
        payload.push(0);
        payload.extend_from_slice(item.1.as_bytes());
    }
    let mut out = payload.clone();
    out.extend_from_slice(b"APETAGEX");
    out.extend_from_slice(&2000u32.to_le_bytes());
    out.extend_from_slice(&((payload.len() + 32) as u32).to_le_bytes());
    out.extend_from_slice(&(items.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x4000_0000u32.to_le_bytes());
    out.extend_from_slice(&[0u8; 8]);
    return out;
}

/// Builds an MPEG-1 Layer III 128 kbit/s 44.1 kHz stereo frame of silent bytes.
pub(crate) fn mp3_frame() -> Vec<u8> {
    let mut frame = vec![0xFF, 0xFB, 0x90, 0x00];
    frame.resize(417, 0);
    return frame;
}

/// Builds two MPEG frames,
/// the second one needed by Symphonia's probe to confirm the sync word.
pub(crate) fn mp3_frames() -> Vec<u8> {
    let mut frames = mp3_frame();
    frames.extend_from_slice(&mp3_frame());
    return frames;
}
