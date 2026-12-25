//! Feeding a whole library into the Search service in batches,
//! off the caller's thread.
//!
//! What:
//! `feed_library` splits a list of display paths into batches and gives them to the service on a background thread.
//! An empty index is filled in place,
//! so results appear while the list is still being consumed;
//! an index that already holds a library is replaced by one built on the side,
//! so the open page never loses its results.
//! Why:
//! the engine reports a rescanned library as one list,
//! and normalizing a million names takes seconds.
//! D111 asks
//! that Search work meanwhile:
//! the first case makes tracks searchable from the first batch,
//! the second keeps answering from the old library until the new one is complete.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! feedLibrary(service, names, 10_000, 0); // returns at once; batches arrive on a worker
//! ```

/// Imports the ordered map that keeps prepared batches in order until they can be handed on.
use std::collections::BTreeMap;
/// Imports the shared ownership type that shares the names with the preparer threads.
use std::sync::Arc;
/// Imports the atomic flag,
/// the counter and their ordering that coordinate the preparer threads.
use std::sync::atomic::{
    AtomicBool,
    AtomicUsize,
    Ordering,
};
/// Imports the channel module that carries prepared batches back to the feeding thread.
use std::sync::mpsc;
/// Imports the thread module that runs the preparers.
use std::thread;
/// Imports the duration type of the pause between batches,
/// which tests lengthen to imitate a slow scan.
use std::time::Duration;

/// Imports the parts-backed index that receives the batches.
use search_core::search_index_parts::SearchIndexParts;
/// Imports the prepared batch and the function that prepares it.
use search_core::search_index_batch::{
    PreparedBatch,
    prepare_batch,
};
/// Imports the service that owns the index and the stream thread.
use crate::search_service::SearchService;
use crate::wine_hang_trace::trace;

/// What:
///      `const MAX_PREPARERS: usize = 4`.
///  The most threads that prepare batches at once.
/// Why:
///       Preparation is the only work that grows with the text,
/// and it parallelizes by batch;
/// four threads cut a
///  million-name feed to about a quarter of the time while leaving cores for the window and for playback.
const MAX_PREPARERS: usize = 4;

/// What:
/// `BatchSink` receives the prepared batches of a feed,
/// in library order.
/// Why:
/// the feed that fills the index in place and the feed that builds a fresh index take each batch differently,
/// and a trait with named implementations carries their state without closures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface BatchSink { accept(number: number, prepared: PreparedBatch): boolean }
/// ```
pub(crate) trait BatchSink {
    /// What:
    /// `accept` takes one prepared batch and says whether the feed goes on.
    /// Why:
    /// a cancelled feed answers `false`,
    /// which stops the preparation.
    fn accept(
        &mut self,
        number: usize,
        prepared: PreparedBatch,
    ) -> bool;
}

/// A callable of the same shape is a sink too,
/// so a test can pass one.
impl<F: FnMut(usize, PreparedBatch) -> bool> BatchSink for F {
    /// What:
    /// `accept` calls the callable.
    /// Why:
    /// it lets a plain callable stand in for a sink.
    fn accept(
        &mut self,
        number: usize,
        prepared: PreparedBatch,
    ) -> bool {
        return self(number, prepared);
    }
}

/// What:
/// `InPlaceFeed` is the sink that appends each batch to the index the service already holds.
/// Why:
/// the feed that refills the live index keeps the generation it started under,
/// and stops when a newer feed starts or the service refuses a batch;
/// a batch refused because another writer appended first is prepared again from its names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class InPlaceFeed implements BatchSink { finished = true; accept(number, prepared) { ... } }
/// ```
struct InPlaceFeed<'service> {
    /// The service whose index is appended to.
    service: &'service SearchService,
    /// The names of the whole library this feed appends.
    names: &'service [String],
    /// The batch size the feed splits `names` into.
    batch: usize,
    /// The number of this feed,
    /// which a newer feed replaces.
    epoch: u64,
    /// The generation of the index when this feed started.
    generation: u64,
    /// The pause after each batch.
    pause: Duration,
    /// Whether every batch was appended.
    finished: bool,
}

/// The in-place feed takes batches into the live index.
impl BatchSink for InPlaceFeed<'_> {
    /// What:
    /// `accept` appends one batch unless the feed was cancelled or refused.
    /// Why:
    /// a newer feed must win,
    /// and a refused batch ends this one.
    fn accept(
        &mut self,
        number: usize,
        prepared: PreparedBatch,
    ) -> bool {
        if !self.service.feed_is_current(self.epoch) {
            tracing::info!(epoch = self.epoch, "library feed cancelled by a newer one");
            self.finished = false;
            return false;
        }
        if !self.service.append_prepared(self.generation, prepared) {
            // A replaced library ends the feed;
            // a track count that another writer changed lets the batch be prepared again and retried.
            if self.service.generation() != self.generation {
                self.finished = false;
                return false;
            }
            let chunk: usize = self.batch.max(1);
            let start: usize = number * chunk;
            let end: usize = (start + chunk).min(self.names.len());
            if !self.service.append_for(self.generation, &self.names[start..end]) {
                self.finished = false;
                return false;
            }
        }
        if !self.pause.is_zero() {
            thread::sleep(self.pause);
        }
        return true;
    }
}

/// What:
/// `SideFeed` is the sink that appends each batch to a fresh library built beside the live one.
/// Why:
/// the live index keeps answering queries while the new one is built,
/// and replaces it only when the feed finished and is still current.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SideFeed implements BatchSink { fresh: SearchIndexParts; finished = true; accept(number, prepared) { ... } }
/// ```
struct SideFeed<'service> {
    /// The service that installs the finished library.
    service: &'service SearchService,
    /// The number of this feed,
    /// which a newer feed replaces.
    epoch: u64,
    /// The parts-backed library under construction.
    fresh: SearchIndexParts,
    /// The pause after each batch.
    pause: Duration,
    /// Whether every batch was appended.
    finished: bool,
}

/// The side feed takes batches into the fresh index.
impl BatchSink for SideFeed<'_> {
    /// What:
    /// `accept` appends one batch to the fresh index unless the feed was cancelled.
    /// Why:
    /// a newer feed must win.
    fn accept(
        &mut self,
        _number: usize,
        prepared: PreparedBatch,
    ) -> bool {
        if !self.service.feed_is_current(self.epoch) {
            tracing::info!(epoch = self.epoch, "library feed cancelled by a newer one");
            self.finished = false;
            return false;
        }
        // The side library has one writer,
        // so its next part is expected at the track count it already holds.
        let expected_tracks: usize = self.fresh.track_count();
        let accepted: bool = self
            .fresh
            .append(SIDE_GENERATION, expected_tracks, prepared);
        assert!(
            accepted,
            "the side library accepts the batch it expects at track {expected_tracks}"
        );
        if !self.pause.is_zero() {
            thread::sleep(self.pause);
        }
        return true;
    }
}

/// What:
///      `fn prepare_in_order(names: &[String], batch: usize, sink: impl FnMut(usize, PreparedBatch) -> bool)`.
///  Prepares batches on several threads and hands them to `sink` in library order.
/// Why:
///       The index must receive batches in order,
/// because a track's position is its place in the list,
/// but preparing them can happen in any order.
/// `sink` returns false to stop early,
/// which also stops the preparers.
pub(crate) fn prepare_in_order(
    names: &[String],
    batch: usize,
    sink: &mut impl BatchSink,
) {
    trace("prepare:enter");
    let chunks: Vec<&[String]> = names.chunks(batch.max(1)).collect();
    let available: usize = match thread::available_parallelism() {
        Ok(count) => count.get(),
        Err(_error) => 1,
    };
    let workers: usize = available.min(MAX_PREPARERS);
    if workers <= 1 || chunks.len() <= 1 {
        trace("prepare:sequential");
        for (number, chunk) in chunks.iter().enumerate() {
            trace("prepare:before-accept");
            if !sink.accept(number, prepare_batch(chunk)) {
                trace("prepare:accept-stopped");
                return;
            }
            trace("prepare:after-accept");
        }
        trace("prepare:done");
        return;
    }
    let next_chunk: AtomicUsize = AtomicUsize::new(0);
    let halted: AtomicBool = AtomicBool::new(false);
    #[cfg_attr(
        dylint_lib = "monochromatic_lint_closure",
        expect(
            avoidable_closure,
            reason = "std::thread::scope takes only a callable bounded by the scope, and the scoped spawn takes only a callable that borrows the counters and the work list; no named function can carry them and no loop can start the threads"
        )
    )]
    trace("prepare:scoped");
    thread::scope(|scope| {
        let (outbox, receiver) = mpsc::sync_channel::<(usize, PreparedBatch)>(workers * 2);
        for _ in 0..workers {
            let worker_outbox = outbox.clone();
            let (claim, halt, work_list) = (&next_chunk, &halted, &chunks);
            scope.spawn(move || {
                trace("prepare:worker-start");
                loop {
                    let number: usize = claim.fetch_add(1, Ordering::AcqRel);
                    if number >= work_list.len() || halt.load(Ordering::Acquire) {
                        trace("prepare:worker-done");
                        return;
                    }
                    if worker_outbox
                        .send((number, prepare_batch(work_list[number])))
                        .is_err()
                    {
                        trace("prepare:worker-send-failed");
                        return;
                    }
                }
            });
        }
        drop(outbox);
        let mut waiting: BTreeMap<usize, PreparedBatch> = BTreeMap::new();
        let mut expected: usize = 0;
        trace("prepare:before-recv");
        for (number, prepared) in receiver.iter() {
            trace("prepare:after-recv");
            waiting.insert(number, prepared);
            while let Some(ready) = waiting.remove(&expected) {
                trace("prepare:before-accept");
                if !sink.accept(expected, ready) {
                    halted.store(true, Ordering::Release);
                    trace("prepare:accept-stopped");
                    return;
                }
                trace("prepare:after-accept");
                expected += 1;
            }
            trace("prepare:before-recv");
        }
        trace("prepare:recv-ended");
    });
    trace("prepare:scope-joined");
}

/// What:
///      `pub const FEED_BATCH: usize = 10_000`.
///  How many tracks one batch holds.
/// Why:
///       A batch of ten thousand prepares in about thirty milliseconds and is published in about a millisecond,
/// so no publication or preparation step is long enough to notice.
pub const FEED_BATCH: usize = 10_000;

/// What:
/// The generation of a library built on the side before it is installed.
/// Why:
/// the side library's snapshot is replaced by the service's new generation when it is installed.
const SIDE_GENERATION: u64 = 0;

/// What:
///      `pub fn feed_library(service: &Arc<SearchService>, names: Arc<Vec<String>>, batch: usize, pause: Duration)`.
///  Starts a feed and returns at once;
/// a newer feed cancels this one.
/// Why:
///       See the module description.
/// `pause` sleeps between batches;
/// production passes zero and tests pass a delay to imitate a slow scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function feedLibrary(service: SearchService, names: string[], batch: number, pauseMs: number): void { /* thread */ }
/// ```
pub fn feed_library(
    service: &Arc<SearchService>,
    names: Arc<Vec<String>>,
    batch: usize,
    pause: Duration,
) {
    trace("feed:enter");
    let epoch: u64 = service.begin_feed();
    let worker: Arc<SearchService> = Arc::clone(service);
    tracing::info!(tracks = names.len(), epoch, "library feed started");
    let _detached = thread::spawn(move || {
        trace("feed:thread-start");
        trace("feed:before-adopt");
        let adopted = worker.adopt_streamed(&names);
        trace("feed:after-adopt");
        if adopted {
            tracing::info!(
                tracks = names.len(),
                epoch,
                "the streamed index already holds this library"
            );
            trace("feed:thread-done");
            return;
        }
        if worker.track_count() == 0 {
            trace("feed:before-in-place");
            feed_in_place(&worker, &names, epoch, batch, pause);
            trace("feed:after-in-place");
        } else {
            trace("feed:before-side");
            feed_on_the_side(&worker, &names, epoch, batch, pause);
            trace("feed:after-side");
        }
        trace("feed:thread-done");
    });
    trace("feed:returned");
}

/// What:
/// `feed_in_place` fills the live index batch by batch.
/// Why:
/// the index is empty,
/// so every track added is a track that was not searchable before.
fn feed_in_place<'a>(
    service: &'a SearchService,
    names: &'a [String],
    epoch: u64,
    batch: usize,
    pause: Duration,
) {
    // A parts library reserves nothing up front,
    // so no path byte count is needed for the reset.
    let generation: u64 = service.reset(names.len(), 0);
    let mut feed = InPlaceFeed {
        service,
        names,
        batch,
        epoch,
        generation,
        pause,
        finished: true,
    };
    prepare_in_order(names, batch, &mut feed);
    if feed.finished {
        service.finish(generation);
        tracing::info!(
            tracks = names.len(),
            epoch,
            "library feed finished in place"
        );
    }
}

/// What:
/// `feed_on_the_side` builds a second index and swaps it in when complete.
/// Why:
/// the live index still answers for the previous library,
/// and replacing it at the end avoids a flash of empty results during a rescan.
fn feed_on_the_side(
    service: &SearchService,
    names: &[String],
    epoch: u64,
    batch: usize,
    pause: Duration,
) {
    let fresh: SearchIndexParts = SearchIndexParts::new(SIDE_GENERATION);
    let mut feed = SideFeed {
        service,
        epoch,
        fresh,
        pause,
        finished: true,
    };
    prepare_in_order(names, batch, &mut feed);
    if feed.finished && service.feed_is_current(epoch) {
        let _generation: u64 = service.install(feed.fresh);
        tracing::info!(
            tracks = names.len(),
            epoch,
            "library feed installed from the side"
        );
    }
}
