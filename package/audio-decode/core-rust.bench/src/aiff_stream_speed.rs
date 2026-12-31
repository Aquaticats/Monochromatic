//! Compare first sound with a partially available file and the complete streaming peak scan.

use super::{
    CHANNELS,
    FRAMES,
    PACKET,
};
use crate::compare_playback_cost::compare_turns;
use monochromatic_audio_decode::playback::{
    Access,
    Opened,
};
use monochromatic_speed_comparison_in_turns::taking_turns::TakeATurn;
use std::{
    hint::black_box,
    io::{
        self,
        Cursor,
        ErrorKind,
        Read,
        Seek,
        SeekFrom,
    },
    time::{
        Duration,
        Instant,
    },
};
use symphonia::core::{
    codecs::audio::AudioDecoderOptions,
    formats::{
        TrackType,
        probe::Hint,
    },
    io::{
        MediaSource,
        MediaSourceStream,
    },
};
use truepeak_core::TruePeakMeter;

/// The device exposes only the first half for held starts and every byte for peak scans.
struct File<'a> {
    cursor: Cursor<&'a [u8]>,
    length: usize,
}

impl Read for File<'_> {
    fn read(
        &mut self,
        target: &mut [u8],
    ) -> io::Result<usize> {
        let count = self.cursor.read(target)?;
        if !target.is_empty() && count == 0 && self.length != self.cursor.get_ref().len() {
            return Err(ErrorKind::WouldBlock.into());
        }
        return Ok(count);
    }
}

impl Seek for File<'_> {
    fn seek(
        &mut self,
        target: SeekFrom,
    ) -> io::Result<u64> {
        return self.cursor.seek(target);
    }
}

impl MediaSource for File<'_> {
    /// Keep Symphonia in streaming mode for the entire probe on a held source.
    /// If only its first query returns false,
    /// the AIFF reader seeks past
    /// the visible prefix to look for tags and cannot produce first sound.
    fn is_seekable(&self) -> bool {
        return self.length == self.cursor.get_ref().len();
    }

    fn byte_len(&self) -> Option<u64> {
        return Some(self.length as u64);
    }
}

#[derive(Debug, PartialEq)]
enum ResultOfRead {
    First(Vec<f32>),
    Peak(f32),
}

/// Previous player with its own container probe and decoder.
fn previous(
    source: File<'_>,
    held: bool,
) -> ResultOfRead {
    let stream = MediaSourceStream::new(Box::new(source), Default::default());
    let mut reader = symphonia::default::get_probe()
        .probe(&Hint::new(), stream, Default::default(), Default::default())
        .expect("reference probe");
    let track = reader
        .first_track_known_codec(TrackType::Audio)
        .expect("audio");
    let params = track
        .codec_params
        .as_ref()
        .and_then(|params| return params.audio())
        .expect("audio params");
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(params, &AudioDecoderOptions::default())
        .expect("reference decoder");
    let mut meter = (!held).then(|| return TruePeakMeter::new(usize::from(CHANNELS)));
    while let Some(packet) = reader.next_packet().expect("reference packet") {
        let mut output = Vec::new();
        decoder
            .decode(&packet)
            .expect("reference audio")
            .copy_to_vec_interleaved(&mut output);
        if let Some(scan) = &mut meter {
            scan.feed(&output);
        } else {
            return ResultOfRead::First(output);
        }
    }
    return ResultOfRead::Peak(meter.expect("meter").peak());
}

/// New player uses identical bytes,
/// meter and measurement endpoints.
fn current(
    source: File<'_>,
    held: bool,
) -> ResultOfRead {
    let access = if held { Access::Held } else { Access::Complete };
    let Opened::Ready(mut track) = Opened::open(source, access).expect("native probe") else {
        panic!("native reader did not claim the input");
    };
    if held {
        return ResultOfRead::First(track.next_chunk().expect("held sound"));
    }
    let mut meter = TruePeakMeter::new(usize::from(CHANNELS));
    loop {
        let chunk = track.next_chunk().expect("peak scan");
        if chunk.is_empty() {
            return ResultOfRead::Peak(meter.peak());
        }
        meter.feed(&chunk);
    }
}

/// The subject sits between two independent runs of the previous player.
struct Batch<'a> {
    bytes: &'a [u8],
    held: bool,
}

impl Batch<'_> {
    fn play(
        &self,
        candidate: bool,
    ) -> ResultOfRead {
        let bytes = black_box(self.bytes);
        let prefix = if self.held {
            &bytes[..bytes.len() / 2]
        } else {
            bytes
        };
        let source = File {
            cursor: Cursor::new(prefix),
            length: bytes.len(),
        };
        return if candidate {
            current(source, self.held)
        } else {
            previous(source, self.held)
        };
    }
}

impl TakeATurn for Batch<'_> {
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration> {
        let samples = if self.held { PACKET } else { FRAMES } * u32::from(CHANNELS);
        // Same per-turn sample budget as the shared playback controls.
        let passes = (2_000_000 / samples).clamp(1, 128);
        let start = Instant::now();
        for _ in 0..passes {
            black_box(self.play(arm == 1));
        }
        return vec![start.elapsed()];
    }
}

/// Require identical sound and true peak before timing either operation.
pub(super) fn check(
    name: &str,
    bytes: &[u8],
    failures: &mut Vec<String>,
) {
    for (phase, held) in [("held", true), ("peak", false)] {
        let mut batch = Batch {
            bytes,
            held,
        };
        assert_eq!(batch.play(false), batch.play(true), "{name} {phase}");
        compare_turns(&format!("{name} {phase}"), &mut batch, failures);
    }
}
