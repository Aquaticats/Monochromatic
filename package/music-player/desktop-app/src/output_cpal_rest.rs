//! A paused cpal stream rests:
//! the callback keeps count of the silent frames it hands to the device,
//! and once half a second of them has left,
//! the engine thread pauses the stream.
//! Play starts it again.
//!
//! Why half a second:
//! the samples handed over before the pause have then left the device's own buffers,
//! so what is still queued is silence and nothing is lost or heard twice.

/// Shared ownership of the silence counter.
use std::sync::Arc;
/// Lock-free counters the callback and the engine thread share.
use std::sync::atomic::{
    AtomicBool,
    AtomicU64,
    Ordering,
};

/// The count of silent frames the callback keeps.
pub(super) struct Silence {
    /// Frames of silence handed over since the last play.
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
    /// Whether the stream was paused.
    resting: AtomicBool,
    /// Whether the device refused to pause,
    /// so it keeps running.
    refused: AtomicBool,
}

/// What a new stream and every look do to the rest.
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
        self.refused.store(false, Ordering::Relaxed);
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

    /// Whether the stream was paused.
    pub(super) fn is_resting(&self) -> bool {
        return self.resting.load(Ordering::Relaxed);
    }

    /// Records whether the stream was paused.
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

    /// Whether the device refused to pause this stream.
    pub(super) fn is_refused(&self) -> bool {
        return self.refused.load(Ordering::Relaxed);
    }

    /// Records that the device refused to pause,
    /// so it keeps running.
    pub(super) fn refuse(&self) {
        self.refused.store(true, Ordering::Relaxed);
    }
}
