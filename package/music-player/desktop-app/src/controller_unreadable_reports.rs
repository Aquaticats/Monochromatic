//! Many files that could not be decoded,
//! taken in without holding the controller up
//!
//! What:
//!     `take_unreadable` records which files a sweep could not decode and tells the person about the new ones;
//!     `not_reported_before` is the recording itself.
//! Why:
//!     a library of broken files has a million of them,
//!     and going through them takes the controller's thread about a second.

/// What:
///     `Path` is a borrowed file path and `PathBuf` an owned one;
///     only the owned one is needed here.
/// Why:
///     the files are moved to another thread and back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// What:
///     `Controller` is the playback state machine the method attaches to.
/// Why:
///     Rust allows an `impl` block only on a type named in the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Controller } from './controller';
/// ```
use crate::controller::Controller;
/// What:
///     `SweepReport` is the message a background sweep sends the controller.
/// Why:
///     the thread sends what there is to tell back as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SweepReport } from './sweep_report';
/// ```
use crate::sweep_report::SweepReport;

/// How many failed files one turn of the controller records.
/// A million took 1043 ms in one turn (`measure_the_turns_of_a_tree`,
/// 2026-12-23),
/// so a thousand take about a millisecond.
pub(super) const LOOKED_THROUGH_IN_ONE_TURN: usize = 1000;

/// Record the version of each failed file and answer the files whose version was not recorded before.
/// The lock is let go after each thousand files,
/// so the controller,
/// which takes it for every measured file,
/// never waits for all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notReportedBefore(reported: Map<string, number | undefined>, versions: [string, number | undefined][]): string[]
/// ```
pub(super) fn not_reported_before(
    reported: &crate::folder_question::ReportedFailures,
    versions: Vec<(PathBuf, Option<u64>)>,
) -> Vec<PathBuf> {
    // A test sees on which thread more files than one turn takes are recorded.
    if versions.len() > LOOKED_THROUGH_IN_ONE_TURN {
        crate::walked::note(versions.len());
    }
    let mut fresh: Vec<PathBuf> = Vec::new();
    // What: `.into_iter().peekable()` walks the list by value and can look at the next item without taking it.
    // Why:  the loop takes one part at a time until none is left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let at = 0; at < versions.length; at += LOOKED_THROUGH_IN_ONE_TURN) { /* one part */ }
    // ```
    let mut left = versions.into_iter().peekable();
    while left.peek().is_some() {
        // The paths are copied before the lock is taken, so the lock is free while they are.
        let mut part: Vec<(PathBuf, PathBuf, Option<u64>)> = Vec::new();
        // `by_ref` lends the walk, so that `take` stops after one part and leaves the rest.
        for (file, version) in left.by_ref().take(LOOKED_THROUGH_IN_ONE_TURN) {
            part.push((file.clone(), file, version));
        }
        let mut recorded = crate::mutex_poison_recovery::lock_recovering_from_poison(reported);
        for (key, file, version) in part {
            if recorded.insert(key, version) != Some(version) {
                fresh.push(file);
            }
        }
    }
    return fresh;
}

/// What:
///     `impl Controller` adds a method to the controller from a second file.
/// Why:
///     the file of the per-track measures is as long as a file may be.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Controller { takeUnreadable(versions: [string, number | undefined][]): void }
/// ```
impl Controller {
    /// Take a sweep's report of the files it could not decode.
    /// The person is told the same,
    /// in one message;
    /// a report of many files is sorted out on a thread of its own,
    /// because it takes the controller about a second for a million files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeUnreadable(versions: [string, number | undefined][]): void
    /// ```
    pub(crate) fn take_unreadable(
        &mut self,
        versions: Vec<(PathBuf, Option<u64>)>,
    ) {
        if versions.len() <= LOOKED_THROUGH_IN_ONE_TURN {
            self.report_unplayable_versions(versions);
            return;
        }
        // What:     `Arc::clone` makes a second owner of the map and of the report sink; `move ||` is a closure that
        //           takes them with it to the new thread.
        // Why:      the thread records the versions and sends back what there is to tell.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // void (async () => sink({ kind: "unplayable", root, files: notReportedBefore(reported, versions) }))();
        // ```
        let reported = std::sync::Arc::clone(&self.reported_unplayable);
        let sink = std::sync::Arc::clone(&self.sweep_sink);
        let root: Option<PathBuf> = self.source_root.clone();
        let _detached = std::thread::spawn(move || {
            let files: Vec<PathBuf> = not_reported_before(&reported, versions);
            if !files.is_empty() {
                sink(SweepReport::Unplayable {
                    root,
                    files,
                });
            }
        });
    }
}
