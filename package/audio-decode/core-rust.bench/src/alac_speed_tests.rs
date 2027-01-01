//! D203 compares the integrated Apple Lossless route with the former player.
//! Keep startup,
//! sustained playback and seeking as separate requirements.
//! The reference reads and decodes through the pinned Symphonia fork.

use crate::compare_playback_cost::{
    CANDIDATE,
    compare_phases,
};
use crate::previous_player;
use crate::previous_seek::Previous;
use monochromatic_audio_decode::playback::{
    Access,
    Opened,
    Track,
};
use monochromatic_speed_comparison_in_turns::taking_turns::TakeATurn;
use std::hint::black_box;
use std::io::Cursor;
use std::time::{
    Duration,
    Instant,
};
use symphonia::core::{
    codecs::audio::AudioDecoderOptions,
    formats::{
        TrackType,
        probe::Hint,
    },
    io::MediaSourceStream,
};
use truepeak_core::TruePeakMeter;

type Player = Track<Cursor<&'static [u8]>>;

/// The standalone reader has no outside decoder factory to fall back to.
fn open(
    bytes: &'static [u8],
    access: Access,
) -> Box<Player> {
    let Opened::Ready(player) = Opened::open(Cursor::new(bytes), access).expect("probe") else {
        panic!("shared player did not recognize Apple Lossless");
    };
    assert!(matches!(*player, Track::Mp4(_)));
    return player;
}

/// Read a cold track through first audio or through EOF.
fn play(
    bytes: &'static [u8],
    first: bool,
    access: Access,
) -> Vec<f32> {
    let mut opened = open(bytes, access);
    let mut samples = Vec::new();
    loop {
        let chunk = opened.next_chunk().expect("ALAC playback");
        if first {
            return chunk;
        }
        if chunk.is_empty() {
            return samples;
        }
        samples.extend(chunk);
    }
}

/// Feed the same streaming meter on both paths,
/// without collecting a song.
pub(super) fn peak(
    bytes: &'static [u8],
    access: Access,
    channels: usize,
    shared: bool,
) -> f32 {
    let mut meter = TruePeakMeter::new(channels);
    if shared {
        let mut source = open(bytes, access);
        loop {
            let chunk = source.next_chunk().expect("peak playback");
            if chunk.is_empty() {
                return meter.peak();
            }
            meter.feed(&chunk);
        }
    }
    let media = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
    let mut reader = symphonia::default::get_probe()
        .probe(&Hint::new(), media, Default::default(), Default::default())
        .expect("reference player");
    let track = reader
        .first_track_known_codec(TrackType::Audio)
        .expect("audio");
    let id = track.id;
    let params = track
        .codec_params
        .as_ref()
        .and_then(|item| return item.audio())
        .expect("ALAC");
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(params, &AudioDecoderOptions::default())
        .expect("reference decoder");
    while let Some(packet) = reader.next_packet().expect("packet") {
        if packet.track_id == id {
            let mut output = Vec::<f32>::new();
            decoder
                .decode(&packet)
                .expect("audio")
                .copy_to_vec_interleaved(&mut output);
            meter.feed(&output);
        }
    }
    return meter.peak();
}

/// One seek includes delivery of the first audible samples at the target.
fn jump(
    player: &mut Player,
    frame: usize,
) -> Vec<f32> {
    let seconds = frame as f64 / f64::from(player.rate());
    player.seek_seconds(seconds).expect("seek");
    return player.next_chunk().expect("ALAC after seek");
}

const PHASES: [&str; 4] = ["first", "whole", "seek", "peak"];

/// What:
/// Keep a pair of opened tracks for seek comparisons only.
/// Why:
/// A jump should measure packet location and decoding without reopening the file.
/// In TypeScript,
/// `const timers = [firstSound(), wholeTrack(), repeatedJumps()]`.
struct Batch {
    source: &'static [u8],
    access: Access,
    channels: usize,
    candidate: Box<Player>,
    previous: Previous,
    targets: [usize; 4],
    passes: usize,
    first_passes: usize,
}

impl TakeATurn for Batch {
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration> {
        let mut timings = Vec::new();
        for first in [true, false] {
            let started = Instant::now();
            for _ in 0..if first {
                self.first_passes
            } else {
                self.passes
            } {
                if arm == CANDIDATE {
                    black_box(play(black_box(self.source), first, self.access));
                } else {
                    black_box(previous_player::decode(black_box(self.source), first));
                }
            }
            timings.push(started.elapsed());
        }
        let started = Instant::now();
        for _ in 0..self.passes {
            for target in self.targets {
                if arm == CANDIDATE {
                    black_box(jump(&mut self.candidate, target));
                } else {
                    black_box(self.previous.at(target));
                }
            }
        }
        timings.push(started.elapsed());
        let meter_start = Instant::now();
        for _ in 0..self.passes {
            black_box(peak(
                black_box(self.source),
                self.access,
                self.channels,
                arm == CANDIDATE,
            ));
        }
        timings.push(meter_start.elapsed());
        return timings;
    }
}

/// Verify all PCM against the previous player.
pub(super) fn verify(
    name: &str,
    source: &'static [u8],
    access: Access,
) {
    let expected = previous_player::decode(source, false);
    assert!(!expected.is_empty());
    assert_eq!(play(source, false, access), expected);
    assert_eq!(
        play(source, true, access),
        previous_player::decode(source, true)
    );
    let mut candidate = open(source, access);
    let mut previous = Previous::open(source);
    let channels = usize::from(candidate.channels());
    assert_eq!(
        peak(source, access, channels, true),
        peak(source, access, channels, false)
    );
    let frames = expected.len() / channels;
    assert_eq!(
        candidate.duration_secs(),
        frames as f64 / f64::from(candidate.rate())
    );
    // Alternate directions and include the partial final packet.
    let targets = [frames * 3 / 4, frames / 3, frames - 1, frames / 2];
    for target in targets {
        let actual = jump(&mut candidate, target);
        let offset = target * channels;
        assert!(!actual.is_empty());
        assert_eq!(actual, expected[offset..offset + actual.len()]);
        assert_eq!(actual, previous.at(target));
    }
    eprintln!("{name}: {frames} frames, {channels} channels, every sample equal");
}

/// Time the route against the previous player after its samples matched.
pub(super) fn time(
    name: &str,
    source: &'static [u8],
    access: Access,
    failures: &mut Vec<String>,
) {
    let samples = previous_player::decode(source, false).len();
    assert!(samples != 0);
    measure(name, source, access, samples, failures);
}

/// Run identical interleaved control turns for every ISO audio description.
/// Correctness checks remain specific to the codec's reference samples.
pub(super) fn measure(
    name: &str,
    source: &'static [u8],
    access: Access,
    samples: usize,
    failures: &mut Vec<String>,
) {
    let candidate = open(source, access);
    let previous = Previous::open(source);
    let channels = usize::from(candidate.channels());
    let frames = samples / channels;
    let targets = [frames * 3 / 4, frames / 3, frames - 1, frames / 2];
    // The old PCM reader yields one packet per frame. Keep the same
    // cold-start batch, but one pass already visits 14,400 PCM packets.
    let first_passes = (2_000_000 / samples).clamp(1, 128);
    let single_frame = previous_player::decode(source, true).len() == channels;
    let mut batch = Batch {
        source,
        access,
        channels,
        candidate,
        previous,
        targets,
        passes: if single_frame { 1 } else { first_passes },
        first_passes,
    };
    let labels = PHASES.map(|phase| return format!("{name} {phase}"));
    compare_phases(&labels, &mut batch, failures);
}

#[test]
fn apple_lossless_matches_all_samples() {
    verify(
        "tone.alac.m4a",
        include_bytes!("../../../music-player/desktop-app/fixture/tone.alac.m4a"),
        Access::Complete,
    );
    verify(
        "seek.alac.m4a",
        include_bytes!("../../../music-player/desktop-app/fixture/seek.alac.m4a"),
        Access::Complete,
    );
}

#[test]
fn apple_lossless_meets_previous_player_speed() {
    let mut failures = Vec::new();
    time(
        "tone.alac.m4a",
        include_bytes!("../../../music-player/desktop-app/fixture/tone.alac.m4a"),
        Access::Complete,
        &mut failures,
    );
    time(
        "seek.alac.m4a",
        include_bytes!("../../../music-player/desktop-app/fixture/seek.alac.m4a"),
        Access::Complete,
        &mut failures,
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
