//! The watchdog of a drive wait and which commands end it.
//!
//! What:
//! tells the window once when a wait lasts longer than `SILENCE_WORTH_TELLING`,
//! and decides which commands give an opening up.
//! Why:
//! keeps the wait register file within its line budget.

use super::{
    DriveWait,
    Inner,
    State,
    UpdateDelivery,
};
use crate::command::Command;
use crate::command::Update;
use crate::waiting_for_a_folder::SILENCE_WORTH_TELLING;
use std::sync::{
    Arc,
    MutexGuard,
    PoisonError,
    Weak,
};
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
        | Command::Rescan
        | Command::SourceChanged(_)
        | Command::WindowLostFront
        | Command::SweepReport(_)
        | Command::RetryKeystoreUnlock => CommandEnds::Nothing,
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
