//! Seek control from the pre-port player's decode_seek.rs and decode.rs.
//! Use the pinned Symphonia reader,
//! packet timestamp conversion,
//! decoder reset
//! and shared pre-roll and output trimming rules.

use std::io::Cursor;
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
    units::{
        TimeBase,
        Timestamp,
    },
};
use truepeak_core::{
    held_container::{
        frames_from_ticks,
        ticks_from_frames,
    },
    seek_to_the_place::{
        SeeksByFrame,
        drop_before_the_place,
        seek_to_before_the_place,
    },
};

/// Keep a single opened track for repeated jumps on the old player path.
pub(super) struct Previous {
    reader: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    id: u32,
    clock: Option<TimeBase>,
    rate: u32,
    width: usize,
    lowest: i64,
    highest: Option<i64>,
}

/// What:
/// The old player asks the format reader for an accurate timestamp.
/// Why:
/// Reuse the same pre-roll,
/// including any retry that moves farther back.
/// In TypeScript,
/// `return reader.seek({track, timestamp}).actualTimestamp`.
impl SeeksByFrame for Previous {
    type Failure = Error;

    fn seek_to_frame(
        &mut self,
        frame: i64,
    ) -> Result<i64, Error> {
        let ticks = ticks_from_frames(self.clock, self.rate, frame);
        let landed = self.reader.seek(
            SeekMode::Accurate,
            SeekTo::Timestamp {
                ts: Timestamp::new(ticks),
                track_id: self.id,
            },
        )?;
        return Ok(frames_from_ticks(
            self.clock,
            self.rate,
            landed.actual_ts.get(),
        ));
    }
}

impl Previous {
    /// Opening belongs to the cold-start measurements,
    /// outside the seek timer.
    pub(super) fn open(bytes: &'static [u8]) -> Self {
        let media = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
        let reader = symphonia::default::get_probe()
            .probe(&Hint::new(), media, Default::default(), Default::default())
            .expect("reference container");
        let track = reader
            .first_track_known_codec(TrackType::Audio)
            .expect("audio");
        let params = track
            .codec_params
            .as_ref()
            .and_then(|p| return p.audio())
            .expect("audio parameters");
        let decoder = symphonia::default::get_codecs()
            .make_audio_decoder(params, &AudioDecoderOptions::default())
            .expect("reference decoder");
        let rate = params.sample_rate.expect("rate");
        let width = params.channels.as_ref().expect("channels").count();
        let clock = track.time_base;
        let lowest = frames_from_ticks(clock, rate, track.start_ts.get());
        let highest = track.duration.map(|duration| {
            return lowest + frames_from_ticks(clock, rate, duration.get() as i64);
        });
        return Self {
            clock,
            lowest,
            highest,
            rate,
            width,
            id: track.id,
            reader,
            decoder,
        };
    }

    /// Seek through the first audible packet at the requested relative position.
    pub(super) fn at(
        &mut self,
        frame: usize,
    ) -> Vec<f32> {
        let target = frame as i64;
        seek_to_before_the_place(target, self.rate, self.lowest, self.highest, self)
            .expect("reference seek");
        self.decoder.reset();
        let mut goal = Some(target);
        while let Some(packet) = self.reader.next_packet().expect("reference packet") {
            if packet.track_id != self.id {
                continue;
            }
            let mut output = Vec::<f32>::new();
            self.decoder
                .decode(&packet)
                .expect("reference audio")
                .copy_to_vec_interleaved(&mut output);
            let from = packet.pts.get() + packet.trim_start.get() as i64;
            let start = frames_from_ticks(self.clock, self.rate, from);
            let kept = drop_before_the_place(&mut goal, start, output, self.width);
            if !kept.is_empty() {
                return kept;
            }
        }
        return Vec::new();
    }
}
