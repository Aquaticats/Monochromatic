//! Counting sent wishes and taking them,
//! for the wait register.

/// What:
///     `CommandEnds` is the enum saying what a command does to a running wait;
///     `DriveWait` is the wait register these methods extend;
///     `WaitKind` tells an opening from a seeking wait;
///     `wake_ended` wakes the held file whose wait was ended.
/// Why:
///     The methods count commands that end an opening and read the active wait's kind,
///     then
///     wake whatever the ended wait held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CommandEnds, DriveWait, WaitKind, wakeEnded } from './drive_wait';
/// ```
use super::{
    CommandEnds,
    DriveWait,
    WaitKind,
    wake_ended,
};
/// What:
///     `PoisonError` is the error a mutex lock returns after a thread panicked while holding
///     the lock.
/// Why:
///     `PoisonError::into_inner` recovers the guard so a panic elsewhere does not make every
///     later wait update fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JS has no poisoned lock; this is the error passed to a recovery callback.
/// ```
use std::sync::PoisonError;

/// Counting commands that end a wait.
impl DriveWait {
    /// Count a sent command that ends an opening and end the wait it overrides.
    pub(crate) fn note_a_command_sent(
        &self,
        ends: CommandEnds,
    ) {
        if ends == CommandEnds::Nothing {
            return;
        }
        let mut state = self
            .inner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let mut end: bool = false;
        if ends == CommandEnds::Opening {
            state.newer_wishes = state.newer_wishes.saturating_add(1);
            end = true;
        } else if matches!(
            state.active.as_ref(),
            Some(active) if matches!(&active.kind, WaitKind::Seeking(_))
        ) {
            end = true;
        }
        let action = if end { state.end_active() } else { None };
        drop(state);
        wake_ended(action);
        self.inner.bell.notify_all();
    }

    /// Count down a command that ends an opening,
    /// now that the engine took it.
    pub(crate) fn note_a_command_taken(
        &self,
        ends: CommandEnds,
    ) {
        if ends != CommandEnds::Opening {
            return;
        }
        let mut state = self
            .inner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        state.newer_wishes = state.newer_wishes.saturating_sub(1);
    }

    /// Which wait the engine thread has in progress,
    /// for tests.
    #[cfg(test)]
    pub(crate) fn wait_kind_in_a_test(&self) -> Option<bool> {
        let state = self
            .inner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let active = state.active.as_ref()?;
        return Some(matches!(&active.kind, WaitKind::Seeking(_)));
    }
}
