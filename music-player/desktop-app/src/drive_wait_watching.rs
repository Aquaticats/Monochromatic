//! The watchdog of a drive wait and which commands end it.
//!
//! What:
//! tells the window once when a wait lasts longer than `SILENCE_WORTH_TELLING`,
//! and decides which commands give an opening up.
//! Why:
//! keeps the wait register file within its line budget.

/// What:
///     `DriveWait` is the wait register that owns the shared state;
///     `Inner` is the shared state behind a lock and condition variable;
///     `State` holds the active wait and its counters;
///     `UpdateDelivery` is the trait that sends one update to the window.
/// Why:
///     `watchdog` reads and updates the wait register while it runs on its own thread,
///     and `start` grabs the register's weak reference and its update delivery.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DriveWait, Inner, State, UpdateDelivery } from './drive_wait';
/// ```
use super::{
    DriveWait,
    Inner,
    State,
    UpdateDelivery,
};
/// What:
///     `Command` is the enum of every command the UI or another thread sends to the engine worker.
/// Why:
///     `what_a_command_ends` matches on every command to say whether it leaves a wait alone,
///     ends an opening,
///     or ends a seek.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Command } from './command';
/// ```
use crate::command::Command;
/// What:
///     `Update` is the enum of messages the engine sends back to the window;
///     this file builds `Update::DriveNotAnswering` from a folder name.
/// Why:
///     The watchdog tells the window once that a wait lasted longer than the threshold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Update } from './command';
/// ```
use crate::command::Update;
/// What:
///     `SILENCE_WORTH_TELLING` is the duration a folder wait may last before the player tells
///     the window it is still waiting.
/// Why:
///     The watchdog adds it to the wait's start instant to know when to send the one notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SILENCE_WORTH_TELLING } from './waiting_for_a_folder';
/// ```
use crate::waiting_for_a_folder::SILENCE_WORTH_TELLING;
/// What:
///     `Arc` shares the update delivery with the watchdog thread (sibling `Rc` is single-threaded);
///     `MutexGuard` is the lock guard type named in the watchdog's wait result annotation;
///     `PoisonError` recovers a lock after a panicking thread;
///     `Weak` is a non-owning reference to the shared `Inner` that does not keep it alive.
/// Why:
///     The watchdog stops when `DriveWait` is dropped,
///     which `Weak::upgrade` reports as `None`,
///     and it must recover the lock after a panic elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared references; JS has no weak reference to a plain object and no poisoned lock.
/// ```
use std::sync::{
    Arc,
    MutexGuard,
    PoisonError,
    Weak,
};
/// What:
///     `Instant` is a point on a monotonically increasing clock;
///     sibling `Duration` is a span of time.
/// Why:
///     The watchdog compares the active wait's start point plus the threshold with `Instant::now`
///     to know when the notice is due.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // performance.now() returns a monotonic timestamp
/// ```
use std::time::Instant;

/// Tell the window once when the current wait lasts longer than a moment.
pub(super) fn watchdog(
    weak: Weak<Inner>,
    notices: Arc<dyn UpdateDelivery>,
) {
    loop {
        let Some(inner) = weak.upgrade() else {
            return;
        };
        let mut state = inner.state.lock().unwrap_or_else(PoisonError::into_inner);
        if state.stopping {
            return;
        }
        let due: Instant = match state.active.as_ref() {
            None => {
                state = inner
                    .bell
                    .wait(state)
                    .unwrap_or_else(PoisonError::into_inner);
                continue;
            }
            Some(active) if active.cancelled || active.told => {
                state = inner
                    .bell
                    .wait(state)
                    .unwrap_or_else(PoisonError::into_inner);
                continue;
            }
            Some(active) => active.started + SILENCE_WORTH_TELLING,
        };
        let now = Instant::now();
        if now < due {
            let waited: std::sync::LockResult<(
                MutexGuard<'_, State>,
                std::sync::WaitTimeoutResult,
            )> = inner.bell.wait_timeout(state, due - now);
            state = waited.unwrap_or_else(PoisonError::into_inner).0;
            continue;
        }
        if state.newer_wishes > 0 {
            let action = state.end_active();
            drop(state);
            super::wake_ended(action);
            inner.bell.notify_all();
            continue;
        }
        let (name, ticket) = match state.active.as_ref() {
            Some(active) => {
                let folder = active.path.parent().unwrap_or(&active.path);
                (
                    crate::controller_measures::display_name_of(folder),
                    active.ticket,
                )
            }
            None => continue,
        };
        if let Some(active) = state.active.as_mut()
            && active.ticket == ticket
        {
            active.told = true;
        }
        drop(state);
        notices.send_update(Update::DriveNotAnswering {
            name,
        });
    }
}

/// What a command does to a wait already running on the engine thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CommandEnds {
    /// The command leaves a running wait alone.
    Nothing,
    /// The command ends an opening,
    /// and also a seek.
    Opening,
    /// The command ends a seek,
    /// and not an opening.
    Seek,
}

/// The one table of what each command ends.
pub(crate) fn what_a_command_ends(command: &Command) -> CommandEnds {
    return match command {
        Command::OpenRoot {
            ..
        }
        | Command::OpenNamed {
            ..
        }
        | Command::OpenNamedWithSavedSettings {
            ..
        }
        | Command::Restore {
            ..
        }
        | Command::RestoreWhenThere {
            ..
        }
        | Command::RestoreDefault {
            ..
        }
        | Command::Next
        | Command::Prev
        | Command::SelectIndex(_)
        | Command::PressRow {
            ..
        }
        | Command::TogglePlay
        | Command::Pause
        | Command::Quit => CommandEnds::Opening,
        Command::Seek(_) => CommandEnds::Seek,
        Command::Play
        | Command::SetPlaybackMode(_)
        | Command::SelectPage(_)
        | Command::SetPageScope(_)
        | Command::SetVisibleTracks(_)
        | Command::RestoredFromTrash {
            ..
        }
        | Command::Rescan
        | Command::SourceChanged(_)
        | Command::WindowLostFront
        | Command::WindowCameFront
        | Command::SweepReport(_)
        | Command::RetryKeystoreUnlock
        | Command::WatchFileDetails(_) => CommandEnds::Nothing,
    };
}

/// Start the watchdog for this wait register.
pub(super) fn start(wait: &DriveWait) {
    let Some(notices) = wait.notices.as_ref() else {
        return;
    };
    let weak: Weak<Inner> = Arc::downgrade(&wait.inner);
    let for_watchdog = Arc::clone(notices);
    let spawned = std::thread::Builder::new()
        .name("drive-watchdog".to_owned())
        .spawn(move || return watchdog(weak, for_watchdog));
    if let Err(error) = spawned {
        tracing::warn!(%error, "no thread to watch for a drive that does not answer");
        let mut state = wait
            .inner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        state.watchdog_started = false;
    }
}
