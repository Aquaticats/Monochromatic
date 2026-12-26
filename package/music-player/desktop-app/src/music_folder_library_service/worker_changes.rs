//! What the worker tells the controller:
//! everything once at the opening,
//! and after that only the tracks whose facts changed.
//!
//! The worker does the work that grows with the library
//! (joining a million paths,
//! building the map),
//! so the controller,
//! which also feeds the sound,
//! only takes what was made.

/// Import the sorted set.
/// What:
///     `BTreeSet` is a set that keeps its members sorted
///     (its sibling `HashSet` has no order).
///     `PathBuf` is an owned file path.
/// Why:
///     Changed paths are collected once each and reported in one order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Set.
/// ```
use std::collections::BTreeSet;
/// Import the owned path.
/// What:
///     `PathBuf` is an owned,
/// growable file path (its sibling `&Path` is a borrowed view).
/// Why:
///     The controller keys its facts by whole paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// Import the rows a launch shows and the report of a look.
/// What:
///     `LaunchEntry` is one track's path,
/// length and level.
///     `LookReport` lists what a look found changed.
/// Why:
///     Both name the tracks an answer has to carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { LaunchEntry, LookReport } from 'truepeak-core';
/// ```
use truepeak_core::facts_of_a_library::{
    LaunchEntry,
    LookReport,
};

/// Import the path helper.
/// What:
///     `path_from_below_root` joins the bytes of a path below a folder onto that folder.
/// Why:
///     The controller gets whole paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathFromBelowRoot } from './worker_paths';
/// ```
use super::path_from_below_root;
/// Import what travels to the controller.
/// What:
///     `FactChanges` and `PreparedLibrary` are the two shapes of an answer.
/// Why:
///     This file makes both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FactChanges, PreparedLibrary } from './service_types';
/// ```
use super::service_types::{
    FactChanges,
    PreparedLibrary,
};
/// Import the worker.
/// What:
///     `Worker` owns the library on its own thread.
/// Why:
///     The changes are read from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from './worker_operations';
/// ```
use super::worker_operations::Worker;
/// Import the fact the controller keeps for one track.
/// What:
///     `KnownFact` holds a track's length and level.
/// Why:
///     The controller and the measuring sweep read this shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KnownFact } from '../sweep_report';
/// ```
use crate::sweep_report::KnownFact;
/// Import the facts of every track.
/// What:
///     `KnownFacts` holds each track's fact by its path.
/// Why:
///     This thread fills it for the controller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KnownFacts } from '../sweep_report';
/// ```
use crate::sweep_report::KnownFacts;

/// What:
///     `impl Worker` adds methods to the worker from this file.
/// Why:
///     Collecting and reporting changes is one job.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // More methods of class Worker.
/// ```
impl Worker {
    /// Remember which tracks a look or a takeover touched.
    /// What:
    ///     `&LookReport` borrows the report;
    /// its paths are those of the cache root.
    /// Why:
    ///     The next answer carries these tracks' rows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// noteReport(report: LookReport): void
    /// ```
    pub(crate) fn note_report(
        &mut self,
        report: &LookReport,
    ) {
        // What:     Four lists are walked in turn; `.chain` glues iterators end to end.
        // Why:      A track in any of them may have another row than before.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const p of [...report.newFiles, ...report.changed, ...report.gone, ...report.dropped]) touched.add(p);
        // ```
        for path in report
            .new_files
            .iter()
            .chain(report.changed.iter())
            .chain(report.gone.iter())
            .chain(report.dropped.iter())
        {
            // `.clone()` copies the bytes so that the set owns them.
            self.touched.insert(path.clone());
        }
        for record in &report.records_to_add {
            self.touched.insert(record.path.clone());
        }
    }

    /// Hand over the rows of every track touched since the last answer.
    /// What:
    ///     `&mut self` because the set of touched tracks is emptied.
    /// Why:
    ///     The work and the size of the answer follow the number of changes,
    ///     not the number of tracks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// drainChanges(): FactChanges
    /// ```
    pub(crate) fn drain_changes(&mut self) -> FactChanges {
        // `std::mem::take` moves the set out and leaves an empty one behind.
        let touched: BTreeSet<Vec<u8>> = std::mem::take(&mut self.touched);
        // `FactChanges::default()` is the value with every list empty.
        let mut changes: FactChanges = FactChanges::default();
        for path in touched {
            // What:     `let ... else` leaves this turn when the path lies outside the opened folder.
            // Why:      The controller knows nothing about such a track.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const opened = toOpenedPath(path); if (opened === undefined) continue;
            // ```
            let Some(opened) = self.to_opened_path(&path) else {
                continue;
            };
            // `&` lends the folder and the bytes to the join.
            let absolute: PathBuf = path_from_below_root(&self.opened_folder, &opened);
            // What:     `match` takes the row apart: `Some` when the library holds the track, `None` when not.
            // Why:      A track without a row has to lose its fact in the controller.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const row = library.launchEntry(path); if (row) add(row); else changes.ended.push(absolute);
            // ```
            match self.library.launch_entry(&path) {
                Some(entry) => {
                    // `if let Some(level)` runs only for a measured track.
                    if let Some(level) = entry.level {
                        changes
                            .gains
                            .push((absolute.clone(), level.gain, level.kind));
                    }
                    changes.facts.push((
                        absolute,
                        KnownFact {
                            duration_secs: entry.duration_secs,
                            level: entry.level,
                        },
                    ));
                }
                None => changes.ended.push(absolute),
            }
        }
        // What:     The tail expression without `;` is the return value.
        // Why:      The caller puts it into its answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return changes;
        // ```
        return changes;
    }

    /// Make the whole list,
    /// its facts and its gains,
    /// once,
    /// on this thread.
    /// What:
    ///     `Vec<LaunchEntry>` is an owned growable list (its sibling `&[LaunchEntry]` only lends one).
    /// Why:
    ///     The controller takes the results over without going through them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// prepare(entries: LaunchEntry[]): PreparedLibrary
    /// ```
    pub(crate) fn prepare(
        &self,
        entries: Vec<LaunchEntry>,
    ) -> PreparedLibrary {
        // `with_capacity` reserves room for every row at once.
        let mut paths: Vec<PathBuf> = Vec::with_capacity(entries.len());
        let mut facts: KnownFacts = KnownFacts::default();
        let mut gains = Vec::with_capacity(entries.len());
        for entry in entries {
            let absolute: PathBuf = path_from_below_root(&self.opened_folder, &entry.path);
            if let Some(level) = entry.level {
                gains.push((absolute.clone(), level.gain, level.kind));
            }
            facts.insert(
                &absolute,
                KnownFact {
                    duration_secs: entry.duration_secs,
                    level: entry.level,
                },
            );
            paths.push(absolute);
        }
        // What:     Sort the paths the way a walk of the folder meets them; `&mut` lends them for change.
        // Why:      The queue shows this order, and the sort grows with the library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sortInWalkOrder(openedFolder, paths);
        // ```
        crate::walk_order::sort_in_walk_order(&self.opened_folder, &mut paths);
        // What:     The struct literal is the tail expression.
        // Why:      It is the whole answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { paths, facts, gains };
        // ```
        // The pages are made here, on the worker's thread, so the controller takes the list without a pass over it.
        let list =
            crate::prepared_track_list::PreparedList::prepare(paths, Some(&self.opened_folder));
        return PreparedLibrary {
            list,
            facts,
            gains,
        };
    }
}
