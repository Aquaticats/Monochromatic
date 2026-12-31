//! Compare the header work before setting a held file's moving-picture read-ahead budget.
//! Keep all Symphonia types inside the previous-player control.

use crate::compare_playback_cost::compare_turns;
use monochromatic_audio_decode::{
    matroska,
    mp4,
};
use monochromatic_speed_comparison_in_turns::taking_turns::TakeATurn;
use std::{
    hint::black_box,
    io::{
        Cursor,
        Read,
        Seek,
    },
    time::{
        Duration,
        Instant,
    },
};
use symphonia::core::{
    codecs::{
        CodecParameters,
        video::{
            VideoCodecId,
            well_known::CODEC_ID_MJPEG,
        },
    },
    common::FourCc,
    formats::{
        TrackType,
        probe::Hint,
    },
    io::MediaSourceStream,
};

/// Previous truepeak-core limit_picture_room_of_held through the duration and video check.
fn previous(data: &[u8]) -> Option<f64> {
    let stream = MediaSourceStream::new(Box::new(Cursor::new(data)), Default::default());
    let reader = symphonia::default::get_probe()
        .probe(&Hint::new(), stream, Default::default(), Default::default())
        .expect("previous player probe");
    let audio = reader.first_track_known_codec(TrackType::Audio)?;
    let video = reader.tracks().iter().any(|track| {
        let Some(CodecParameters::Video(params)) = &track.codec_params else {
            return false;
        };
        let still = [
            CODEC_ID_MJPEG,
            VideoCodecId::new(FourCc::new(*b"png ")),
            VideoCodecId::new(FourCc::new(*b"jpeg")),
            VideoCodecId::new(FourCc::new(*b"jpe ")),
            VideoCodecId::new(FourCc::new(*b"webp")),
            VideoCodecId::new(FourCc::new(*b"gif ")),
        ];
        return !still.contains(&params.codec);
    });
    if !video {
        return None;
    }
    let rate = audio.codec_params.as_ref()?.audio()?.sample_rate;
    if let (Some(frames), Some(hz)) = (audio.num_frames, rate)
        && hz != 0
    {
        return Some(frames as f64 / f64::from(hz));
    }
    let info = reader.media_info();
    let time = info.time_base?.calc_duration(info.duration?)?;
    return Some(time.as_nanos() as f64 / 1_000_000_000.0);
}

/// Include the initial signature read the background probe performs on both platforms.
fn current(data: &[u8]) -> Option<f64> {
    let mut cursor = Cursor::new(data);
    let mut signature = [0; 8];
    cursor.read_exact(&mut signature).expect("header");
    if &signature[4..] == b"ftyp" {
        return mp4::moving_picture_duration(&mut cursor).expect("MP4 header");
    }
    cursor.rewind().expect("rewind");
    return matroska::moving_picture_duration(&mut cursor).expect("Matroska header");
}

/// As in the startup gates,
/// time a batch of separate opens on identical in-memory bytes.
struct Probe<'a>(&'a [u8]);

impl TakeATurn for Probe<'_> {
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration> {
        let inspect = if arm == 1 { current } else { previous };
        let start = Instant::now();
        for _ in 0..128 {
            black_box(inspect(black_box(self.0)));
        }
        return vec![start.elapsed()];
    }
}

#[test]
fn held_picture_header_preserves_room_inputs_and_probe_cost() {
    let mut failures = Vec::new();
    // The same test executable runs on an Android device with no checkout.
    // Embed these short, generated inputs just like the playback controls.
    let fixtures: &[(&str, &[u8])] = &[
        (
            "test-pattern-with-sound.webm",
            include_bytes!(
                "../../../music-player/desktop-app/fixture/test-pattern-with-sound.webm"
            ),
        ),
        (
            "first-sound.mkv",
            include_bytes!("../../../music-player/desktop-app/fixture/first-sound.mkv"),
        ),
        (
            "picture-only.webm",
            include_bytes!("../../../music-player/desktop-app/fixture/picture-only.webm"),
        ),
        (
            "tone.mka",
            include_bytes!("../../../music-player/desktop-app/fixture/tone.mka"),
        ),
        (
            "tone-cover.m4a",
            include_bytes!("../../../music-player/desktop-app/fixture/tone-cover.m4a"),
        ),
        (
            "tone.aac.m4a",
            include_bytes!("../../../music-player/desktop-app/fixture/tone.aac.m4a"),
        ),
    ];
    for &(name, file) in fixtures {
        let control = previous(file);
        assert_eq!(
            control.is_some(),
            matches!(name, "test-pattern-with-sound.webm" | "first-sound.mkv")
        );
        assert_eq!(control, current(file), "{name} picture duration");
        compare_turns(
            &format!("{name} held picture probe"),
            &mut Probe(file),
            &mut failures,
        );
    }
    assert!(failures.is_empty(), "held probe costs {failures:?}");
}
