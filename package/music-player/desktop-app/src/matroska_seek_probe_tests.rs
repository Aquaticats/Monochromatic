//! Hand-run probe for the cost of a Matroska middle seek on an imitated slow drive.

use super::*;
use monochromatic_file_read_ahead::{
    Drive,
    HeldFile,
    Stamp,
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
use std::time::{
    Duration,
    Instant,
};
use symphonia::core::formats::{
    FormatOptions,
    FormatReader,
    SeekMode,
    SeekTo,
    TrackType,
    probe::Hint,
};
use symphonia::core::io::{
    MediaSource,
    MediaSourceStream,
};
use symphonia::core::meta::MetadataOptions;
use symphonia::core::units::Timestamp;
use truepeak_core::held_container::{
    container_duration_secs,
    ticks_from_frames,
};

struct SlowMedia {
    file: File,
    length: u64,
    reads: Arc<AtomicU64>,
    bytes: Arc<AtomicU64>,
}

impl Read for SlowMedia {
    fn read(
        &mut self,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        let nanos = 20_000_000_u64 + into.len() as u64 * 500;
        std::thread::sleep(Duration::from_nanos(nanos));
        let got = self.file.read(into)?;
        self.reads.fetch_add(1, Ordering::SeqCst);
        self.bytes.fetch_add(got as u64, Ordering::SeqCst);
        return Ok(got);
    }
}

impl Seek for SlowMedia {
    fn seek(
        &mut self,
        to: SeekFrom,
    ) -> std::io::Result<u64> {
        return self.file.seek(to);
    }
}

impl MediaSource for SlowMedia {
    fn is_seekable(&self) -> bool {
        return true;
    }

    fn byte_len(&self) -> Option<u64> {
        return Some(self.length);
    }
}

struct SlowHeldDrive {
    file: File,
    stamp: Stamp,
    reads: Arc<AtomicU64>,
    bytes: Arc<AtomicU64>,
}

impl Drive for SlowHeldDrive {
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        return Ok(self.stamp);
    }

    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        let nanos = 20_000_000_u64 + into.len() as u64 * 500;
        std::thread::sleep(Duration::from_nanos(nanos));
        self.file.seek(SeekFrom::Start(offset))?;
        let got = self.file.read(into)?;
        self.reads.fetch_add(1, Ordering::SeqCst);
        self.bytes.fetch_add(got as u64, Ordering::SeqCst);
        return Ok(got);
    }
}

fn slow_media(
    path: &std::path::Path,
    reads: Arc<AtomicU64>,
    bytes: Arc<AtomicU64>,
) -> SlowMedia {
    let file = File::open(path).expect("the film opens");
    let length = file.metadata().expect("metadata").len();
    return SlowMedia {
        file,
        length,
        reads,
        bytes,
    };
}

fn first_sound(
    source: &mut Box<dyn Source>,
    seconds: f64,
) -> (Duration, usize) {
    let start = Instant::now();
    source.seek(seconds).expect("the seek lands");
    let chunk = source.next_chunk().expect("first sound");
    let elapsed = start.elapsed();
    return (elapsed, chunk.len());
}

#[test]
#[ignore = "a measurement, run by hand"]
fn matroska_seek_probe() {
    let operation = std::env::var("PROBE_OP").expect("PROBE_OP");
    let path = std::path::PathBuf::from(std::env::var("PROBE_PATH").expect("PROBE_PATH"));
    let reads = Arc::new(AtomicU64::new(0));
    let bytes = Arc::new(AtomicU64::new(0));
    match operation.as_str() {
        "file" => {
            let media = slow_media(&path, Arc::clone(&reads), Arc::clone(&bytes));
            let mut source = open_from(&path, Box::new(media), None).expect("the film opens");
            let middle = source.spec().duration_secs / 2.0;
            reads.store(0, Ordering::SeqCst);
            bytes.store(0, Ordering::SeqCst);
            let (elapsed, len) = first_sound(&mut source, middle);
            eprintln!(
                "PROBE file middle={middle:.4} reads={} bytes={} ms={:.1} samples={len}",
                reads.load(Ordering::SeqCst),
                bytes.load(Ordering::SeqCst),
                elapsed.as_secs_f64() * 1000.0
            );
        }
        "held" => {
            let drive_path = path.clone();
            let drive_reads = Arc::clone(&reads);
            let drive_bytes = Arc::clone(&bytes);
            let held = HeldFile::start(
                Box::new(move || {
                    let file = File::open(&drive_path)?;
                    let stamp = Stamp::of(&file.metadata()?);
                    return Ok(Box::new(SlowHeldDrive {
                        file,
                        stamp,
                        reads: Arc::clone(&drive_reads),
                        bytes: Arc::clone(&drive_bytes),
                    }) as Box<dyn Drive>);
                }),
                64 * 1024 * 1024,
                Box::new(|| return Box::new(())),
            );
            let mut source = open_heard(&path, held.clone()).expect("the held film opens");
            let middle = source.spec().duration_secs / 2.0;
            let wait = Instant::now();
            let mut last = held.held_bytes();
            let mut stable = Instant::now();
            while wait.elapsed() < Duration::from_secs(30) {
                let now = held.held_bytes();
                if now != last {
                    last = now;
                    stable = Instant::now();
                } else if stable.elapsed() > Duration::from_millis(500) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            reads.store(0, Ordering::SeqCst);
            bytes.store(0, Ordering::SeqCst);
            let (elapsed, len) = first_sound(&mut source, middle);
            eprintln!(
                "PROBE held middle={middle:.4} reads={} bytes={} ms={:.1} samples={len} held={} room={}",
                reads.load(Ordering::SeqCst),
                bytes.load(Ordering::SeqCst),
                elapsed.as_secs_f64() * 1000.0,
                held.held_bytes(),
                held.room_bytes()
            );
        }
        "compare" => {
            let media = slow_media(&path, Arc::clone(&reads), Arc::clone(&bytes));
            let stream = MediaSourceStream::new(Box::new(media), Default::default());
            let mut hint = Hint::new();
            hint.with_extension("mkv");
            let opened = symphonia::default::get_probe()
                .probe(
                    &hint,
                    stream,
                    FormatOptions::default(),
                    MetadataOptions::default(),
                )
                .expect("the film opens");
            let mut holder: Option<Box<dyn FormatReader>> = Some(opened);
            let duration = container_duration_secs(holder.as_ref().expect("a reader").as_ref())
                .expect("a film duration");
            let format = holder.as_ref().expect("a reader").as_ref();
            let track = format
                .tracks()
                .iter()
                .find(|track| return track.track_type() == Some(TrackType::Audio))
                .expect("an audio track");
            let track_id = track.id;
            let time_base = track.time_base;
            let (place, rate) =
                place_of(format, track_id, duration / 2.0, None).expect("the middle place");
            let pre_roll = i64::from(rate) * 80 / 1000;
            let asked = place - pre_roll;
            let first = holder
                .as_mut()
                .expect("a reader")
                .seek(
                    SeekMode::Accurate,
                    SeekTo::Timestamp {
                        ts: Timestamp::new(ticks_from_frames(time_base, rate, asked)),
                        track_id,
                    },
                )
                .expect("the first try lands");
            let landed = frames_from_ticks(time_base, rate, first.actual_ts.get());
            eprintln!("PROBE compare asked={asked} landed={landed} place={place}");
            reads.store(0, Ordering::SeqCst);
            bytes.store(0, Ordering::SeqCst);
            let start = Instant::now();
            let drained = holder
                .as_mut()
                .expect("a reader")
                .next_packet()
                .expect("a packet");
            let drain_ms = start.elapsed().as_secs_f64() * 1000.0;
            eprintln!(
                "PROBE drain reads={} bytes={} ms={drain_ms:.1} got={}",
                reads.load(Ordering::SeqCst),
                bytes.load(Ordering::SeqCst),
                drained.is_some()
            );
            reads.store(0, Ordering::SeqCst);
            bytes.store(0, Ordering::SeqCst);
            let start = Instant::now();
            reopen_after_the_end(&mut holder).expect("the reader opens again");
            let reopen_ms = start.elapsed().as_secs_f64() * 1000.0;
            eprintln!(
                "PROBE reopen reads={} bytes={} ms={reopen_ms:.1}",
                reads.load(Ordering::SeqCst),
                bytes.load(Ordering::SeqCst)
            );
        }
        _ => panic!("unknown operation {operation}"),
    }
}
