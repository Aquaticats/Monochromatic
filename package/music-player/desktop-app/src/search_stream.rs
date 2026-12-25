//! The stream thread:
//! takes the batches the folder walk reports and appends them to the Search index.
//!
//! What:
//! `stream_loop` receives `(first_index, names)` from the engine thread over a channel,
//! prepares each batch and pushes it,
//! in order,
//! on its own thread.
//! `reset_index` and `append_prepared_batch` are the two operations on the
//! shared parts-backed index that this thread and the service handle both use.
//! Why:
//! D111 makes tracks searchable while the walk runs,
//! but the walk is on the engine thread,
//! and preparing a batch costs milliseconds.
//! The engine thread must only hand the names over,
//! so the walk,
//! and the first rows of the library that wait for it,
//! are not slowed by the feed.
//! Each writer names the generation and track count it expects,
//! and a writer that another publication preceded re-reads and retries.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! streamWorker.onmessage = ({ firstIndex, names }) => index.append(prepare(names)); // off the walk's thread
//! ```

/// Imports the atomic ordering that publishes the stream's progress.
use std::sync::atomic::Ordering;
/// Imports the channel ends through which the stream thread takes requests and answers flushes.
use std::sync::mpsc::{
    Receiver,
    Sender,
};
/// Imports the shared ownership type that shares the service state with the stream thread.
use std::sync::Arc;
/// Imports the duration type that bounds each wait for a flush.
use std::time::Duration;

/// Imports the prepared batch and the function that prepares it.
use search_core::search_index_batch::{
    PreparedBatch,
    prepare_batch,
};
/// Imports the shared state and the writer helpers that the stream thread uses.
use crate::search_worker::Shared;
use crate::wine_hang_trace::trace;

/// What:
///      `pub(crate) const FLUSH_PATIENCE: Duration`.
///  How long `flush` waits for the stream thread to catch up.
/// Why:
///       A flush must not hang the window if the thread is gone.
pub(crate) const FLUSH_PATIENCE: Duration = Duration::from_secs(120);

/// What:
///      `pub(crate) enum StreamRequest`.
///  Messages to the stream thread.
/// Why:
///       Batches arrive in walk order;
/// a flush answers once everything sent before it has been appended.
pub(crate) enum StreamRequest {
    /// A batch with the queue position of its first name.
    Batch(
        /// Queue position of the first name.
        usize,
        /// The names of the batch.
        Vec<String>,
    ),
    /// Answer on the sender once every earlier batch is appended.
    Flush(
        /// Where to send the answer.
        Sender<()>,
    ),
    /// Stop the thread.
    Stop,
}

/// What:
///      `pub(crate) fn reset_index(shared: &Shared) -> u64`.
///  Publishes an empty library of a new generation and marks the library incomplete.
/// Why:
///       A library that cannot be expressed as an append starts over;
/// a publication that another writer preceded is retried under a newer generation.
pub(crate) fn reset_index(shared: &Shared) -> u64 {
    loop {
        // Take the next library number for this reset.
        let generation: u64 = shared.take_next_generation();
        if shared.index.clear(generation) {
            // The empty library is live,
            // so the scan is no longer complete.
            shared.complete.store(false, Ordering::Release);
            shared.signal_grew();
            return generation;
        }
        // Another writer published since the clear read its snapshot,
        // so try again with a newer library number.
        tracing::debug!(
            generation,
            "library reset was refused because another writer published first; retrying"
        );
    }
}

/// What:
///      `pub(crate) fn append_prepared_batch(shared: &Shared, generation: u64, batch: PreparedBatch) -> bool`.
///  Appends a prepared batch to library `generation`,
/// or refuses when that library was replaced or another writer appended first.
/// Why:
///       A feeder may outlive its library,
/// and its late batch must not land in the new one;
/// the index refuses a track count that changed since the writer read it.
pub(crate) fn append_prepared_batch(
    shared: &Shared,
    generation: u64,
    batch: PreparedBatch,
) -> bool {
    // Read one snapshot's generation and track count to name what this append expects.
    let (current_generation, expected_tracks): (u64, usize) =
        shared.index.generation_and_track_count();
    if current_generation != generation {
        return false;
    }
    if shared.index.append(generation, expected_tracks, batch) {
        shared.signal_grew();
        return true;
    }
    // Another writer published first,
    // and the prepared batch was consumed by the refused attempt.
    tracing::debug!(
        generation,
        expected_tracks,
        "prepared append was refused because another writer published first"
    );
    return false;
}

/// What:
///      `pub(crate) fn append_paths_for<S: AsRef<str>>(shared: &Shared, generation: u64, paths: &[S]) -> bool`.
///  Prepares and appends `paths` to library `generation`,
/// retrying when another writer appended first.
/// Why:
///       A caller that has the names can prepare the batch again after a lost race,
/// so a concurrent append does not lose its tracks.
pub(crate) fn append_paths_for<S: AsRef<str>>(
    shared: &Shared,
    generation: u64,
    paths: &[S],
) -> bool {
    loop {
        // Read one snapshot's generation and track count to name what this append expects.
        let (current_generation, expected_tracks): (u64, usize) =
            shared.index.generation_and_track_count();
        if current_generation != generation {
            return false;
        }
        // Prepare the batch outside the snapshot publication.
        let batch: PreparedBatch = prepare_batch(paths);
        if shared.index.append(generation, expected_tracks, batch) {
            shared.signal_grew();
            return true;
        }
        // Another writer published first,
        // so re-read the library and retry unless its generation was replaced.
        tracing::debug!(
            generation,
            expected_tracks,
            "path append was refused because another writer published first; retrying"
        );
    }
}

/// What:
///      `fn apply_batch(shared: &Shared, first_index: usize, names: &[String])`.
///  Appends one streamed batch,
/// starting a new library when it begins at position zero.
/// Why:
///       A batch that does not continue the index would put names at positions that are not queue positions,
/// so it is ignored and logged.
fn apply_batch(
    shared: &Shared,
    first_index: usize,
    names: &[String],
) {
    // A batch at position zero starts a new library and cancels older feeds.
    let expected_generation: u64 = if first_index == 0 {
        let _cancelled = shared.feed_epoch.fetch_add(1, Ordering::AcqRel);
        let generation: u64 = reset_index(shared);
        tracing::info!(
            batch = names.len(),
            generation,
            "scan stream: the first batch is being appended"
        );
        generation
    } else {
        shared.index.generation()
    };
    loop {
        // Read one snapshot's generation and track count to name what this append expects.
        let (generation, known): (u64, usize) =
            shared.index.generation_and_track_count();
        if generation != expected_generation {
            tracing::warn!(
                generation,
                expected_generation,
                first_index,
                "ignored a scan batch from a library that was replaced"
            );
            return;
        }
        if known != first_index {
            tracing::warn!(
                known,
                first_index,
                "ignored a scan batch that does not continue the index"
            );
            return;
        }
        // Prepare the batch outside the snapshot and publish it at the expected count.
        let prepared: PreparedBatch = prepare_batch(names);
        if shared.index.append(expected_generation, first_index, prepared) {
            shared.signal_grew();
            return;
        }
        // Another writer published first;
        // re-read the library to see whether this batch still continues it.
    }
}

/// What:
///      `pub(crate) fn stream_loop(shared: Arc<Shared>, inbox: Receiver<StreamRequest>)`.
///  The stream thread's loop.
/// Why:
///       See the module description.
pub(crate) fn stream_loop(
    shared: Arc<Shared>,
    inbox: Receiver<StreamRequest>,
) {
    trace("stream:loop-start");
    loop {
        trace("stream:before-recv");
        let received = inbox.recv();
        trace("stream:after-recv");
        let Ok(request) = received else {
            trace("stream:recv-ended");
            return;
        };
        match request {
            StreamRequest::Batch(first_index, names) => apply_batch(&shared, first_index, &names),
            StreamRequest::Flush(done) => {
                let _answered = done.send(());
            }
            StreamRequest::Stop => {
                trace("stream:stop");
                return;
            }
        }
    }
}
