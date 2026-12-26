//! The one wait for a drive that holds the engine thread,
//! and how a newer command ends it without marking the song broken.
//!
//! What:
//! `DriveWait` remembers what the engine thread is waiting for,
//! wakes that wait when a command that changes what is heard arrives,
//! and reports a wait that lasts longer than `SILENCE_WORTH_TELLING`.
//! Why:
//! Opening a song stays on the engine's own thread,
//! yet another song,
//! Next,
//! Pause,
//! a song opened from outside or Quit must win at once.

/// Import the held file whose wait is ended.
use monochromatic_file_read_ahead::HeldFile;
/// Import the channel that carries one answer back to the waiting engine thread.
use std::sync::mpsc::{
    self,
    TryRecvError,
};
/// Import the sharing,
/// locking and signaling types.
use std::sync::{
    Arc,
    Condvar,
    Mutex,
    PoisonError,
};
/// Import the thread of a background answer.
use std::thread;
/// Import the clock.
use std::time::Instant;

/// Reporting and the given-up error.
#[path = "drive_wait_noticing.rs"]
mod noticing;
/// The watchdog and the commands that end a wait.
#[path = "drive_wait_watching.rs"]
mod watching;
pub(crate) use self::noticing::{
    UpdateDelivery,
    callback_and_delivery,
    is_wait_ended,
    wait_ended_error,
};

/// Identifies one wait so an old finish cannot clear a newer wait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WaitTicket(u64);

/// What a registered wait is asking the drive.
enum WaitKind {
    /// Opening a song;
    /// the held file is attached once it exists.
    Preparing(Option<HeldFile>),
    /// Seeking in a song that is already playing;
    /// the held file may be attached later.
    Seeking(Option<HeldFile>),
}

/// What one wait knows.
struct Active {
    /// Which wait this is.
    ticket: WaitTicket,
    /// The path shown in a notice.
    path: std::path::PathBuf,
    /// What the drive is asked.
    kind: WaitKind,
    /// When the wait began.
    started: Instant,
    /// Set once the wait is given up.
    cancelled: bool,
    /// Set once the window has been told of the silence.
    told: bool,
}

/// What the wait shares between the engine,
/// senders and watchdog.
struct State {
    /// The next ticket number.
    next_ticket: u64,
    /// The one wait in progress.
    active: Option<Active>,
    /// Whether the watchdog thread was started.
    watchdog_started: bool,
    /// Set when the owning `DriveWait` is dropped.
    stopping: bool,
}

/// The record and its signal.
struct Inner {
    /// The record behind its lock.
    state: Mutex<State>,
    /// Signaled when a wait changes or an answer arrives.
    bell: Condvar,
}

/// The engine's register of a drive wait.
pub(crate) struct DriveWait {
    /// The shared record.
    inner: Arc<Inner>,
    /// Where a notice of silence goes.
    notices: Option<Arc<dyn UpdateDelivery>>,
}

/// Ending a wait when the `DriveWait` is no longer held.
impl Drop for DriveWait {
    /// Stop the watchdog.
    fn drop(&mut self) {
        let mut state = self
            .inner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        state.stopping = true;
        self.inner.bell.notify_all();
    }
}

/// Waiting on the drive from the engine thread.
impl DriveWait {
    /// Make a register that reports to `notices` when there is one.
    pub(crate) fn new(notices: Option<Arc<dyn UpdateDelivery>>) -> DriveWait {
        return DriveWait {
            inner: Arc::new(Inner {
                state: Mutex::new(State {
                    next_ticket: 0,
                    active: None,
                    watchdog_started: false,
                    stopping: false,
                }),
                bell: Condvar::new(),
            }),
            notices,
        };
    }

    /// Register an opening of `path` and give its ticket.
    pub(crate) fn begin_opening(
        &self,
        path: &std::path::Path,
    ) -> WaitTicket {
        return self.begin(path, WaitKind::Preparing(None));
    }

    /// Attach the held file of the opening `ticket`;
    /// false when a newer wish already ended it.
    pub(crate) fn attach_opening(
        &self,
        ticket: WaitTicket,
        held: &HeldFile,
    ) -> bool {
        let state = self
            .inner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let mut state = state;
        let matched: bool = match state.active.as_mut() {
            Some(active) if active.ticket == ticket => match &mut active.kind {
                WaitKind::Preparing(slot) if !active.cancelled => {
                    *slot = Some(held.clone());
                    true
                }
                _ => false,
            },
            _ => false,
        };
        drop(state);
        if !matched {
            held.let_go();
        }
        return matched;
    }

    /// Register a seek in `path` and give its ticket.
    pub(crate) fn begin_seeking(
        &self,
        path: &std::path::Path,
    ) -> WaitTicket {
        return self.begin(path, WaitKind::Seeking(None));
    }

    /// Attach the held file of the seek `ticket`;
    /// false when a newer wish already ended it.
    pub(crate) fn attach_seeking(
        &self,
        ticket: WaitTicket,
        held: &HeldFile,
    ) -> bool {
        let mut state = self
            .inner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let matched: bool = match state.active.as_mut() {
            Some(active) if active.ticket == ticket => match &mut active.kind {
                WaitKind::Seeking(slot) if !active.cancelled => {
                    *slot = Some(held.clone());
                    true
                }
                _ => false,
            },
            _ => false,
        };
        drop(state);
        self.inner.bell.notify_all();
        return matched;
    }

    /// End the wait `ticket`;
    /// answers whether a newer wish had cancelled it.
    pub(crate) fn finish(
        &self,
        ticket: WaitTicket,
    ) -> bool {
        let mut state = self
            .inner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let Some(active) = state.active.as_ref() else {
            return false;
        };
        if active.ticket != ticket {
            return false;
        }
        let cancelled = active.cancelled;
        let active = state.active.take();
        drop(state);
        if let Some(Active {
            kind: WaitKind::Seeking(Some(held)),
            ..
        }) = active
        {
            held.let_readers_wait_again();
        }
        self.inner.bell.notify_all();
        return cancelled;
    }

    /// End the active wait,
    /// if any,
    /// without reporting the song broken.
    pub(crate) fn cancel(&self) -> bool {
        let mut state = self
            .inner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let Some(active) = state.active.as_mut() else {
            return false;
        };
        if active.cancelled {
            return false;
        }
        active.cancelled = true;
        let action: Option<(HeldFile, bool)> = match &active.kind {
            WaitKind::Preparing(Some(held)) => Some((held.clone(), false)),
            WaitKind::Seeking(Some(held)) => Some((held.clone(), true)),
            WaitKind::Preparing(None) | WaitKind::Seeking(None) => None,
        };
        drop(state);
        if let Some((held, seeking)) = action {
            if seeking {
                held.interrupt_waiting_readers();
            } else {
                held.let_go();
            }
        }
        self.inner.bell.notify_all();
        return true;
    }

    /// Whether `ticket` is still the active wait and was not cancelled.
    pub(crate) fn still_wanted(
        &self,
        ticket: WaitTicket,
    ) -> bool {
        let state = self
            .inner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let Some(active) = state.active.as_ref() else {
            return false;
        };
        return active.ticket == ticket && !active.cancelled;
    }

    /// Run `work` on a background thread and wait for its answer unless `ticket` is cancelled.
    /// `None` means the wait was ended or no thread could answer.
    pub(crate) fn drive_call<T: Send + 'static>(
        &self,
        ticket: WaitTicket,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> Option<T> {
        if !self.still_wanted(ticket) {
            return None;
        }
        let (answers_out, answers) = mpsc::channel::<T>();
        let inner_for_worker = Arc::clone(&self.inner);
        let spawned = thread::Builder::new()
            .name("drive-answer".to_owned())
            .spawn(move || {
                let answer = work();
                let _ = answers_out.send(answer);
                let _guard = inner_for_worker
                    .state
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner);
                inner_for_worker.bell.notify_all();
            });
        if let Err(error) = spawned {
            tracing::warn!(%error, "no thread to ask the drive");
            return None;
        }
        let mut state = self
            .inner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        loop {
            match answers.try_recv() {
                Ok(answer) => return Some(answer),
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => return None,
            }
            let wanted: bool = match state.active.as_ref() {
                Some(active) => active.ticket == ticket && !active.cancelled,
                None => false,
            };
            if !wanted {
                return None;
            }
            state = self
                .inner
                .bell
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// Put one wait in place and start the watchdog when it has somewhere to report.
    fn begin(
        &self,
        path: &std::path::Path,
        kind: WaitKind,
    ) -> WaitTicket {
        let mut state = self
            .inner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        state.next_ticket = state.next_ticket.wrapping_add(1);
        let ticket = WaitTicket(state.next_ticket);
        state.active = Some(Active {
            ticket,
            path: path.to_path_buf(),
            kind,
            started: Instant::now(),
            cancelled: false,
            told: false,
        });
        let start_watchdog: bool = self.notices.is_some() && !state.watchdog_started;
        if start_watchdog {
            state.watchdog_started = true;
        }
        drop(state);
        self.inner.bell.notify_all();
        if start_watchdog {
            self.start_watchdog();
        }
        return ticket;
    }

    /// Start the watchdog thread that tells the window about a wait that lasts.
    fn start_watchdog(&self) {
        watching::start(self);
    }
}

/// Tests of this module.
#[cfg(test)]
#[path = "drive_wait_tests.rs"]
mod tests;
