// Temporary probe: reads, bytes and time to first sound of an ordinary song on an
// imitated 2 MB/s drive with 20 ms per read, old room schedule against the new one.

use monochromatic_file_read_ahead::{
    Drive,
    FEWEST_PIECES,
    HeldFile,
    PIECE_BYTES,
    Stamp,
};
use std::fs::File;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{
    AtomicU64,
    AtomicUsize,
    Ordering,
};
use std::time::{
    Duration,
    Instant,
};

struct SlowDrive {
    file: File,
    stamp: Stamp,
    reads: Arc<AtomicUsize>,
    bytes: Arc<AtomicU64>,
}

impl Drive for SlowDrive {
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
        use std::io::{
            Read,
            Seek,
            SeekFrom,
        };
        self.file.seek(SeekFrom::Start(offset))?;
        let got = self.file.read(into)?;
        self.reads.fetch_add(1, Ordering::SeqCst);
        self.bytes.fetch_add(got as u64, Ordering::SeqCst);
        return Ok(got);
    }
}

struct Measured {
    reads: usize,
    bytes: u64,
    elapsed: Duration,
}

fn measure(
    path: &PathBuf,
    old_schedule: bool,
    full_room: usize,
) -> Measured {
    let file = File::open(path).expect("the song opens");
    let stamp = Stamp::of(&file.metadata().expect("metadata"));
    let reads = Arc::new(AtomicUsize::new(0));
    let bytes = Arc::new(AtomicU64::new(0));
    let drive = SlowDrive {
        file,
        stamp,
        reads: Arc::clone(&reads),
        bytes: Arc::clone(&bytes),
    };
    let start = Instant::now();
    let start_room = if old_schedule {
        full_room
    } else {
        FEWEST_PIECES * PIECE_BYTES
    };
    let held = HeldFile::start(
        Box::new(move || return Ok(Box::new(drive) as Box<dyn Drive>)),
        start_room,
        Box::new(|| return Box::new(())),
    );
    held.set_full_room_bytes(full_room);
    let mut source = crate::decode::open_heard(path, held.clone()).expect("opens");
    let elapsed = start.elapsed();
    let chunk = source.next_chunk().expect("first sound");
    assert!(!chunk.is_empty(), "the song sounds");
    let result = Measured {
        reads: reads.load(Ordering::SeqCst),
        bytes: bytes.load(Ordering::SeqCst),
        elapsed,
    };
    drop(source);
    drop(held);
    return result;
}

#[test]
#[ignore = "a measurement, run by hand"]
fn slow_start_compare() {
    let folder = PathBuf::from(std::env::var("PROBE_DIR").expect("PROBE_DIR"));
    let full_room = 16 * PIECE_BYTES;
    let names = ["cover.flac", "song.mp3", "song.opus"];
    for round in 0..5 {
        for name in names {
            let path = folder.join(name);
            let old_first = round % 2 == 0;
            let first = if old_first { true } else { false };
            let second = !first;
            let a = measure(&path, first, full_room);
            let b = measure(&path, second, full_room);
            let (old, new) = if old_first { (a, b) } else { (b, a) };
            eprintln!(
                "PROBE round={round} file={name} old_reads={} old_bytes={} old_ms={:.3} new_reads={} new_bytes={} new_ms={:.3}",
                old.reads,
                old.bytes,
                old.elapsed.as_secs_f64() * 1000.0,
                new.reads,
                new.bytes,
                new.elapsed.as_secs_f64() * 1000.0
            );
        }
    }
}
