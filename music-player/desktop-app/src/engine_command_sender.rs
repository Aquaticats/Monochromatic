//! Sending a command to the engine and waking its worker.

/// What:
///     `Command` is the enum queued for the engine worker;
///     `CommandSender` is the off-UI-thread handle whose `send` wraps this helper;
///     `Sender` is the channel's writing end;
///     `Thread` is the worker thread handle whose `unpark` wakes it;
///     `UpdateRelay` is the shared callback that reports a stopped worker.
/// Why:
///     `send_and_wake` queues one command,
///     ends the wait it overrides,
///     and wakes that worker,
///     and `CommandSender::send` hands its stored channel,
///     worker and relay to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command, CommandSender, Sender, Thread, UpdateRelay } from './engine';
/// ```
use super::{
    Command,
    CommandSender,
    Sender,
    Thread,
    UpdateRelay,
};
/// What:
///     `what_a_command_ends` reads one `Command` and returns the `CommandEnds` value that says
///     whether it leaves a wait alone,
///     ends an opening,
///     or ends a seek.
/// Why:
///     `send_and_wake` calls it before queueing the command so the wait register can end or
///     count the wait the command overrides before the worker takes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { whatACommandEnds } from './drive_wait';
/// ```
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

    /// What:
    /// `set_app_volume` stores the Settings slider's whole percentage in the shared gain target.
    /// Why:
    /// every open output reads the target on its next block,
    /// even while the worker waits for a slow drive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setAppVolume(percent: number): void { this.appVolume.setPercent(percent); }
    /// ```
    pub fn set_app_volume(
        &self,
        percent: u8,
    ) {
        self.app_volume.set_percent(percent);
    }

    /// What:
    /// `send` queues one command for the engine worker and wakes it.
    /// Why:
    /// the UI's only way to control playback,
    /// shared with the off-UI-thread command sender.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// send(command: Command): void { sendAndWake(this.tx, this.worker, command, this.updates); }
    /// ```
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

/// Test access to the wait the engine thread is in.
#[cfg(test)]
impl super::Engine {
    /// Which wait the engine thread has in progress,
    /// for tests.
    pub(crate) fn wait_kind_in_a_test(&self) -> Option<bool> {
        return self.drive_wait.wait_kind_in_a_test();
    }
}
