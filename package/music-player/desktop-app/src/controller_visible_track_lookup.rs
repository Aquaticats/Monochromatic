//! Controller-side visible-row and startable-track lookups against the peak-cache actor.
//!
//! What:
//! The request types and `impl Controller` methods that send the actor the tracks that can start next,
//! ask for the visible page rows' cached measures without waiting,
//! poll that answer on the controller loop,
//! and publish the measures it carries.
//! Why:
//! the thread that pumps audio must never block on the cache actor while the list scrolls,
//! and a newer visible-row request replaces one that was not answered yet.
//! Sweep-report forwarding and the rest of the controller measures live in `controller_measures.rs`.

/// Import owned track paths carried by visible-row requests.
use std::path::PathBuf;
/// Import the receiver and non-blocking error of the one-shot cache answer channel.
use std::sync::mpsc::{
    Receiver,
    TryRecvError,
};

/// Import the update that carries cached measures to the window.
use crate::command::Update;
/// Import the controller whose lookup methods this module extends.
use crate::controller::Controller;
/// Import the conversion from page-lookup decisions to paired track measures.
use crate::measure_peek::{
    measure_from_known_fact,
    measures_from_decisions,
};
/// Import the cache actor's page lookup answer and its store-availability flag.
use crate::peakcache::PageLookup;
/// Import the update's measure shape.
use crate::track_measure::TrackMeasure;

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
///     so the thread that pumps audio never blocks on the cache actor.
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

/// Methods of `Controller` for visible-row and startable-track cache lookups.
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
            current.map(PathBuf::as_path),
            page_anchor.map(PathBuf::as_path),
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
        if self.music_folder_start.library.is_some()
            && self.music_folder_start.folder_writable != Some(false)
        {
            let facts = match self.music_folder_start.known_facts.lock() {
                Ok(guard) => guard,
                Err(_) => return,
            };
            let mut measures: Vec<(PathBuf, TrackMeasure)> = Vec::new();
            for path in &paths {
                if let Some(fact) = facts.get(path) {
                    measures.push((path.clone(), measure_from_known_fact(&fact)));
                }
            }
            if !measures.is_empty() {
                self.emit(Update::CachedMeasures(measures));
            }
            return;
        }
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
        match self
            .peaks
            .request_page_lookup_with_fit(&request.paths, wake)
        {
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
}
