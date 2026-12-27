//! Cancels one File details facts read and ends its running FFmpeg child at once.

/// Import the shared pointer type.
use std::sync::Arc;
/// Import the lock that guards the running child's process number.
use std::sync::Mutex;
/// Import the poison recovery used for a lock whose holder panicked.
use std::sync::PoisonError;
/// Import the atomic flag and its orderings.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

/// The cancellation flag and running child of one facts read.
#[derive(Clone, Default)]
pub struct FactsStop {
    /// Set once the dialog closed or another read replaced this one.
    cancelled: Arc<AtomicBool>,
    /// The process number of the running FFmpeg child,
    /// while one runs.
    child: Arc<Mutex<Option<u32>>>,
}

/// Cancelling and child tracking of one facts read.
impl FactsStop {
    /// A stop that has not been asked to end anything yet.
    pub fn new() -> Self {
        return Self::default();
    }

    /// Ends the read and kills its running child unless it already ended.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        let child = self.child.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(pid) = *child {
            end_process(pid);
        }
    }

    /// Whether the dialog closed or another read replaced this one.
    pub fn is_cancelled(&self) -> bool {
        return self.cancelled.load(Ordering::SeqCst);
    }

    /// Records the running child and ends it at once when already cancelled.
    pub(crate) fn child_started(
        &self,
        pid: u32,
    ) {
        let mut child = self.child.lock().unwrap_or_else(PoisonError::into_inner);
        *child = Some(pid);
        if self.is_cancelled() {
            end_process(pid);
        }
    }

    /// Forgets a child that was ended and reaped.
    pub(crate) fn child_ended(
        &self,
        pid: u32,
    ) {
        let mut child = self.child.lock().unwrap_or_else(PoisonError::into_inner);
        if *child == Some(pid) {
            *child = None;
        }
    }
}

/// Kills one child process of this read on systems with Unix signals.
fn end_process(pid: u32) {
    #[cfg(unix)]
    {
        let Ok(signal_pid) = i32::try_from(pid) else {
            return;
        };
        // SAFETY: signal_pid names a child this read spawned, and SIGKILL holds no memory.
        unsafe {
            libc::kill(signal_pid, libc::SIGKILL);
        }
    }
    #[cfg(not(unix))]
    {
        let _ = pid;
    }
}
