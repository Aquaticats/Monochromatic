//! A paused PipeWire stream rests:
//! once its callback has handed over half a second of nothing but silence,
//! the engine thread sets the stream inactive,
//! so the server stops calling it and a mixer shows it as corked.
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
/// Shared ownership of the silence counter and the wake moment.
use std::sync::{
    Arc,
    Mutex,
};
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

/// Whether a woken stream at `since` still has time to start.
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
    pub(super) fn note(
        &self,
        playing: bool,
        frames: u64,
    ) -> bool {
        if playing {
            self.frames.store(0, Ordering::Relaxed);
            return false;
        }
        // `fetch_add` adds and returns the count from before.
        let before = self.frames.fetch_add(frames, Ordering::Relaxed);
        return before < self.enough && before.saturating_add(frames) >= self.enough;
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
    woken: Mutex<Option<Instant>>,
}

/// What a new stream does to the rest.
impl Rest {
    /// Starts over for a new stream of `rate` frames a second,
    /// and gives its callback's counter.
    /// `playing` says whether the stream is opened active.
    pub(super) fn begin(
        &self,
        rate: u32,
        playing: bool,
    ) -> Silence {
        let enough = u64::from(rate / 2);
        self.silent.store(0, Ordering::Relaxed);
        self.enough.store(enough, Ordering::Relaxed);
        self.resting.store(!playing, Ordering::Relaxed);
        *crate::mutex_poison_recovery::lock_recovering_from_poison(&self.woken) = None;
        return Silence {
            frames: Arc::clone(&self.silent),
            enough,
        };
    }

    /// Clears the silence counted so far.
    pub(super) fn reset_silence(&self) {
        self.silent.store(0, Ordering::Relaxed);
    }

    /// Whether the silence counted is enough to rest.
    pub(super) fn quiet_enough(&self) -> bool {
        return self.silent.load(Ordering::Relaxed) >= self.enough.load(Ordering::Relaxed);
    }

    /// Whether the stream was set inactive.
    pub(super) fn is_resting(&self) -> bool {
        return self.resting.load(Ordering::Relaxed);
    }

    /// Records whether the stream was set inactive.
    pub(super) fn mark_resting(
        &self,
        resting: bool,
    ) {
        self.resting.store(resting, Ordering::Relaxed);
    }

    /// Writes `false` and answers whether the stream was resting before.
    pub(super) fn take_resting(&self) -> bool {
        return self.resting.swap(false, Ordering::Relaxed);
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
        if !self.rest.quiet_enough()
            || self.playing.load(Ordering::Relaxed)
            || self.rest.is_resting()
        {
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
        self.rest.mark_resting(true);
    }

    /// Makes a resting stream active again.
    pub(super) fn wake_stream(&self) {
        self.rest.reset_silence();
        // `swap` writes `false` and returns what stood there before.
        if !self.rest.take_resting() {
            return;
        }
        let Some(stream) = self.stream.as_ref() else {
            return;
        };
        let _guard = self.thread_loop.lock();
        lost_reports::begin_wake(&self.flow);
        *crate::mutex_poison_recovery::lock_recovering_from_poison(&self.rest.woken) =
            Some(Instant::now());
        if let Err(error) = stream.set_active(true) {
            tracing::warn!(error = %error, "the sound stream did not wake; the output is given up");
            self.lost.store(true, Ordering::Release);
            self.worker.unpark();
            self.rest.mark_resting(true);
        }
    }

    /// A woken stream that the server has nowhere to link to reports no change at all,
    /// so after `WAKE_ALLOWANCE` its state is asked for.
    fn judge_the_woken_stream(
        &self,
        stream: &pipewire::stream::StreamRc,
    ) {
        let mut woken = crate::mutex_poison_recovery::lock_recovering_from_poison(&self.rest.woken);
        // `is_none_or` answers yes for an empty slot: nothing to judge, or not yet.
        if woken.is_none_or(may_still_start) {
            return;
        }
        *woken = None;
        drop(woken);
        let _guard = self.thread_loop.lock();
        let plays = matches!(stream.state(), StreamState::Streaming);
        lost_reports::end_wake(&self.flow, plays);
    }
}

/// Playing and pausing of the output itself.
impl super::Output {
    /// What:
    ///      `pub fn set_playing(&self, on: bool)`.
    ///  Flip the shared pause/play flag.
    ///           Takes `&self` (read-only borrow) because writing an atomic does NOT need exclusive access;
    ///  the cell handles concurrent writes.
    /// Why:
    ///       The engine calls this on pause/play so the realtime callback can react immediately.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setPlaying(on: boolean): void { Atomics.store(playingFlag, 0, on ? 1 : 0); }
    /// ```
    pub fn set_playing(
        &self,
        on: bool,
    ) {
        // What:     `self.playing.store(on, Ordering::Relaxed);`. The atomic WRITE: store
        //           `on` into the shared flag. `Relaxed` matches the loose ordering used by
        //           the callback's `.load` (a lone flag needs no stronger guarantee).
        // Why:      Make the new state visible to the audio thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.store(playingFlag, 0, on ? 1 : 0);
        // ```
        self.playing.store(on, Ordering::Relaxed);
        // The flag is raised before the stream wakes, so its first callback already plays.
        if on {
            self.wake_stream();
        }
    }

    /// Lets a paused stream rest;
    /// asked at every engine look.
    pub fn rest_when_quiet(&self) {
        self.rest_stream_when_quiet();
    }
}
