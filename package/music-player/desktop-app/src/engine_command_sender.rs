//! Sending a command to the engine and waking its worker.

use super::{
    Command,
    CommandSender,
    Sender,
    Thread,
    UpdateRelay,
};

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
    let ends_wait: bool = command.ends_a_waiting_open();
    if tx.send(command).is_err() {
        updates.report_worker_stopped();
    }
    if ends_wait {
        drive_wait.cancel();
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
