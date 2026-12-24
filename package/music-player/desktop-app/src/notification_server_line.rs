//! What every notifier of one-call notifications shares:
//! a thread of its own with a bounded end,
//! and a line to the notification server that is opened when first needed.
//!
//! The users are the notifiers of files that cannot be played,
//! of a folder that cannot be written,
//! and of the states and events that the player noticed by itself.
//! The analysis indicator is not one:
//! it follows a running job and keeps its own thread.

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

/// Import the bus connection type.
/// What:
///     `zbus` is the most used pure Rust D-Bus library,
/// and `Connection` is one open line to a bus.
/// Why:
///     Notifications are posted over the session bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sessionBus } from 'dbus-next';
/// ```
use zbus::Connection;

/// What:
///     `Connect` is the boxed function that opens a bus connection.
///     `Box<dyn Fn() -> ... + Send>` is "any function of this shape,
///     owned,
///     that may move to another thread".
/// Why:
///     Production connects to the session bus and a test to a private one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Connect = () => Connection;
/// ```
pub(crate) type Connect = Box<dyn Fn() -> zbus::Result<Connection> + Send + 'static>;

/// What:
///     `ServerLine` holds the way to connect,
///     the connection once made,
///     and whether a failure was reported.
/// Why:
///     A notifier connects when it first has something to say,
///     connects anew after a failure,
///     and warns once instead of once for every report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServerLine = { connect: Connect; connection?: Connection; warned: boolean };
/// ```
pub(crate) struct ServerLine {
    /// Opens a connection when there is none.
    connect: Connect,
    /// The open connection;
    /// `None` before the first use and after a failure.
    connection: Option<Connection>,
    /// Whether the one warning of this notifier was already logged.
    warned: bool,
}

/// Methods of `ServerLine`.
impl ServerLine {
    /// What:
    ///     `new` builds a line that has not connected yet.
    /// Why:
    ///     Starting the player must not wait for the bus.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const newServerLine = (connect: Connect): ServerLine => ({ connect, warned: false });
    /// ```
    pub(crate) fn new(connect: Connect) -> ServerLine {
        return ServerLine {
            connect,
            // `None`: no connection yet.
            connection: None,
            warned: false,
        };
    }

    /// What:
    ///     `connection` returns the open connection,
    ///     or opens one.
    /// Why:
    ///     One connection serves every call until a call fails.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// connection(): Connection { return this.open ??= this.connect(); }
    /// ```
    pub(crate) fn connection(&mut self) -> zbus::Result<Connection> {
        // What:     `if let Some(existing) = self.connection.as_ref()` runs when a connection is kept,
        //           borrowing it; `.clone()` copies the handle, not the socket.
        // Why:      The kept connection is used again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.open) return this.open;
        // ```
        if let Some(existing) = self.connection.as_ref() {
            // `Ok` is the success case of `Result`.
            return Ok(existing.clone());
        }
        // What:     `(self.connect)()?` calls the stored function; `?` returns its failure to the caller.
        // Why:      Without a connection there is nothing to post on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const made = this.connect();
        // ```
        let made = (self.connect)()?;
        tracing::info!("notifier connected to the session bus");
        // `Some` marks the connection as present; the clone is the copy that is kept.
        self.connection = Some(made.clone());
        return Ok(made);
    }

    /// Forget the connection,
    /// so the next call opens a new one.
    pub(crate) fn disconnect(&mut self) {
        self.connection = None;
    }

    /// Whether the one warning was logged,
    /// for the notifiers' tests.
    #[cfg(test)]
    pub(crate) fn warned(&self) -> bool {
        return self.warned;
    }

    /// Whether a connection is kept,
    /// for the notifiers' tests.
    #[cfg(test)]
    pub(crate) fn connected(&self) -> bool {
        return self.connection.is_some();
    }

    /// What:
    ///     `failed` logs the first failure as a warning and the later ones as debug lines.
    ///     `what` says which notification could not be posted and what the person still has.
    /// Why:
    ///     A desktop without a notification server would otherwise warn on every report.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// failed(what: string, error: unknown): void { this.warned ? debug(what, error) : warn(what, error); }
    /// ```
    pub(crate) fn failed(
        &mut self,
        // `&'static str` is a text built into the program, not a `String` made while it runs.
        what: &'static str,
        // `&` lends the error for the log line.
        error: &zbus::Error,
    ) {
        if self.warned {
            // `%error` writes the error as its readable text.
            tracing::debug!(error = %error, "{what}");
            return;
        }
        self.warned = true;
        tracing::warn!(error = %error, "{what}");
    }
}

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
pub(crate) struct NotifierThread<Input> {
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
    pub(crate) fn spawn(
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
    pub(crate) fn send(
        &self,
        input: Input,
    ) {
        if self.sender.send(input).is_err() {
            tracing::debug!(thread = self.name, "report dropped: the notifier thread has stopped");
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
    pub(crate) fn shutdown(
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
                crate::joining_no_longer_than::join_within(
                    handle,
                    crate::joining_no_longer_than::NOTIFIER_END_WAIT
                ),
                Some(Err(_))
            )
        {
            tracing::warn!(thread = self.name, "notifier thread panicked");
        }
    }
}
