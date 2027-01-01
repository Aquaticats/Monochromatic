//! Exercise the same playback and retry boundaries used by the players.
//! Each invented PCM frame encodes its absolute location in the recording.

use super::{
    matroska_test_files::{
        Cues,
        Layout,
        build,
    },
    seek_to_the_place::{
        SeeksByFrame,
        seek_to_before_the_place,
    },
};
use monochromatic_audio_decode::playback::{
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
    sync::{
        Arc,
        atomic::{
            AtomicU64,
            Ordering,
        },
    },
};

/// Count physical reads,
/// excluding byte ranges skipped by position.
struct CountedSource<'a> {
    bytes: Cursor<&'a [u8]>,
    read: Arc<AtomicU64>,
}

impl Read for CountedSource<'_> {
    fn read(
        &mut self,
        into: &mut [u8],
    ) -> io::Result<usize> {
        let count = self.bytes.read(into)?;
        self.read.fetch_add(count as u64, Ordering::Relaxed);
        return Ok(count);
    }
}

impl Seek for CountedSource<'_> {
    fn seek(
        &mut self,
        from: SeekFrom,
    ) -> io::Result<u64> {
        return self.bytes.seek(from);
    }
}

/// Recover a frame index from its signed 16-bit PCM words.
/// This observes a stale laced packet even if its timestamp was rewritten.
fn frame_index(frame: &[f32]) -> i64 {
    let mut number = 0;
    for &value in frame.iter().rev() {
        let word = (value * -f32::from(i16::MIN)) as i16 as u16;
        number = (number << u16::BITS) | i64::from(word);
    }
    return number;
}

/// Keep the first decoded buffer so that checking the actual landed frame consumes no sound.
struct HolderSeeker<'a> {
    track: Box<Track<CountedSource<'a>>>,
    first: Option<Vec<f32>>,
}

impl SeeksByFrame for HolderSeeker<'_> {
    type Failure = io::Error;

    fn seek_to_frame(
        &mut self,
        frame: i64,
    ) -> io::Result<i64> {
        self.track
            .seek_seconds(frame as f64 / f64::from(self.track.rate()))?;
        self.first = None;
        let samples = self.track.next_chunk()?;
        if samples.is_empty() {
            return Err(ErrorKind::UnexpectedEof.into());
        }
        let channels = usize::from(self.track.channels());
        let actual = frame_index(&samples[..channels]);
        self.first = Some(samples);
        return Ok(actual);
    }
}

/// Open through the shared header probe without scanning the tail on a held source.
fn open<'a>(
    file: &'a [u8],
    read: &Arc<AtomicU64>,
) -> HolderSeeker<'a> {
    let source = CountedSource {
        bytes: Cursor::new(file),
        read: read.clone(),
    };
    let Opened::Ready(track) = Opened::open(source, Access::Held).expect("Matroska probe") else {
        panic!("the PCM file was not claimed");
    };
    assert!(matches!(track.as_ref(), Track::Matroska(_)));
    return HolderSeeker {
        track,
        first: None,
    };
}

/// Seek through the real pre-roll helper and inspect every frame until reaching the place.
fn verify(
    seeker: &mut HolderSeeker<'_>,
    place: u32,
    covers: bool,
) {
    let rate = seeker.track.rate();
    let target = i64::from(place) * i64::from(rate) / 1000;
    let width = usize::from(seeker.track.channels());
    seek_to_before_the_place(target, rate, 0, None, seeker).expect("the seek lands");
    let mut previous = None;
    loop {
        let samples = if let Some(first) = seeker.first.take() {
            first
        } else {
            seeker.track.next_chunk().expect("a packet or end")
        };
        if samples.is_empty() {
            assert!(!covers, "no packet reached frame {target}");
            return;
        }
        assert!(samples.len().is_multiple_of(width));
        for frame in samples.chunks_exact(width) {
            let position = frame_index(frame);
            assert!(position <= target, "landed after frame {target}");
            if let Some(last) = previous {
                assert_eq!(position, last + 1, "a frame was skipped or repeated");
            }
            if position == target {
                assert!(covers);
                return;
            }
            previous = Some(position);
        }
    }
}

fn seek_and_check(
    file: &[u8],
    rate: u32,
    place: u32,
    covers: bool,
) {
    let mut seeker = open(file, &Arc::new(AtomicU64::new(0)));
    assert_eq!(seeker.track.rate(), rate);
    verify(&mut seeker, place, covers);
}

#[test]
fn places_with_cues_land_at_or_before_the_place() {
    let layout = Layout {
        clusters: 6,
        cues: Cues::WithRelative,
        laces: 1,
        rate: 1000,
        channels: 1,
    };
    let file = build(layout).bytes;
    for (place, covers) in [
        (500, true),
        (2000, true),
        (1990, true),
        (5500, true),
        (7000, false),
    ] {
        seek_and_check(&file, layout.rate, place, covers);
    }
}

#[test]
fn places_with_cues_without_relative_positions_land() {
    let layout = Layout {
        clusters: 6,
        cues: Cues::WithoutRelative,
        laces: 1,
        rate: 1000,
        channels: 1,
    };
    let file = build(layout).bytes;
    for (place, covers) in [
        (500, true),
        (2000, true),
        (1990, true),
        (5500, true),
        (7000, false),
    ] {
        seek_and_check(&file, layout.rate, place, covers);
    }
}

#[test]
fn places_without_cues_land() {
    let layout = Layout {
        clusters: 6,
        cues: Cues::None,
        laces: 1,
        rate: 1000,
        channels: 1,
    };
    let file = build(layout).bytes;
    for (place, covers) in [
        (500, true),
        (2000, true),
        (1990, true),
        (5500, true),
        (7000, false),
    ] {
        seek_and_check(&file, layout.rate, place, covers);
    }
}

#[test]
fn a_laced_block_leaves_no_old_frame_before_another_try() {
    let layout = Layout {
        clusters: 4,
        cues: Cues::WithRelative,
        laces: 4,
        rate: 1000,
        channels: 1,
    };
    let file = build(layout).bytes;
    let mut seeker = open(&file, &Arc::new(AtomicU64::new(0)));
    // Read only one of four laces, then jump away while others remain queued.
    assert_eq!(seeker.seek_to_frame(0).expect("first frame"), 0);
    verify(&mut seeker, 1500, true);
    verify(&mut seeker, 85, true);
}

#[test]
fn a_middle_seek_reads_only_a_few_clusters() {
    let layout = Layout {
        clusters: 64,
        cues: Cues::WithRelative,
        laces: 1,
        rate: 48_000,
        channels: 2,
    };
    let invented = build(layout);
    let read = Arc::new(AtomicU64::new(0));
    let mut seeker = open(&invented.bytes, &read);
    verify(&mut seeker, 32_500, true);
    let bytes = read.load(Ordering::Relaxed);
    // Preserve the previous test's eight-cluster bound including startup and pre-roll.
    assert!(
        bytes <= 8 * invented.cluster_bytes as u64,
        "read {bytes} bytes for a {}-byte cluster",
        invented.cluster_bytes
    );
}

#[test]
fn seeking_back_lands_in_a_file_with_cues_and_in_one_without_cues() {
    for cues in [Cues::WithRelative, Cues::WithoutRelative, Cues::None] {
        let layout = Layout {
            clusters: 6,
            cues,
            laces: 1,
            rate: 1000,
            channels: 1,
        };
        let file = build(layout).bytes;
        let mut seeker = open(&file, &Arc::new(AtomicU64::new(0)));
        for place in [500, 2000, 5500] {
            verify(&mut seeker, 5000, true);
            verify(&mut seeker, place, true);
        }
    }
}

/// A first seek cannot rely on checkpoints left by an earlier linear scan.
/// The bytes through this position exceed one read-ahead piece at stereo PCM width.
#[test]
fn a_cold_seek_skips_pcm_data_even_with_fixed_laces() {
    for laces in [1, 4] {
        let layout = Layout {
            clusters: 2,
            cues: Cues::None,
            laces,
            rate: 48_000,
            channels: 2,
        };
        let file = build(layout);
        let target = layout.rate as usize * 19 / 20;
        let width = usize::from(layout.channels) * size_of::<i16>();
        assert!(target * width > monochromatic_file_read_ahead::PIECE_BYTES);
        let bytes = Arc::new(AtomicU64::new(0));
        let mut seeker = open(&file.bytes, &bytes);
        let landed = seeker
            .seek_to_frame(target as i64)
            .expect("seek past a read-ahead piece");
        assert_eq!(landed, target as i64);
        assert!(bytes.load(Ordering::Relaxed) < file.cluster_bytes as u64);
    }
}

#[test]
fn a_rounded_cluster_timestamp_lands_on_the_same_frame_grid() {
    let layout = Layout {
        clusters: 2,
        cues: Cues::WithRelative,
        laces: 1,
        rate: 44_100,
        channels: 2,
    };
    let file = super::matroska_test_files::build_with_tick_error(layout, 1);
    let mut seeker = open(&file.bytes, &Arc::new(AtomicU64::new(0)));
    let target = i64::from(layout.rate) * 3 / 2;
    assert_eq!(
        seeker.seek_to_frame(target).expect("second cluster"),
        target
    );
}
