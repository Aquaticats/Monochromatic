//! Sweeps over a drive in memory that counts readers,
//! pieces and their order,
//! and can hang.

use super::shared_by_sweeps::{
    Drive,
    SharedBySweeps,
};
use super::*;
use crate::sweep_report::FileStamp;
use crate::what_is_heard_goes_first::HeardFirst;
use std::io::{
    Read,
    Seek,
    SeekFrom,
};
/// Import the atomic cell the test clock moves and its ordering.
/// What:
///     `AtomicU64` is a whole number threads change without a lock,
///     the sibling of `AtomicUsize` and `AtomicBool`;
///     `Ordering` says how reads and writes are ordered.
/// Why:
///     the test moves its clock from its thread while sweep workers read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: SharedArrayBuffer with Atomics, or Date.now() mocked by the test.
/// ```
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
use std::sync::{
    Condvar,
    PoisonError,
};

/// Pieces each file is read in.
const PIECES: usize = 20;
/// Bytes of one piece.
const PIECE: usize = 1_000;
/// Longest a test waits for a sweep.
const PATIENCE: Duration = crate::time_limits_for_tests::A_HANG;
/// How long a reader has to be silent before the test of a file that does not answer counts it as stalled.
/// It has to be longer than any pause of a reader that does answer.
/// Sweep threads run at the lowest priority,
/// and macOS then wakes a 2 ms sleep after 50 to 130 ms (measured on an Apple Silicon Mac,
/// 2026-12-23),
/// so a bound of 50 ms took healthy readers for stalled ones and the sweep ended without their files.
const STALL_IN_THIS_TEST: Duration = Duration::from_secs(2);

/// What the drive saw and what it holds back.
#[derive(Default)]
struct Seen {
    /// File number of every piece asked for,
    /// in order.
    asked: Vec<usize>,
    /// Files whose next piece does not answer.
    hung: HashSet<usize>,
    /// Files whose next piece answers with an error.
    broken: HashSet<usize>,
}

/// The drive.
#[derive(Default)]
struct Memory {
    seen: Mutex<Seen>,
    released: Condvar,
    /// Counts every stamp the drive was asked for.
    stamps: AtomicUsize,
    /// Tells the test when a stamp starts,
    /// once.
    stamp_entered: Mutex<Option<std::sync::mpsc::Sender<()>>>,
    /// Holds the first stamp until the test lets it go.
    stamp_release: Mutex<Option<std::sync::mpsc::Receiver<()>>>,
}

impl Memory {
    fn lock(&self) -> std::sync::MutexGuard<'_, Seen> {
        return self.seen.lock().unwrap_or_else(PoisonError::into_inner);
    }

    fn hang(
        &self,
        file: usize,
    ) {
        self.lock().hung.insert(file);
    }

    fn release(
        &self,
        file: usize,
    ) {
        self.lock().hung.remove(&file);
        self.released.notify_all();
    }

    fn break_file(
        &self,
        file: usize,
    ) {
        self.lock().broken.insert(file);
    }

    fn heal(
        &self,
        file: usize,
    ) {
        self.lock().broken.remove(&file);
    }

    fn asked(&self) -> Vec<usize> {
        return self.lock().asked.clone();
    }
}

/// One open file of the drive.
struct MemoryFile {
    drive: Arc<Memory>,
    file: usize,
    left: usize,
}

impl Read for MemoryFile {
    fn read(
        &mut self,
        _buffer: &mut [u8],
    ) -> std::io::Result<usize> {
        if self.left == 0 {
            return Ok(0);
        }
        let mut seen = self.drive.lock();
        seen.asked.push(self.file);
        while seen.hung.contains(&self.file) {
            seen = self
                .drive
                .released
                .wait(seen)
                .unwrap_or_else(PoisonError::into_inner);
        }
        if seen.broken.contains(&self.file) {
            return Err(std::io::Error::from(std::io::ErrorKind::TimedOut));
        }
        drop(seen);
        thread::sleep(Duration::from_millis(2));
        self.left -= 1;
        return Ok(PIECE);
    }
}

impl Seek for MemoryFile {
    fn seek(
        &mut self,
        _position: SeekFrom,
    ) -> std::io::Result<u64> {
        return Ok(0);
    }
}

impl symphonia::core::io::MediaSource for MemoryFile {
    fn is_seekable(&self) -> bool {
        return false;
    }

    fn byte_len(&self) -> Option<u64> {
        return None;
    }
}

/// The drive as the sweeps see it.
struct MemoryDrive(Arc<Memory>);

/// The number in a path such as `/memory/3.flac`.
fn number(path: &Path) -> usize {
    return path
        .file_stem()
        .and_then(std::ffi::OsStr::to_str)
        .and_then(|stem| return stem.parse().ok())
        .expect("a numbered file");
}

impl Drive for MemoryDrive {
    fn stamp(
        &self,
        path: &Path,
    ) -> Option<(u64, FileStamp)> {
        self.0.stamps.fetch_add(1, Ordering::SeqCst);
        let entered = self
            .0
            .stamp_entered
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(told) = entered {
            let _ = told.send(());
        }
        let release = self
            .0
            .stamp_release
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(wait) = release {
            let _ = wait.recv_timeout(PATIENCE);
        }
        return Some((
            number(path) as u64,
            FileStamp {
                size: (PIECES * PIECE) as u64,
                time_nanos: 0,
            },
        ));
    }

    fn measure(
        &self,
        path: &Path,
    ) -> Result<truepeak_core::Decision, super::shared_by_sweeps::Unmeasured> {
        let mut source = paced_reads::source(MemoryFile {
            drive: Arc::clone(&self.0),
            file: number(path),
            left: PIECES,
        });
        let mut buffer = [0_u8; PIECE];
        loop {
            match source.read(&mut buffer) {
                Ok(0) => break,
                Ok(_read) => {}
                Err(error) => {
                    return Err(super::shared_by_sweeps::Unmeasured {
                        cause: error.to_string(),
                        denied: false,
                    });
                }
            }
        }
        return Ok(
            crate::truepeak::resolve_full(Path::new("fixture/tone.flac"))
                .expect("the fixture measures"),
        );
    }

    fn duration_secs(
        &self,
        _path: &Path,
    ) -> Option<f64> {
        return None;
    }
}

/// A drive,
/// the shared state over it and the reports of its sweeps.
struct Rig {
    memory: Arc<Memory>,
    sweeps: Arc<SharedBySweeps>,
    heard: Arc<HeardFirst>,
    reports: Arc<Mutex<Vec<SweepReport>>>,
}

impl Rig {
    fn new(
        most_readers: usize,
        stalled_after: Duration,
    ) -> Rig {
        return Rig::whose_clock_is(most_readers, stalled_after, Arc::new(Instant::now));
    }

    fn whose_clock_is(
        most_readers: usize,
        stalled_after: Duration,
        now: Arc<dyn Fn() -> Instant + Send + Sync>,
    ) -> Rig {
        let memory: Arc<Memory> = Arc::default();
        let heard: Arc<HeardFirst> = Arc::default();
        let sweeps = Arc::new(SharedBySweeps::new(
            Arc::new(MemoryDrive(Arc::clone(&memory))),
            Arc::clone(&heard),
            most_readers,
            stalled_after,
            now,
        ));
        return Rig {
            memory,
            sweeps,
            heard,
            reports: Arc::default(),
        };
    }

    fn sweep(
        &self,
        generation: u64,
        files: &[usize],
    ) {
        let reports = Arc::clone(&self.reports);
        spawn_queue_measurement(SweepJob {
            tracks: files
                .iter()
                .map(|file| return PathBuf::from(format!("/memory/{file}.flac")))
                .collect(),
            current: None,
            cache: CacheHandle::open_degraded(),
            sink: crate::sweep_report::sink_from(move |report| {
                reports
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push(report);
            }),
            generation,
            gate: Arc::new(SweepGate::new()),
            sweeps: Arc::clone(&self.sweeps),
            quiet: false,
            listed: false,
            announce: Vec::new(),
            pages: Vec::new(),
            refresh_id: None,
            on_measured: None,
            private_levels: Arc::new(AtomicBool::new(false)),
            known_facts: Arc::default(),
        });
    }

    /// Files reported with a peak under `generation`,
    /// sorted.
    fn peaks(
        &self,
        generation: u64,
    ) -> Vec<usize> {
        let mut files: Vec<usize> = Vec::new();
        for report in self
            .reports
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
        {
            if let SweepReport::Measures {
                generation: tagged,
                measures,
            } = report
                && *tagged == generation
            {
                for (path, _measure) in measures {
                    files.push(number(path));
                }
            }
        }
        files.sort_unstable();
        return files;
    }

    fn ended(
        &self,
        generation: u64,
        total: usize,
    ) -> bool {
        return self.reports.lock().unwrap_or_else(PoisonError::into_inner).iter().any(|report| {
            return matches!(report, SweepReport::Progress { generation: tagged, done, .. } if *tagged == generation && *done == total);
        });
    }
}

/// A stamp is an open on the drive:
/// the answer waits while one runs,
/// and none starts after the drive is leaving.
#[test]
fn a_stamp_on_the_drive_is_counted_so_an_eject_waits_and_no_stamp_starts_after_it_leaves() {
    SweepGate::shared().set_drive_leaving(false);
    let memory: Arc<Memory> = Arc::default();
    let (entered_tx, entered_rx) = std::sync::mpsc::channel();
    let (release_tx, release_rx) = std::sync::mpsc::channel();
    *memory
        .stamp_entered
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = Some(entered_tx);
    *memory
        .stamp_release
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = Some(release_rx);
    let sweeps = Arc::new(SharedBySweeps::new(
        Arc::new(MemoryDrive(Arc::clone(&memory))),
        Arc::default(),
        1,
        PATIENCE,
        Arc::new(Instant::now),
    ));
    spawn_queue_measurement(SweepJob {
        tracks: vec![
            PathBuf::from("/memory/0.flac"),
            PathBuf::from("/memory/1.flac"),
        ],
        current: None,
        cache: CacheHandle::open_degraded(),
        sink: crate::sweep_report::noop_sink(),
        generation: 1,
        gate: SweepGate::shared(),
        sweeps,
        quiet: false,
        listed: false,
        announce: Vec::new(),
        pages: Vec::new(),
        refresh_id: None,
        on_measured: None,
        private_levels: Arc::new(AtomicBool::new(false)),
        known_facts: Arc::default(),
    });
    entered_rx
        .recv_timeout(PATIENCE)
        .expect("the first stamp started");
    SweepGate::shared().set_drive_leaving(true);
    let waited = crate::files_on_the_drive::wait_until_none_is_open(Duration::from_millis(100));
    let stamps_while = memory.stamps.load(Ordering::SeqCst);
    let _ = release_tx.send(());
    let after = crate::files_on_the_drive::wait_until_none_is_open(PATIENCE);
    thread::sleep(Duration::from_millis(100));
    let stamps_after = memory.stamps.load(Ordering::SeqCst);
    SweepGate::shared().set_drive_leaving(false);
    assert!(!waited, "the answer waited while a stamp was running");
    assert!(after, "the answer goes on once the stamp ended");
    assert_eq!(
        stamps_after, stamps_while,
        "a stamp started after the drive was leaving"
    );
}

fn until(
    what: &str,
    done: impl Fn() -> bool,
) {
    let start = std::time::Instant::now();
    while !done() {
        assert!(start.elapsed() < PATIENCE, "{what} did not happen");
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn started_twice_each_file_is_read_once_and_the_newer_sweep_takes_over() {
    let rig = Rig::new(1, PATIENCE);
    rig.memory.hang(0);
    rig.sweep(1, &[0, 1, 2, 3, 4, 5]);
    until("the first file is in hand", || {
        return !rig.memory.asked().is_empty();
    });
    rig.sweep(2, &[5, 4, 3, 2, 1, 0]);
    rig.memory.release(0);
    until("every file is reported to the newer sweep", || {
        return rig.peaks(2) == [0, 1, 2, 3, 4, 5];
    });
    // Time for a sweep that did not stop to read something again.
    thread::sleep(Duration::from_millis(300));
    let mut order: Vec<usize> = rig.memory.asked();
    assert_eq!(order.len(), 6 * PIECES, "each file is read once");
    order.dedup();
    assert_eq!(
        order,
        [0, 5, 4, 3, 2, 1],
        "what was in hand is finished, then the newer order holds"
    );
}

/// What:
///     `TestClock` is a clock the test moves,
///     starting at the current monotone instant with zero added nanoseconds.
/// Why:
///     the test decides when a reader counts as stalled,
///     so a healthy reader is never counted stalled while the host is busy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TestClock { origin = performance.now(); movedNanos = 0; }
/// ```
struct TestClock {
    /// The monotone instant this clock starts from.
    origin: Instant,
    /// Nanoseconds added to `origin` by the test so far.
    moved_nanos: AtomicU64,
}

impl TestClock {
    /// A clock at zero that the test can advance.
    fn held_by_test() -> Arc<TestClock> {
        return Arc::new(TestClock {
            origin: Instant::now(),
            moved_nanos: AtomicU64::new(0),
        });
    }

    /// Moves the clock forward by `by`.
    fn advance(
        &self,
        by: Duration,
    ) {
        self.moved_nanos
            .fetch_add(by.as_nanos() as u64, Ordering::SeqCst);
    }

    /// The clock as the sweep reads it.
    fn clock(self: &Arc<TestClock>) -> Arc<dyn Fn() -> Instant + Send + Sync> {
        // What:     `Arc::clone(self)` shares this test clock with the closure the sweep calls.
        // Why:      the test keeps its handle to advance the same clock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const clock = this;
        // ```
        let clock = Arc::clone(self);
        return Arc::new(move || {
            return clock.origin + Duration::from_nanos(clock.moved_nanos.load(Ordering::SeqCst));
        });
    }
}

#[test]
fn a_file_that_does_not_answer_holds_up_only_its_own_reader() {
    // What:     `TestClock::held_by_test()` starts the clock this case moves itself.
    // Why:      the host's load must not decide which reader counts as stalled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clock = new TestClock();
    // ```
    let clock: Arc<TestClock> = TestClock::held_by_test();
    // What:     `Rig::whose_clock_is(...)` builds the drive's shared state over `clock`.
    // Why:      the turn timings come from the clock this case advances.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rig = new Rig(1, STALL_IN_THIS_TEST, clock);
    // ```
    let rig = Rig::whose_clock_is(1, STALL_IN_THIS_TEST, clock.clock());
    rig.memory.hang(0);
    rig.sweep(1, &[0, 1, 2, 3]);
    until("the first file is in hand", || {
        return !rig.memory.asked().is_empty();
    });
    // What:     `clock.advance(STALL_IN_THIS_TEST + 1 ms)` moves the clock past the stall bound once.
    // Why:      only the reader of the hung file is then counted stalled;
    //           every healthy reader's move stays at the frozen clock time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // clock.advance(STALL_IN_THIS_TEST + 1);
    // ```
    clock.advance(STALL_IN_THIS_TEST + Duration::from_millis(1));
    until("the sweep ends without the hung file", || {
        return rig.ended(1, 4);
    });
    assert_eq!(rig.peaks(1), [1, 2, 3]);
    let told_unreadable = rig
        .reports
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .any(|report| {
            return matches!(report, SweepReport::Unreadable { .. });
        });
    assert!(
        !told_unreadable,
        "a file that does not answer is not told as unplayable"
    );
    rig.memory.release(0);
    until("the late answer counts", || {
        return rig.peaks(1) == [0, 1, 2, 3];
    });
}

/// Longest silence before a reader counts as stalled,
/// in the tests where every file hangs:
/// there a healthy reader taken for stalled changes nothing that is looked at.
const STALL_WHEN_ALL_HANG: Duration = Duration::from_millis(20);
/// Longer than a worker waits between two reports of its progress,
/// so the report after a late answer is due.
const PAST_A_PROGRESS_INTERVAL: Duration = Duration::from_millis(300);

/// Every reader of a sweep hangs and tracks are left that none of them took.
#[test]
fn a_sweep_ends_when_every_reader_hangs_and_goes_on_through_its_list_when_the_drive_answers() {
    let rig = Rig::new(1, STALL_WHEN_ALL_HANG);
    // More files than the sweep has threads, which are at most two for each core.
    let files: Vec<usize> = (0..super::cores() * 2 + 3).collect();
    for &file in &files {
        rig.memory.hang(file);
    }
    rig.sweep(1, &files);
    until("the sweep ends without the drive", || {
        return rig.ended(1, files.len());
    });
    thread::sleep(PAST_A_PROGRESS_INTERVAL);
    for &file in &files {
        rig.memory.release(file);
    }
    until("every track gets its turn", || return rig.peaks(1) == files);
    thread::sleep(PAST_A_PROGRESS_INTERVAL);
    assert_eq!(
        rig.memory.asked().len(),
        files.len() * PIECES,
        "each file is read once"
    );
    let reports = rig.reports.lock().unwrap_or_else(PoisonError::into_inner);
    let end = reports
        .iter()
        .position(|report| return matches!(report, SweepReport::Progress { done, total, .. } if done == total))
        .expect("the sweep said it ended");
    for report in reports.iter().skip(end) {
        assert!(
            !matches!(report, SweepReport::Progress { done, total, .. } if done < total),
            "the bar came back after the sweep ended: {report:?}"
        );
        assert!(
            !matches!(report, SweepReport::Unreadable { .. }),
            "no file is broken: {report:?}"
        );
    }
}

/// A network share gives up on a request with an error after a long silence.
#[test]
fn a_file_whose_drive_was_silent_before_the_error_is_not_told_as_broken_and_is_read_again() {
    let rig = Rig::new(1, STALL_WHEN_ALL_HANG);
    rig.memory.hang(0);
    rig.sweep(1, &[0]);
    until("the sweep ends without the drive", || {
        return rig.ended(1, 1);
    });
    rig.memory.break_file(0);
    rig.memory.release(0);
    thread::sleep(PAST_A_PROGRESS_INTERVAL);
    let told_broken = rig
        .reports
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .any(|report| {
            return matches!(report, SweepReport::Unreadable { .. });
        });
    assert!(
        !told_broken,
        "the drive was silent; the file is not known to be broken"
    );
    rig.memory.heal(0);
    rig.sweep(2, &[0]);
    until("the next sweep reads it", || return rig.peaks(2) == [0]);
}

/// The control of the test with a silent drive:
/// an error that comes at once is the file's.
#[test]
fn a_file_whose_error_comes_at_once_is_told_as_broken() {
    let rig = Rig::new(1, PATIENCE);
    rig.memory.break_file(0);
    rig.sweep(1, &[0]);
    until("the broken file is told", || {
        return rig
            .reports
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .any(|report| {
                return matches!(report, SweepReport::Unreadable { .. });
            });
    });
}

#[test]
fn nothing_more_is_asked_for_while_something_is_to_be_heard_and_the_sweep_goes_on_after() {
    let rig = Rig::new(1, PATIENCE);
    let files: [usize; 4] = [0, 1, 2, 3];
    rig.sweep(1, &files);
    until("the sweep reads", || return rig.memory.asked().len() > 2);
    let click = rig.heard.raise();
    let at_the_click: usize = rig.memory.asked().len();
    // The clicked track is opened now; far longer than the rest of the sweep would take.
    thread::sleep(Duration::from_millis(400));
    let after: usize = rig.memory.asked().len() - at_the_click;
    assert!(
        after <= 1,
        "{after} foreign pieces were asked for after the click; only the one under way may be"
    );
    drop(click);
    until("the sweep goes on", || return rig.peaks(1) == files);
    assert_eq!(rig.memory.asked().len(), files.len() * PIECES);
}

/// What:
///     A quit in the middle of a long song asks for no further piece of it,
///     nor starts the next song.
/// Why:
///     a read already in the kernel finishes,
///     while every read after the quit must never start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// memory.hang(0);
/// rig.sweep(1, [0, 1]);
/// await firstRead();
/// const asked = memory.asked();
/// SweepGate.shared().close();
/// memory.release(0);
/// await sweepEnded();
/// expect(memory.asked()).toEqual(asked);
/// ```
#[test]
fn a_quit_in_the_middle_of_a_long_song_starts_no_more_reads() {
    let rig = Rig::new(1, PATIENCE);
    rig.memory.hang(0);
    rig.sweep(1, &[0, 1]);
    until("the long song's first piece is in the kernel", || {
        return !rig.memory.asked().is_empty();
    });
    // What: copy the file numbers asked for so far before raising the quit sign.
    // Why: any number added afterwards is a read that started after the quit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const askedBeforeQuit = memory.asked();
    // ```
    let asked_before_quit: Vec<usize> = rig.memory.asked();
    // What: `close` raises the shared quit sign, the one a production quit raises.
    // Why: every measuring read checks it before starting the next piece or track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // SweepGate.shared().close();
    // ```
    crate::sweep_gate::SweepGate::shared().close();
    rig.memory.release(0);
    until("the sweep ends after the quit", || return rig.ended(1, 2));
    assert_eq!(
        rig.memory.asked(),
        asked_before_quit,
        "a read started after the quit"
    );
    thread::sleep(PAST_A_PROGRESS_INTERVAL);
    assert_eq!(
        rig.memory.asked(),
        asked_before_quit,
        "a late worker started a read after the quit"
    );
}
