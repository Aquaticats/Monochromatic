//! A paused stream rests:
//! once its callback has handed over half a second of nothing but silence,
//! the engine thread sets the stream inactive,
//! so the server stops calling and a mixer shows it as paused.
//! Play makes it active again.
//!
//! Why half a second:
//! every sample handed over before the pause has then left the stream's own buffers
//! (one buffer holds at least `FILL_FRAMES_FLOOR` frames,
//! a graph cycle at most 8192),
//! so what is still queued is silence and nothing is lost or heard twice.

/// Shared numbers the realtime callback and the engine thread write without a lock.
use std::sync::atomic::{
    AtomicBool,
    AtomicU64,
    Ordering,
};
/// Shared ownership of the silence counter.
use std::sync::Arc;
/// When a resting stream was woken.
use std::time::{
    Duration,
    Instant,
};

/// The stream's states as the binding tells them.
use pipewire::stream::StreamState;

/// The output whose stream rests.
use super::Output;
/// The notes on how a stream stands.
use super::lost_reports;

/// How long a woken stream may take to play before it counts as having nowhere to play to:
/// a suspended device has to start first.
const WAKE_ALLOWANCE: Duration = Duration::from_secs(3);

/// Whether a stream woken at `since` still has time to start.
fn may_still_start(since: Instant) -> bool {
    return since.elapsed() < WAKE_ALLOWANCE;
}

/// The count of silent frames the callback keeps.
pub(super) struct Silence {
    /// Frames of silence handed over since the last play;
    /// `Arc<AtomicU64>` is one number both threads see.
    frames: Arc<AtomicU64>,
    /// The count at which the stream may rest:
    /// half a second of this stream's rate.
    enough: u64,
}

/// The callback's side.
impl Silence {
    /// Notes one buffer;
    /// answers yes once,
    /// when the silence becomes long enough,
    /// so the callback wakes the engine thread for it.
    pub(super) fn note(&self, playing: bool, frames: u64) -> bool {
        if playing {
            self.frames.store(0, Ordering::Relaxed);
            return false;
        }
        // `fetch_add` adds and returns the count from before.
        let before = self.frames.fetch_add(frames, Ordering::Relaxed);
        return before < self.enough && before + frames >= self.enough;
    }
}

/// What the engine thread knows about the present stream's rest.
#[derive(Default)]
pub(super) struct Rest {
    /// The callback's count.
    silent: Arc<AtomicU64>,
    /// The count that is enough for the present stream.
    enough: AtomicU64,
    /// Whether the stream was set inactive.
    resting: AtomicBool,
    /// When it was woken,
    /// until it is seen to play;
    /// `Mutex<Option<Instant>>` is a lockable "moment or nothing".
    woken: std::sync::Mutex<Option<Instant>>,
}

/// What a new stream does to the rest.
impl Rest {
    /// Starts over for a new stream of `rate` frames a second,
    /// and gives its callback's counter.
    pub(super) fn begin(&self, rate: u32) -> Silence {
        let enough = u64::from(rate / 2);
        self.silent.store(0, Ordering::Relaxed);
        self.enough.store(enough, Ordering::Relaxed);
        self.resting.store(false, Ordering::Relaxed);
        return Silence { frames: Arc::clone(&self.silent), enough };
    }
}

/// The engine thread's side.
impl Output {
    /// Sets the stream inactive when it is paused,
    /// plays nothing but silence for long enough and stands well.
    /// Also judges a woken stream that does not play.
    pub(super) fn rest_stream_when_quiet(&self) {
        // `let Some(..) = .. else` leaves when there is no stream yet.
        let Some(stream) = self.stream.as_ref() else {
            return;
        };
        self.judge_the_woken_stream(stream);
        let quiet = self.rest.silent.load(Ordering::Relaxed) >= self.rest.enough.load(Ordering::Relaxed);
        if !quiet || self.playing.load(Ordering::Relaxed) || self.rest.resting.load(Ordering::Relaxed) {
            return;
        }
        // The lock keeps PipeWire's loop thread still, so its state notes cannot fall between these lines.
        let _guard = self.thread_loop.lock();
        // Only a stream that plays rests: one that never began or lost its sink keeps what it says.
        if !lost_reports::begin_rest(&self.flow) {
            return;
        }
        // `Err(error)` is the failure variant; the stream then stays active as it was.
        if let Err(error) = stream.set_active(false) {
            tracing::warn!(error = %error, "the paused sound stream did not rest");
            lost_reports::rest_refused(&self.flow);
            return;
        }
        tracing::info!("the paused sound stream rests");
        self.rest.resting.store(true, Ordering::Relaxed);
    }

    /// Makes a resting stream active again.
    pub(super) fn wake_stream(&self) {
        self.rest.silent.store(0, Ordering::Relaxed);
        // `swap` writes `false` and returns what stood there before.
        if !self.rest.resting.swap(false, Ordering::Relaxed) {
            return;
        }
        let Some(stream) = self.stream.as_ref() else {
            return;
        };
        let _guard = self.thread_loop.lock();
        lost_reports::begin_wake(&self.flow);
        // `if let Ok(..)` reads the slot unless another thread panicked while holding it.
        if let Ok(mut woken) = self.rest.woken.lock() {
            *woken = Some(Instant::now());
        }
        if let Err(error) = stream.set_active(true) {
            tracing::warn!(error = %error, "the sound stream did not wake; the output is given up");
            self.lost.store(true, Ordering::Release);
        }
    }

    /// A woken stream that the server has nowhere to link to reports no change at all,
    /// so after `WAKE_ALLOWANCE` its state is asked for.
    fn judge_the_woken_stream(&self, stream: &pipewire::stream::StreamRc) {
        let Ok(mut woken) = self.rest.woken.lock() else {
            return;
        };
        // `is_none_or` answers yes for an empty slot: nothing to judge, or not yet.
        if woken.is_none_or(may_still_start) {
            return;
        }
        *woken = None;
        let _guard = self.thread_loop.lock();
        let plays = matches!(stream.state(), StreamState::Streaming);
        lost_reports::end_wake(&self.flow, plays);
    }
}
