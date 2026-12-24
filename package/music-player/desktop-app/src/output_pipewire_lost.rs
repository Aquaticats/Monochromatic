//! How PipeWire says that an output is gone:
//! the connection reports an error when the server goes,
//! a stream changes its state when the server ends it.

/// The flag the engine thread reads.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// The flag is shared with the callbacks.
use std::sync::Arc;
/// The handle that wakes the engine's thread.
use std::thread::Thread;

/// The PipeWire bindings.
use pipewire as pw;
/// The connection.
use pw::core::CoreRc;
/// The states of a stream.
use pw::stream::StreamState;

/// The output whose handles may change threads together.
use super::Output;

/// Raise the flag and wake the engine's thread when the connection itself fails.
pub(super) fn watch_connection(
    core: &CoreRc,
    lost: Arc<AtomicBool>,
    worker: Thread,
) -> pw::core::Listener {
    return core
        .add_listener_local()
        .error(move |id, _seq, res, message| {
            tracing::warn!(id, res, message, "PipeWire reported an error");
            // Object 0 is the connection; errors of other objects arrive as stream states.
            if id == 0 {
                lost.store(true, Ordering::Release);
                worker.unpark();
            }
        })
        .register();
}

/// Raise the flag and wake the engine's thread when the stream is ended.
pub(super) fn note_state(
    lost: &AtomicBool,
    worker: &Thread,
    old: &StreamState,
    new: &StreamState,
) {
    tracing::info!(?old, ?new, "PipeWire stream state");
    if matches!(new, StreamState::Error(_) | StreamState::Unconnected) {
        lost.store(true, Ordering::Release);
        worker.unpark();
    }
}

/// What:
///     `unsafe impl Send` promises the compiler that a whole `Output` may move to another thread.
///     The PipeWire handles count their owners without atomics,
///     so the compiler cannot see it.
/// Why:
///     An output is opened on a helper thread,
///     handed to the engine thread and closed on a helper thread.
///     Every owner of each counted handle is a field of this one struct or lives inside it
///     (the stream holds the connection,
///     the connection holds the context),
///     so they all move together and are never counted from two threads at once.
///     Calls that race the loop's own thread take the loop's lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // nothing: a value is handed to another worker whole
/// ```
unsafe impl Send for Output {}
