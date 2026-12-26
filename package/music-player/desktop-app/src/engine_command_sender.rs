//! Sending a command to the engine and waking its worker.

use super::{
    Command,
    CommandSender,
    Sender,
    Thread,
    UpdateRelay,
};
use crate::drive_wait::what_a_command_ends;

/// Queue `command` on the channel,
/// end a wait that the command overrides,
/// then unpark the worker.
/// A failed send is reported through `updates`.
pub(super) fn send_and_wake(
    tx: &Sender<Command>,
    worker: &Thread,
    command: Command,
    updates: &UpdateRelay,
    drive_wait: &crate::drive_wait::DriveWait,
) {
    let ends = what_a_command_ends(&command);
    drive_wait.note_a_command_sent(ends);
    if tx.send(command).is_err() {
        updates.report_worker_stopped();
    }
    worker.unpark();
}

/// Sending from another thread than the window's.
impl CommandSender {
    /// Queue a command,
    /// end a wait that the command overrides,
    /// then wake the worker.
    pub fn send(
        &self,
        command: Command,
    ) {
        send_and_wake(
            &self.tx,
            &self.worker,
            command,
            &self.updates,
            &self.drive_wait,
        );
    }
}

/// Engine settings that do not wait for the worker.
impl super::Engine {
    /// Ask the peak-cache actor to take a chosen whole-MB limit,
    /// or Automatic when `chosen` is `None`.
    pub fn set_memory_limit(
        &self,
        chosen: Option<usize>,
    ) {
        crate::read_ahead::note_memory_setting(chosen);
        self.cache.set_memory_limit(chosen);
    }
}

/// Test access to the wait the engine thread is in.
#[cfg(test)]
impl super::Engine {
    /// Which wait the engine thread has in progress,
    /// for tests.
    pub(crate) fn wait_kind_in_a_test(&self) -> Option<bool> {
        return self.drive_wait.wait_kind_in_a_test();
    }
}
