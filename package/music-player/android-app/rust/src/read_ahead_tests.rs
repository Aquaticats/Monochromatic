//! Tests that a track being measured is let go of once it is in memory,
//! and only when it fits.

/// The function under test.
use super::for_measuring;
/// A real WAV file of the given samples,
/// returned open.
use crate::engine_worker::test_output::wav_track;
/// Rust's reading interface.
use std::io::Read;
/// How long to wait for the reading thread.
use std::time::{
    Duration,
    Instant,
};

/// Whether any of this process's open files is `path`.
fn is_open(path: &std::path::Path) -> bool {
    let open = std::fs::read_dir("/proc/self/fd").expect("the open files are listed");
    return open.flatten().any(|entry| return std::fs::read_link(entry.path()).is_ok_and(|target| return target == path));
}

// The measuring reads on from memory after its file is gone, every byte of it.
#[test]
fn a_track_being_measured_is_closed_once_it_is_in_memory_whole() {
    let track = wav_track(&vec![1000_i16; 500_000]);
    let path = std::fs::read_link(format!("/proc/self/fd/{}", std::os::fd::AsRawFd::as_raw_fd(&track)))
        .expect("the track is open");
    let length = track.metadata().expect("its length").len();
    let mut source = for_measuring(track);
    let start = Instant::now();
    while is_open(&path) {
        assert!(start.elapsed() < Duration::from_secs(30), "the file stayed open");
        std::thread::sleep(Duration::from_millis(2));
    }
    let mut bytes = Vec::new();
    source.read_to_end(&mut bytes).expect("all of it is in memory");
    assert_eq!(bytes.len() as u64, length);
}
