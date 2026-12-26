//! The write that is made while measuring runs:
//! when it is due,
//! on a clock the test moves.

use std::sync::Arc;
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
use std::time::{
    Duration,
    Instant,
};

use super::super::MusicFolderLibrary;
use super::super::test_folder::{
    Fault,
    InMemoryApp,
    InMemoryCache,
};
use super::super::when_a_write_is_due::{
    MIN_WAIT_BETWEEN_WRITES,
    WAIT_AFTER_A_FAILED_WRITE,
    WRITE_AFTER_WAITING_LEVELS,
    wait_between_writes,
    write_is_due,
};
use crate::decision::{
    Decision,
    DecisionKind,
};
use crate::facts_of_a_library::{
    FolderLook,
    ObservedFile,
};

/// Bytes the facts file takes for one measured song,
/// as the plan of the cloud drive measured it.
const BYTES_A_SONG: u64 = 271;

fn identity() -> crate::policy::CacheIdentity {
    return crate::policy::default_policy().cache_identity(101);
}

fn observed(number: u64) -> ObservedFile {
    return ObservedFile {
        path: format!("A/{number}.flac").into_bytes(),
        size: number * 10,
        time_nanos: 1_700_000_000_123_456_789,
    };
}

fn measure(
    library: &mut MusicFolderLibrary,
    number: u64,
    gain: f32,
) {
    library.record_measurement(
        &observed(number),
        Decision {
            gain,
            kind: DecisionKind::FullScanExact,
            measured_peak: 0.8,
            duration_secs: 120.0,
        },
        None,
    );
}

/// A library on an empty folder whose clock stands at the milliseconds in the answer.
fn open_with_a_clock(
    cache: &InMemoryCache,
    app: &InMemoryApp,
    files: u64,
) -> (MusicFolderLibrary, Arc<AtomicU64>) {
    let mut library =
        MusicFolderLibrary::open(Box::new(cache.clone()), Box::new(app.clone()), identity())
            .expect("library opens")
            .0;
    let passed = Arc::new(AtomicU64::new(0));
    let seen = Arc::clone(&passed);
    let start = Instant::now();
    library.set_clock(Box::new(move || {
        return start + Duration::from_millis(seen.load(Ordering::SeqCst));
    }));
    library.apply_look(
        &FolderLook {
            opened_folder: Vec::new(),
            files: (1..=files).map(observed).collect(),
            ended_without_error: true,
        },
        10,
    );
    return (library, passed);
}

fn pass(
    passed: &AtomicU64,
    wait: Duration,
) {
    passed.fetch_add(
        u64::try_from(wait.as_millis()).expect("milliseconds"),
        Ordering::SeqCst,
    );
}

#[test]
fn the_wait_grows_with_the_file_and_never_falls_below_half_a_minute() {
    for (songs, seconds) in [
        (1_000, 30),
        (10_000, 30),
        (100_000, 216),
        (1_000_000, 2168),
    ] {
        assert_eq!(
            wait_between_writes(songs * BYTES_A_SONG).as_secs(),
            seconds,
            "{songs} songs"
        );
    }
    assert_eq!(wait_between_writes(0), MIN_WAIT_BETWEEN_WRITES);
}

#[test]
fn a_write_is_due_when_the_wait_has_passed_and_later_after_a_failure() {
    let bytes = 1_000 * BYTES_A_SONG;
    let wait = wait_between_writes(bytes);
    assert!(
        write_is_due(bytes, None, false, 0),
        "nothing written since the folder was opened"
    );
    assert!(!write_is_due(
        bytes,
        Some(wait - Duration::from_micros(1)),
        false,
        0
    ));
    assert!(write_is_due(bytes, Some(wait), false, 0));
    assert!(!write_is_due(bytes, Some(wait), true, 0));
    assert!(write_is_due(
        bytes,
        Some(WAIT_AFTER_A_FAILED_WRITE),
        true,
        0
    ));
}

#[test]
fn more_waiting_levels_than_the_limit_make_a_write_due_before_the_wait_passes() {
    let bytes = 1_000_000 * BYTES_A_SONG;
    let wait = wait_between_writes(bytes);
    let just_before = Some(wait - Duration::from_micros(1));
    assert!(
        !write_is_due(bytes, just_before, false, WRITE_AFTER_WAITING_LEVELS),
        "at the limit the time rule stays",
    );
    assert!(
        write_is_due(bytes, just_before, false, WRITE_AFTER_WAITING_LEVELS + 1),
        "one over the limit is due",
    );
    assert!(write_is_due(
        bytes,
        Some(Duration::ZERO),
        false,
        WRITE_AFTER_WAITING_LEVELS + 1
    ));
}

#[test]
fn a_refused_write_waits_for_its_failure_wait_although_the_count_is_over_the_limit() {
    let bytes = 1_000 * BYTES_A_SONG;
    let over = WRITE_AFTER_WAITING_LEVELS + 1;
    assert!(
        write_is_due(bytes, Some(Duration::ZERO), false, over),
        "the count asks when the last write worked"
    );
    assert!(
        !write_is_due(bytes, Some(Duration::ZERO), true, over),
        "no storm of tries after a refusal"
    );
    assert!(!write_is_due(
        bytes,
        Some(WAIT_AFTER_A_FAILED_WRITE - Duration::from_micros(1)),
        true,
        over
    ));
    assert!(write_is_due(
        bytes,
        Some(WAIT_AFTER_A_FAILED_WRITE),
        true,
        over
    ));
}

#[test]
fn the_library_writes_when_more_levels_wait_than_the_limit_and_waits_long_after_a_refusal() {
    let cache = InMemoryCache::new_without_steps();
    let app = InMemoryApp::new(7);
    let (mut library, passed) = open_with_a_clock(&cache, &app, 1_000);
    measure(&mut library, 0, 0.25);
    assert!(
        library
            .flush_facts_if_due()
            .expect("the first level writes at once")
            .failure
            .is_none()
    );
    let limit = u64::try_from(WRITE_AFTER_WAITING_LEVELS).expect("fits");
    // Below the limit the time rule still holds the write.
    for number in 1..=limit {
        measure(&mut library, number, 0.25);
        assert!(
            library.flush_facts_if_due().is_none(),
            "below or at the limit the time rule holds, level {number}",
        );
    }
    measure(&mut library, limit + 1, 0.25);
    assert_eq!(
        library
            .flush_facts_if_due()
            .expect("the first level over the limit")
            .written
            .len(),
        WRITE_AFTER_WAITING_LEVELS + 1,
    );
    // A refused write keeps its five-minute wait although the next batch is over the limit again.
    for number in 0..=limit {
        measure(&mut library, number + limit + 2, 0.25);
    }
    cache.fail_once(Fault::PendingNoteWrite);
    app.fail_once(Fault::PendingNoteWrite);
    assert!(
        library
            .flush_facts_if_due()
            .expect("due from the count")
            .failure
            .is_some()
    );
    for number in 0..=limit {
        measure(&mut library, number + 2 * limit + 3, 0.25);
    }
    assert!(
        library.flush_facts_if_due().is_none(),
        "over the limit again, the refusal still waits five minutes",
    );
    pass(&passed, WAIT_AFTER_A_FAILED_WRITE);
    assert!(
        library
            .flush_facts_if_due()
            .expect("asked again after the failure wait")
            .failure
            .is_none()
    );
}

#[test]
fn a_measured_level_is_written_at_once_after_a_rest_and_the_next_after_the_wait() {
    let cache = InMemoryCache::new();
    let app = InMemoryApp::new(7);
    let (mut library, passed) = open_with_a_clock(&cache, &app, 1_000);
    measure(&mut library, 1, 0.25);
    assert!(
        library.flush_facts_if_due().is_some(),
        "the first level of the opening"
    );
    measure(&mut library, 2, 0.25);
    assert!(library.flush_facts_if_due().is_none(), "no time has passed");
    pass(&passed, MIN_WAIT_BETWEEN_WRITES - Duration::from_millis(1));
    assert!(
        library.flush_facts_if_due().is_none(),
        "the half minute has not passed"
    );
    pass(&passed, Duration::from_millis(1));
    let written = library.flush_facts_if_due().expect("due after the wait");
    assert_eq!(written.written.len(), 1);
    assert!(library.flush_facts_if_due().is_none(), "nothing waits");
}

#[test]
fn a_forced_write_starts_the_wait_too_and_a_refused_one_makes_it_long() {
    let cache = InMemoryCache::new();
    let app = InMemoryApp::new(7);
    let (mut library, passed) = open_with_a_clock(&cache, &app, 1_000);
    assert!(library.flush_facts().failure.is_none());
    measure(&mut library, 1, 0.25);
    assert!(
        library.flush_facts_if_due().is_none(),
        "the walk's write has just ended"
    );
    pass(&passed, MIN_WAIT_BETWEEN_WRITES);
    cache.fail_once(Fault::PendingNoteWrite);
    app.fail_once(Fault::PendingNoteWrite);
    let refused = library.flush_facts_if_due().expect("due");
    assert!(refused.failure.is_some());
    pass(&passed, Duration::from_secs(10));
    assert!(
        library.flush_facts_if_due().is_none(),
        "a refusing folder is not asked after every song"
    );
    pass(&passed, WAIT_AFTER_A_FAILED_WRITE);
    assert_eq!(
        library
            .flush_facts_if_due()
            .expect("asked again")
            .written
            .len(),
        1
    );
}

#[test]
fn a_file_written_anew_waits_as_one_added_to() {
    let cache = InMemoryCache::new();
    let app = InMemoryApp::new(7);
    let (mut library, passed) = open_with_a_clock(&cache, &app, 1);
    assert!(library.flush_facts().failure.is_none());
    let mut names = Vec::new();
    // The same song measured again and again replaces its record, so the file is soon mostly replaced records.
    for round in 1..=8_u8 {
        measure(&mut library, 1, f32::from(round) / 16.0);
        assert!(
            library.flush_facts_if_due().is_none(),
            "no time has passed, round {round}"
        );
        pass(&passed, MIN_WAIT_BETWEEN_WRITES);
        assert!(library.flush_facts_if_due().expect("due").failure.is_none());
        names.extend(cache.names());
    }
    names.sort();
    names.dedup();
    assert!(
        names.len() > 1,
        "a rewrite happened among these writes: {names:?}"
    );
}
