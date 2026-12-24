//! A measured level reaches the folder without anyone asking for a write.

/// Import the stand-in folder and the helpers that drive the owner over it.
/// What:
///     `StandIn` is a folder held in memory,
///     and the functions start the owner over it and read its answers.
/// Why:
///     The write under test is made by the owner's thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StandIn, startWorker, opened, report, measured, closeAndFinish } from "./music_folder_cache_tests";
/// ```
use crate::music_folder_cache_tests::{
    StandIn,
    close_and_finish,
    measured,
    opened,
    report,
    start_worker,
};
/// Import the track position message.
/// What:
///     `Place` is the playing track and position.
/// Why:
///     Writing one gives the test an answer that would come first if no level were written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Place } from "./music_folder_library_requests";
/// ```
use crate::music_folder_library_requests::Place;

#[test]
fn a_measured_level_is_written_without_being_asked() {
    // `&` lends the stand-in to the worker; `Vec::new()` is an empty list, the folder is the library itself.
    let ops = StandIn::new(7);
    let worker = start_worker(&ops, Vec::new());
    opened(&worker);
    worker.record_measured(measured("A/1.flac", 10, 1_700_000_000_123_456_789, 0.5));
    worker.write_listening_state(Place {
        track_uri: "track:A/1.flac".to_string(),
        position_secs: 1.0,
        written_at_nanos: 1_700_000_000_000_000_000,
    });
    let first = report(&worker);
    assert_eq!(first.written, 1);
    assert!(first.problem.is_none());
    // The write of the level names its track's row; the write of a position names none.
    assert_eq!(first.rows.len(), 1, "the level was written first");
    close_and_finish(worker);
}
