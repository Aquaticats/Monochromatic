//! Progressive and fragmented MP4 playback.
//! Decode pre-roll before exposing samples,
//! including fully trimmed AAC blocks.

use crate::{
    aac,
    alac,
    flac,
    mp3,
    mp4::{
        Codec,
        Description,
        Pcm,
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
/// The decoder for the selected MP4 sample description.
/// Why:
/// The MP4 reader owns presentation trims and drops fully hidden packets
/// only after they have advanced the decoder.
/// In TypeScript,
/// `type Decoder = OpusDecoder | AacDecoder | AlacDecoder`.
enum Decoder {
    Opus(Box<opus::Decoder>),
    Aac(Box<aac::Decoder>),
    Alac(Box<alac::Decoder>),
    MpegAudio(Box<mp3::PacketDecoder>),
    Flac(flac::StreamInfo),
    Pcm(Pcm),
}

fn opus_error(error: opus::Error) -> io::Error {
    return io::Error::new(ErrorKind::InvalidData, error);
}

impl Decoder {
    fn open(info: &Description) -> io::Result<Self> {
        return Ok(match info.codec {
            Codec::Pcm(layout) => Self::Pcm(layout),
            Codec::Flac(stream) => Self::Flac(stream),
            Codec::MpegAudio => {
                Self::MpegAudio(Box::new(mp3::PacketDecoder::new(info.rate, info.channels)?))
            }
            Codec::Opus => Self::Opus(Box::new(
                opus::Decoder::from_stream(info.channels as u8, info.gain_q8)
                    .map_err(opus_error)?,
            )),
            Codec::Aac | Codec::HeAac => Self::Aac(Box::new(aac::Decoder::open(&info.config)?)),
            Codec::Alac => {
                let decoder = alac::Decoder::open(&info.config)?;
                if decoder.rate() != info.rate || decoder.channels() != info.channels {
                    return Err(io::Error::new(
                        ErrorKind::InvalidData,
                        "inconsistent ALAC output layout",
                    ));
                }
                Self::Alac(Box::new(decoder))
            }
        });
    }

    fn decode_packet(
        &mut self,
        bytes: &[u8],
    ) -> io::Result<Cow<'_, [f32]>> {
        return match self {
            Self::Pcm(layout) => layout.decode(bytes).map(Cow::Owned),
            Self::Flac(stream) => stream.decode_packet(bytes, 0, 0).map(Cow::Owned),
            Self::MpegAudio(decoder) => decoder.decode(bytes, 0, 0).map(Cow::Owned),
            Self::Opus(decoder) => decoder
                .decode_borrowed(bytes)
                .map(Cow::Borrowed)
                .map_err(opus_error),
            Self::Aac(decoder) => decoder.decode(bytes, 0, 0).map(Cow::Owned),
            Self::Alac(decoder) => decoder.decode(bytes).map(Cow::Owned),
        };
    }

    fn reset(&mut self) {
        match self {
            Self::Opus(decoder) => decoder.reset(),
            Self::Aac(decoder) => decoder.reset(),
            Self::MpegAudio(decoder) => decoder.reset(),
            // ALAC stores all predictor coefficients and history in the packet.
            Self::Alac(_) | Self::Pcm(_) | Self::Flac(_) => {}
        }
    }
}

pub struct Playback<R> {
    reader: Reader<R>,
    decoder: Decoder,
    first: Option<Vec<f32>>,
    wanted: u64,
    grouped: bool,
    /// Hidden packets before this number restore MPEG main data or AAC overlap.
    prime_until: u32,
}

/// FFmpeg n9.1 looping tone-short-2.5.mp4 with stream copy for two hours
/// produced a 12,284,068-byte movie.
/// Round up for retained playback tables.
/// Artwork and padding can exceed this allowance because the reader skips them.
pub(crate) const METADATA_LIMIT: usize = 12_284_068_usize.next_power_of_two();
/// Keep the previous per-packet limit derived from the one-hour copy.
pub(crate) const PACKET_LIMIT: usize = 6_142_392_usize.next_power_of_two();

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
        tail_available: bool,
    ) -> io::Result<Opened<R>> {
        let opened = Reader::open(input, METADATA_LIMIT, PACKET_LIMIT, tail_available);
        let reader = match opened {
            Ok(reader) => reader,
            Err((source, error)) => return fallback(source, start, error),
        };
        let decoder = match Decoder::open(reader.description()) {
            Ok(value) => value,
            Err(error) => return fallback(reader.into_inner(), start, error),
        };
        let mut stream = Self {
            reader,
            decoder,
            first: None,
            wanted: 0,
            grouped: false,
            prime_until: 0,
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
        return self.reader.duration_frames().unwrap_or(0) as f64
            / f64::from(self.reader.description().rate);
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
        let pcm = matches!(self.decoder, Decoder::Pcm(_));
        while let Some(packet) = self.reader.next_group(self.grouped)? {
            let number = packet.number;
            if number < self.prime_until {
                match &mut self.decoder {
                    Decoder::MpegAudio(decoder) => {
                        decoder.prime(packet.bytes)?;
                        continue;
                    }
                    Decoder::Aac(decoder) => {
                        // Preserve the same timing validation for an overlap-only block.
                        decoder.decode(packet.bytes, u64::MAX, 0)?;
                        self.reader.clock().packet(number, decoder.packet_frames())?;
                        continue;
                    }
                    _ => {}
                }
            }
            let samples = self.decoder.decode_packet(packet.bytes)?;
            if !samples.len().is_multiple_of(width) {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "incomplete MP4 output frame",
                ));
            }
            let decoded = u32::try_from(samples.len() / width)
                .map_err(|_| return io::Error::new(ErrorKind::InvalidData, "MP4 block too long"))?;
            let span = if pcm {
                self.reader.clock().pcm(number, decoded)?
            } else {
                self.reader.clock().packet(number, decoded)?
            };
            let begin = (i128::from(self.wanted) - span.timestamp).max(i128::from(span.trim_start));
            let end = decoded - span.trim_end;
            if begin >= i128::from(end) {
                continue;
            }
            self.wanted = 0;
            self.grouped = true;
            let range = begin as usize * width..end as usize * width;
            // The AAC and ALAC decoders already interleaved these samples.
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
            Codec::Alac | Codec::Pcm(_) | Codec::Flac(_) => 0,
            Codec::HeAac => 80 + aac::EXTRA_SEEK_HISTORY_MS,
            _ => 80,
        };
        let ordinary = (u64::from(info.rate) * u64::from(history_ms)).div_ceil(1000);
        let history = if let Decoder::Aac(decoder) = &self.decoder
            && !decoder.high_efficiency()
        {
            // Like ADTS, AAC-LC needs the preceding transform's overlap.
            // Use its configured frame length, including 960-sample streams.
            self.prime_until = self.reader.clock().packet_at(target).unwrap_or(0);
            u64::from(decoder.packet_frames())
        } else if let Decoder::MpegAudio(decoder) = &self.decoder {
            // Layer III uses two synthesis frames plus up to 511 bytes of
            // main data from earlier packets. At low bit rates that prefix
            // spans much more than the player's ordinary 80 ms pre-roll.
            let synthesis = decoder.synthesis_history_frames();
            let earliest = target.saturating_sub(synthesis);
            self.prime_until = if earliest > 0 {
                self.reader.clock().packet_at(earliest).unwrap_or(0)
            } else {
                0
            };
            let size = self.reader.fixed_packet_bytes(synthesis / 2);
            ordinary.max(decoder.seek_history_frames(size))
        } else {
            ordinary
        };
        // A reset now discards all AAC history, including perceptual noise.
        // An overshoot can go directly to EOF without reconstructing a tail.
        let origin = if self.reader.fully_indexed() && target >= self.reader.clock().frames() {
            target
        } else {
            target.saturating_sub(history)
        };
        self.reader.seek_to_frame(origin);
        self.first = None;
        self.grouped = false;
        self.wanted = target;
        self.decoder.reset();
        return Ok(());
    }
}
