// What:     Unit tests for `controller_measures.rs`, pulled in by `#[cfg(test)] #[path = "controller_measures_tests.rs"] mod tests;`.
// Why:      Reports from a replaced queue must never reach the window, the folder name must be sent for each state,
//           and nothing offers a manual re-analysis (D113).

// What:     `use super::*;` brings the controller methods and their imports into the test scope.
// Why:      The tests drive the methods on a real controller built with a recording callback.
use super::*;

use std::path::PathBuf;
use std::sync::{
    Arc,
    Mutex,
};

use crate::controller::Controller;
use crate::peakcache::CacheHandle;

// What:     `fn recording_controller() -> (Controller, Arc<Mutex<Vec<String>>>)` builds a controller whose updates are recorded as short tags.
// Why:      `Update` has no `Debug`, so each update is reduced to a tag the assertions can compare.
fn recording_controller() -> (Controller, Arc<Mutex<Vec<String>>>) {
    let log: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let sink_log = Arc::clone(&log);
    let controller = Controller::new(
        Box::new(move |update| {
            let tag = match update {
                Update::CachedMeasures(measures) => format!("metadata:{}", measures.len()),
                Update::Measures(measures) => format!("measures:{}", measures.len()),
                Update::Analysis {
                    done,
                    total,
                } => format!("analysis:{done}/{total}"),
                Update::SourceRoot(name) => format!("root:{name:?}"),
                _ => "other".to_string(),
            };
            sink_log.lock().expect("update log lock").push(tag);
        }),
        None,
        CacheHandle::open_degraded(),
    );
    return (controller, log);
}

// What:     `fn tags(log) -> Vec<String>` copies the recorded tags out of the log.
// Why:      Each assertion compares the whole list, so the lock is released before the comparison.
fn tags(log: &Arc<Mutex<Vec<String>>>) -> Vec<String> {
    return log.lock().expect("update log lock").clone();
}

#[test]
fn progress_from_the_newest_generation_reaches_the_window() {
    let (mut controller, log) = recording_controller();
    controller.analysis_generation = 2;
    controller.handle_sweep_report(SweepReport::Progress {
        generation: 2,
        done: 1,
        total: 3,
    });
    assert_eq!(tags(&log), vec!["analysis:1/3".to_string()]);
}

#[test]
fn progress_from_a_replaced_queue_is_dropped() {
    let (mut controller, log) = recording_controller();
    controller.analysis_generation = 2;
    controller.handle_sweep_report(SweepReport::Progress {
        generation: 1,
        done: 1,
        total: 3,
    });
    assert!(tags(&log).is_empty());
}

#[test]
fn measures_from_the_newest_generation_reach_the_window() {
    let (mut controller, log) = recording_controller();
    controller.analysis_generation = 4;
    let measure = (
        PathBuf::from("/music/a.flac"),
        crate::track_measure::TrackMeasure::default(),
    );
    controller.handle_sweep_report(SweepReport::Measures {
        generation: 4,
        measures: vec![measure],
    });
    assert_eq!(tags(&log), vec!["measures:1".to_string()]);
}

#[test]
fn measures_from_a_replaced_queue_are_dropped() {
    let (mut controller, log) = recording_controller();
    controller.analysis_generation = 4;
    let measure = (
        PathBuf::from("/music/a.flac"),
        crate::track_measure::TrackMeasure::default(),
    );
    controller.handle_sweep_report(SweepReport::Measures {
        generation: 3,
        measures: vec![measure],
    });
    assert!(tags(&log).is_empty());
}

#[test]
fn source_root_without_a_folder_says_none() {
    let (controller, log) = recording_controller();
    controller.emit_source_root();
    assert_eq!(tags(&log), vec!["root:None".to_string()]);
}

#[test]
fn source_root_names_the_folder_by_its_last_component() {
    let (mut controller, log) = recording_controller();
    controller.source_root = Some(PathBuf::from("/music/Albums"));
    controller.emit_source_root();
    assert_eq!(tags(&log), vec!["root:Some(\"Albums\")".to_string()]);
}

#[test]
fn source_root_of_a_filesystem_root_uses_the_whole_path() {
    assert_eq!(display_name_of(Path::new("/")), "/");
}

#[test]
fn decision_measure_of_the_playing_track_is_published() {
    let (controller, log) = recording_controller();
    let decision = truepeak_core::Decision {
        gain: 0.5,
        kind: truepeak_core::DecisionKind::FullScanExact,
        measured_peak: 0.5,
        duration_secs: 20.0,
    };
    controller.publish_decision_measure(Path::new("/music/a.flac"), &decision);
    assert_eq!(tags(&log), vec!["measures:1".to_string()]);
}

/// What:
/// `poison` panics while holding `mutex`,
/// leaving the lock poisoned for the test's recovery path.
/// Why:
/// a mutex only becomes poisoned after a real panic in a holder.
fn poison<T>(mutex: &Mutex<T>) {
    let poisoned = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _guard = mutex.lock().expect("the fresh test mutex is not poisoned");
        panic!("poison the test mutex");
    }));
    assert!(poisoned.is_err(), "the test poisoned the lock");
}

#[test]
fn unplayable_reports_are_remembered_and_forgotten_under_a_poisoned_lock() {
    let (controller, log) = recording_controller();
    let path = PathBuf::from("/music/poisoned-unplayable.flac");
    poison(&controller.reported_unplayable);
    controller.report_unplayable_once(vec![path.clone()]);
    controller.report_unplayable_once(vec![path.clone()]);
    assert_eq!(
        tags(&log),
        vec!["other".to_string()],
        "the reported path is remembered so the second report is not repeated"
    );
    let measure = crate::track_measure::TrackMeasure {
        peak_dbtp: Some(0.0),
        ..crate::track_measure::TrackMeasure::default()
    };
    controller.forget_reports_of_decoded(&[(path.clone(), measure)]);
    assert!(
        !controller
            .reported_unplayable
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains_key(&path),
        "the decoded path is forgotten through the recovered lock"
    );
}

#[test]
fn opening_a_folder_clears_unplayable_reports_under_a_poisoned_lock() {
    let (mut controller, _log) = recording_controller();
    let path = PathBuf::from("/music/poisoned-reopen.flac");
    controller
        .reported_unplayable
        .lock()
        .expect("the fresh reported lock is not poisoned")
        .insert(path.clone(), None);
    poison(&controller.reported_unplayable);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| return elapsed.as_nanos());
    let root = crate::test_scratch::scratch_root().join(format!(
        "music-player-poison-root-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&root).expect("the scratch folder is created");
    controller.scan_root_into_queue(root.clone());
    assert!(
        controller
            .reported_unplayable
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_empty(),
        "the reopened folder clears the old reports through the recovered lock"
    );
    std::fs::remove_dir_all(&root).ok();
}

/// An ordinary rescan can replace one bad file with another without an intervening successful scan.
#[test]
fn replacing_a_broken_track_allows_one_report_for_the_new_version() {
    let (controller, log) = recording_controller();
    let path = crate::identity::config_dir().expect("disposable profile").join("bad.mp4");
    assert!(path.starts_with(crate::test_scratch::scratch_root()));
    for bytes in [b"bad".as_slice(), b"changed".as_slice()] {
        std::fs::write(&path, bytes).expect("replace broken track");
        controller.report_unplayable_once(vec![path.clone(), path.clone()]);
        controller.report_unplayable_once(vec![path.clone()]);
    }
    assert_eq!(tags(&log), ["other", "other"]);
}

/// A header or an exact peak from another run does not establish that today's decoder can read the file.
#[test]
fn metadata_is_published_only_for_the_current_library_and_cannot_clear_a_failure() {
    let (mut controller, log) = recording_controller();
    let path = PathBuf::from("/invented/unreadable.m4a");
    controller.report_unplayable_once(vec![path.clone()]);
    let current = controller.analysis_generation;
    for generation in [current.wrapping_add(1), current] {
        let cached = crate::track_measure::TrackMeasure {
            peak_dbtp: Some(-3.0),
            peak_exact: true,
            ..crate::track_measure::TrackMeasure::default()
        };
        controller.handle_sweep_report(SweepReport::Peeked {
            generation,
            measures: vec![(path.clone(), cached)],
        });
    }
    controller.report_unplayable_once(vec![path]);
    assert_eq!(tags(&log), ["other", "metadata:1"]);
}
