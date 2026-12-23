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
/// Imports the cache actor's page lookup answer and its store-availability flag.
use crate::peakcache::PageLookup;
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

/// What:
///     `VisibleTrackLookupRequest` names one visible-row lookup:
///     its identifier and the paths the rows asked for.
/// Why:
///     A newer request replaces one that waits.
///     The answer names its tracks by path,
///     so it fills the right rows even when the list changed while it was on its way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type VisibleTrackLookupRequest = { id: number; paths: string[] };
/// ```
pub(crate) struct VisibleTrackLookupRequest {
    /// Monotonic identifier of this request among the visible-row lookups.
    pub(crate) id: u64,
    /// The track paths of the visible rows,
    /// in requested order.
    pub(crate) paths: Vec<PathBuf>,
}

/// What:
///     `PendingVisibleLookup` pairs a request already sent to the cache actor with the channel its answer arrives on.
/// Why:
///     The controller's loop polls that channel without waiting,
///     so the thread that pumps audio never blocks on the
///     cache actor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingVisibleLookup = { request: VisibleTrackLookupRequest; answer: Receiver<PageLookup> };
/// ```
pub(crate) struct PendingVisibleLookup {
    /// The request this answer belongs to.
    pub(crate) request: VisibleTrackLookupRequest,
    /// The receiver of the actor's one-shot page lookup answer.
    pub(crate) answer: Receiver<PageLookup>,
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

/// Methods of `Controller` for the per-track measures:
/// forwarding sweep reports and refreshing measures when files change.
impl Controller {
    /// What:
    ///     `pub(crate) fn tell_startable_tracks(&self)` sends the actor the tracks that can start next in the
    ///     design's fill order without waiting for an answer.
    /// Why:
    ///     The actor keeps those gains at the table's bound and fills them before the rest of the library;
    ///     the controller's thread must not wait for that message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tellStartableTracks(): void {
    ///   const current = this.queue.currentPath();
    ///   const pageAnchor = this.queue.pageScopeAnchorPath();
    ///   this.peaks.setStartableTracks(current, pageAnchor, this.visiblePaths);
    /// }
    /// ```
    pub(crate) fn tell_startable_tracks(&self) {
        // What:     Borrow the current track and one open-page anchor path on this thread.
        // Why:      The message names the page and current track without copying the page's paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const current = this.queue.currentPath();
        // const pageAnchor = this.queue.pageScopeAnchorPath();
        // ```
        let current = self.queue.current_path();
        let page_anchor = self.queue.page_scope_anchor_path();
        // What:     Queue the compact fire-and-forget message with only the visible rows.
        // Why:      No reply channel exists, so a busy cache actor never blocks this thread, and cost follows visible rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.peaks.setStartableTracks(current, pageAnchor, this.visiblePaths);
        // ```
        self.peaks.set_startable_tracks(
            current.map(|path| return path.as_path()),
            page_anchor.map(|path| return path.as_path()),
            &self.visible_paths,
        );
    }

    /// What:
    ///     `pub(crate) fn lookup_visible_tracks(&mut self, indices: &[usize])` asks for the visible page rows' cached
    ///     measures and returns at once;
    ///     the answer arrives through the controller's loop.
    /// Why:
    ///     A page wider than one read proceeds only through the rows on screen;
    ///     the controller's thread also fills the audio ring,
    ///     so it never waits for the cache actor here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lookupVisibleTracks(indices: number[]): void {
    ///   this.visibleLookupGeneration += 1n;
    ///   const paths = indices.map((i) => this.queue.tracks()[i]).filter(Boolean);
    ///   if (paths.length === 0) { this.queuedVisibleLookup = null; return; }
    ///   const request = { id: this.visibleLookupGeneration, tracksGeneration: this.queue.tracksGeneration(), paths };
    ///   if (this.pendingVisibleLookup) { this.queuedVisibleLookup = request; return; }
    ///   this.startVisibleLookup(request);
    /// }
    /// ```
    pub(crate) fn lookup_visible_tracks(
        &mut self,
        indices: &[usize],
    ) {
        // What:     Advance the visible-lookup identifier so any earlier answer becomes stale.
        // Why:      A newer request must win over a lookup still waiting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.visibleLookupGeneration += 1n;
        // const requestId = this.visibleLookupGeneration;
        // ```
        self.visible_lookup_generation = self.visible_lookup_generation.wrapping_add(1);
        let request_id: u64 = self.visible_lookup_generation;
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
            // What:     Drop only the waiting newer request; the in-flight answer now carries an older identifier.
            // Why:      No rows were asked for, and the stale answer must not fill any.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.queuedVisibleLookup = null; return;
            // ```
            self.queued_visible_lookup = None;
            self.visible_paths = Vec::new();
            self.tell_startable_tracks();
            return;
        }
        // What:     Remember the visible rows the player last asked for as its visible search-result group.
        // Why:      The actor fills those gains first, and they are the tracks a person can start next from the screen.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.visiblePaths = paths.slice();
        // ```
        self.visible_paths = paths.clone();
        // What:     Tell the actor the new startable order without waiting.
        // Why:      The visible group changed, so the table refills it first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.tellStartableTracks();
        // ```
        self.tell_startable_tracks();
        // What:     Build the request that names its lookup order and row paths.
        // Why:      The answer is checked against the newest identifier before it fills rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const request = { id: requestId, paths };
        // ```
        let request = VisibleTrackLookupRequest {
            id: request_id,
            paths,
        };
        if self.pending_visible_lookup.is_some() {
            // What:     Keep only the newest request until the in-flight answer arrives.
            // Why:      A burst of scroll requests must not pile up in the cache actor's queue.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.queuedVisibleLookup = request; return;
            // ```
            self.queued_visible_lookup = Some(request);
            return;
        }
        self.start_visible_lookup(request);
    }

    /// What:
    ///     `fn start_visible_lookup(&mut self, request)` sends one lookup to the cache actor without waiting and stores
    ///     the channel its answer will arrive on.
    /// Why:
    ///     The controller's thread returns at once;
    ///     the actor unparks it when the answer lands.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startVisibleLookup(request) {
    ///   const answer = this.peaks.requestPageLookupWithFit(request.paths, currentWorker);
    ///   if (answer) this.pendingVisibleLookup = { request, answer };
    /// }
    /// ```
    fn start_visible_lookup(
        &mut self,
        request: VisibleTrackLookupRequest,
    ) {
        // What:     Give the cache handle this thread's handle so the actor can wake it after replying.
        // Why:      The engine loop parks between work, and the answer must not wait for the fallback timeout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const wake = Worker.current;
        // ```
        let wake = std::thread::current();
        match self.peaks.request_page_lookup_with_fit(&request.paths, wake) {
            Some(answer) => {
                // What:     Keep the request and its answer channel until the loop polls the reply.
                // Why:      Nothing is applied on the calling thread, so a busy actor never blocks it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.pendingVisibleLookup = { request, answer };
                // ```
                self.pending_visible_lookup = Some(PendingVisibleLookup {
                    request,
                    answer,
                });
            }
            None => {
                // What:     Leave the rows unchanged when the cache actor is closed.
                // Why:      A closed actor cannot answer, so no update may be built from an empty reply.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // logger.debug("visible-track lookup skipped because the cache actor is closed");
                // ```
                tracing::debug!("visible-track lookup skipped because the cache actor is closed");
            }
        }
    }

    /// What:
    ///     `pub(crate) fn poll_visible_track_lookup(&mut self) -> bool` takes a landed answer,
    ///     publishes its measures,
    ///     and starts the newest waiting lookup.
    /// Why:
    ///     The engine loop calls this like `poll_pending_peak`,
    ///     so rows fill without the audio thread waiting.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pollVisibleTrackLookup(): boolean {
    ///   if (!this.pendingVisibleLookup) return false;
    ///   const lookup = this.pendingVisibleLookup.answer.tryRead();
    ///   if (lookup.empty) return false;
    ///   if (lookup.closed) { this.pendingVisibleLookup = null; this.queuedVisibleLookup = null; return true; }
    ///   const finished = this.pendingVisibleLookup; this.pendingVisibleLookup = null;
    ///   if (finished.request.id === this.visibleLookupGeneration && finished.request.tracksGeneration === this.queue.tracksGeneration())
    ///     this.applyVisibleLookup(finished.request.paths, lookup.value);
    ///   const next = this.queuedVisibleLookup; this.queuedVisibleLookup = null;
    ///   if (next && next.id === this.visibleLookupGeneration && next.tracksGeneration === this.queue.tracksGeneration()) this.startVisibleLookup(next);
    ///   return true;
    /// }
    /// ```
    pub(crate) fn poll_visible_track_lookup(&mut self) -> bool {
        // What:     Borrow the one in-flight lookup, or stop when there is none.
        // Why:      Polling an absent lookup is no work for the loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pendingVisibleLookup ??= null;
        // if (!this.pendingVisibleLookup) return false;
        // ```
        let Some(pending) = self.pending_visible_lookup.as_ref() else {
            return false;
        };
        // What:     Read the answer without blocking, keeping the lookup pending on an empty channel.
        // Why:      The audio loop must keep running while the cache actor is busy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outcome = pending.answer.tryRead();
        // ```
        let lookup = match pending.answer.try_recv() {
            Ok(lookup) => lookup,
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => {
                // What:     Forget a closed answer channel and any waiting request.
                // Why:      A closed cache leaves the rows as they are.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.pendingVisibleLookup = null; this.queuedVisibleLookup = null; return true;
                // ```
                self.pending_visible_lookup = None;
                self.queued_visible_lookup = None;
                tracing::debug!("visible-track lookup answer channel closed");
                return true;
            }
        };
        // What:     Take the finished lookup out of the pending slot.
        // Why:      Its answer is ready, so the slot may take the next queued request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const finished = this.pendingVisibleLookup; this.pendingVisibleLookup = null;
        // ```
        let Some(finished) = self.pending_visible_lookup.take() else {
            return false;
        };
        // What:     Require the answer to belong to the newest request.
        // Why:      A newer request waits right behind it and covers the rows now on screen. A list that
        //           changed meanwhile is no reason to drop the answer: measures are kept by path, and
        //           the window asks again only when its visible rows change.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const isCurrent = finished.request.id === this.visibleLookupGeneration;
        // ```
        let is_current: bool = finished.request.id == self.visible_lookup_generation;
        if is_current {
            self.apply_visible_lookup(&finished.request.paths, &lookup);
        } else {
            // What:     Log the dropped answer with both identifiers.
            // Why:      A stale answer must leave every row untouched.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // logger.debug({ request: finished.request.id, newest: this.visibleLookupGeneration }, "dropped a stale visible-track lookup answer");
            // ```
            tracing::debug!(
                request = finished.request.id,
                newest = self.visible_lookup_generation,
                "dropped a stale visible-track lookup answer"
            );
        }
        if let Some(next) = self.queued_visible_lookup.take()
            && next.id == self.visible_lookup_generation
        {
            self.start_visible_lookup(next);
        }
        return true;
    }

    /// What:
    ///     `fn apply_visible_lookup(&self, paths, lookup)` turns a current answer into measures and emits the same
    ///     `CachedMeasures` update the synchronous lookup sent.
    /// Why:
    ///     Rows get the cached peaks and lengths without opening a decoder,
    ///     and a locked or closed cache changes nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyVisibleLookup(paths, lookup) {
    ///   if (!lookup.available) return;
    ///   const measures = measuresFromDecisions(paths, lookup.decisions);
    ///   if (measures.length > 0) this.emit({ kind: "cachedMeasures", measures });
    /// }
    /// ```
    fn apply_visible_lookup(
        &self,
        paths: &[PathBuf],
        lookup: &PageLookup,
    ) {
        if !lookup.available {
            // What:     Keep the rows as they are when the store was locked or closed.
            // Why:      An empty locked answer is not a measurement that may replace the row's measure.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // logger.debug("visible-track lookup skipped because the cache is locked or closed"); return;
            // ```
            tracing::debug!("visible-track lookup skipped because the cache is locked or closed");
            return;
        }
        // What:     Convert the decisions to measures in the requested path order.
        // Why:      The rows receive their true peaks without implying a decoder opened the files.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const measures = measuresFromDecisions(paths, lookup.decisions);
        // ```
        let measures = measures_from_decisions(paths, &lookup.decisions);
        if !measures.is_empty() {
            // What:     Publish the measures through the existing cached-metadata update.
            // Why:      The window applies them by path exactly as before.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.emit({ kind: "cachedMeasures", measures });
            // ```
            self.emit(Update::CachedMeasures(measures));
        }
    }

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
