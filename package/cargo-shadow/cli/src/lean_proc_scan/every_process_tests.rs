//! The controls of the walk over every process by several threads:
//! several are read at once,
//! every one is read and their uses keep the order of the list,
//! a deadline that passes part way answers nothing,
//! and a thread that panics answers that the table was not read.

use std::{
    path::PathBuf,
    sync::atomic::{
        AtomicBool,
        AtomicUsize,
        Ordering,
    },
    time::{
        Duration,
        Instant,
    },
};

use super::super::{
    ProcessUse,
    ScanReport,
};
use super::{
    Listed,
    read_every_process,
};
use crate::lean_identity::Deadline;

/// How many processes the fixture lists,
/// more than the threads of any reading.
const LISTED: i32 = 100;

/// A list of processes numbered from zero.
fn listed() -> Vec<Listed> {
    return (0..LISTED)
        .map(|pid| return (pid, PathBuf::new()))
        .collect();
}

#[test]
fn several_processes_are_read_at_once() {
    if std::thread::available_parallelism().map_or(1, |count| return count.get()) < 2 {
        eprintln!("one core: nothing to show");
        return;
    }
    static ENTERED: AtomicUsize = AtomicUsize::new(0);
    let report = read_every_process(
        listed(),
        Deadline::after(Duration::from_secs(60)),
        |_, _| {
            ENTERED.fetch_add(1, Ordering::SeqCst);
            // No reading ends before a second one began.
            let started: Instant = Instant::now();
            while ENTERED.load(Ordering::SeqCst) < 2 {
                assert!(
                    started.elapsed() < Duration::from_secs(10),
                    "the processes are read one at a time"
                );
                std::thread::yield_now();
            }
        },
    );
    assert!(matches!(report, Some(Ok(_))), "{report:?}");
}

#[test]
fn every_process_is_read_and_the_uses_keep_the_order_of_the_list() {
    let report: ScanReport = read_every_process(
        listed(),
        Deadline::after(Duration::from_secs(60)),
        |report, one| {
            // The first ones are slow, so a later one is read before them.
            if one.0 < 4 {
                std::thread::sleep(Duration::from_millis(20));
            }
            report.scanned += 1;
            report.uses.push(ProcessUse {
                pid: one.0,
                how: "cwd",
                path: PathBuf::new(),
            });
        },
    )
    .expect("the deadline did not pass")
    .expect("every thread read");
    assert_eq!(report.scanned, LISTED as usize);
    let pids: Vec<i32> = report.uses.iter().map(|used| return used.pid).collect();
    assert_eq!(pids, (0..LISTED).collect::<Vec<i32>>());
}

#[test]
fn a_deadline_that_passes_part_way_answers_nothing() {
    static TIME_IS_UP: AtomicBool = AtomicBool::new(false);
    let report = read_every_process(listed(), Deadline::passing_when(&TIME_IS_UP), |_, _| {
        TIME_IS_UP.store(true, Ordering::SeqCst);
    });
    assert_eq!(report, None);
}

#[test]
fn a_reading_thread_that_panics_answers_an_unread_table_and_no_shorter_report() {
    let answer = read_every_process(
        listed(),
        Deadline::after(Duration::from_secs(60)),
        |report, one| {
            assert!(one.0 != 7, "a planted failure of one reading");
            report.scanned += 1;
        },
    );
    let unread = match answer {
        Some(Err(unread)) => unread,
        other => panic!("not an unread table: {other:?}"),
    };
    assert!(
        unread.why.contains("a reading thread failed"),
        "{}",
        unread.why
    );
}
