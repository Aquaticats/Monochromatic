//! Controller side of the per-track measures:
//! forwards sweep reports,
//! refreshes them when files change,
//! and names the opened folder.
//!
//! What:
//! `impl Controller` methods that turn sweep reports into `Update::Measures` and `Update::Analysis`,
//! and announce the opened folder's display name.
//! Why:
//! the controller owns the queue generation and the cache handle,
//! so stale reports are dropped here.

/// Imports the path types that name tracks and the opened folder.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the shared ownership type that the refresh tests use to share a cache.
#[cfg(test)]
use std::sync::Arc;

/// Imports the cached decision that a measure is derived from.
use truepeak_core::Decision;

/// Imports the update that carries measures to the window.
use crate::command::Update;
/// Imports the controller whose measure handling this module extends.
use crate::controller::Controller;
/// Imports the sweep report whose measures the controller forwards.
use crate::sweep_report::SweepReport;
/// Imports the conversion from page-lookup decisions to paired track measures.
/// What:
///     `measures_from_decisions` turns one page lookup's decision list into path-and-measure pairs.
/// Why:
///     The visible-rows lookup publishes cached peaks without opening any decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { measuresFromDecisions } from "./measure_peek";
/// ```
use crate::measure_peek::measures_from_decisions;
/// Imports the conversion from a cached decision to a track measure.
use crate::track_measure::measure_from_decision;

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

/// Methods of `Controller` for the per-track measures:
/// forwarding sweep reports and refreshing measures when files change.
impl Controller {
    /// What:
    ///     `pub(crate) fn lookup_visible_tracks(&self, indices: &[usize])` looks the visible page rows up as one
    ///     page view and emits their cached measures.
    /// Why:
    ///     A page wider than one read proceeds only through the rows on screen;
    ///     as the list scrolls or the page changes,
    ///     the newly built visible rows come from this page lookup instead of reading folders ahead.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lookupVisibleTracks(indices: number[]): void {
    ///   const paths = indices.map((i) => this.queue.tracks()[i]).filter(Boolean);
    ///   const lookup = this.peaks.lookupPageWithFit(paths);
    ///   const measures = measuresFromDecisions(paths, lookup.decisions);
    ///   if (measures.length > 0) this.emit({ kind: "cachedMeasures", measures });
    /// }
    /// ```
    pub(crate) fn lookup_visible_tracks(
        &self,
        indices: &[usize],
    ) {
        // What:     Map the visible queue indices to their paths, skipping any index that left the queue.
        // Why:      The cache handle takes paths and the UI's indices may race a queue edit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const paths: string[] = [];
        // ```
        let mut paths: Vec<PathBuf> = Vec::with_capacity(indices.len());
        let tracks = self.queue.tracks();
        for index in indices {
            if let Some(path) = tracks.get(*index) {
                paths.push(path.clone());
            }
        }
        if paths.is_empty() {
            return;
        }
        // What:     Look the visible rows up with the page's full-listing clusters.
        // Why:      Narrow pages fill from one page read; wide pages read only the folders those visible rows touch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lookup = this.peaks.lookupPageWithFit(paths);
        // ```
        let lookup = self.peaks.lookup_page_with_fit(&paths);
        // What:     Convert the decisions to measures and publish them as cached metadata.
        // Why:      The rows receive their true peaks without implying a decoder opened the files.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const measures = measuresFromDecisions(paths, lookup.decisions);
        // if (measures.length > 0) this.emit({ kind: "cachedMeasures", measures });
        // ```
        let measures = measures_from_decisions(&paths, &lookup.decisions);
        if !measures.is_empty() {
            self.emit(Update::CachedMeasures(measures));
        }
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
            if result.fingerprint.is_some()
                && self.queue.position_of_path(&result.path).is_some()
                && result.fingerprint == crate::peakcache::fingerprint(&result.path)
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
            }
            SweepReport::RefreshDone {
                id,
                ..
            } => self.finish_refresh(id),
            SweepReport::Unreadable {
                generation,
                files,
            } => {
                if generation != self.analysis_generation {
                    tracing::debug!(
                        generation,
                        current = self.analysis_generation,
                        "dropped unreadable files from a replaced queue"
                    );
                    return;
                }
                self.report_unplayable_once(files);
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
        let mut fresh = Vec::new();
        {
            let mut reported =
                crate::mutex_poison_recovery::lock_recovering_from_poison(&self.reported_unplayable);
            for (file, version) in versions {
                if reported.insert(file.clone(), version) != Some(version) {
                    fresh.push(file);
                }
            }
        }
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
