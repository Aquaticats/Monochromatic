// SPDX-License-Identifier: LGPL-3.0-or-later
//! Exercise the same container dispatch,
//! PCM output and seek interface as both players.
//! FFmpeg n9.1 supplied frame counts by decoding the first audio stream as f32le.

use crate::playback::{
    Access,
    Opened,
    Track,
};
use std::{
    io::{
        self,
        Cursor,
        ErrorKind,
        Read,
        Seek,
        SeekFrom,
    },
    path::Path,
    sync::{
        Arc,
        atomic::{
            AtomicUsize,
            Ordering,
        },
    },
};

/// The first audio track's reference layout and audible output,
/// per channel.
struct Recording {
    /// Shared player fixture name.
    name: &'static str,
    /// Frames per second.
    rate: u32,
    /// Interleaved samples per audio frame.
    channels: u16,
    /// Sample frames after removing codec delay and end padding.
    frames: usize,
    /// Whether the same file has a moving video stream.
    video: bool,
}

/// Includes FLAC with an incomplete final block,
/// three AAC cluster layouts and Vorbis
/// selected ahead of another audio track in a file with moving video.
const RECORDINGS: &[Recording] = &[
    // FFmpeg n9.1 converted desktop-app/fixture/tone.wav using
    // ffmpeg -i tone.wav -map 0:a:0 -c:a CODEC -strict -2 -f matroska matroska-CODEC.mka
    // for CODEC alac, libmp3lame and mp2. Each decoded reference has the
    // original 14,400 frames after CodecDelay and DiscardPadding.
    Recording {
        name: "matroska-alac.mka",
        rate: 48_000,
        channels: 2,
        frames: 14_400,
        video: false,
    },
    Recording {
        name: "matroska-libmp3lame.mka",
        rate: 48_000,
        channels: 2,
        frames: 14_400,
        video: false,
    },
    Recording {
        name: "matroska-mp2.mka",
        rate: 48_000,
        channels: 2,
        frames: 14_400,
        video: false,
    },
    Recording {
        name: "invented-matroska.mka",
        rate: 44_100,
        channels: 2,
        frames: 44_100,
        video: false,
    },
    Recording {
        name: "unfinished-matroska.mka",
        rate: 8_000,
        channels: 1,
        frames: 3_072,
        video: false,
    },
    Recording {
        name: "first-sound.mkv",
        rate: 44_100,
        channels: 2,
        frames: 44_100,
        video: true,
    },
    Recording {
        name: "seek.mka",
        rate: 22_050,
        channels: 1,
        frames: 26_460,
        video: false,
    },
    Recording {
        name: "cues-aac.mka",
        rate: 48_000,
        channels: 1,
        frames: 288_000,
        video: false,
    },
    Recording {
        name: "halves-aac.mka",
        rate: 48_000,
        channels: 1,
        frames: 768_000,
        video: false,
    },
];

/// Read a controlled fixture before imposing partial-read and seek limits.
fn bytes(name: &str) -> Vec<u8> {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../music-player/desktop-app/fixture");
    return std::fs::read(base.join(name)).expect("committed player fixture");
}

/// Drain through the normal clean end,
/// even after a partial final FLAC packet.
fn rest<R: Read + Seek>(player: &mut Track<R>) -> Vec<f32> {
    let mut output = Vec::new();
    loop {
        let samples = player.next_chunk().expect("decoded Matroska block");
        if samples.is_empty() {
            return output;
        }
        assert!(samples.iter().all(|sample| return sample.is_finite()));
        output.extend(samples);
    }
}

#[test]
fn every_supported_audio_track_trims_and_seeks_to_the_sequential_pcm() {
    for recording in RECORDINGS {
        let name = recording.name;
        let source = Cursor::new(bytes(name));
        let Opened::Ready(mut player) = Opened::open(source, Access::Complete).expect(name) else {
            panic!("{name} fell through to another decoder");
        };
        assert!(matches!(player.as_ref(), Track::Matroska(_)), "{name}");
        assert_eq!(player.rate(), recording.rate, "{name}");
        assert_eq!(player.channels(), recording.channels, "{name}");
        assert_eq!(player.has_video(), recording.video, "{name}");
        assert!(player.largest_packet_bytes() > 0);
        let expected_time = recording.frames as f64 / f64::from(recording.rate);
        assert_eq!(player.duration_secs(), expected_time, "{name}");
        let whole = rest(&mut player);
        let width = usize::from(recording.channels);
        assert_eq!(whole.len(), recording.frames * width, "{name}");
        assert!(whole.iter().any(|sample| return *sample != 0.0));
        // A new seek must work after EOF, after an overshoot, and back across cluster boundaries.
        for frame in [
            recording.frames - 1,
            recording.frames / 3,
            recording.frames * 2,
            recording.frames / 2,
            0,
        ] {
            player
                .seek_seconds(frame as f64 / f64::from(recording.rate))
                .expect(name);
            let actual = rest(&mut player);
            let start = frame.min(recording.frames) * width;
            let expected = &whole[start..];
            assert_eq!(actual.len(), expected.len(), "{name} frame {frame}");
            for (index, (&a, &b)) in actual.iter().zip(expected).enumerate() {
                assert_eq!(a, b, "{name} frame {frame} at output sample {index}");
            }
        }
    }
}

/// What:
///     An interruptible file that makes only a leading prefix available.
/// Why:
///     Starting playback must not read end-of-file cues,
///     track duration or future clusters.
///     Short reads independently split element headers and packet data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const visible = allBytes.subarray(cursor, available); if (!visible.length) throw wouldBlock();
/// ```
struct Held<'a> {
    bytes: Cursor<&'a [u8]>,
    available: Arc<AtomicUsize>,
}

impl Read for Held<'_> {
    fn read(
        &mut self,
        target: &mut [u8],
    ) -> io::Result<usize> {
        let visible = self.available.load(Ordering::Relaxed);
        let at = self.bytes.position() as usize;
        if at >= visible && visible < self.bytes.get_ref().len() {
            return Err(ErrorKind::WouldBlock.into());
        }
        let count = target.len().min(visible.saturating_sub(at)).min(7);
        return self.bytes.read(&mut target[..count]);
    }
}

impl Seek for Held<'_> {
    fn seek(
        &mut self,
        target: SeekFrom,
    ) -> io::Result<u64> {
        let at = self.bytes.seek(target)?;
        if at > self.available.load(Ordering::Relaxed) as u64 {
            return Err(ErrorKind::WouldBlock.into());
        }
        return Ok(at);
    }
}

#[test]
fn partial_files_start_before_the_tail_arrives_and_finish_at_the_same_sample() {
    for recording in RECORDINGS {
        let file = bytes(recording.name);
        let visible = Arc::new(AtomicUsize::new(file.len() * 3 / 4));
        let source = Held {
            bytes: Cursor::new(file.as_slice()),
            available: visible.clone(),
        };
        let Opened::Ready(mut held) = Opened::open(source, Access::Held).expect(recording.name)
        else {
            panic!("partial file rejected: {}", recording.name);
        };
        assert!(matches!(held.as_ref(), Track::Matroska(_)));
        let mut output = held.next_chunk().expect("first sound from held bytes");
        assert!(!output.is_empty());
        visible.store(file.len(), Ordering::Relaxed);
        output.extend(rest(&mut held));
        let Opened::Ready(mut complete) =
            Opened::open(Cursor::new(&file), Access::Complete).expect(recording.name)
        else {
            panic!("complete recording refused");
        };
        assert_eq!(output, rest(&mut complete), "{}", recording.name);
        assert_eq!(held.duration_secs(), complete.duration_secs());
    }
}

#[test]
fn rejected_indexed_aac_seek_keeps_the_decoder_and_primed_audio() {
    let file = bytes("seek.mka");
    let visible = Arc::new(AtomicUsize::new(file.len()));
    let source = Held {
        bytes: Cursor::new(file.as_slice()),
        available: visible.clone(),
    };
    // The duration query visits every block in this file's only cluster.
    let Opened::Ready(mut held) = Opened::open(source, Access::Complete).expect("indexed AAC")
    else {
        panic!("AAC was not claimed");
    };
    let Opened::Ready(mut reference) =
        Opened::open(Cursor::new(&file), Access::Complete).expect("sequential AAC")
    else {
        panic!("AAC reference was not claimed");
    };
    // The underlying seek moves the handle before reporting that the tail is unavailable.
    visible.store(file.len() / 2, Ordering::Relaxed);
    let error = held
        .seek_seconds(held.duration_secs() * 3.0 / 4.0)
        .expect_err("unavailable tail");
    assert_eq!(error.kind(), ErrorKind::WouldBlock);
    visible.store(file.len(), Ordering::Relaxed);
    assert_eq!(rest(&mut held), rest(&mut reference));
}

/// Rewrap the synthetic Vorbis packets with independent Matroska timing.
#[path = "matroska_vorbis_clock_tests.rs"]
mod vorbis_clock;
