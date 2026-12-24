//! Controller side of the per-track measures:
//! forwards sweep reports,
//! publishes new measurements,
//! reports unplayable files,
//! and names the opened folder.
//!
//! What:
//! `impl Controller` methods that turn sweep reports into `Update::Measures` and `Update::Analysis`,
//! poll table-hit start decisions,
//! and announce the opened folder's display name.
//! Why:
//! the controller owns the queue generation and the cache handle,
//! so stale reports are dropped here.
//! Visible-row and startable-track lookups live in `controller_visible_track_lookup.rs`.

/// Imports the path types that name tracks and the opened folder.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the shared ownership type that the refresh tests use to share a cache.
#[cfg(test)]
use std::sync::Arc;
/// Imports the receiver and non-blocking error of the one-shot cache answer channel.
use std::sync::mpsc::{
    Receiver,
    TryRecvError,
};

/// Imports the cached decision that a measure is derived from.
use truepeak_core::Decision;

/// Imports the update that carries measures to the window.
use crate::command::Update;
/// Imports the controller whose measure handling this module extends.
use crate::controller::Controller;
/// Imports the sweep report whose measures the controller forwards.
use crate::sweep_report::SweepReport;
/// Imports the conversion from a cached decision to a track measure.
use crate::track_measure::measure_from_decision;
/// Re-export the visible-row lookup request types from their sibling lookup module.
pub(crate) use crate::controller_visible_track_lookup::{
    PendingVisibleLookup,
    VisibleTrackLookupRequest,
};

/// What:
///      `fn display_name_of(root: &Path) -> String`.
///  The folder's last path component,
/// or its whole path when it has none.
/// Why:
///       A root such as `/` has no file name,
/// and the first-run copy still needs a name to show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const displayNameOf = (root: string) => basename(root) || root;
/// ```
pub(crate) fn display_name_of(root: &Path) -> String {
    return match root.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => root.display().to_string(),
    };
}

/// What:
///     `PendingStartDecision` pairs a table-hit start's cached decision request with its answer channel and generation.
/// Why:
///     The controller polls the answer without waiting so the deck line still shows the cached peak for a track
///     whose page was never opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingStartDecision = { path: string; generation: number; answer: Receiver<Decision | null> };
/// ```
pub(crate) struct PendingStartDecision {
    /// The track whose cached decision was requested.
    pub(crate) path: PathBuf,
    /// The peak generation that was current when the request was sent.
    pub(crate) generation: u64,
    /// The receiver of the actor's one-shot decision answer.
    pub(crate) answer: Receiver<Option<Decision>>,
}

/// Methods of `Controller` for per-track measures:
/// forwarding sweep reports,
/// publishing new measurements,
/// and reporting unplayable files.
impl Controller {
    /// What:
    ///     `pub(crate) fn request_start_decision(&mut self, path, generation)` asks the cache actor for one
    ///     table-hit start's cached decision without waiting.
    /// Why:
    ///     The gain table holds only the gain,
    ///     so the deck line needs the cached peak requested by message;
    ///     a busy actor must never delay a start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// requestStartDecision(path: string, generation: number): void {
    ///   const answer = this.peaks.requestDecisionWithWake(path, Worker.current);
    ///   this.pendingStartDecision = answer ? { path, generation, answer } : null;
    /// }
    /// ```
    pub(crate) fn request_start_decision(
        &mut self,
        path: &Path,
        generation: u64,
    ) {
        // What:     Queue one path decision lookup and keep its receiver while it waits for the actor.
        // Why:      The controller loop polls the answer later; a closed actor leaves no pending request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = this.peaks.requestDecisionWithWake(path, Worker.current);
        // this.pendingStartDecision = answer ? { path, generation, answer } : null;
        // ```
        match self
            .peaks
            .request_decision_with_wake(path, std::thread::current())
        {
            Some(answer) => {
                self.pending_start_decision = Some(PendingStartDecision {
                    path: path.to_path_buf(),
                    generation,
                    answer,
                });
            }
            None => {
                self.pending_start_decision = None;
                tracing::debug!("start decision lookup skipped because the cache actor is closed");
            }
        }
    }

    /// What:
    ///     `pub(crate) fn poll_start_decision(&mut self) -> bool` takes a landed table-hit decision and publishes
    ///     its measure for the deck line and row.
    /// Why:
    ///     The engine loop calls this without blocking so the peak arrives by message after a fast start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pollStartDecision(): boolean {
    ///   const pending = this.pendingStartDecision; if (!pending) return false;
    ///   const result = pending.answer.tryRead();
    ///   if (result.empty) return false;
    ///   this.pendingStartDecision = null;
    ///   if (!result.closed && pending.generation === this.peakGeneration && result.value)
    ///     this.publishDecisionMeasure(pending.path, result.value);
    ///   return true;
    /// }
    /// ```
    pub(crate) fn poll_start_decision(&mut self) -> bool {
        // What:     Borrow the pending request and read its answer without blocking.
        // Why:      The audio loop must keep running while the cache actor is busy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pending = this.pendingStartDecision; if (!pending) return false;
        // const answer = pending.answer.tryRead();
        // ```
        let Some(pending) = self.pending_start_decision.as_ref() else {
            return false;
        };
        let answer_decision = match pending.answer.try_recv() {
            Ok(decision) => decision,
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => {
                // What:     Forget a closed answer channel.
                // Why:      A closed cache leaves the deck and rows as they are.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.pendingStartDecision = null; return true;
                // ```
                self.pending_start_decision = None;
                tracing::debug!("start decision answer channel closed");
                return true;
            }
        };
        // What:     Take the finished request out of the pending slot.
        // Why:      Its answer is ready, so no later poll should apply it again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const finished = this.pendingStartDecision; this.pendingStartDecision = null;
        // ```
        let Some(finished) = self.pending_start_decision.take() else {
            return false;
        };
        // What:     Publish the cached decision only when it still belongs to the current track.
        // Why:      A stale answer from a previous start must not overwrite the current deck line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (finished.generation === this.peakGeneration && decision) this.publishDecisionMeasure(finished.path, decision);
        // ```
        if finished.generation == self.peak_generation
            && let Some(decision) = answer_decision
        {
            self.publish_decision_measure(&finished.path, &decision);
        } else if answer_decision.is_none() {
            tracing::debug!(
                path = %finished.path.display(),
                "start decision lookup found no cached decision"
            );
        }
        return true;
    }

    /// A skip detaches the gain,
    /// but the background worker is already measuring and caching the file.
    pub(crate) fn retire_pending_peak(&mut self) {
        if let Some(pending) = self.pending_peak.take() {
            self.previous_peaks.push(pending);
        }
    }

    /// Drain each finished worker once.
    /// A late success can clear the old row and notice,
    /// but never change the active gain or clear a failure on a replacement file.
    pub(crate) fn collect_previous_peaks(&mut self) {
        /// Outcome of polling one pending peak measurement.
        use crate::peak_swap::PendingPeakStatus;

        if self.previous_peaks.is_empty() {
            return;
        }
        let mut previous = std::mem::take(&mut self.previous_peaks);
        let mut kept = Vec::with_capacity(previous.len());
        for pending in previous.drain(..) {
            let result = match pending.try_result() {
                PendingPeakStatus::Pending => {
                    kept.push(pending);
                    continue;
                }
                PendingPeakStatus::Closed => continue,
                PendingPeakStatus::Ready(result) => result,
            };
            // The measuring thread already dropped the version of a file that changed under it.
            // A failure recorded for another version stays: this result says nothing about that one.
            let failed_as_another_version: bool = match crate::mutex_poison_recovery::lock_recovering_from_poison(
                &self.reported_unplayable,
            )
            .get(&result.path)
            {
                Some(failed) => *failed != result.fingerprint,
                None => false,
            };
            if result.fingerprint.is_some()
                && self.queue.position_of_path(&result.path).is_some()
                && !failed_as_another_version
            {
                self.publish_decision_measure(&result.path, &result.decision);
            } else {
                tracing::debug!("discarded a late measurement for a changed or removed file");
            }
        }
        self.previous_peaks = kept;
    }

    /// What:
    ///      `pub(crate) fn emit_source_root(&self)`.
    ///  Sends the opened folder's display name,
    /// or `None` when no folder is open.
    /// Why:
    ///       The first-run copy depends on whether a folder is open and what it is called.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitSourceRoot(): void { this.emit({ kind: "sourceRoot", name: this.sourceRoot ? displayNameOf(this.sourceRoot) : null }); }
    /// ```
    pub(crate) fn emit_source_root(&self) {
        let name = self.source_root.as_deref().map(display_name_of);
        self.emit(Update::SourceRoot(name));
    }

    /// What:
    ///      `pub(crate) fn handle_sweep_report(&mut self, report: SweepReport)`.
    ///  Forwards a sweep report to the window when it belongs to the newest queue load.
    /// Why:
    ///       Sweeps are never cancelled,
    /// so a report from a replaced queue must not update the rows or the bar.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// handleSweepReport(report: SweepReport): void { if (report.generation === this.analysisGeneration) this.emit(toUpdate(report)); }
    /// ```
    pub(crate) fn handle_sweep_report(
        &mut self,
        report: SweepReport,
    ) {
        match report {
            SweepReport::Peeked {
                generation,
                measures,
            } => {
                if generation == self.analysis_generation {
                    self.emit(Update::CachedMeasures(measures));
                } else {
                    tracing::debug!(generation, "dropped metadata from a replaced queue");
                }
            }
            SweepReport::Measures {
                generation,
                measures,
            } => {
                if generation != self.analysis_generation {
                    tracing::debug!(
                        generation,
                        current = self.analysis_generation,
                        "dropped measures from a replaced queue"
                    );
                    return;
                }
                self.forget_reports_of_decoded(&measures);
                self.emit(Update::Measures(measures));
            }
            SweepReport::Progress {
                generation,
                done,
                total,
            } => {
                if generation != self.analysis_generation {
                    tracing::debug!(
                        generation,
                        current = self.analysis_generation,
                        "dropped progress from a replaced queue"
                    );
                    return;
                }
                self.emit(Update::Analysis {
                    done,
                    total,
                });
                if done >= total {
                    self.request_facts_flush();
                }
            }
            SweepReport::RefreshDone {
                id,
                ..
            } => {
                self.request_facts_flush();
                self.finish_refresh(id)
            }
            SweepReport::Unreadable {
                generation,
                files,
                versions,
            } => {
                // Files that could not be read because their folder left are not broken.
                if self.music_folder_start.folder_gone {
                    return;
                }
                if generation != self.analysis_generation {
                    tracing::debug!(
                        generation,
                        current = self.analysis_generation,
                        "dropped unreadable files from a replaced queue"
                    );
                    return;
                }
                // What:     `.zip(versions)` pairs each file with its version and `.collect()` gathers the pairs into a list.
                // Why:      a few files are looked through here; many are looked through on a thread of their own.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.takeUnreadable(files.map((file, i) => [file, versions[i]]));
                // ```
                self.take_unreadable(files.into_iter().zip(versions).collect());
            }
            SweepReport::Unplayable {
                root,
                files,
            } => {
                // The folder went away while the files were sorted out: as with a report that arrives then, nobody is told,
                // and the files are forgotten again, on a thread of their own, so that they are told of when they fail again.
                if self.music_folder_start.folder_gone {
                    let reported = std::sync::Arc::clone(&self.reported_unplayable);
                    let _detached = std::thread::spawn(move || {
                        let mut recorded = crate::mutex_poison_recovery::lock_recovering_from_poison(&reported);
                        for file in &files {
                            recorded.remove(file);
                        }
                    });
                    return;
                }
                // Another folder was opened while the files were sorted out; they are not in its list.
                if root != self.source_root {
                    crate::prepared_track_list::free_elsewhere(files);
                    return;
                }
                self.emit_unplayable(files);
            }
        }
    }

    /// What:
    ///      `pub(crate) fn publish_decision_measure(&self, path: &Path, decision: &Decision)`.
    ///  Sends the measure of the track that was just measured on the current-track worker.
    /// Why:
    ///       The playing track is measured outside the sweep,
    /// so its row and deck would otherwise stay blank until the next load.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// publishDecisionMeasure(path: string, decision: Decision): void { this.emit({ kind: "measures", measures: [[path, measureFromDecision(decision)]] }); }
    /// ```
    pub(crate) fn publish_decision_measure(
        &self,
        path: &Path,
        decision: &Decision,
    ) {
        let measures = vec![(path.to_path_buf(), measure_from_decision(decision))];
        self.forget_reports_of_decoded(&measures);
        self.emit(Update::Measures(measures));
    }

    /// Keep row marks independent from the desktop notification history.
    /// A changed file may fail again before any successful measurement.
    /// Read metadata outside the lock and emit after releasing it.
    pub(crate) fn report_unplayable_once(&self, files: Vec<PathBuf>) {
        let mut versions = Vec::with_capacity(files.len());
        for file in files {
            let version = crate::peakcache::fingerprint(&file);
            versions.push((file, version));
        }
        self.report_unplayable_versions(versions);
    }

    /// Report the files whose failed version was not reported before.
    /// The versions come with them,
    /// so this asks the drive nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reportUnplayableVersions(versions: [string, number | undefined][]): void
    /// ```
    pub(crate) fn report_unplayable_versions(&self, versions: Vec<(PathBuf, Option<u64>)>) {
        // `&self.reported_unplayable` lends the map to the function that records the versions.
        let fresh: Vec<PathBuf> = not_reported_before(&self.reported_unplayable, versions);
        if fresh.is_empty() {
            tracing::debug!("every unplayable version was already reported");
            return;
        }
        self.emit_unplayable(fresh);
    }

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
    fn take_unreadable(&mut self, versions: Vec<(PathBuf, Option<u64>)>) {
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
                sink(SweepReport::Unplayable { root, files });
            }
        });
    }

    /// What:
    ///      `fn forget_reports_of_decoded(&self, measures: &[(PathBuf, TrackMeasure)])`.
    ///  Forgets the failure report of every file that now has a measured peak.
    /// Why:
    ///       A file that decodes again was fixed or replaced;
    /// if it breaks later the person is told again (D113).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forgetReportsOfDecoded(measures: [string, TrackMeasure][]): void { for (const [p, m] of measures) if (m.peakDbtp !== null) reported.delete(p); }
    /// ```
    fn forget_reports_of_decoded(
        &self,
        measures: &[(PathBuf, crate::track_measure::TrackMeasure)],
    ) {
        let mut reported =
            crate::mutex_poison_recovery::lock_recovering_from_poison(&self.reported_unplayable);
        for (path, measure) in measures {
            if measure.peak_dbtp.is_some() {
                reported.remove(path);
            }
        }
    }
}

/// How many failed files one turn of the controller records.
/// A million took 1043 ms in one turn (`measure_the_turns_of_a_tree`,
/// 2026-12-23),
/// so a thousand take about a millisecond.
const LOOKED_THROUGH_IN_ONE_TURN: usize = 1000;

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
fn not_reported_before(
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

/// Unit tests of `controller_measures`,
/// in the sidecar file `controller_measures_tests.rs`.
/// Role of the module:
/// controller side of the per-track measures:
/// forwards sweep reports,
/// refreshes them when files change,
/// and names the opened folder.
#[cfg(test)]
#[path = "controller_measures_tests.rs"]
mod tests;

/// Unit tests of `controller_measures`,
/// in the sidecar file `controller_refresh_tests.rs`.
/// Role of the module:
/// controller side of the per-track measures:
/// forwards sweep reports,
/// refreshes them when files change,
/// and names the opened folder.
#[cfg(test)]
#[path = "controller_refresh_tests.rs"]
mod refresh_tests;

/// Unit tests of `controller_measures`,
/// in the sidecar file `refresh_cost_tests.rs`.
/// Role of the module:
/// controller side of the per-track measures:
/// forwards sweep reports,
/// refreshes them when files change,
/// and names the opened folder.
#[cfg(test)]
#[path = "refresh_cost_tests.rs"]
mod refresh_cost_tests;
