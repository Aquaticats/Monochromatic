//! Seek control from the pre-port player's decode_seek.rs and decode.rs.
//! Use the pinned Symphonia reader,
//! packet timestamp conversion,
//! decoder reset
//! and shared pre-roll and output trimming rules.

use crate::previous_clock::{
    frames_from_ticks,
    ticks_from_frames,
};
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
    packet::Packet,
    units::{
        TimeBase,
        Timestamp,
    },
};
use truepeak_core::seek_to_the_place::{
    SeeksByFrame,
    drop_before_the_place,
    seek_to_before_the_place,
};

#[path = "previous_seek_he_aac.rs"]
mod he_aac;

/// Keep a single opened track for repeated jumps on the old player path.
pub(super) struct Previous<D = Box<dyn AudioDecoder>> {
    reader: Box<dyn FormatReader>,
    decoder: D,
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
impl<D> SeeksByFrame for Previous<D> {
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
        let mut reader = symphonia::default::get_probe()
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
        let mut decoder = symphonia::default::get_codecs()
            .make_audio_decoder(params, &AudioDecoderOptions::default())
            .expect("reference decoder");
        let id = track.id;
        let start = track.start_ts.get();
        let duration = track.duration;
        let clock = track.time_base;
        // The old reader leaves MOV MP3 channels unset. The previous player
        // took its final layout from the first successfully decoded block.
        let (rate, width) =
            if let (Some(rate), Some(layout)) = (params.sample_rate, params.channels.as_ref()) {
                (rate, layout.count())
            } else {
                loop {
                    let packet = reader
                        .next_packet()
                        .expect("reference packet")
                        .expect("first sound");
                    if packet.track_id == id {
                        let block = decoder.decode(&packet).expect("reference layout");
                        let spec = block.spec();
                        break (spec.rate(), spec.channels().count());
                    }
                }
            };
        let lowest = frames_from_ticks(clock, rate, start);
        let highest = duration.map(|ticks| {
            return lowest + frames_from_ticks(clock, rate, ticks.get() as i64);
        });
        return Self {
            clock,
            lowest,
            highest,
            rate,
            width,
            id,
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
        return self.read_to_place(target, |decoder, packet| {
            let mut output = Vec::<f32>::new();
            decoder
                .decode(packet)
                .expect("reference audio")
                .copy_to_vec_interleaved(&mut output);
            return output;
        });
    }
}

impl<D> Previous<D> {
    /// Keep packet selection and presentation trimming identical for
    /// the Symphonia registry and the separate HE-AAC control.
    fn read_to_place(
        &mut self,
        target: i64,
        decode: impl Fn(&mut D, &Packet) -> Vec<f32>,
    ) -> Vec<f32> {
        let mut goal = Some(target);
        while let Some(packet) = self.reader.next_packet().expect("reference packet") {
            if packet.track_id != self.id {
                continue;
            }
            let output = decode(&mut self.decoder, &packet);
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
