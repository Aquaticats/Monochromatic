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
/// Import the sharing,
/// locking and signaling types.
use std::sync::{
    Arc,
    Condvar,
    Mutex,
    PoisonError,
};
/// Import the clock.
use std::time::Instant;

/// Waiting for an answer on a thread of its own.
#[path = "drive_wait_answers.rs"]
mod answers;
/// Counting sent commands and taking them.
#[path = "drive_wait_commands.rs"]
mod commands;
/// Reporting and the given-up error.
#[path = "drive_wait_noticing.rs"]
mod noticing;
/// The watchdog and the commands that end a wait.
#[path = "drive_wait_watching.rs"]
mod watching;
/// What:
///     `UpdateDelivery` is the trait that delivers one `Update` to the window;
///     `callback_and_delivery` splits a controller callback into that delivery and an
///     equivalent boxed callback;
///     `is_wait_ended` tells a wait-ended `PlayerError` from others;
///     `wait_ended_error` builds that `PlayerError`.
/// Why:
///     The engine and controller reach these through the `drive_wait` module to report a long
///     wait and to treat a wait ended by a newer command as a normal interruption.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { UpdateDelivery, callbackAndDelivery, isWaitEnded, waitEndedError } from './drive_wait_noticing';
/// ```
pub(crate) use self::noticing::{
    UpdateDelivery,
    callback_and_delivery,
    is_wait_ended,
    wait_ended_error,
};
/// What:
///     `CommandEnds` is the enum that says whether a command leaves a wait,
///     ends an opening or
///     ends a seek;
///     `what_a_command_ends` is the table that answers it for one `Command`.
/// Why:
///     Senders ask before queueing a command so they end or count the running wait,
///     and the
///     worker asks when taking a command so the count goes down again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { CommandEnds, whatACommandEnds } from './drive_wait_watching';
/// ```
pub(crate) use self::watching::{
    CommandEnds,
    what_a_command_ends,
};

/// Identifies one wait so an old finish cannot clear a newer wait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WaitTicket(
    /// What:
    ///     `u64` is the unsigned 64-bit whole number that numbers this ticket;
    ///     siblings `u32` would wrap after about four billion waits and `i64` would waste a
    ///     sign bit.
    /// Why:
    ///     `State::next_ticket` counts up for every wait,
    ///     and the number must not repeat while
    ///     an old finish could still be compared with a newer wait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // type WaitTicket = number; // opaque counter
    /// ```
    u64,
);

/// What a registered wait is asking the drive.
enum WaitKind {
    /// Opening a song;
    /// the held file is attached once it exists.
    Preparing(
        /// What:
        ///     `Option<HeldFile>` is either the held file whose read is paused for this opening
        ///     or `None` when the file is not attached yet.
        ///     `HeldFile` keeps the open file and lets a wait be interrupted;
        ///     sibling `Result<HeldFile, Error>` would carry a failure reason this wait does not
        ///     report.
        /// Why:
        ///     Opening attaches the held file once it exists,
        ///     and ending the wait must know
        ///     which file to let go or interrupt.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // HeldFile | undefined
        /// ```
        Option<HeldFile>,
    ),
    /// Seeking in a song that is already playing;
    /// the held file may be attached later.
    Seeking(
        /// What:
        ///     `Option<HeldFile>` is either the held file of the song already playing whose seek
        ///     is waiting on the drive,
        ///     or `None` when no file is attached yet.
        ///     `HeldFile` owns the open file and lets readers be interrupted;
        ///     sibling `Result<HeldFile, Error>` would need an error value this wait does not
        ///     produce.
        /// Why:
        ///     A seek in a playing song must interrupt its waiting readers when a newer command
        ///     changes what is heard,
        ///     and only the attached file can be interrupted.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // HeldFile | undefined
        /// ```
        Option<HeldFile>,
    ),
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
    /// Commands that end an opening were sent and not yet taken by the engine.
    newer_wishes: u32,
    /// Whether the watchdog thread was started.
    watchdog_started: bool,
    /// Set when the owning `DriveWait` is dropped.
    stopping: bool,
}

/// Ending the active wait,
/// if one runs.
impl State {
    /// Mark the active wait cancelled and tell what must be woken outside the lock.
    fn end_active(&mut self) -> Option<(HeldFile, bool)> {
        let active = self.active.as_mut()?;
        if active.cancelled {
            return None;
        }
        active.cancelled = true;
        return match &active.kind {
            WaitKind::Preparing(Some(held)) => Some((held.clone(), false)),
            WaitKind::Seeking(Some(held)) => Some((held.clone(), true)),
            WaitKind::Preparing(None) | WaitKind::Seeking(None) => None,
        };
    }
}

/// Wake what ended wait `action` names.
pub(super) fn wake_ended(action: Option<(HeldFile, bool)>) {
    let Some((held, seeking)) = action else {
        return;
    };
    if seeking {
        held.interrupt_waiting_readers();
    } else {
        held.let_go();
    }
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
                    newer_wishes: 0,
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
        let mut state = self
            .inner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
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
        let taken = state.active.take();
        drop(state);
        if let Some(Active {
            kind: WaitKind::Seeking(Some(held)),
            ..
        }) = taken
        {
            held.let_readers_wait_again();
        }
        self.inner.bell.notify_all();
        return cancelled;
    }

    /// End the active wait,
    /// if any,
    /// without reporting the song broken.
    #[cfg(test)]
    pub(crate) fn cancel(&self) -> bool {
        let mut state = self
            .inner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let Some(active) = state.active.as_ref() else {
            return false;
        };
        if active.cancelled {
            return false;
        }
        let action = state.end_active();
        drop(state);
        wake_ended(action);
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
