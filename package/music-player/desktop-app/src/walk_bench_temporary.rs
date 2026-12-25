//! TEMPORARY:
//! one walk and one reader of a song,
//! timed.

use crate::scan_stream::{BatchListener, scan_streaming};
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

struct First {
    started: Instant,
    first: Option<Duration>,
}

impl BatchListener for First {
    fn on_batch(&mut self, batch: &[PathBuf]) {
        if self.first.is_none() && !batch.is_empty() {
            self.first = Some(self.started.elapsed());
        }
    }
}

#[test]
#[ignore]
fn one_walk() {
    let root: String = std::env::var("MP_WALK_ROOT").expect("root");
    let over: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let song = std::env::var("MP_SONG").ok().map(|path| {
        let over = over.clone();
        return std::thread::spawn(move || {
            // A song file is opened counted, as the player's reading ahead opens it.
            let mut file = crate::files_on_the_drive::Counted::<std::fs::File>::open(Path::new(&path)).expect("song");
            let mut chunk = vec![0u8; 32 * 1024];
            // A new place each walk, so nothing is left over.
            file.seek(std::io::SeekFrom::Start(0)).expect("seek");
            let mut waits: Vec<u128> = Vec::new();
            while !over.load(Ordering::Relaxed) {
                let asked = Instant::now();
                if file.read(&mut chunk).expect("read") == 0 {
                    file.seek(std::io::SeekFrom::Start(0)).expect("seek");
                }
                waits.push(asked.elapsed().as_micros());
                std::thread::sleep(Duration::from_millis(50));
            }
            return waits;
        });
    });
    if song.is_some() {
        std::thread::sleep(Duration::from_millis(500));
    }
    let mut listener = First { started: Instant::now(), first: None };
    let found = scan_streaming(Path::new(&root), 100, &mut listener);
    let total = listener.started.elapsed();
    over.store(true, Ordering::Relaxed);
    let waits: Vec<u128> = song.map(|s| return s.join().expect("song thread")).unwrap_or_default();
    // The first read opens the song and is left out: it happens before the walk.
    let during = waits.iter().skip(10);
    println!(
        "WALKED first={} total={} found={} songmax={} songreads={}",
        listener.first.unwrap_or(total).as_millis(),
        total.as_millis(),
        found.len(),
        during.clone().max().copied().unwrap_or(0) / 1000,
        during.count(),
    );
}
