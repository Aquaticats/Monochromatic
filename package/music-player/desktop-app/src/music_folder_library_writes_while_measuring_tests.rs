//! The desktop worker writes measured levels into the folder while measuring runs.

use super::*;
use std::io;

use truepeak_core::music_folder_library::when_a_write_is_due::MIN_WAIT_BETWEEN_WRITES;

impl MusicFolderLibrary {
    /// Gives the worker a test's clock for the pace of its writes.
    fn set_clock(
        &self,
        clock: Box<dyn Fn() -> Instant + Send>,
    ) -> io::Result<()> {
        return self.send(crate::music_folder_library_service::worker::Request::SetClock(clock));
    }
}

/// Songs in the measured library.
const SONGS: u64 = 1_000;

/// Songs in one batch the controller hands over,
/// and the time the batch took to measure.
const SONGS_A_BATCH: u64 = 10;
const BATCH_MILLIS: u64 = 1_000;

fn song(number: u64) -> ObservedFile {
    return observed(format!("A/{number}.flac").as_bytes(), number, TIME_A);
}

/// Opens the folder,
/// shows the worker every song and gives it a clock that stands at the milliseconds in the answer.
fn open_and_look(library: &MusicFolderLibrary) -> Arc<std::sync::atomic::AtomicU64> {
    let passed = Arc::new(std::sync::atomic::AtomicU64::new(0));
    let seen = Arc::clone(&passed);
    let start = Instant::now();
    library
        .set_clock(Box::new(move || {
            return start + Duration::from_millis(seen.load(Ordering::SeqCst));
        }))
        .expect("clock");
    library
        .look(look((0..SONGS).map(song).collect()), 1)
        .expect("look request");
    assert!(
        matches!(wait_event(library), MusicFolderEvent::Looked(Ok(_))),
        "the look is answered"
    );
    return passed;
}

/// Hands one batch of measured levels over,
/// after the time it took to measure them.
fn measure_batch(
    library: &MusicFolderLibrary,
    passed: &std::sync::atomic::AtomicU64,
    batch: u64,
) {
    passed.fetch_add(BATCH_MILLIS, Ordering::SeqCst);
    let files: Vec<(ObservedFile, Decision)> = (batch * SONGS_A_BATCH..(batch + 1) * SONGS_A_BATCH)
        .map(|number| return (song(number), decision(0.5, DecisionKind::FullScanExact)))
        .collect();
    library
        .record_measurements(files)
        .expect("measurements sent");
}

/// Waits until the worker has served what was sent and answers how many records its writes reported.
fn written_so_far(library: &MusicFolderLibrary) -> usize {
    let (reached, served) = std::sync::mpsc::channel();
    library.say_when_written(reached).expect("barrier");
    served
        .recv_timeout(crate::refresh_test_support::HANG_LIMIT)
        .expect("the worker served the batch");
    return library
        .take_events()
        .into_iter()
        .map(|event| {
            return match event {
                MusicFolderEvent::Flushed {
                    result,
                    ..
                } => {
                    assert!(result.failure.is_none(), "a write was refused");
                    result.written.len()
                }
                _ => 0,
            };
        })
        .sum();
}

#[test]
fn a_player_that_dies_while_measuring_keeps_all_but_the_levels_since_the_last_write() {
    let tree = TempTree::new("levels-written-while-measuring");
    let opened = tree.path("music");
    let app = tree.path("app");
    fs::create_dir_all(&opened).expect("music fixture");
    let (library, _opening) = open_library(&tree, &opened, &app);
    let passed = open_and_look(&library);
    let mut written: usize = 0;
    for batch in 0..SONGS / SONGS_A_BATCH {
        measure_batch(&library, &passed, batch);
        written += written_so_far(&library);
    }
    // Gone without a quit: nothing asks for the levels that wait.
    drop(library);
    let (again, _reopening) = open_library(&tree, &opened, &app);
    let found = levels_wait(&again).len();
    assert_eq!(
        found, written,
        "the next start finds what the writes reported"
    );
    // The wait at 1,000 measured songs is half a minute, so at most that many batches follow the last write.
    let batches_in_wait = (MIN_WAIT_BETWEEN_WRITES.as_millis() / BATCH_MILLIS as u128) as usize;
    let at_most_lost = batches_in_wait * SONGS_A_BATCH as usize;
    assert!(
        found >= SONGS as usize - at_most_lost,
        "{found} of {SONGS} levels found"
    );
}

#[test]
fn a_write_on_a_silent_drive_holds_no_batch_up_and_no_second_write_follows_it() {
    let tree = TempTree::new("levels-written-silent-drive");
    let opened = tree.path("music");
    let app = tree.path("app");
    fs::create_dir_all(&opened).expect("music fixture");
    let appends = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let (release, answer_of_the_drive) = std::sync::mpsc::channel::<()>();
    let waiting_for_the_drive = std::sync::Mutex::new(answer_of_the_drive);
    let counted = Arc::clone(&appends);
    let hooks = Arc::new(DesktopTestHooks {
        on_open_read: None,
        before_append: Some(Box::new(move |_path| {
            // Only the first addition meets the silent drive.
            if counted.fetch_add(1, Ordering::SeqCst) == 0 {
                waiting_for_the_drive
                    .lock()
                    .expect("release")
                    .recv_timeout(crate::refresh_test_support::HANG_LIMIT)
                    .expect("released");
            }
            return Ok(());
        })),
        before_new_file: None,
        on_cache_operation: None,
    });
    let library = MusicFolderLibrary::start(
        base_request(&tree, &opened, &app),
        std::thread::current(),
        None,
        Some(hooks),
    );
    let _opened = wait_open(&library);
    let passed = open_and_look(&library);
    // The first batches meet the wait of the walk's own write; this one is past it.
    passed.fetch_add(3_600_000, Ordering::SeqCst);
    for batch in 0..5 {
        // Sending returns at once, also while the worker waits on the drive.
        measure_batch(&library, &passed, batch);
    }
    release.send(()).expect("the worker still waits");
    let written = written_so_far(&library);
    assert_eq!(
        appends.load(Ordering::SeqCst),
        1,
        "one write, and none queued behind it"
    );
    assert_eq!(
        written as u64, SONGS_A_BATCH,
        "the write took what had arrived when it began"
    );
}
