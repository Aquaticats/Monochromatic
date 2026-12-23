//! The owner-thread benchmark that answers whole-index searches over a message channel.

/// Import the harness shared imports and types from the crate root.
use super::*;

/// Commands the benchmark sends to the owner thread that holds the whole index.
pub(crate) enum OwnerCommand {
    /// Runs one query and replies with its compute time and resulting search state.
    Search {
        /// Query text the owner thread passes to the index search.
        query: String,
        /// Channel the owner thread sends the compute duration and search state on.
        reply: mpsc::Sender<(Duration, SearchState)>,
    },
    /// Stops the owner loop after it returns the index it owns.
    Stop,
}

/// Spawns the owner thread,
/// waits for its readiness signal and returns its command sender.
pub(crate) fn start_owner(
    index: SearchIndex,
    ready: mpsc::Sender<()>,
) -> (mpsc::Sender<OwnerCommand>, thread::JoinHandle<SearchIndex>) {
    let (sender, receiver) = mpsc::channel::<OwnerCommand>();
    let handle = thread::spawn(move || {
        let mut index = index;
        let _ = ready.send(());
        while let Ok(command) = receiver.recv() {
            match command {
                OwnerCommand::Search { query, reply } => {
                    let compute_started = Instant::now();
                    let state = index.search(&query);
                    let compute = compute_started.elapsed();
                    let _ = reply.send((compute, state));
                }
                OwnerCommand::Stop => break,
            }
        }
        return index;
    });
    return (sender, handle);
}

/// Sends one query to the owner thread and returns the round trip,
/// compute time and state.
pub(crate) fn owner_search(
    sender: &mpsc::Sender<OwnerCommand>,
    query: &str,
) -> (Duration, Duration, SearchState) {
    let started = Instant::now();
    let (reply_sender, reply_receiver) = mpsc::channel::<(Duration, SearchState)>();
    sender
        .send(OwnerCommand::Search {
            query: query.to_string(),
            reply: reply_sender,
        })
        .expect("owner receives search");
    let (compute, state) = reply_receiver.recv().expect("owner replies");
    return (started.elapsed(), compute, state);
}

/// Sends the stop command to the owner thread and joins it to recover the index.
pub(crate) fn stop_owner(
    sender: mpsc::Sender<OwnerCommand>,
    handle: thread::JoinHandle<SearchIndex>,
) -> SearchIndex {
    sender.send(OwnerCommand::Stop).expect("owner stops");
    return handle.join().expect("owner joins");
}
