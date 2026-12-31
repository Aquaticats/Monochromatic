//! The previous player's MP3 and ADPCM seek,
//! measured from an already primed source.
//! Native MP3 and WAVE ADPCM tracks use one tick per sample frame.
//! Assert that before converting timestamps.

/// What:
/// the same memory-backed input is supplied to the new and previous readers.
/// Why:
/// storage latency would obscure differences in packet scanning and decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stream = new ReadableStream<Uint8Array>();
/// ```
use std::io::Cursor;
/// What:
/// use the previous player's MPEG demuxer,
/// decoder and accurate sample-based seek.
/// Why:
/// seek speed must include restoring the MP3 reservoir,
/// decoder history and trimming.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type AudioDecoder, type FormatReader, Hint, SeekMode, SeekTo, Timestamp } from "symphonia";
/// ```
use symphonia::core::{
    codecs::audio::{
        AudioDecoder,
        AudioDecoderOptions,
    },
    errors::Error,
    formats::{
        FormatReader,
        SeekMode,
        SeekTo,
        TrackType,
        probe::Hint,
    },
    io::MediaSourceStream,
    units::Timestamp,
};
/// What:
/// the player's common seek helper selects the earlier position and removes pre-roll.
/// Why:
/// replay the same operation as the desktop and Android sources before the migration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dropBeforeThePlace, seekToBeforeThePlace } from "truepeak-core/seek_to_the_place";
/// ```
use truepeak_core::seek_to_the_place::{
    SeeksByFrame,
    drop_before_the_place,
    seek_to_before_the_place,
};

/// What:
/// a borrowing reader tied to the recording and an owned previous decoder.
/// Why:
/// repeated measurements can open the same input without repeatedly copying it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Previous = { reader: FormatReader, decoder: AudioDecoder, track: number, rate: number };
/// ```
pub(super) struct Previous<'a> {
    /// Original demuxer over the borrowed file.
    reader: Box<dyn FormatReader + 'a>,
    /// Original audio decoder preserving its reservoir until a reader seek.
    decoder: Box<dyn AudioDecoder>,
    /// Selected track identifier.
    track: u32,
    /// Original output clock.
    rate: u32,
    /// First timestamp the reader accepts.
    start: i64,
    /// Actual end of the presentation after padding.
    end: Option<i64>,
}

/// Seek on the same 1/rate clock that the old source used for MPEG audio.
impl SeeksByFrame for Previous<'_> {
    /// The original demuxer's failure,
    /// including out-of-range seeks.
    type Failure = Error;
    /// The MP3 demuxer can back up to reference packets before the requested sample.
    fn seek_to_frame(
        &mut self,
        frame: i64,
    ) -> Result<i64, Error> {
        let landed = self.reader.seek(
            SeekMode::Accurate,
            SeekTo::Timestamp {
                ts: Timestamp::new(frame),
                track_id: self.track,
            },
        )?;
        return Ok(landed.actual_ts.get());
    }
}

/// Open and seek without any production dependency on the control implementation.
impl<'a> Previous<'a> {
    /// Prime the first audible block exactly as opening the previous player did.
    pub fn open(bytes: &'a [u8]) -> Self {
        let stream = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
        let reader = symphonia::default::get_probe()
            .probe(&Hint::new(), stream, Default::default(), Default::default())
            .expect("audio probe");
        let track = reader
            .first_track_known_codec(TrackType::Audio)
            .expect("audio track");
        let params = track
            .codec_params
            .as_ref()
            .and_then(|value| return value.audio())
            .expect("codec parameters");
        let rate = params.sample_rate.expect("audio clock");
        let base = track.time_base.expect("audio timebase");
        assert_eq!((base.numer.get(), base.denom.get()), (1, rate));
        let decoder = symphonia::default::get_codecs()
            .make_audio_decoder(params, &AudioDecoderOptions::default())
            .expect("previous audio decoder");
        let start = track.start_ts.get();
        let end = track
            .duration
            .map(|duration| return start + duration.get() as i64);
        let mut source = Self {
            track: track.id,
            reader,
            decoder,
            rate,
            start,
            end,
        };
        // The startup block has to be decoded before measuring the cost of the seek.
        assert!(!source.next(None).is_empty());
        return source;
    }

    /// Decode to the first audible block at the requested position.
    fn next(
        &mut self,
        mut place: Option<i64>,
    ) -> Vec<f32> {
        while let Some(packet) = self.reader.next_packet().expect("previous audio packet") {
            if packet.track_id != self.track {
                continue;
            }
            let start = packet.pts.get() + packet.trim_start.get() as i64;
            let decoded = match self.decoder.decode(&packet) {
                Ok(decoded) => decoded,
                Err(Error::DecodeError(_) | Error::IoError(_)) => continue,
                Err(error) => panic!("previous audio decode: {error}"),
            };
            let channels = decoded.spec().channels().count();
            let mut samples = Vec::new();
            decoded.copy_to_vec_interleaved(&mut samples);
            let audible = drop_before_the_place(&mut place, start, samples, channels);
            if !audible.is_empty() {
                return audible;
            }
        }
        return Vec::new();
    }

    /// Reproduce a seek beyond the already decoded first block and its cache.
    pub fn seek(
        &mut self,
        seconds: f64,
    ) -> Vec<f32> {
        let target = (seconds * f64::from(self.rate)).round() as i64;
        seek_to_before_the_place(target, self.rate, self.start, self.end, self)
            .expect("previous seek");
        self.decoder.reset();
        return self.next(Some(target));
    }
}
