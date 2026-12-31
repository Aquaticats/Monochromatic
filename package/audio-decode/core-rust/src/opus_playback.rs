//! Decode Ogg,
//! WebM and Matroska Opus through one sample clock.
//!
//! The reader reports each packet's audible range in 48 kHz frames.
//! The decoder
//! sees every packet,
//! even ones made entirely of pre-skip.
//! Only the caller's
//! returned samples are copied.
//! A nearby seek reuses the last decoded packet.

// What: Select a container reader while keeping the codec independent of framing.
// Why: Both containers describe the same compressed packet and two edge trims.
// In TypeScript, `import { ogg, matroska, opus } from "audio-decode"`.
use crate::{
    matroska,
    ogg,
    opus,
};
use oxideav_opus::PRE_ROLL_SAMPLES_48K;
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// Which container signature was found at the start of the stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Container {
    Ogg,
    Matroska,
}

/// Return the original input at its original position on a format the reader cannot claim.
pub enum Probe<R> {
    Ready(Box<Playback<R>>),
    Other(R),
}

/// Store one reader.
/// Its own buffered pages and seek index survive across calls.
enum Reader<R> {
    Ogg(Box<ogg::OpusReader<R>>),
    Matroska(Box<matroska::OpusReader<R>>),
}

impl<R: Read + Seek> Reader<R> {
    fn release(self) -> R {
        return match self {
            Self::Ogg(source) => source.into_inner(),
            Self::Matroska(source) => source.into_inner(),
        };
    }

    fn header(&self) -> ogg::OpusHeader {
        return match self {
            Self::Ogg(source) => *source.header(),
            Self::Matroska(source) => *source.header(),
        };
    }

    fn duration(
        &mut self,
        tail_available: bool,
    ) -> io::Result<Option<u64>> {
        return match self {
            Self::Ogg(source) if tail_available => source.duration_frames(),
            Self::Matroska(source) if tail_available => {
                // A bounded search can end in a long uncued cluster. Preserve
                // the segment duration until playback observes its exact end.
                if let Some(frames) = source.duration_frames()? {
                    return Ok(Some(frames));
                }
                return Ok(source.known_duration_frames());
            }
            Self::Ogg(source) => Ok(source.known_duration_frames()),
            Self::Matroska(source) => Ok(source.known_duration_frames()),
        };
    }

    fn packet(&mut self) -> io::Result<Option<ogg::Packet>> {
        return match self {
            Self::Ogg(source) => source.next_packet(),
            Self::Matroska(source) => source.next_packet(),
        };
    }

    fn seek(
        &mut self,
        frame: u64,
    ) -> io::Result<()> {
        return match self {
            Self::Ogg(source) => source.seek_to_frame(frame),
            Self::Matroska(source) => source.seek_to_frame(frame),
        };
    }
}

/// The range still in the decoder's reusable output,
/// in per-channel frames.
/// The start is relative to the first audible frame,
/// even on cropped streams.
#[derive(Clone, Copy)]
struct Span {
    start: u64,
    offset: usize,
    frames: usize,
}

fn packet_error(error: opus::Error) -> io::Error {
    return io::Error::new(ErrorKind::InvalidData, error);
}

/// A track with a primed first packet and a stable output layout.
pub struct Playback<R> {
    reader: Reader<R>,
    decoder: opus::Decoder,
    origin: Option<u64>,
    duration: Option<u64>,
    largest: u64,
    last: Option<Span>,
    requested: Option<u64>,
    pending: bool,
}

impl<R: Read + Seek> Probe<R> {
    /// What:
    /// Open,
    /// decode the first audible packet,
    /// then publish the stream.
    /// Why:
    /// Until that packet is verified,
    /// a different reader may still need the input.
    /// A held file that is still filling must never fetch its tail just to open.
    /// In TypeScript,
    /// `return tryOpen(input, { container, tailAvailable })`.
    pub fn open(
        mut input: R,
        container: Container,
        tail_available: bool,
    ) -> io::Result<Self> {
        let start = input.stream_position()?;
        return match container {
            Container::Ogg => match ogg::OpusReader::try_open(input) {
                Ok(reader) => Self::from_ogg(reader, start, tail_available),
                Err((original, error)) => Self::recover(original, start, error),
            },
            Container::Matroska => match matroska::OpusReader::try_open(input) {
                Ok(reader) => Self::from_matroska(reader, start, tail_available),
                Err((original, error)) => Self::recover(original, start, error),
            },
        };
    }

    /// Continue from an Ogg identification packet that the shared container probe read.
    pub(crate) fn from_ogg(
        reader: ogg::OpusReader<R>,
        start: u64,
        tail_available: bool,
    ) -> io::Result<Self> {
        return Self::prime_reader(
            Reader::Ogg(Box::new(reader.for_playback())),
            start,
            tail_available,
        );
    }

    /// Continue from a Matroska track selection without re-reading the Segment headers.
    pub(crate) fn from_matroska(
        reader: matroska::OpusReader<R>,
        start: u64,
        tail_available: bool,
    ) -> io::Result<Self> {
        return Self::prime_reader(Reader::Matroska(Box::new(reader)), start, tail_available);
    }

    /// Both containers use the same gain,
    /// priming and rewind-on-failure policy.
    fn prime_reader(
        reader: Reader<R>,
        start: u64,
        tail_available: bool,
    ) -> io::Result<Self> {
        let header = reader.header();
        let decoder = match opus::Decoder::from_stream(header.channels, header.output_gain_q8) {
            Ok(decoder) => decoder,
            Err(error) => {
                return Self::recover(
                    reader.release(),
                    start,
                    io::Error::new(ErrorKind::Unsupported, error),
                );
            }
        };
        let mut playback = Box::new(Playback {
            reader,
            decoder,
            origin: None,
            duration: None,
            largest: 0,
            last: None,
            requested: None,
            pending: false,
        });
        if let Err(error) = playback.prime(tail_available) {
            return Self::recover(playback.reader.release(), start, error);
        }
        return Ok(Self::Ready(playback));
    }

    fn recover(
        mut input: R,
        start: u64,
        error: io::Error,
    ) -> io::Result<Self> {
        match error.kind() {
            ErrorKind::InvalidData | ErrorKind::Unsupported | ErrorKind::UnexpectedEof => {
                input.seek(SeekFrom::Start(start))?;
                return Ok(Self::Other(input));
            }
            _ => return Err(error),
        }
    }
}

impl<R: Read + Seek> Playback<R> {
    fn prime(
        &mut self,
        tail_available: bool,
    ) -> io::Result<()> {
        self.advance()?;
        if !self.pending {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "Opus track has no audible frames",
            ));
        }
        self.duration = self.reader.duration(tail_available)?;
        return Ok(());
    }

    /// Whether the held-file policy must account for a moving picture.
    pub fn has_video(&self) -> bool {
        return matches!(&self.reader, Reader::Matroska(reader) if reader.has_video());
    }

    /// Number of output samples per frame.
    pub fn channels(&self) -> u16 {
        return u16::from(self.reader.header().channels);
    }

    /// Duration without an additional read.
    /// Zero denotes an unknown length.
    pub fn duration_secs(&self) -> f64 {
        return self.duration.unwrap_or_default() as f64 / f64::from(opus::RATE);
    }

    /// Largest encoded packet observed,
    /// for the caller's read-ahead margin.
    pub fn largest_packet_bytes(&self) -> u64 {
        return self.largest;
    }

    /// What:
    /// Walk the requested pre-roll in place until the first audible frame.
    /// Why:
    /// The two packet trims include pre-skip already.
    /// Applying it twice
    /// would move the whole stream and truncate a seek after a cropped start.
    /// In TypeScript,
    /// `const skip = Math.max(0, target - start)`.
    fn advance(&mut self) -> io::Result<()> {
        while let Some(packet) = self.reader.packet()? {
            self.last = None;
            self.largest = self.largest.max(packet.data.len() as u64);
            let channels = usize::from(self.channels());
            let samples = self
                .decoder
                .decode_borrowed(&packet.data)
                .map_err(packet_error)?;
            if samples.len() / channels != packet.decoded_frames as usize {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "Opus frame length disagrees with packet clock",
                ));
            }
            let origin = *self.origin.get_or_insert(packet.start_frame);
            let start = packet.start_frame.saturating_sub(origin);
            let frames = packet.decoded_frames - packet.trim_start - packet.trim_end;
            if frames == 0 {
                continue;
            }
            if let Some(target) = self.requested {
                if target >= start.saturating_add(u64::from(frames)) {
                    continue;
                }
            }
            self.last = Some(Span {
                start,
                offset: packet.trim_start as usize,
                frames: frames as usize,
            });
            self.pending = true;
            return Ok(());
        }
        self.duration = self.reader.duration(false)?.or(self.duration);
        return Ok(());
    }

    /// What:
    /// Return the requested part of a packet,
    /// or an empty vector at EOF.
    /// Why:
    /// The sample slice stays available until the next decode for short seeks.
    /// In TypeScript,
    /// `return samples.slice(first * channels, end * channels)`.
    pub fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        if !self.pending {
            self.advance()?;
        }
        if !self.pending {
            return Ok(Vec::new());
        }
        let Some(span) = self.last else {
            return Ok(Vec::new());
        };
        self.pending = false;
        let skipped = self
            .requested
            .take()
            .unwrap_or_default()
            .saturating_sub(span.start);
        let first = span.offset + skipped as usize;
        let end = span.offset + span.frames;
        let channels = usize::from(self.channels());
        return Ok(self.decoder.samples[first * channels..end * channels].to_vec());
    }

    /// What:
    /// Request a position relative to the start of the audible track.
    /// Why:
    /// RFC 7845 section 4.6 requires 80 ms of prediction history on a jump.
    /// Going forward by less than that is cheaper with the current decoder state.
    /// In TypeScript,
    /// `reader.seek(Math.max(0, requested - preRoll))`.
    pub fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        if !seconds.is_finite() {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "non-finite Opus seek position",
            ));
        }
        let target = (seconds * f64::from(opus::RATE)).round() as u64;
        let history = u64::from(PRE_ROLL_SAMPLES_48K);
        if let Some(last) = self.last {
            let end = last.start.saturating_add(last.frames as u64);
            if target >= last.start && target <= end.saturating_add(history) {
                self.pending = target < end;
                self.requested = Some(target);
                return Ok(());
            }
        }
        let reachable = match self.duration {
            Some(end) => target.min(end),
            None => target,
        };
        self.reader.seek(reachable.saturating_sub(history))?;
        self.decoder.reset();
        self.last = None;
        self.pending = false;
        self.requested = Some(target);
        return Ok(());
    }
}

#[cfg(test)]
#[path = "opus_playback_tests.rs"]
mod tests;
