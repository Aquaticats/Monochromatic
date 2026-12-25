//! TEMPORARY:
//! probing folder questions on an imitated share,
//! timed per folder.

use crate::folder_listing::read_folder_listing;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

#[test]
#[ignore]
fn read_folders() {
    let root = PathBuf::from(std::env::var("MP_PROBE_ROOT").expect("root"));
    let list = PathBuf::from(std::env::var("MP_PROBE_LIST").expect("list"));
    let at_once: usize = std::env::var("MP_AT_ONCE").unwrap_or_else(|_| "1".to_string()).parse().expect("at_once");
    let text = std::fs::read_to_string(&list).expect("list reads");
    let paths: Vec<PathBuf> = text.lines().filter(|line| return !line.is_empty()).map(PathBuf::from).collect();
    let next = AtomicUsize::new(0);
    let times: Mutex<Vec<u128>> = Mutex::new(Vec::new());
    let started = Instant::now();
    std::thread::scope(|scope| {
        for _asker in 0..at_once {
            // Each thread takes the next folder, lists it as a walk does, and keeps its time.
            let asker = scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(path) = paths.get(index) else {
                        return;
                    };
                    let asked = Instant::now();
                    let read = read_folder_listing(path, &root);
                    let elapsed = asked.elapsed().as_micros();
                    assert!(read.folder.is_some());
                    times.lock().expect("times").push(elapsed);
                }
            });
            let _ = asker;
        }
    });
    let total = started.elapsed().as_millis();
    let mut times = times.into_inner().expect("times");
    times.sort();
    let count = times.len();
    let sum: u128 = times.iter().sum();
    let median = if count == 0 { 0 } else { times[count / 2] };
    let min = times.first().copied().unwrap_or(0);
    let max = times.last().copied().unwrap_or(0);
    println!(
        "PROBE at_once={at_once} folders={count} total_ms={total} mean_ms={} median_ms={} min_ms={} max_ms={}",
        if count == 0 { 0 } else { sum / count as u128 } / 1000,
        median / 1000,
        min / 1000,
        max / 1000,
    );
    println!("DETAIL {:?}", times.iter().map(|value| return value / 1000).collect::<Vec<u128>>());
}
