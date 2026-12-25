//! Search worker threads:
//! the query worker and what the service shares with its writers.
//!
//! What:
//! `Shared` holds the parts-backed index,
//! the library number counter and the queues;
//! `work` answers the newest query and re-answers it after appends.
//! Why:
//! see `search_service.rs`;
//! this file is the thread side of that service,
//! split out to keep each file short.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! worker.onmessage = (m) => m.kind === "query" ? answer(m) : scheduleRefresh();
//! ```

/// Imports the atomic flag,
/// counter and ordering that signal the worker.
use std::sync::atomic::{
    AtomicBool,
    AtomicU64,
    Ordering,
};
/// Imports the channel ends and errors through which the worker takes requests.
use std::sync::mpsc::{
    Receiver,
    RecvTimeoutError,
    Sender,
};
/// Imports the shared ownership type that shares the state with the service handle and threads.
use std::sync::Arc;
/// Imports the duration and instant types that schedule refreshes.
use std::time::{
    Duration,
    Instant,
};

/// Imports the parts-backed index that the workers query.
use search_core::search_index_parts::SearchIndexParts;
/// Imports the search state that an answer carries.
use search_core::search_results::SearchState;
use crate::wine_hang_trace::trace;

/// What:
///      `pub const REFRESH_INTERVAL: Duration`.
///  The fewest time between two refresh answers.
/// Why:
///       A scan appends many batches per second;
/// re-answering after each one would only repaint the same rows.
pub const REFRESH_INTERVAL: Duration = Duration::from_millis(120);

/// What:
///      `pub struct SearchAnswer`.
///  One answer delivered to the window.
/// Why:
///       The window needs the sequence to drop answers to an older query,
/// the refresh flag to choose between replacing the list and updating it in place,
/// and the completeness flag because a partial scan cannot establish "no match" (D69).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchAnswer {
    /// Sequence number `query` returned for the query this answers.
    pub sequence: u64,
    /// The query text.
    pub query: String,
    /// The ranked state.
    pub state: SearchState,
    /// How many tracks the index held when it answered.
    pub known_tracks: usize,
    /// Whether the scan that feeds the index has finished.
    pub complete: bool,
    /// True when this re-answers the same query because tracks were appended.
    pub refresh: bool,
}

/// What:
///      `enum Request`.
///  Messages to the worker.
/// Why:
///       Queries,
/// refresh signals and stop all arrive on one queue so the worker can coalesce them.
pub(crate) enum Request {
    /// A new query with its sequence number.
    Query(
        /// Sequence number of the query.
        u64,
        /// The text that was typed.
        String,
    ),
    /// Tracks were appended or the scan finished.
    Refresh,
    /// Stop the worker.
    Stop,
}

/// What:
///      `struct Shared`.
///  State shared by the service handle,
/// the worker and feeder threads.
/// Why:
///       Everything that crosses threads is here,
/// behind `Arc`;
/// the index publishes immutable snapshots through its own atomic pointer.
pub(crate) struct Shared {
    /// The parts-backed index;
    /// a writer publishes a new snapshot and a search loads one.
    pub(crate) index: SearchIndexParts,
    /// The last library number handed out;
    /// each reset and installation takes the next number.
    pub(crate) next_generation: AtomicU64,
    /// Whether the scan feeding the index has finished.
    pub(crate) complete: AtomicBool,
    /// Queue to the worker.
    pub(crate) requests: Sender<Request>,
    /// Number of the newest library feed;
    /// an older feeder stops when it sees a larger number.
    pub(crate) feed_epoch: AtomicU64,
    /// Queue to the stream thread.
    pub(crate) stream: Sender<crate::search_stream::StreamRequest>,
}

/// Methods of `Shared`.
impl Shared {
    /// What:
    /// `take_next_generation` returns the next library number.
    /// Why:
    /// every reset and installation publishes its library under a number larger than every earlier one.
    pub(crate) fn take_next_generation(&self) -> u64 {
        return self.next_generation.fetch_add(1, Ordering::AcqRel) + 1;
    }

    /// What:
    /// `signal_grew` tells the worker to re-answer the current query.
    /// Why:
    /// the worker reacts to every append,
    /// reset and finish.
    pub(crate) fn signal_grew(&self) {
        let _refresh = self.requests.send(Request::Refresh);
    }
}

/// What:
///      `fn answer_for(shared: &Shared, sequence: u64, query: &str, refresh: bool) -> SearchAnswer`.
///  Ranks one query on one snapshot and reads the snapshot's track count.
/// Why:
///       The worker calls it for new queries and for refreshes;
/// a writer that publishes during the ranking makes the answer retry so the rows and `known_tracks` agree.
fn answer_for(
    shared: &Shared,
    sequence: u64,
    query: &str,
    refresh: bool,
) -> SearchAnswer {
    let index: &SearchIndexParts = &shared.index;
    loop {
        // Read one snapshot's library number and track count before the search.
        let (generation_before, tracks_before): (u64, usize) =
            index.generation_and_track_count();
        // Answer the query from one loaded snapshot.
        let state: SearchState = index.search(query);
        // Read both facts again to tell whether a writer published during the search.
        let (generation_after, tracks_after): (u64, usize) =
            index.generation_and_track_count();
        if generation_before == generation_after && tracks_before == tracks_after {
            // Return the answer with the track count of the snapshot the rows came from.
            return SearchAnswer {
                sequence,
                query: query.to_string(),
                state,
                known_tracks: tracks_before,
                complete: shared.complete.load(Ordering::Acquire),
                refresh,
            };
        }
    }
}

/// What:
///      `fn work(shared: Arc<Shared>, requests: Receiver<Request>, deliver: Box<dyn Fn(SearchAnswer) + Send>)`.
///  The query worker:
/// coalesces requests,
/// answers the latest query,
/// and throttles refreshes.
/// Why:
///       Search must run off the window thread,
/// and only the newest query matters.
pub(crate) fn work(
    shared: Arc<Shared>,
    requests: Receiver<Request>,
    deliver: Box<dyn Fn(SearchAnswer) + Send>,
) {
    trace("worker:start");
    eprintln!("[trace] worker thread id={:?}", std::thread::current().id());
    let mut current: Option<(u64, String)> = None;
    let mut refresh_due: Option<Instant> = None;
    let mut last_answer: Instant = Instant::now();
    loop {
        let wait: Duration = match refresh_due {
            Some(due) => due.saturating_duration_since(Instant::now()),
            None => Duration::from_secs(3600),
        };
        let mut inbox: Vec<Request> = Vec::new();
        trace("worker:before-recv");
        let received = requests.recv_timeout(wait);
        trace("worker:after-recv");
        match received {
            Ok(first) => {
                inbox.push(first);
                inbox.extend(requests.try_iter());
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {
                trace("worker:disconnected");
                return;
            }
        }
        let mut new_query: Option<(u64, String)> = None;
        for request in inbox {
            match request {
                Request::Query(sequence, text) => new_query = Some((sequence, text)),
                Request::Refresh => {
                    refresh_due.get_or_insert(last_answer + REFRESH_INTERVAL);
                }
                Request::Stop => {
                    trace("worker:stop");
                    return;
                }
            }
        }
        if let Some((sequence, text)) = new_query {
            tracing::debug!(sequence, query = %text, "search worker answers a new query");
            let computing: Instant = Instant::now();
            trace("worker:before-answer");
            let answer: SearchAnswer = answer_for(&shared, sequence, &text, false);
            trace("worker:after-answer");
            tracing::debug!(
                sequence,
                compute_ms = computing.elapsed().as_millis(),
                "search answer computed; delivering it"
            );
            deliver(answer);
            trace("worker:after-deliver");
            last_answer = Instant::now();
            current = Some((sequence, text));
            refresh_due = None;
        } else if matches!(refresh_due, Some(due) if Instant::now() >= due) {
            refresh_due = None;
            if let Some((sequence, text)) = &current {
                tracing::debug!(sequence, "search worker refreshes the current query");
                let computing: Instant = Instant::now();
                trace("worker:before-refresh-answer");
                let answer: SearchAnswer = answer_for(&shared, *sequence, text, true);
                trace("worker:after-refresh-answer");
                tracing::debug!(
                    sequence,
                    compute_ms = computing.elapsed().as_millis(),
                    "refresh answer computed; delivering it"
                );
                deliver(answer);
                trace("worker:after-refresh-deliver");
                last_answer = Instant::now();
            }
        }
    }
}
