//! A thread of its own with a bounded end,
//! for an app that must never wait for the notification server.

/// Import the lock that guards the thread's handle.
/// What:
///     `Mutex` is the standard library's lock:
/// one holder at a time reaches the value inside.
/// Why:
///     A notifier is shared by copies,
/// and whichever copy shuts it down takes the handle out once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: one thread, so there is nothing to lock.
/// ```
use std::sync::Mutex;
/// Import the channel into the notifier's thread.
/// What:
///     `mpsc` is the standard library's queue with many senders and one receiver,
///     `Sender` its sending end and `Receiver` its receiving end.
/// Why:
///     A caller drops its report into the queue and goes on,
///     so no caller ever waits for the notification server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { port1: sender, port2: receiver } = new MessageChannel();
/// ```
use std::sync::mpsc::{
    self,
    Receiver,
    Sender,
};
/// Import the handle of a running thread.
/// What:
///     `JoinHandle` is the standard library's ticket for waiting until a thread has ended.
/// Why:
///     The shutdown waits for the notifier's last calls,
/// but no longer than a stated time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread::JoinHandle;

/// What:
///     `NotifierThread<Input>` is the sending end of the queue and the handle of the thread that reads it.
///     `<Input>` is the type of the messages,
///     chosen by each notifier.
/// Why:
///     Every notifier starts,
///     feeds and ends its thread the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NotifierThread<Input> = { send(input: Input): void; shutdown(stop: Input): void };
/// ```
pub struct NotifierThread<Input> {
    /// The queue into the thread.
    sender: Sender<Input>,
    /// The thread,
    /// until a shutdown takes it;
    /// `None` also when it could not start.
    thread: Mutex<Option<JoinHandle<()>>>,
    /// The thread's name,
    /// for the log lines.
    name: &'static str,
}

/// Methods of `NotifierThread`.
impl<Input: Send + 'static> NotifierThread<Input> {
    /// What:
    ///     `spawn` starts a thread called `name` that runs `run` with the receiving end.
    ///     `impl FnOnce(...)` is "a function that is called once".
    /// Why:
    ///     The bus calls happen there,
    ///     away from the engine's and the window's threads.
    ///     A thread that cannot start is logged,
    ///     and reports are then dropped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const spawnNotifier = <Input>(name: string, run: (receiver: Receiver<Input>) => void) => ...;
    /// ```
    pub fn spawn(
        name: &'static str,
        run: impl FnOnce(&Receiver<Input>) + Send + 'static,
    ) -> NotifierThread<Input> {
        // `::<Input>` names the message type of this queue.
        let (sender, receiver) = mpsc::channel::<Input>();
        let spawned = std::thread::Builder::new()
            // `.to_string()` makes the owned `String` the builder wants.
            .name(name.to_string())
            // `move ||` is a closure that takes `receiver` and `run` with it to the new thread.
            .spawn(move || run(&receiver));
        // What:     `match` takes the `Result` of the start apart.
        // Why:      A failed start is logged instead of ending the player.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let thread; try { thread = start(); } catch (error) { warn(error); }
        // ```
        let thread = match spawned {
            Ok(handle) => Some(handle),
            // `Err` is the failure case.
            Err(error) => {
                tracing::warn!(error = %error, thread = name, "notifier thread could not start; it posts nothing");
                None
            }
        };
        return NotifierThread {
            sender,
            thread: Mutex::new(thread),
            name,
        };
    }

    /// What:
    ///     `send` puts one message into the queue and returns at once.
    ///     `.is_err()` is true when the thread no longer listens.
    /// Why:
    ///     The caller never waits for the notification server.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// send(input: Input): void { port.postMessage(input); }
    /// ```
    pub fn send(
        &self,
        input: Input,
    ) {
        if self.sender.send(input).is_err() {
            tracing::debug!(
                thread = self.name,
                "report dropped: the notifier thread has stopped"
            );
        }
    }

    /// What:
    ///     `shutdown` sends the notifier's stop message and waits for the thread,
    ///     for a stated time at most.
    /// Why:
    ///     The thread takes back what must not outlive the player,
    ///     and a silent bus must not keep the process.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async shutdown(stop: Input) { send(stop); await Promise.race([ended, sleep(bound)]); }
    /// ```
    pub fn shutdown(
        &self,
        stop: Input,
    ) {
        self.send(stop);
        // What:     `.lock()` waits for the lock; `.take()` moves the handle out and leaves `None`.
        // Why:      A second shutdown finds nothing to wait for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const handle = this.thread; this.thread = undefined;
        // ```
        let taken = match self.thread.lock() {
            Ok(mut guard) => guard.take(),
            Err(error) => {
                tracing::warn!(error = %error, thread = self.name, "notifier thread handle lock was poisoned");
                None
            }
        };
        // `if let ... && matches!(...)` runs when there is a handle and the thread ended in a panic.
        if let Some(handle) = taken
            && matches!(
                crate::what_every_system_shares::joining_no_longer_than::join_within(
                    handle,
                    crate::what_every_system_shares::joining_no_longer_than::NOTIFIER_END_WAIT
                ),
                Some(Err(_))
            )
        {
            tracing::warn!(thread = self.name, "notifier thread panicked");
        }
    }
}

/// Tests of the thread's end.
#[cfg(test)]
#[path = "notifier_thread_tests.rs"]
mod tests;
