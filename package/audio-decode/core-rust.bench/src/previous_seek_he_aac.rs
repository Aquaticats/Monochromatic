//! HE-AAC seek control from desktop-app/src/decode.rs and
//! audio-decode/core-rust/src/aac.rs at 22151f56da04.
//! Both arms open the same bytes once.
//! Each jump includes packet lookup,
//! decoder reset,
//! hidden packet synthesis and the first requested samples.

use super::{
    Previous,
    frames_from_ticks,
    seek_to_before_the_place,
};
use crate::compare_playback_cost::{
    CANDIDATE,
    compare_turns,
};
use aac_decoder::{
    AudioSpecificConfig,
    Decoder,
    Ps,
    Sbr,
};
use monochromatic_audio_decode::playback::{
    Access,
    Opened,
    Track,
};
use monochromatic_speed_comparison_in_turns::taking_turns::TakeATurn;
use std::{
    hint::black_box,
    io::Cursor,
    time::{
        Duration,
        Instant,
    },
};
use symphonia::core::{
    formats::{
        TrackType,
        probe::Hint,
    },
    io::MediaSourceStream,
};

struct HighEfficiency {
    config: AudioSpecificConfig,
    raw: Decoder,
}

impl Previous<HighEfficiency> {
    /// This branch used aac-decoder with the profile's actual output clock.
    /// A PS stream expands a single core channel to two presentation channels.
    fn open_he(bytes: &'static [u8]) -> Self {
        let media = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
        let reader = symphonia::default::get_probe()
            .probe(&Hint::new(), media, Default::default(), Default::default())
            .expect("old reader");
        let track = reader
            .first_track_known_codec(TrackType::Audio)
            .expect("track");
        let params = track
            .codec_params
            .as_ref()
            .and_then(|p| return p.audio())
            .expect("AAC");
        let config = AudioSpecificConfig::parse(params.extra_data.as_deref().expect("config"))
            .expect("AudioSpecificConfig");
        let Sbr::Present {
            sample_rate: rate,
        } = config.sbr()
        else {
            panic!("missing SBR in HE-AAC fixture");
        };
        assert_eq!(params.sample_rate, Some(rate));
        let width = if config.ps() == Ps::Present {
            2
        } else {
            config.channels()
        };
        let clock = track.time_base;
        let lowest = frames_from_ticks(clock, rate, track.start_ts.get());
        let highest = track.duration.map(|ticks| {
            return lowest + frames_from_ticks(clock, rate, ticks.get() as i64);
        });
        return Self {
            decoder: HighEfficiency {
                raw: Decoder::new(&config),
                config,
            },
            id: track.id,
            clock,
            lowest,
            highest,
            rate,
            width,
            reader,
        };
    }

    /// Retain the previous player's extra history before its common 80 ms.
    /// Apply both trim fields in output frames before dropping whole packets.
    fn he_at(
        &mut self,
        target: i64,
    ) -> Vec<f32> {
        const EXTRA_MS: i64 = 250 - 80;
        let rate = self.rate;
        let clock = self.clock;
        let before = target.saturating_sub(i64::from(rate) * EXTRA_MS / 1000);
        seek_to_before_the_place(before, rate, self.lowest, self.highest, self).expect("seek");
        self.decoder.raw = Decoder::new(&self.decoder.config);
        return self.read_to_place(target, |decoder, packet| {
            let block = decoder.raw.decode(&packet.data).expect("old HE-AAC");
            let samples = block.interleaved();
            let trim = |ticks: u64| {
                return frames_from_ticks(clock, rate, ticks as i64) as usize * block.channels();
            };
            let front = trim(packet.trim_start.get()).min(samples.len());
            let end = samples
                .len()
                .saturating_sub(trim(packet.trim_end.get()))
                .max(front);
            return samples[front..end].to_vec();
        });
    }
}

struct Jumps {
    candidate: Box<Track<Cursor<&'static [u8]>>>,
    old: Previous<HighEfficiency>,
    targets: [i64; 4],
}

impl Jumps {
    fn jump(
        &mut self,
        target: i64,
    ) -> Vec<f32> {
        let seconds = target as f64 / f64::from(self.candidate.rate());
        self.candidate.seek_seconds(seconds).expect("MP4 seek");
        return self.candidate.next_chunk().expect("sound after MP4 seek");
    }
}

impl TakeATurn for Jumps {
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration> {
        let start = Instant::now();
        for target in self.targets {
            if arm == CANDIDATE {
                black_box(self.jump(target));
            } else {
                black_box(self.old.he_at(target));
            }
        }
        return vec![start.elapsed()];
    }
}

/// HE-AAC seek speed and sample test.
#[cfg(test)]
#[path = "previous_seek_he_aac_tests.rs"]
mod tests;
