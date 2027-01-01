//! What an answer of the music folder carries over JNI,
//! counted for libraries of three sizes.
//!
//! What:
//! a library of invented,
//! measured tracks is opened,
//! looked at without a change,
//! given one batch of new levels and one listening place,
//! and the entries of each answer are counted.
//! Why:
//! only the opening may grow with the library,
//! and a count says so on a busy computer,
//! where a clock would not.

/// The helpers of the neighbouring tests:
/// an in-memory folder and the calls that start an owner on it and read its answers.
use crate::music_folder_cache_tests::{
    StandIn,
    close_and_finish,
    look,
    measured,
    observed,
    opened,
    report,
    seed_measured_facts,
    start_worker,
};
/// The entries these tests count come in an opening answer or a later one.
use crate::music_folder_library_events::{
    OpenSummary,
    Report,
};
/// The last track and position,
/// which the third step writes.
use crate::music_folder_library_requests::Place;
/// The walk's description of one file.
use truepeak_core::facts_of_a_library::ObservedFile;

/// A modification time with a part below the second,
/// in nanoseconds.
const TIME_NANOS: i128 = 1_766_500_123_456_000_000;

/// The sizes of library the counts are taken for.
const LIBRARY_SIZES: [usize; 3] = [1_000, 10_000, 100_000];

/// How many levels one batch of measuring holds.
const BATCH: usize = 32;

/// The entries of one kind of answer each,
/// for one size of library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Counts = { opening: number; look: number; flush: number; place: number };
/// ```
#[derive(Debug, PartialEq)]
struct Counts {
    /// Rows of the opening answer.
    opening: usize,
    /// Entries of the answer to a look at unchanged files.
    look: usize,
    /// Entries of the answer to one batch of new levels.
    flush: usize,
    /// Entries of the answer to a written listening place.
    place: usize,
}

/// Every entry an opening answer carries over JNI.
fn opening_entries(summary: &OpenSummary) -> usize {
    return summary.launch_list.len();
}

/// Every entry a later answer carries over JNI.
fn report_entries(answer: &Report) -> usize {
    return answer.rows.len() + answer.changed.len() + answer.kept.len();
}

/// Open a measured library of `size` tracks and count what its answers carry.
fn count_for(size: usize) -> Counts {
    // `0..size` is the range of numbers below `size`; `.map` and `.collect` are TS's `Array.from`.
    let files: Vec<ObservedFile> = (0..size)
        .map(|number| return observed(format!("A/{number}.flac").as_bytes(), 10, TIME_NANOS))
        .collect();
    // `&` lends the value to the call, which only reads it.
    let ops: StandIn = StandIn::new(7);
    seed_measured_facts(&ops, &files, 0.4);
    let worker = start_worker(&ops, Vec::new());
    let opening: usize = opening_entries(&opened(&worker));
    worker.send_look(look(files), 10);
    let looked: usize = report_entries(&report(&worker));
    for number in 0..BATCH {
        worker.record_measured(measured(&format!("A/{number}.flac"), 10, TIME_NANOS, 0.5));
    }
    // Nothing was written since this opening, so the first level goes at once and the others wait.
    let first = report(&worker);
    worker.send_flush();
    let flushed = report(&worker);
    // Every level of the batch was written, so the count is that of real writes.
    assert_eq!(first.written + flushed.written, BATCH);
    let flush: usize = report_entries(&first) + report_entries(&flushed);
    worker.write_listening_state(Place {
        track_uri: "track:A/1.flac".to_owned(),
        position_secs: 3.0,
        written_at_nanos: TIME_NANOS,
    });
    let place: usize = report_entries(&report(&worker));
    close_and_finish(worker);
    return Counts {
        opening,
        look: looked,
        flush,
        place,
    };
}

/// Only the opening grows with the library.
#[test]
fn an_answer_carries_only_what_changed() {
    for size in LIBRARY_SIZES {
        let counts: Counts = count_for(size);
        // Shown with `--no-capture`, for the record.
        println!("{size} tracks: {counts:?}");
        assert_eq!(
            counts,
            Counts {
                opening: size,
                look: 0,
                flush: BATCH,
                place: 0,
            },
            "{size} tracks"
        );
    }
}
