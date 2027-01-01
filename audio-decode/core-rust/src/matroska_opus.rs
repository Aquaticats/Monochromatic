// SPDX-License-Identifier: LGPL-3.0-or-later
//! Typed Opus packet access over the same Matroska reader used for playback.

/// A successful selection proves the identification header belongs to this codec.
use super::{
    OpusHeader,
    Packet,
    Reader,
    codec::Codec,
    elements::unsupported,
};
/// Reading and seeking use the caller's existing source.
use std::io::{
    self,
    Read,
    Seek,
};

/// What:
///     A reader with a verified Opus identification record.
/// Why:
///     The shared Opus player also accepts Ogg streams.
///     It can use the same
///     header and packet interface while Matroska selects additional codecs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpusReader<R> = { reader: Reader<R>, header: OpusHeader };
/// ```
pub struct OpusReader<R> {
    /// Common EBML cursor and cluster index.
    pub(super) reader: Reader<R>,
    /// Copied once during codec selection,
    /// so header access never needs a runtime type check.
    pub(super) header: OpusHeader,
}

/// Preserve the public Opus-only contract for tools that consume compressed packets.
impl<R: Read + Seek> OpusReader<R> {
    /// Read the headers and stop at the first cluster.
    pub fn open(source: R) -> io::Result<Self> {
        return Self::try_open(source).map_err(|(_, error)| return error);
    }

    /// Return the original input for unsupported tracks,
    /// including other audio codecs.
    pub fn try_open(source: R) -> Result<Self, (R, io::Error)> {
        let reader = Reader::try_open(source)?;
        let Codec::Opus(header) = reader.track.codec else {
            return Err((
                reader.into_inner(),
                unsupported("First Matroska audio track is not Opus"),
            ));
        };
        return Ok(Self {
            reader,
            header,
        });
    }

    /// Borrow the original input without moving its cursor.
    pub fn get_ref(&self) -> &R {
        return self.reader.input.source.get_ref();
    }

    /// Bytes consumed by the parser,
    /// excluding skipped media and buffered look-ahead.
    pub fn bytes_read(&self) -> u64 {
        return self.reader.input.read;
    }

    /// Initial Opus gain,
    /// layout and decoder history.
    pub fn header(&self) -> &OpusHeader {
        return &self.header;
    }

    /// Track number shared by all returned blocks.
    pub fn track_number(&self) -> u64 {
        return self.reader.track.number;
    }

    /// Encoder delay in decoded frames.
    /// Packet trims already include it.
    pub fn codec_delay_frames(&self) -> u32 {
        return self.reader.track.delay;
    }

    /// Return the original file handle.
    /// Rewind it before another format probe.
    pub fn into_inner(self) -> R {
        return self.reader.into_inner();
    }

    /// Whether the same file also contains moving pictures.
    pub fn has_video(&self) -> bool {
        return self.reader.has_video();
    }

    /// Estimated or measured duration without reading anything further.
    pub fn known_duration_frames(&self) -> Option<u64> {
        return self.reader.known_duration_frames();
    }

    /// Bounded search for the exact audible end on a complete input.
    pub fn duration_frames(&mut self) -> io::Result<Option<u64>> {
        return self.reader.duration_frames();
    }

    /// Position at or before a frame measured from the first audible sample.
    pub fn seek_to_frame(
        &mut self,
        frame: u64,
    ) -> io::Result<()> {
        return self.reader.seek_to_frame(frame);
    }

    /// Return complete Opus packets including the ones fully trimmed from the output.
    pub fn next_packet(&mut self) -> io::Result<Option<Packet>> {
        return self.reader.next_packet();
    }
}
