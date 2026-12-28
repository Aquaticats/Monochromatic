//! Tests of Matroska seeking through the shared retry helper.

use super::held_container::{
    frames_from_ticks,
    ticks_from_frames,
};
use super::matroska_test_files::{
    Cues,
    Layout,
    build,
};
use super::seek_to_the_place::{
    SeeksByFrame,
    seek_to_before_the_place,
};
use std::io::{
    Read,
    Seek,
    SeekFrom,
};
use std::sync::Arc;
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
use symphonia::core::errors::Error;
use symphonia::core::formats::{
    FormatOptions,
    FormatReader,
    SeekMode,
    SeekTo,
    probe::Hint,
};
use symphonia::core::io::{
    MediaSource,
    MediaSourceStream,
};
use symphonia::core::meta::MetadataOptions;
use symphonia::core::units::{
    TimeBase,
    Timestamp,
};

/// A byte stream that counts how many bytes were read from it.
struct CountedSource {
    bytes: Vec<u8>,
    position: usize,
    read_bytes: Arc<AtomicU64>,
}

/// Reads count every byte handed to Symphonia.
impl Read for CountedSource {
    fn read(
        &mut self,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        let left = self.bytes.len().saturating_sub(self.position);
        let count = left.min(into.len());
        into[..count].copy_from_slice(&self.bytes[self.position..self.position + count]);
        self.position += count;
        self.read_bytes.fetch_add(count as u64, Ordering::Relaxed);
        return Ok(count);
    }
}

/// Moves the counting stream.
impl Seek for CountedSource {
    fn seek(
        &mut self,
        from: SeekFrom,
    ) -> std::io::Result<u64> {
        let next = match from {
            SeekFrom::Start(at) => at as i64,
            SeekFrom::Current(by) => self.position as i64 + by,
            SeekFrom::End(by) => self.bytes.len() as i64 + by,
        };
        self.position = usize::try_from(next.max(0)).unwrap_or(self.bytes.len());
        return Ok(self.position as u64);
    }
}

/// The bytes are seekable and their length is known.
impl MediaSource for CountedSource {
    fn is_seekable(&self) -> bool {
        return true;
    }

    fn byte_len(&self) -> Option<u64> {
        return Some(self.bytes.len() as u64);
    }
}

/// A Matroska reader moved through the shared retry step.
struct HolderSeeker<'a> {
    holder: &'a mut Option<Box<dyn FormatReader>>,
    rate: u32,
    time_base: Option<TimeBase>,
}

/// One try seeks the reader.
impl SeeksByFrame for HolderSeeker<'_> {
    type Failure = Error;

    fn seek_to_frame(
        &mut self,
        frame: i64,
    ) -> Result<i64, Error> {
        let reader = self.holder.as_mut().expect("a reader");
        let ticks = ticks_from_frames(self.time_base, self.rate, frame);
        let landed = reader.seek(
            SeekMode::Accurate,
            SeekTo::Timestamp {
                ts: Timestamp::new(ticks),
                track_id: 1,
            },
        )?;
        return Ok(frames_from_ticks(
            self.time_base,
            self.rate,
            landed.actual_ts.get(),
        ));
    }
}

/// Opens invented bytes as a Matroska reader.
fn open(source: CountedSource) -> Option<Box<dyn FormatReader>> {
    let stream = MediaSourceStream::new(Box::new(source), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("mkv");
    let reader = symphonia::default::get_probe()
        .probe(
            &hint,
            stream,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .expect("the invented file opens");
    return Some(reader);
}

/// Seeks one fresh reader and checks that it lands at or before `place`
/// and covers the place when the file reaches that far.
fn seek_and_check(
    file: &[u8],
    rate: u32,
    place: u32,
    covers: bool,
) {
    let source = CountedSource {
        bytes: file.to_vec(),
        position: 0,
        read_bytes: Arc::new(AtomicU64::new(0)),
    };
    let mut holder = open(source);
    let time_base = Some(TimeBase::try_new(1, 1000).expect("a time base"));
    let frames = i64::from(place) * i64::from(rate) / 1000;
    let mut seeker = HolderSeeker {
        holder: &mut holder,
        rate,
        time_base,
    };
    seek_to_before_the_place(frames, rate, 0, None, &mut seeker).expect("the seek lands");
    let reader = holder.as_mut().expect("a reader");
    let mut previous: Option<i64> = None;
    let mut covered = false;
    loop {
        let Some(packet) = reader.next_packet().expect("a packet or end") else {
            break;
        };
        if packet.track_id != 1 {
            continue;
        }
        let pts = frames_from_ticks(time_base, rate, packet.pts.get());
        let duration = frames_from_ticks(time_base, rate, packet.dur.get() as i64);
        assert!(
            pts <= frames,
            "a packet at {pts} lies after the place {frames}"
        );
        if let Some(last) = previous {
            assert!(pts > last, "packets go back from {last} to {pts}");
        }
        previous = Some(pts);
        if pts <= frames && pts + duration > frames {
            covered = true;
            break;
        }
    }
    if covers {
        assert!(covered, "no packet covers the place {frames}");
    }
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
    seek_and_check(&file, layout.rate, 1500, true);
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
    let read_bytes = Arc::new(AtomicU64::new(0));
    let source = CountedSource {
        bytes: invented.bytes.clone(),
        position: 0,
        read_bytes: Arc::clone(&read_bytes),
    };
    let mut holder = open(source);
    let time_base = Some(TimeBase::try_new(1, 1000).expect("a time base"));
    let place = (32_500_u32) * layout.rate / 1000;
    let mut seeker = HolderSeeker {
        holder: &mut holder,
        rate: layout.rate,
        time_base,
    };
    seek_to_before_the_place(i64::from(place), layout.rate, 0, None, &mut seeker)
        .expect("the middle seek lands");
    let read = read_bytes.load(Ordering::Relaxed);
    assert!(
        read <= 8 * invented.cluster_bytes as u64,
        "read {read} bytes for a {}-byte cluster",
        invented.cluster_bytes
    );
}


/// A forward seek then back to an earlier place lands at or before that place,
/// in a file with cues and in one without cues.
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
        for place in [500, 2000, 5500] {
            let source = CountedSource {
                bytes: file.clone(),
                position: 0,
                read_bytes: Arc::new(AtomicU64::new(0)),
            };
            let mut holder = open(source);
            let time_base = Some(TimeBase::try_new(1, 1000).expect("a time base"));
            let mut seeker = HolderSeeker {
                holder: &mut holder,
                rate: layout.rate,
                time_base,
            };
            seek_to_before_the_place(5000, layout.rate, 0, None, &mut seeker)
                .expect("the forward seek lands");
            let frames = i64::from(place) * i64::from(layout.rate) / 1000;
            seek_to_before_the_place(frames, layout.rate, 0, None, &mut seeker)
                .expect("the seek back lands");
            let reader = holder.as_mut().expect("a reader");
            let mut previous: Option<i64> = None;
            let mut covered = false;
            loop {
                let Some(packet) = reader.next_packet().expect("a packet or end") else {
                    break;
                };
                if packet.track_id != 1 {
                    continue;
                }
                let pts = frames_from_ticks(time_base, layout.rate, packet.pts.get());
                let duration =
                    frames_from_ticks(time_base, layout.rate, packet.dur.get() as i64);
                assert!(
                    pts <= frames,
                    "a packet at {pts} lies after the place {frames}"
                );
                if let Some(last) = previous {
                    assert!(pts > last, "packets go back from {last} to {pts}");
                }
                previous = Some(pts);
                if pts <= frames && pts + duration > frames {
                    covered = true;
                    break;
                }
            }
            assert!(covered, "no packet covers the place {frames}");
        }
    }
}
