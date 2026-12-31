//! Compare complete AAC metadata reads against the pinned demuxer,
//! including cursor restoration.
use crate::compare_playback_cost::compare_turns;
use monochromatic_audio_decode::elementary;
use monochromatic_speed_comparison_in_turns::taking_turns::TakeATurn;
use std::{
    hint::black_box,
    io::{
        Cursor,
        Read,
        Seek,
        SeekFrom,
    },
    sync::{
        Arc,
        atomic::{
            AtomicUsize,
            Ordering,
        },
    },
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
    io::{
        MediaSource,
        MediaSourceStream,
    },
};

/// Instrument data requested from the backing source separately from elapsed time.
#[derive(Default)]
struct Counts {
    reads: AtomicUsize,
    bytes: AtomicUsize,
    seeks: AtomicUsize,
}
/// Source with the same length and random access behavior as a held file snapshot.
struct Counted<'a> {
    data: Cursor<&'a [u8]>,
    counts: Arc<Counts>,
}
impl Read for Counted<'_> {
    fn read(
        &mut self,
        bytes: &mut [u8],
    ) -> std::io::Result<usize> {
        let n = self.data.read(bytes)?;
        self.counts.reads.fetch_add(1, Ordering::Relaxed);
        self.counts.bytes.fetch_add(n, Ordering::Relaxed);
        return Ok(n);
    }
}
impl Seek for Counted<'_> {
    fn seek(
        &mut self,
        target: SeekFrom,
    ) -> std::io::Result<u64> {
        self.counts.seeks.fetch_add(1, Ordering::Relaxed);
        return self.data.seek(target);
    }
}
impl MediaSource for Counted<'_> {
    fn is_seekable(&self) -> bool {
        return true;
    }
    fn byte_len(&self) -> Option<u64> {
        return Some(self.data.get_ref().len() as u64);
    }
}
/// The previous demuxer estimates ADTS duration without allocating a decoder.
fn original(input: impl MediaSource) -> f64 {
    let media = MediaSourceStream::new(Box::new(input), Default::default());
    let reader = symphonia::default::get_probe()
        .probe(&Hint::new(), media, Default::default(), Default::default())
        .expect("AAC probe");
    let track = reader
        .first_track_known_codec(TrackType::Audio)
        .expect("audio track");
    let rate = track
        .codec_params
        .as_ref()
        .and_then(|p| return p.audio())
        .and_then(|p| return p.sample_rate)
        .expect("clock");
    return track.num_frames.unwrap_or(0) as f64 / f64::from(rate);
}
/// A complete metadata probe restores its original position,
/// including after unsupported input.
fn current(mut input: impl Read + Seek) -> f64 {
    return elementary::details(&mut input)
        .expect("metadata")
        .expect("AAC")
        .duration_secs;
}
/// One turn runs the same in-memory cursor workload as the playback controls.
struct Batch<'a>(&'a [u8]);
impl TakeATurn for Batch<'_> {
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration> {
        let start = Instant::now();
        for _ in 0..512 {
            let reader = Cursor::new(black_box(self.0));
            black_box(if arm == 1 {
                current(reader)
            } else {
                original(reader)
            });
        }
        return vec![start.elapsed()];
    }
}

/// Complete AAC metadata read counts and speed test.
#[cfg(test)]
#[path = "elementary_metadata_speed_tests.rs"]
mod tests;
