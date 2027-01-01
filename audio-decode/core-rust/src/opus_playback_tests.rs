//! Player-level seek checks compare the entire remaining sound with uninterrupted playback.
//! Include both cropped starts and packets consumed wholly by codec delay.

use super::{
    Container,
    Playback,
    Probe,
};
use crate::opus::RATE;
use std::io::{
    Cursor,
    Read,
    Seek,
    SeekFrom,
};
use std::path::Path;

fn fixture(name: &str) -> Vec<u8> {
    let directory =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../music-player/desktop-app/fixture");
    return std::fs::read(directory.join(name)).expect("test file");
}

fn source(name: &str) -> Box<Playback<Cursor<Vec<u8>>>> {
    let format = if name.ends_with(".opus") {
        Container::Ogg
    } else {
        Container::Matroska
    };
    let opened = Probe::open(Cursor::new(fixture(name)), format, true).expect("open");
    let Probe::Ready(player) = opened else {
        panic!("{name}: unexpected fallback");
    };
    return player;
}

fn remaining(player: &mut Playback<Cursor<Vec<u8>>>) -> Vec<f32> {
    let mut samples = Vec::new();
    loop {
        let chunk = player.next_chunk().expect("Opus packet");
        if chunk.is_empty() {
            return samples;
        }
        samples.extend(chunk);
    }
}

#[test]
fn audible_position_and_output_length_survive_rewind_and_forward_seeks() {
    for name in [
        "tone.opus",
        "offset.opus",
        "seek.opus",
        "tone-short-2.5.opus",
        "tone.mka",
        "tone.mkv",
        "tone.webm",
        "tone-short-2.5.mka",
        "seek.webm",
        "test-pattern-with-sound.webm",
    ] {
        let mut player = source(name);
        let channels = usize::from(player.channels());
        let initial_duration = player.duration_secs();
        let all = remaining(&mut player);
        assert!(!all.is_empty(), "{name}");
        let frames = all.len() / channels;
        assert_eq!(
            (player.duration_secs() * f64::from(RATE)).round() as usize,
            frames,
            "{name}: after EOF"
        );
        assert_eq!(
            (initial_duration * f64::from(RATE)).round() as usize,
            frames,
            "{name}: at open"
        );
        assert!(player.largest_packet_bytes() > 0);
        assert!(player.next_chunk().expect("repeat EOF").is_empty());
        assert!(player.seek_seconds(f64::NAN).is_err());
        // Include the same out-of-order positions as the two players, plus the last sample.
        for at in [
            0,
            frames / 3,
            frames - 1,
            frames,
            frames + 1,
            1,
            frames / 2,
            0,
        ] {
            player
                .seek_seconds(at as f64 / f64::from(RATE))
                .expect("seek");
            let heard = remaining(&mut player);
            let expected = &all[at.min(frames) * channels..];
            assert_eq!(heard.len(), expected.len(), "{name} at {at}");
            let error = expected
                .iter()
                .zip(&heard)
                .map(|(a, b)| return (a - b).abs())
                .fold(0.0_f32, f32::max);
            // Existing desktop and Android Opus seek tests allow 0.1 of full scale.
            let limit = if at == 0 { 0.0 } else { 0.1 };
            assert!(error <= limit, "{name} at {at} of {frames}: {error}");
        }
    }
}

#[test]
fn seeking_inside_a_pending_or_just_heard_packet_reuses_the_original_sound() {
    for name in ["seek.opus", "tone-short-2.5.mka", "seek.webm"] {
        let mut player = source(name);
        let width = usize::from(player.channels());
        let first = player.next_chunk().expect("first");
        let frames = first.len() / width;
        for target in [frames / 2, 0, 1, frames - 1] {
            player
                .seek_seconds(target as f64 / f64::from(RATE))
                .expect("near");
            let part = player.next_chunk().expect("remainder");
            assert_eq!(part, &first[target * width..], "{name}");
        }
        player
            .seek_seconds(frames as f64 / f64::from(RATE))
            .expect("boundary");
        let second = player.next_chunk().expect("second");
        player.seek_seconds(-1.0).expect("negative becomes zero");
        assert_eq!(first, player.next_chunk().expect("first again"));
        assert_eq!(second, player.next_chunk().expect("second again"));
    }
}

#[test]
fn unsupported_or_empty_streams_return_their_original_bytes() {
    for (container, name) in [
        (Container::Ogg, "nosound.opus"),
        (Container::Ogg, "seek.ogg"),
        (Container::Matroska, "picture-only.webm"),
        (Container::Matroska, "cues-aac.mka"),
    ] {
        let bytes = fixture(name);
        let Probe::Other(input) = Probe::open(Cursor::new(&bytes), container, true).expect("probe")
        else {
            panic!("wrongly accepted {name}");
        };
        assert_eq!(input.position(), 0);
        assert_eq!(input.into_inner(), &bytes);
    }
}

/// Simulate a file that reads a few bytes at a time and refuses any search from the end.
struct Partial(Cursor<Vec<u8>>);
impl Read for Partial {
    fn read(
        &mut self,
        destination: &mut [u8],
    ) -> std::io::Result<usize> {
        let count = destination.len().min(7);
        return self.0.read(&mut destination[..count]);
    }
}
impl Seek for Partial {
    fn seek(
        &mut self,
        requested: SeekFrom,
    ) -> std::io::Result<u64> {
        assert!(
            !matches!(requested, SeekFrom::End(_)),
            "opened by asking for the tail"
        );
        return self.0.seek(requested);
    }
}

#[test]
fn starting_a_held_song_requires_only_its_first_pages() {
    for (container, name) in [
        (Container::Ogg, "seek.opus"),
        (Container::Matroska, "test-pattern-with-sound.webm"),
    ] {
        let Probe::Ready(mut player) =
            Probe::open(Partial(Cursor::new(fixture(name))), container, false).expect("held probe")
        else {
            panic!("failed to claim {name}");
        };
        assert!(!player.next_chunk().expect("first packet").is_empty());
        assert_eq!(player.has_video(), name.ends_with(".webm"));
        player.seek_seconds(0.0).expect("back to start");
        assert!(!player.next_chunk().expect("repeat").is_empty());
    }
}
