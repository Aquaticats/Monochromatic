//! The requests an owner serves,
//! and the session that holds its open library while it serves them.
//!
//! What:
//! looks,
//! measured levels,
//! the listening place,
//! flushes and the closing are applied one at a time in the order they were sent.
//! Why:
//! one thread owns the library,
//! so nothing here needs a lock.
//! Levels are written in batches,
//! when the app says measuring paused,
//! as desktop does.

/// Levels that wait for the first look at their file;
/// TS would use a `Map`.
use std::collections::HashMap;
/// The first-in-first-out row list of one answer,
/// so its rows are cut into runs without moving the rest.
use std::collections::VecDeque;
/// A set that keeps its members sorted
/// (its sibling `HashSet` has no order),
/// for the tracks touched since the last answer:
/// each is named once,
/// in one order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Set.
/// ```
use std::collections::BTreeSet;
/// The channel end requests arrive on.
use std::sync::mpsc;
/// The library.
use truepeak_core::music_folder_library::{
    FlushResult,
    ListeningFlushResult,
    MusicFolderLibrary,
};
/// The walk,
/// file and report shapes.
use truepeak_core::facts_of_a_library::{
    FolderLook,
    LookReport,
    ObservedFile,
};
/// The saved place shape.
use truepeak_core::appended_records::ListeningState;
/// The answers.
use crate::music_folder_library_events::{
    Event,
    Events,
    OpenSummary,
    Problem,
    Report,
    problem_of,
};
/// Views of the answers cut to the opened folder.
use crate::music_folder_library_worker_views::{
    open_summary,
    opened_paths,
    opened_rows,
};
/// Path translation between the opened folder and the folder holding the cache.
use crate::music_folder_paths::{
    to_cache_path,
    to_opened_path,
};

/// Nanoseconds in one second.
const NANOS_PER_SECOND: i128 = 1_000_000_000;

/// The request shapes the owner serves.
/// What:
///     `Measured`,
/// `Place` and `Request` are the values the worker sends its owner thread.
/// Why:
///     Callers keep naming them through this module,
/// which re-exports them from their own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Measured, Place, Request } from "./music_folder_library_request_shapes";
/// ```
pub(crate) use crate::music_folder_library_request_shapes::{
    Measured,
    Place,
    Request,
};

/// Gives a track address's path below the opened folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface OpenedPathOf { openedPathOf(trackUri: string): Uint8Array | undefined; }
/// ```
pub(crate) trait OpenedPathOf: Send {
    /// The path below the opened folder,
    /// or nothing when the track lies outside it.
    fn opened_path_of(&self, track_uri: &str) -> Option<Vec<u8>>;
}


/// The open library and what the thread keeps beside it.
pub(crate) struct Session {
    /// The shared library.
    library: MusicFolderLibrary,
    /// The opened folder's path below the folder holding the cache.
    prefix: Vec<u8>,
    /// Gives a track address's path below the opened folder.
    opened_path_of: Box<dyn OpenedPathOf>,
    /// Levels of files no look or record has shown yet,
    /// by path below the folder holding the cache.
    unseen: HashMap<Vec<u8>, Measured>,
    /// A listening place whose write failed.
    kept_place: Option<ListeningState>,
    /// Whether the last facts write failed,
    /// so records wait for the folder to take writing again.
    facts_refused: bool,
    /// Paths below the folder holding the cache of the tracks whose facts were touched since the last answer
    /// to a look or a flush.
    /// The next such answer carries these rows and no others,
    /// so it costs what changed and not what the library holds.
    touched: BTreeSet<Vec<u8>>,
}

/// Serving requests.
impl Session {
    /// Wrap one opened library.
    pub(crate) fn new(
        library: MusicFolderLibrary,
        prefix: Vec<u8>,
        opened_path_of: Box<dyn OpenedPathOf>,
    ) -> Session {
        return Session {
            library,
            prefix,
            opened_path_of,
            unseen: HashMap::new(),
            kept_place: None,
            facts_refused: false,
            // `BTreeSet::new()` is an empty set, TS's `new Set()`.
            touched: BTreeSet::new(),
        };
    }

    /// The opening answer.
    pub(crate) fn summary(&self) -> OpenSummary {
        return open_summary(&self.library, &self.prefix);
    }

    /// Serve until closed,
    /// or until the handle is dropped.
    pub(crate) fn run(
        &mut self,
        receiver: &mpsc::Receiver<Request>,
        events: &Events,
    ) {
        // What:     `while let Ok` loops until the sending side is gone.
        while let Ok(request) = receiver.recv() {
            match request {
                Request::Look {
                    look,
                    day,
                } => {
                    // What:     `mut` lets the next line change one field.
                    let mut report: Report = self.look(&look, day);
                    report.looked = true;
                    events.push(Event::Reported(report));
                }
                Request::Record(measured) => {
                    self.record(measured);
                    // The wait since the last write may have passed; a player killed later keeps what goes now.
                    if let Some(report) = self.write_if_due() {
                        events.push(Event::Reported(report));
                    }
                }
                Request::Listen(place) => {
                    let report: Report = self.listen(&place);
                    events.push(Event::Reported(report));
                }
                Request::Flush => {
                    let report: Report = self.flush();
                    events.push(Event::Reported(report));
                }
                Request::Close => break,
            }
        }
        // Keep the work: what no look showed is recorded with the time the measurer had.
        for (path, measured) in std::mem::take(&mut self.unseen) {
            self.record_at(path, measured.time_nanos, &measured);
        }
        let report: Report = self.flush();
        if report.problem.is_some() {
            tracing::warn!("the last music folder write failed; what it held is measured again");
        }
    }

    /// Apply one walk,
    /// record the levels that waited for it,
    /// take over other files and write once.
    fn look(
        &mut self,
        look: &FolderLook,
        day: u32,
    ) -> Report {
        // What:     `for` builds one observed file per looked file, with its path inside the cache folder.
        // Why:      The library works on the cache folder's paths, not the opened folder's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const files = look.files.map((file) => ({ path: toCachePath(prefix, file.path), size: file.size, timeNanos: file.timeNanos }));
        // ```
        let mut files: Vec<ObservedFile> = Vec::with_capacity(look.files.len());
        for file in &look.files {
            files.push(ObservedFile {
                path: to_cache_path(&self.prefix, &file.path),
                size: file.size,
                time_nanos: file.time_nanos,
            });
        }
        let cache_look: FolderLook = FolderLook {
            opened_folder: self.prefix.clone(),
            files,
            ended_without_error: look.ended_without_error,
        };
        let applied: LookReport = self.library.apply_look(&cache_look, day);
        // Every new record, among them that of each new and changed file, and every dropped file is another row.
        // A file that is missing again on the same day has no new record, so a look without changes adds nothing.
        // What:     `for` adds a copy of each added record's path and of each dropped path to the touched set.
        // Why:      The answer to a look names the tracks that changed since the last one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const record of applied.recordsToAdd) touched.add(record.path.clone());
        // for (const path of applied.dropped) touched.add(path.clone());
        // ```
        for record in &applied.records_to_add {
            self.touched.insert(record.path.clone());
        }
        for path in &applied.dropped {
            self.touched.insert(path.clone());
        }
        for (path, measured) in std::mem::take(&mut self.unseen) {
            self.record_or_wait(path, measured);
        }
        // `match` takes the result apart: what was taken over on success, the error otherwise.
        match self.library.take_over(&cache_look.files) {
            Ok(taken) => {
                // What another device's file brought is another row than before.
                // What:     `for` takes each added record's path into the touched set.
                // Why:      The answer to a look names the tracks that changed since the last one.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (const record of taken.recordsToAdd) touched.add(record.path);
                // ```
                for record in taken.records_to_add {
                    self.touched.insert(record.path);
                }
            }
            Err(error) => tracing::warn!(?error, "could not take over another device's facts file"),
        }
        let mut report: Report = self.flush();
        for path in applied.changed.iter().chain(applied.dropped.iter()) {
            if let Some(opened) = to_opened_path(&self.prefix, path) {
                report.changed.push(opened);
            }
        }
        return report;
    }

    /// Hold one measured level.
    fn record(&mut self, measured: Measured) {
        let Some(opened) = self.opened_path_of.opened_path_of(&measured.track_uri) else {
            tracing::warn!("a measured track lies outside the opened folder; its level stays out");
            return;
        };
        let path: Vec<u8> = to_cache_path(&self.prefix, &opened);
        self.record_or_wait(path, measured);
    }

    /// Record a level under the file's exact time,
    /// or keep it until a look shows the file.
    ///
    /// A time without a part below the second may be cut to seconds by the measurer's source
    /// while the walk gives milliseconds.
    /// A record with the cut time would make the next look call the file changed and drop the level.
    fn record_or_wait(
        &mut self,
        path: Vec<u8>,
        measured: Measured,
    ) {
        if measured.time_nanos % NANOS_PER_SECOND != 0 {
            self.record_at(path, measured.time_nanos, &measured);
            return;
        }
        let Some(known) = self.library.recorded_file(&path) else {
            self.unseen.insert(path, measured);
            return;
        };
        let same_file: bool = known.size == measured.size
            && known.time_nanos.div_euclid(NANOS_PER_SECOND)
                == measured.time_nanos.div_euclid(NANOS_PER_SECOND);
        let time_nanos: i128 = if same_file { known.time_nanos } else { measured.time_nanos };
        self.record_at(path, time_nanos, &measured);
    }

    /// Hand one level to the library.
    fn record_at(
        &mut self,
        path: Vec<u8>,
        time_nanos: i128,
        measured: &Measured,
    ) {
        // Also a level the library already held is named again, so the app hears about every level it sent.
        self.touched.insert(path.clone());
        let file: ObservedFile = ObservedFile {
            path,
            size: measured.size,
            time_nanos,
        };
        self.library.record_measurement(&file, measured.decision, measured.content_id);
    }

    /// Write the listening place into its own file.
    fn listen(&mut self, place: &Place) -> Report {
        let Some(opened) = self.opened_path_of.opened_path_of(&place.track_uri) else {
            tracing::warn!("the playing track lies outside the opened folder; its place is not written");
            return self.report(0, None, Vec::new());
        };
        let state: ListeningState = ListeningState {
            path: to_cache_path(&self.prefix, &opened),
            position_secs: place.position_secs,
            written_at_nanos: place.written_at_nanos,
        };
        let report: Report = self.write_place(state);
        // This write worked while facts wait from a refused one: the folder takes writing again,
        // and nothing else may write them before the app ends, so they go now.
        // Facts that only wait to be due are left to that.
        if report.written == 0 || !self.facts_refused {
            return report;
        }
        // `mut` lets the lines below change the answer.
        let mut facts: Report = self.flush();
        facts.written += report.written;
        return facts;
    }

    /// Write one place and keep it when that failed.
    fn write_place(&mut self, state: ListeningState) -> Report {
        let result: ListeningFlushResult = self.library.write_listening_state(state);
        self.kept_place = result.kept.first().cloned();
        // What:     `for` keeps the places whose paths lie inside the opened folder, named below it.
        // Why:      The app knows only the paths below the opened folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kept = result.kept.flatMap((held) => toOpenedPath(prefix, held.path) ?? []);
        // ```
        let mut kept: Vec<Vec<u8>> = Vec::new();
        for held in &result.kept {
            if let Some(opened) = to_opened_path(&self.prefix, &held.path) {
                kept.push(opened);
            }
        }
        // What:     `match` names the problem of a failed write, or leaves nothing when it worked.
        // Why:      The app shows the failure only when there is one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const problem = result.failure ? problemOf(...) : undefined;
        // ```
        let problem: Option<Problem> = match result.failure {
            Some(failure) => Some(problem_of(
                &failure.error,
                failure.earlier_write_worked,
                failure.bytes_needed,
            )),
            None => None,
        };
        return self.report(result.written.len(), problem, kept);
    }

    /// Write the held facts and a place whose write failed,
    /// and answer with the rows of the tracks touched since the last such answer.
    fn flush(&mut self) -> Report {
        let result: FlushResult = self.library.flush_facts();
        return self.answer_a_write(result);
    }

    /// The answer of the write that has come due,
    /// or `None` when none has.
    /// It runs on the owner's thread,
    /// so measuring goes on while the provider is silent,
    /// and the wait starts when the write ends,
    /// so no second write queues behind it.
    fn write_if_due(&mut self) -> Option<Report> {
        // `?` leaves with `None` when no write was made.
        let result: FlushResult = self.library.flush_facts_if_due()?;
        return Some(self.answer_a_write(result));
    }

    /// Build the answer about one facts write,
    /// with the rows it touched.
    fn answer_a_write(&mut self, result: FlushResult) -> Report {
        // `is_some` is true when there is a failure, as TS's `!== undefined`.
        self.facts_refused = result.failure.is_some();
        // What:     `match` logs and names the problem of a failed write, or leaves nothing when it worked.
        // Why:      The app shows the failure only when there is one, and the log keeps how many records waited.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let problem = undefined;
        // if (result.failure) { console.warn(result.failure, result.kept.length); problem = problemOf(...); }
        // ```
        let problem: Option<Problem> = match result.failure.as_ref() {
            Some(failure) => {
                tracing::warn!(
                    kind = ?failure.error.kind(),
                    kept = result.kept.len(),
                    "the music folder facts could not be written; they are kept in memory"
                );
                Some(problem_of(
                    &failure.error,
                    failure.earlier_write_worked,
                    failure.bytes_needed,
                ))
            }
            None => None,
        };
        // `std::mem::take` moves the set out and leaves an empty one behind.
        let touched: BTreeSet<Vec<u8>> = std::mem::take(&mut self.touched);
        // What:     Of the records that still wait, only the ones touched since the last answer are named.
        //           `.filter` keeps the elements the closure says true for.
        // Why:      A folder that cannot be written holds more records with each batch.
        //           The app was told of the older ones when they were new and keeps them elsewhere since.
        // What:     `for` keeps the waiting facts whose paths were touched since the last answer.
        // Why:      Older waiting facts were already named in an earlier answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const waiting = new Set();
        // for (const fact of result.kept) if (touched.has(fact.path)) waiting.add(fact.path);
        // ```
        let mut waiting: BTreeSet<&Vec<u8>> = BTreeSet::new();
        for fact in &result.kept {
            if touched.contains(&fact.path) {
                waiting.insert(&fact.path);
            }
        }
        let kept: Vec<Vec<u8>> = opened_paths(&self.prefix, waiting.into_iter());
        let mut report: Report = self.report(result.written.len(), problem, kept);
        report.rows = opened_rows(&self.prefix, &self.library, &touched).into();
        // What:     `take` moves the value out and leaves nothing behind; a failed write puts it back.
        if let Some(place) = self.kept_place.take() {
            let second: Report = self.write_place(place);
            report.written += second.written;
            report.problem = report.problem.or(second.problem);
            report.kept.extend(second.kept);
        }
        return report;
    }

    /// Build an answer about one write,
    /// without any track's row.
    fn report(
        &self,
        written: usize,
        problem: Option<Problem>,
        kept: Vec<Vec<u8>>,
    ) -> Report {
        return Report {
            rows: VecDeque::new(),
            changed: Vec::new(),
            written,
            problem,
            kept,
            looked: false,
            more_follows: false,
        };
    }
}
