// SPDX-License-Identifier: LGPL-3.0-or-later
//! The player path for Matroska tracks after EBML selected the first audio codec.
//! Opus continues through the same synthesis,
//! gain and seek logic as Ogg Opus.

/// Keep codec initialization,
/// packet reads and first-output validation on one byte handle.
use super::{
    OpusReader,
    Packet,
    Reader,
    codec::Codec,
    elements::invalid,
};
/// The player owns the access policy and the fallback for unsupported input.
use crate::{
    aac,
    opus_playback::Probe,
    playback::{
        Access,
        Opened,
        Track,
    },
};
/// Preserve underlying drive and cancellation errors.
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     An initialized,
///     primed FLAC,
///     AAC or Vorbis stream.
/// Why:
///     The device can ask for its rate,
///     layout and position before consuming any audio.
///     A held source never needs a second open or a look at the end to start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Playback<R> = { reader: Reader<R>, first?: Float32Array, origin?: bigint, wanted: bigint };
/// ```
pub struct Playback<R> {
    /// The shared Matroska cursor,
    /// codec context and seek index.
    reader: Reader<R>,
    /// First nonempty buffer,
    /// delivered once unless a seek replaces it.
    first: Option<Vec<f32>>,
    /// Absolute position of the first audible frame.
    origin: Option<u64>,
    /// Target frame relative to that origin.
    wanted: u64,
    /// Largest compressed packet seen by the player,
    /// in bytes.
    largest: u64,
}

/// Decoder selection and packet delivery to the existing player interface.
impl<R: Read + Seek> Playback<R> {
    /// Select once,
    /// leaving the caller's existing handle available to a fallback on rejection.
    pub(crate) fn probe(
        input: R,
        start: u64,
        access: Access,
    ) -> io::Result<Opened<R>> {
        let reader = match Reader::try_open(input) {
            Ok(parsed) => parsed,
            // Required EBML fields have already identified this container.
            // Preserve their diagnostic when the header is damaged.
            Err((_, error)) if error.kind() == ErrorKind::InvalidData => return Err(error),
            Err((source, error)) => return Self::recover(source, start, error),
        };
        let complete = access == Access::Complete;
        if let Codec::Opus(header) = reader.track.codec {
            let opus = OpusReader {
                reader,
                header,
            };
            return match Probe::from_matroska(opus, start, complete)? {
                Probe::Ready(source) => Ok(Opened::Ready(Box::new(Track::Opus(source)))),
                Probe::Other(source) => Ok(Opened::Other(source)),
            };
        }
        let mut stream = Box::new(Self {
            reader,
            first: None,
            origin: None,
            wanted: 0,
            largest: 0,
        });
        if let Err(error) = stream.prime(complete) {
            return Self::recover(stream.reader.into_inner(), start, error);
        }
        return Ok(Opened::Ready(Box::new(Track::Matroska(stream))));
    }

    /// Hand back an unsupported or incomplete input.
    /// Cancellation and I/O errors propagate.
    fn recover(
        mut source: R,
        start: u64,
        error: io::Error,
    ) -> io::Result<Opened<R>> {
        if !matches!(
            error.kind(),
            ErrorKind::Unsupported | ErrorKind::InvalidData | ErrorKind::UnexpectedEof
        ) {
            return Err(error);
        }
        source.seek(SeekFrom::Start(start))?;
        return Ok(Opened::Other(source));
    }

    /// Probe through any fully discarded packet covering the decoder's initial delay.
    fn prime(
        &mut self,
        complete: bool,
    ) -> io::Result<()> {
        let first = self.next_chunk()?;
        if first.is_empty() {
            return Err(invalid("Matroska track contains no audible samples"));
        }
        self.first = Some(first);
        // As on the previous playback path, use the declared duration for PCM at open.
        // Counting every payload in the last cluster delayed first sound. Each packet
        // still advances the exact sample clock, so reaching EOF resolves fractional ticks.
        let declared_pcm = matches!(self.reader.track.codec, Codec::Pcm(_))
            && self.reader.track.delay == 0
            && self.reader.known_duration_frames().is_some();
        if complete && !declared_pcm {
            self.reader.duration_frames()?;
        }
        return Ok(());
    }

    /// Output frames per second after synthesis.
    pub fn rate(&self) -> u32 {
        return self.reader.track.codec.rate();
    }

    /// Interleaved samples per output frame.
    pub fn channels(&self) -> u16 {
        return self.reader.track.codec.channels();
    }

    /// Seconds from the first sound,
    /// or zero until enough of the file is available.
    pub fn duration_secs(&self) -> f64 {
        let frames = self.reader.known_duration_frames().unwrap_or(0);
        return frames as f64 / f64::from(self.rate());
    }

    /// The player reserves a smaller read-ahead window for files containing moving video.
    pub fn has_video(&self) -> bool {
        return self.reader.has_video();
    }

    /// Largest packet needed by the audio decoder so far.
    pub fn largest_packet_bytes(&self) -> u64 {
        return self.largest;
    }

    /// Serve the primed sound first.
    /// End-of-stream is the only empty return.
    pub fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        if let Some(chunk) = self.first.take() {
            return Ok(chunk);
        }
        while let Some(packet) = self.reader.next_packet()? {
            self.largest = self.largest.max(packet.data.len() as u64);
            if self.origin.is_none()
                && let Codec::Pcm(pcm) = &mut self.reader.track.codec
            {
                pcm.step = packet.decoded_frames;
            }
            let origin = *self.origin.get_or_insert(packet.start_frame);
            let position = packet.start_frame.saturating_sub(origin);
            let before = self.wanted.saturating_sub(position);
            let heard = packet.decoded_frames - packet.trim_start - packet.trim_end;
            let start = packet.trim_start + before.min(u64::from(heard)) as u32;
            // Collect reservoir bytes separately from the synthesis warm-up window.
            if self.wanted != 0
                && let Codec::Mpeg(decoder, _) = &mut self.reader.track.codec
                && before >= u64::from(heard) + decoder.synthesis_history_frames()
            {
                decoder.prime(&packet.data)?;
                continue;
            }
            // Decode even completely trimmed packets to reconstruct overlap on the next packet.
            let samples = decode(&mut self.reader.track.codec, &packet, start)?;
            if !samples.is_empty() {
                self.wanted = 0;
                return Ok(samples);
            }
        }
        return Ok(Vec::new());
    }

    /// Restore codec history before the target.
    /// The packet clock discards encoder
    /// delay only at the real start and supplies exact trims for the final block.
    pub fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        if !seconds.is_finite() {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "Non-finite Matroska seek",
            ));
        }
        let target = (seconds * f64::from(self.rate())).round() as u64;
        let history = match &self.reader.track.codec {
            Codec::Aac(decoder) if decoder.high_efficiency() => {
                // HE-AAC needs the same extended synthesis history as MP4.
                (u64::from(self.rate()) * u64::from(80 + aac::EXTRA_SEEK_HISTORY_MS)).div_ceil(1000)
            }
            // AAC-LC and Vorbis use one complete preceding packet to restore overlap.
            Codec::Aac(decoder) => u64::from(decoder.packet_frames()),
            Codec::Vorbis(decoder) => decoder.max_frames_per_packet() as u64,
            Codec::Flac(_) | Codec::Pcm(_) | Codec::Alac(_) => 0,
            // MPEG Layer III needs the reservoir and previous synthesis state.
            Codec::Mpeg(decoder, _) => decoder.seek_history_frames(None),
            Codec::Opus(_) => return Err(invalid("Opus uses the shared Opus playback path")),
        };
        self.reader.seek_to_frame(target.saturating_sub(history))?;
        match &mut self.reader.track.codec {
            Codec::Aac(decoder) => decoder.reset(),
            Codec::Vorbis(decoder) => decoder.reset(),
            Codec::Mpeg(decoder, _) => decoder.reset(),
            _ => {}
        }
        self.first = None;
        self.wanted = target;
        return Ok(());
    }
}

/// Synthesize a complete packet and return only the audible interval requested by the player.
fn decode(
    codec: &mut Codec,
    packet: &Packet,
    start: u32,
) -> io::Result<Vec<f32>> {
    let front = u64::from(start);
    let back = u64::from(packet.trim_end);
    return match codec {
        Codec::Pcm(pcm) => pcm.decode(&packet.data, start, packet.trim_end),
        Codec::Flac(stream) => stream.decode_packet(&packet.data, front, back),
        Codec::Aac(decoder) => decoder.decode(&packet.data, front, back),
        Codec::Mpeg(decoder, _) => {
            let skip = if start + packet.trim_end == packet.decoded_frames {
                u64::MAX
            } else {
                front
            };
            decoder.decode(&packet.data, skip, back)
        }
        Codec::Alac(decoder) => {
            let mut audio = decoder.decode(&packet.data)?;
            let width = usize::from(decoder.channels());
            let end = audio.len() - packet.trim_end as usize * width;
            let begin = start as usize * width;
            if begin > 0 {
                audio.copy_within(begin..end, 0);
            }
            audio.truncate(end - begin);
            Ok(audio)
        }
        Codec::Vorbis(decoder) => {
            let mut output = decoder.decode(&packet.data)?;
            let width = decoder.channels();
            let end = output
                .len()
                .saturating_sub(packet.trim_end as usize * width);
            let begin = (start as usize * width).min(end);
            if begin > 0 {
                output.copy_within(begin..end, 0);
            }
            output.truncate(end - begin);
            Ok(output)
        }
        Codec::Opus(_) => Err(invalid(
            "Unexpected Opus packet on the alternate Matroska path",
        )),
    };
}
