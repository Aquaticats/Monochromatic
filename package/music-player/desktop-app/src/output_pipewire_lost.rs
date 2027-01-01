//! How PipeWire says that an output is gone:
//! the connection reports an error when the server goes,
//! a stream changes its state when the server ends it.

/// The flag is shared with the callbacks.
use std::sync::Arc;
/// The flag the engine thread reads.
use std::sync::atomic::{
    AtomicBool,
    AtomicU8,
    Ordering,
};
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

/// How a stream stands.
use monochromatic_sound_engine::Flow;

/// The stream has taken nothing yet.
pub(super) const STARTING: u8 = 0;
/// The stream takes samples.
const FLOWING: u8 = 1;
/// The stream stopped with no error.
const WAITING: u8 = 2;
/// The stream was set inactive by the player while paused;
/// it stands well.
pub(super) const RESTING: u8 = 3;
/// The stream was made active again and has not been seen to play.
const WAKING: u8 = 4;
/// A woken stream took no sample within the allowance,
/// so it has nowhere to play to.
pub(super) const WAKE_FAILED: u8 = 5;

/// Read what `note_state` noted.
pub(super) fn flow_of(flow: &AtomicU8) -> Flow {
    return match flow.load(Ordering::Acquire) {
        FLOWING | RESTING => Flow::Flowing,
        WAITING | WAKE_FAILED => Flow::Waiting,
        _ => Flow::Starting,
    };
}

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
    flow: &AtomicU8,
    worker: &Thread,
    old: &StreamState,
    new: &StreamState,
) {
    tracing::info!(?old, ?new, "PipeWire stream state");
    // A sink that goes with no other there unlinks the stream: it pauses with no error and is linked again
    // by the session manager when there is a sink. Measured with PipeWire and WirePlumber.
    let now_stands = match (old, new) {
        (_, StreamState::Streaming) => Some(FLOWING),
        // A stream the player set inactive pauses too, and that is no missing sink.
        (StreamState::Streaming, StreamState::Paused)
            if !matches!(flow.load(Ordering::Acquire), RESTING | WAKING) =>
        {
            Some(WAITING)
        }
        _ => None,
    };
    if let Some(stands) = now_stands {
        flow.store(stands, Ordering::Release);
        worker.unpark();
    }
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

/// Marks a flowing stream as resting;
/// answers no for a stream that does not flow.
/// `compare_exchange` writes the new value only over the expected one,
/// and `is_ok` says whether it did.
pub(super) fn begin_rest(flow: &AtomicU8) -> bool {
    return flow
        .compare_exchange(FLOWING, RESTING, Ordering::AcqRel, Ordering::Acquire)
        .is_ok();
}

/// Takes the mark back after the server refused.
pub(super) fn rest_refused(flow: &AtomicU8) {
    flow.store(FLOWING, Ordering::Release);
}

/// Marks a stream as woken.
pub(super) fn begin_wake(flow: &AtomicU8) {
    flow.store(WAKING, Ordering::Release);
}

/// Settles a woken stream that no state change has settled.
pub(super) fn end_wake(
    flow: &AtomicU8,
    plays: bool,
) {
    let stands = if plays { FLOWING } else { WAKE_FAILED };
    // The `Result` says whether the value was still `WAKING`; either way there is nothing more to do.
    match flow.compare_exchange(WAKING, stands, Ordering::AcqRel, Ordering::Acquire) {
        Ok(_previous) => {}
        Err(_current) => {}
    }
}
