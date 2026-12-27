//! Captures the header bytes read once and recovers RIFF INFO tags from a WAV header.
//! Symphonia's WavReader reads INFO chunks into a local log and then discards that log,
//! keeping only external metadata,
//! so the package parses the captured header with Symphonia's own RIFF INFO parser.

/// Import the tag record type and collector.
use crate::tags::{
    TagRecord,
    collect_tags,
};
/// Import read and seek traits for the media source wrapper.
use std::io::{
    Read,
    Seek,
    SeekFrom,
};
/// Import the mutex shared with the header capture.
use std::sync::{
    Arc,
    Mutex,
};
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

/// Largest header prefix kept for recovering WAV tags;
/// 1 MiB covers RIFF INFO headers under the 256 KiB tag cap.
pub(crate) const CAPTURED_HEADER_BYTES: usize = 1024 * 1024;

/// Metadata description used for the recovered RIFF INFO revision.
const WAVE_INFO: MetadataInfo = MetadataInfo {
    metadata: METADATA_ID_WAVE,
    short_name: "wave",
    long_name: "Waveform Audio File Format",
};

/// A media source that records the first bytes read while forwarding every call.
pub(crate) struct RecordingSource {
    /// The real source below.
    inner: Box<dyn MediaSource>,
    /// Bytes captured from the start of the file.
    captured: Arc<Mutex<Vec<u8>>>,
    /// Current position in the source.
    position: u64,
}

/// Reading and seeking the wrapped source.
impl RecordingSource {
    /// Wraps a source and returns the shared capture handle.
    pub(crate) fn new(inner: Box<dyn MediaSource>) -> (RecordingSource, Arc<Mutex<Vec<u8>>>) {
        let captured = Arc::new(Mutex::new(Vec::new()));
        let source = RecordingSource {
            inner,
            captured: Arc::clone(&captured),
            position: 0,
        };
        return (source, captured);
    }

    /// Copies one read into the capture.
    fn record(
        &self,
        position: u64,
        bytes: &[u8],
    ) {
        let start = match usize::try_from(position) {
            Ok(value) if value < CAPTURED_HEADER_BYTES => value,
            _ => return,
        };
        let end = start.saturating_add(bytes.len()).min(CAPTURED_HEADER_BYTES);
        let Ok(mut buffer) = self.captured.lock() else {
            return;
        };
        if buffer.len() < end {
            buffer.resize(end, 0);
        }
        buffer[start..end].copy_from_slice(&bytes[..end - start]);
    }
}

/// Reading through the wrapped source.
impl Read for RecordingSource {
    /// Reads bytes and records them before returning them.
    fn read(
        &mut self,
        buf: &mut [u8],
    ) -> std::io::Result<usize> {
        let count = self.inner.read(buf)?;
        self.record(self.position, &buf[..count]);
        self.position += count as u64;
        return Ok(count);
    }
}

/// Seeking the wrapped source.
impl Seek for RecordingSource {
    /// Moves the inner source and keeps the recorded position in step.
    fn seek(
        &mut self,
        position: SeekFrom,
    ) -> std::io::Result<u64> {
        let moved = self.inner.seek(position)?;
        self.position = moved;
        return Ok(moved);
    }
}

/// Forwarding source facts to Symphonia.
impl MediaSource for RecordingSource {
    /// Matches the inner source.
    fn is_seekable(&self) -> bool {
        return self.inner.is_seekable();
    }

    /// Matches the inner source length.
    fn byte_len(&self) -> Option<u64> {
        return self.inner.byte_len();
    }
}

/// Parses RIFF INFO chunks from captured header bytes and appends their tags.
pub(crate) fn collect_captured_wave_info(
    captured: &Arc<Mutex<Vec<u8>>>,
    records: &mut Vec<TagRecord>,
) {
    let Ok(bytes) = captured.lock() else {
        return;
    };
    if bytes.len() < 12 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return;
    }
    let mut offset = 12;
    while offset + 8 <= bytes.len() {
        let chunk_id = &bytes[offset..offset + 4];
        let length = u32::from_le_bytes([
            bytes[offset + 4],
            bytes[offset + 5],
            bytes[offset + 6],
            bytes[offset + 7],
        ]) as usize;
        let body_start = offset + 8;
        let Some(body_end) = body_start.checked_add(length) else {
            return;
        };
        if body_end > bytes.len() {
            return;
        }
        if chunk_id == b"LIST" && length >= 4 && &bytes[body_start..body_start + 4] == b"INFO" {
            parse_wave_info_body(&bytes[body_start + 4..body_end], records);
            return;
        }
        offset = body_end + (length & 1);
    }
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
