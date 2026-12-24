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

    /// Whether a sweep's report of `path` is about the open folder.
    /// Why:
    /// a file that an earlier folder's sweep still had in hand is reported under the newest generation,
    /// so the generation alone does not tell the folders apart.
    /// While a newly chosen folder is being read,
    /// the list is still the earlier one,
    /// and its files count.
    fn is_of_the_open_folder(
        &self,
        path: &Path,
    ) -> bool {
        return self.source_root.as_deref().is_none_or(|root| return path.starts_with(root))
            || self.queue.position_of_path(path).is_some();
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
                let ours: Vec<(PathBuf, crate::track_measure::TrackMeasure)> = measures
                    .into_iter()
                    .filter(|(path, _measure)| return self.is_of_the_open_folder(path))
                    .collect();
                if ours.is_empty() {
                    return;
                }
                self.forget_reports_of_decoded(&ours);
                self.emit(Update::Measures(ours));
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
                if self.music_folder_start.folder_gone || self.a_drive_is_leaving() {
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
                // const unreadable = files.map((file, i) => [file, versions[i]]);
                // ```
                let unreadable: Vec<(PathBuf, Option<u64>)> = files
                    .into_iter()
                    .zip(versions)
                    .filter(|(path, _version)| return self.is_of_the_open_folder(path))
                    .collect();
                if unreadable.is_empty() {
                    return;
                }
                // Told once a look has found the folder there; a folder that left takes its files with it.
                if self.look_at_the_folder() {
                    self.waiting_failures.unreadable.extend(unreadable);
                } else {
                    self.take_unreadable(unreadable);
                }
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

/// What:
///     `mod unreadable_reports;` with `#[path]` builds the sibling file as part of this module.
/// Why:
///     a report of many unreadable files is taken in there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './controller_unreadable_reports';
/// ```
#[path = "controller_unreadable_reports.rs"]
mod unreadable_reports;
/// What:
///     `use` brings the recording function into this file.
/// Why:
///     a few files are recorded here,
///     without the thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { notReportedBefore } from './controller_unreadable_reports';
/// ```
use unreadable_reports::not_reported_before;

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
