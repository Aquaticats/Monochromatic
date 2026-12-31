//! Progressive MP4 playback.
//! Only the caller supplies AAC-LC and ALAC codecs.
//! Decode pre-roll before exposing samples,
//! including fully trimmed AAC blocks.

use crate::{
    aac,
    mp4::{
        Codec,
        Description,
        Reader,
    },
    opus,
    playback::{
        Opened,
        Track,
    },
};
use std::borrow::Cow;
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
/// The same contract for the built-in and caller-supplied packet decoders.
/// Why:
/// Trimming belongs to the MP4 clock.
/// All codecs must return the complete
/// untrimmed block in the declared channel order until the next decode.
/// In TypeScript,
/// `type Decoder = { decode(bytes: Uint8Array): Float32Array; reset(): void }`.
pub trait Decoder: Send {
    fn decode_packet(
        &mut self,
        bytes: &[u8],
    ) -> io::Result<Cow<'_, [f32]>>;
    fn reset(&mut self);
}

/// An adapter for codecs whose implementations are still provided by the player.
pub type Factory = fn(&Description) -> io::Result<Box<dyn Decoder>>;

fn opus_error(error: opus::Error) -> io::Error {
    return io::Error::new(ErrorKind::InvalidData, error);
}

impl Decoder for opus::Decoder {
    fn decode_packet(
        &mut self,
        bytes: &[u8],
    ) -> io::Result<Cow<'_, [f32]>> {
        return self
            .decode_borrowed(bytes)
            .map(Cow::Borrowed)
            .map_err(opus_error);
    }
    fn reset(&mut self) {
        opus::Decoder::reset(self);
    }
}

impl Decoder for aac::Decoder {
    fn decode_packet(
        &mut self,
        bytes: &[u8],
    ) -> io::Result<Cow<'_, [f32]>> {
        return self.decode_borrowed(bytes, 0, 0).map(Cow::Borrowed);
    }
    fn reset(&mut self) {
        aac::Decoder::reset(self);
    }
}

/// Keep the general format dependency outside this library.
fn decoder(
    info: &Description,
    external: Factory,
) -> io::Result<Box<dyn Decoder>> {
    return match info.codec {
        Codec::Opus => Ok(Box::new(
            opus::Decoder::from_stream(info.channels as u8, info.gain_q8).map_err(opus_error)?,
        )),
        Codec::HeAac => Ok(Box::new(aac::Decoder::open(&info.config)?)),
        Codec::Aac | Codec::Alac => external(info),
    };
}

pub struct Playback<R> {
    reader: Reader<R>,
    decoder: Box<dyn Decoder>,
    first: Option<Vec<f32>>,
    wanted: u64,
}

/// The largest movie header in a one-hour stream copied from the 2.5 ms
/// Opus fixture with FFmpeg was 6,142,392 bytes.
/// Round up to a power of two.
/// This also bounds one compressed packet.
/// Larger headers use the fallback.
const ALLOWANCE: usize = 6_142_392_usize.next_power_of_two();

fn fallback<R: Seek>(
    mut input: R,
    start: u64,
    error: io::Error,
) -> io::Result<Opened<R>> {
    if !matches!(
        error.kind(),
        ErrorKind::Unsupported | ErrorKind::UnexpectedEof | ErrorKind::InvalidData
    ) {
        return Err(error);
    }
    input.seek(SeekFrom::Start(start))?;
    return Ok(Opened::Other(input));
}

impl<R: Read + Seek> Playback<R> {
    /// Priming proves that the clock,
    /// configuration and first block agree.
    /// Device failure must stay distinct from an unsupported format.
    pub(crate) fn probe(
        input: R,
        start: u64,
        external: Factory,
    ) -> io::Result<Opened<R>> {
        let reader = match Reader::try_open(input, ALLOWANCE) {
            Ok(reader) => reader,
            Err((source, error)) => return fallback(source, start, error),
        };
        let decoder = match decoder(reader.description(), external) {
            Ok(value) => value,
            Err(error) => return fallback(reader.into_inner(), start, error),
        };
        let mut stream = Self {
            reader,
            decoder,
            first: None,
            wanted: 0,
        };
        let chunk = match stream.next_chunk() {
            Ok(chunk) if !chunk.is_empty() => chunk,
            Ok(_) => {
                return fallback(
                    stream.reader.into_inner(),
                    start,
                    io::Error::new(ErrorKind::InvalidData, "no audible MP4 packet"),
                );
            }
            Err(error) => return fallback(stream.reader.into_inner(), start, error),
        };
        stream.first = Some(chunk);
        return Ok(Opened::Ready(Box::new(Track::Mp4(Box::new(stream)))));
    }

    pub(crate) fn reader(&self) -> &Reader<R> {
        return &self.reader;
    }

    pub(crate) fn duration_secs(&self) -> f64 {
        return self.reader.clock().frames() as f64 / f64::from(self.reader.description().rate);
    }

    /// What:
    /// Intersect the presentation range with the requested start.
    /// Why:
    /// A target inside a packet must not discard the next packet's prefix.
    /// In TypeScript,
    /// `return pcm.slice(max(trim, target - pts), block - padding)`.
    pub(crate) fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        if let Some(chunk) = self.first.take() {
            return Ok(chunk);
        }
        let width = usize::from(self.reader.description().channels);
        while let Some(packet) = self.reader.next_packet()? {
            let number = packet.number;
            let samples = self.decoder.decode_packet(packet.bytes)?;
            if !samples.len().is_multiple_of(width) {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "incomplete MP4 output frame",
                ));
            }
            let decoded = u32::try_from(samples.len() / width)
                .map_err(|_| return io::Error::new(ErrorKind::InvalidData, "MP4 block too long"))?;
            let span = self.reader.clock().packet(number, decoded)?;
            let begin = (i128::from(self.wanted) - span.timestamp).max(i128::from(span.trim_start));
            let end = decoded - span.trim_end;
            if begin >= i128::from(end) {
                continue;
            }
            self.wanted = 0;
            let range = begin as usize * width..end as usize * width;
            // The AAC-LC and ALAC adapters already interleaved these samples.
            // Transfer that allocation directly and trim in place if needed.
            return Ok(match samples {
                Cow::Borrowed(data) => data[range].to_vec(),
                Cow::Owned(mut data) => {
                    if range.start != 0 {
                        data.copy_within(range.clone(), 0);
                    }
                    data.truncate(range.len());
                    data
                }
            });
        }
        return Ok(Vec::new());
    }

    pub(crate) fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        if !seconds.is_finite() {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "non-finite MP4 seek",
            ));
        }
        let info = self.reader.description();
        let target = (seconds * f64::from(info.rate)).round() as u64;
        // Match the player's 80 ms history. The HE-AAC tests require 250 ms
        // total to rebuild the synthesis and parametric stereo state.
        let history_ms = match info.codec {
            Codec::Alac => 0,
            Codec::HeAac => 80 + aac::EXTRA_SEEK_HISTORY_MS,
            _ => 80,
        };
        let history = (u64::from(info.rate) * u64::from(history_ms)).div_ceil(1000);
        // The fallback AAC decoder keeps its perceptual noise generator
        // across resets. Visit exactly the same history even on an overshoot,
        // so the next seek produces the same PCM for a held and a complete file.
        let origin = if info.codec == Codec::Aac {
            target
                .min(self.reader.clock().legacy_seek_end())
                .saturating_sub(history)
        } else if target >= self.reader.clock().frames() {
            target
        } else {
            target.saturating_sub(history)
        };
        self.reader.seek_to_frame(origin);
        self.first = None;
        self.wanted = target;
        self.decoder.reset();
        return Ok(());
    }
}
