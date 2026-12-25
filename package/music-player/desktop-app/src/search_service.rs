//! Search service:
//! the parts-backed index,
//! a worker thread that answers queries,
//! and the refresh signal.
//!
//! What:
//! `SearchService` appends batches of tracks to a shared `SearchIndexParts` without blocking readers,
//! answers each query on its own worker thread (never on the caller's thread),
//! and re-answers the latest query after every batch so an open Search page updates in place (D111,
//! D112).
//! Why:
//! the window thread must not wait for ranking,
//! and a scan that adds tracks must not make a keystroke wait.
//! The index publishes immutable parts through one atomic snapshot pointer;
//! batch preparation runs before publication;
//! every writer names the generation and track count it expects;
//! and queries are coalesced so a burst of keystrokes costs one ranking.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const search = new SearchService((answer) => render(answer));
//! search.query("cam");           // answered on a worker, delivered to the callback
//! search.appendBatch(paths);     // publish one new part, then re-answer the latest query
//! ```

/// Imports the atomic flag,
/// counters and their ordering that signal the worker threads.
use std::sync::atomic::{
    AtomicBool,
    AtomicU64,
    Ordering,
};
/// Imports the channel module that carries requests to the workers.
use std::sync::mpsc;
/// Imports the shared ownership,
/// lock and poison types that join the service's threads.
use std::sync::{
    Arc,
    Mutex,
    PoisonError,
};
/// Imports the thread module and handle that run and join the workers.
use std::thread::{
    self,
    JoinHandle,
};

use crate::wine_hang_trace::trace;

/// Imports the parts-backed index that the service reads and publishes.
use search_core::search_index_parts::SearchIndexParts;
/// Imports the prepared batch that a feeder hands to the service.
use search_core::search_index_batch::PreparedBatch;
/// Imports the search state that an answer carries.
use search_core::search_results::SearchState;
/// Imports the stream thread's loop,
/// request type and helpers.
use crate::search_stream::{
    FLUSH_PATIENCE,
    StreamRequest,
    append_paths_for,
    append_prepared_batch,
    reset_index,
    stream_loop,
};
/// Imports the worker request and shared state and the worker loop.
use crate::search_worker::{
    Request,
    Shared,
    work,
};

/// Re-exports the worker refresh interval and the answer type that callers of the service use.
pub use crate::search_worker::{
    REFRESH_INTERVAL,
    SearchAnswer,
};

/// What:
///      `pub struct SearchService`.
///  Handle to the shared index and its worker thread.
/// Why:
///       See the module description.
pub struct SearchService {
    /// State shared with the threads.
    shared: Arc<Shared>,
    /// Source of query sequence numbers.
    sequence: AtomicU64,
    /// The worker and the streamer,
    /// joined on drop.
    threads: Mutex<Vec<JoinHandle<()>>>,
}

/// Methods of `SearchService`.
impl SearchService {
    /// What:
    /// `start` spawns the worker;
    /// `deliver` receives every answer on the worker thread.
    /// Why:
    /// the caller decides how an answer reaches the window,
    /// such as posting it to the event loop.
    pub fn start(deliver: impl Fn(SearchAnswer) + Send + 'static) -> SearchService {
        trace("service:start");
        let (requests, receiver) = mpsc::channel::<Request>();
        let (stream, stream_receiver) = mpsc::channel::<StreamRequest>();
        let shared: Arc<Shared> = Arc::new(Shared {
            index: SearchIndexParts::new(0),
            next_generation: AtomicU64::new(0),
            complete: AtomicBool::new(false),
            requests,
            feed_epoch: AtomicU64::new(0),
            stream,
        });
        let worker_shared: Arc<Shared> = Arc::clone(&shared);
        trace("service:before-spawn-worker");
        let worker: JoinHandle<()> =
            thread::spawn(move || {
                trace("worker:closure-start");
                work(worker_shared, receiver, Box::new(deliver));
                trace("worker:closure-after-work");
            });
        trace("service:after-spawn-worker");
        let streamer_shared: Arc<Shared> = Arc::clone(&shared);
        let streamer: JoinHandle<()> =
            thread::spawn(move || {
                trace("stream:closure-start");
                stream_loop(streamer_shared, stream_receiver);
                trace("stream:closure-after-loop");
            });
        trace("service:after-spawn-streamer");
        return SearchService {
            shared,
            sequence: AtomicU64::new(0),
            threads: Mutex::new(vec![worker, streamer]),
        };
    }

    /// What:
    /// `query` queues a query and returns its sequence number.
    /// Why:
    /// the answer arrives later through the callback;
    /// the number lets the receiver drop older answers.
    pub fn query(
        &self,
        text: &str,
    ) -> u64 {
        trace("service:query:before");
        let sequence: u64 = self.sequence.fetch_add(1, Ordering::AcqRel) + 1;
        let _sent = self
            .shared
            .requests
            .send(Request::Query(sequence, text.to_string()));
        trace("service:query:after");
        return sequence;
    }

    /// What:
    /// `search_now` ranks a query on the caller's thread.
    /// Why:
    /// tests and benchmarks need an answer without a worker round trip.
    #[must_use]
    pub fn search_now(
        &self,
        text: &str,
    ) -> SearchState {
        return self.shared.index.search(text);
    }

    /// What:
    /// `begin_feed` starts a new library feed and returns its number.
    /// Why:
    /// a feeder compares the number with `feed_is_current` between batches,
    /// so a newer feed cancels an older one.
    pub fn begin_feed(&self) -> u64 {
        return self.shared.feed_epoch.fetch_add(1, Ordering::AcqRel) + 1;
    }

    /// What:
    /// `feed_is_current` tells whether feed `epoch` is still the newest.
    /// Why:
    /// see `begin_feed`.
    #[must_use]
    pub fn feed_is_current(
        &self,
        epoch: u64,
    ) -> bool {
        return self.shared.feed_epoch.load(Ordering::Acquire) == epoch;
    }

    /// What:
    /// `install` replaces the library with one built on the side under a new generation
    /// and marks it complete.
    /// Why:
    /// a rescan builds the new library while the old one keeps answering,
    /// then publishes its finished parts in one snapshot swap,
    /// so results never vanish
    /// and reappear.
    /// A publication that another writer preceded is retried under a newer generation.
    pub fn install(
        &self,
        fresh: SearchIndexParts,
    ) -> u64 {
        loop {
            // Take the next library number for the installed library.
            let generation: u64 = self.shared.take_next_generation();
            if self.shared.index.replace_library_from_parts(generation, &fresh) {
                // The complete library is live,
                // so the scan is complete.
                self.shared.complete.store(true, Ordering::Release);
                self.shared.signal_grew();
                return generation;
            }
            // Another writer published since the installation read its snapshot,
            // so try again under a newer library number.
            tracing::debug!(
                generation,
                "library installation was refused because another writer published first; retrying"
            );
        }
    }

    /// What:
    /// `generation` is the number of the current library.
    /// Why:
    /// a feeder compares it to stop appending to a library that was replaced.
    #[must_use]
    pub fn generation(&self) -> u64 {
        return self.shared.index.generation();
    }

    /// What:
    /// `track_count` is the number of tracks in the index.
    /// Why:
    /// tests and status text read it.
    #[must_use]
    pub fn track_count(&self) -> usize {
        return self.shared.index.track_count();
    }

    /// What:
    /// `heap_bytes` estimates the index memory.
    /// Why:
    /// the scale tests report the cost per million tracks.
    #[must_use]
    pub fn heap_bytes(&self) -> usize {
        return self.shared.index.heap_bytes();
    }

    /// What:
    /// `reset` starts a new library:
    /// an empty parts snapshot and a new generation.
    /// Why:
    /// a rescan that is not a pure append invalidates every position,
    /// so the old snapshot is replaced.
    /// The expected track and path byte counts are accepted for callers;
    /// a parts library allocates each part from its prepared batch and reserves nothing up front.
    pub fn reset(
        &self,
        _expected_tracks: usize,
        _expected_path_bytes: usize,
    ) -> u64 {
        return reset_index(&self.shared);
    }

    /// What:
    /// `append_for` adds tracks to library `generation`;
    /// it does nothing when that library was replaced.
    /// Why:
    /// a feeder thread may outlive the library it was feeding,
    /// and its late batch must not land in the new one.
    pub fn append_for<S: AsRef<str>>(
        &self,
        generation: u64,
        display_paths: &[S],
    ) -> bool {
        return append_paths_for(&self.shared, generation, display_paths);
    }

    /// What:
    /// `append_prepared` adds an already prepared batch to library `generation`.
    /// Why:
    /// the feeder prepares batches on several threads and pushes them here in order.
    pub(crate) fn append_prepared(
        &self,
        generation: u64,
        batch: PreparedBatch,
    ) -> bool {
        return append_prepared_batch(&self.shared, generation, batch);
    }

    /// What:
    /// `append_batch` adds tracks to the current library.
    /// Why:
    /// a scan that owns the library calls it once per batch.
    pub fn append_batch<S: AsRef<str>>(
        &self,
        display_paths: &[S],
    ) {
        let generation: u64 = self.generation();
        self.append_for(generation, display_paths);
    }

    /// What:
    /// `stream_batch` hands a batch found by the folder walk to the stream thread,
    /// placed by its first position.
    /// Why:
    /// D111:
    /// tracks become searchable while the walk still runs.
    /// Only the move of the names happens on the caller's thread,
    /// which is the walk's.
    /// A batch that starts at position zero begins a new library and cancels any feed still running;
    /// a batch that does not continue the index is ignored by the stream thread.
    pub fn stream_batch(
        &self,
        first_index: usize,
        names: Vec<String>,
    ) {
        let _sent = self
            .shared
            .stream
            .send(StreamRequest::Batch(first_index, names));
    }

    /// What:
    /// `stream_flush` waits until the stream thread has appended every batch handed to it so far.
    /// Why:
    /// the final queue is compared with the streamed index only after the index has caught up.
    pub fn stream_flush(&self) {
        let (done, answered) = mpsc::channel::<()>();
        if self.shared.stream.send(StreamRequest::Flush(done)).is_ok() {
            let _waited = answered.recv_timeout(FLUSH_PATIENCE);
        }
    }

    /// What:
    /// `adopt_streamed` tells whether the index already holds exactly `names`,
    /// and if so marks it complete.
    /// Why:
    /// when the walk ends the queue arrives as one list;
    /// if the streamed index equals it,
    /// there is nothing to rebuild.
    /// Every path is compared,
    /// so any different name or order refuses adoption.
    pub fn adopt_streamed(
        &self,
        names: &[String],
    ) -> bool {
        self.stream_flush();
        if names.is_empty() {
            return false;
        }
        let Some(generation) = self.shared.index.matching_paths_generation(names) else {
            return false;
        };
        self.finish(generation);
        return true;
    }

    /// What:
    /// `finish` marks the scan of library `generation` as complete and signals a refresh.
    /// Why:
    /// only a complete scan can support the statement that nothing matches (D69).
    pub fn finish(
        &self,
        generation: u64,
    ) {
        if self.generation() == generation {
            self.shared.complete.store(true, Ordering::Release);
            self.shared.signal_grew();
        }
    }
}

/// Method of `SearchService` that stops its threads.
impl SearchService {
    /// What:
    /// `shutdown` stops the worker and the streamer and waits for both;
    /// a second call does nothing.
    /// Why:
    /// the window thread keeps the last handle in a `thread_local!`.
    /// On Windows that value is dropped while the process is already ending,
    /// after the other threads were killed,
    /// and joining a killed thread panics inside the
    /// thread-local destructor (`threads should not terminate unexpectedly`,
    /// then an abort with exit code 0xC0000409).
    /// `main` calls this while every thread is still alive.
    pub fn shutdown(&self) {
        trace("service:shutdown:before-stop");
        let _worker_stop = self.shared.requests.send(Request::Stop);
        let _streamer_stop = self.shared.stream.send(StreamRequest::Stop);
        trace("service:shutdown:before-lock");
        let running: Vec<JoinHandle<()>> =
            std::mem::take(&mut *self.threads.lock().unwrap_or_else(PoisonError::into_inner));
        trace("service:shutdown:after-lock");
        for (index, handle) in running.into_iter().enumerate() {
            eprintln!("[trace] joining handle {index} id={:?}", handle.thread().id());
            trace("service:shutdown:before-join");
            let _joined = handle.join();
            trace("service:shutdown:after-join");
        }
        trace("service:shutdown:done");
    }
}

/// Teardown of `SearchService`.
impl Drop for SearchService {
    /// What:
    /// `drop` calls `shutdown`,
    /// which stops the worker and the streamer and waits for both.
    /// Why:
    /// none of the threads may outlive the callback target.
    fn drop(&mut self) {
        trace("service:drop");
        self.shutdown();
    }
}

/// Service and feeder tests in `search_service_tests.rs`,
///  pulled in at this point.
#[cfg(test)]
#[path = "search_service_tests.rs"]
mod tests;
