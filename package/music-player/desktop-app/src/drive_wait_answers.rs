//! Waiting for an answer of the drive without blocking a newer command.

/// What:
///     `DriveWait` is the wait register whose lock and condition variable this file uses,
///     and `WaitTicket` is the number that names one wait.
/// Why:
///     `drive_call` checks the register before starting work and compares the ticket with the
///     active wait before each wait for the background thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DriveWait, WaitTicket } from './drive_wait';
/// ```
use super::{
    DriveWait,
    WaitTicket,
};
/// What:
///     `mpsc` is Rust's multi-producer single-consumer channel module,
///     used here for its
///     `channel` constructor;
///     `TryRecvError` is the failure type of a non-blocking receive,
///     telling an empty channel
///     from one whose sender was dropped.
/// Why:
///     The background thread sends one answer back,
///     and the waiting loop polls with `try_recv`
///     while holding the lock so it can wait on the condition variable between polls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { channel, TryRecvError } from './mpsc';
/// ```
use std::sync::mpsc::{
    self,
    TryRecvError,
};
/// What:
///     `Arc` is an atomically reference-counted pointer that shares one `Inner` between the
///     caller and the answer thread (sibling `Rc` is single-threaded only);
///     `PoisonError` is what a mutex lock returns when a thread panicked while holding it.
/// Why:
///     The answer thread needs the shared wait register after the caller may have left,
///     and
///     `PoisonError::into_inner` lets this code keep using the lock after such a panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared object reference; JS has no poisoned-lock error.
/// ```
use std::sync::{
    Arc,
    PoisonError,
};
/// What:
///     `std::thread` is the standard library module for starting and naming OS threads.
/// Why:
///     The drive call runs on a thread of its own so a hung drive cannot block the engine
///     thread while it waits for the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;

/// Running a drive call on its own thread and waiting for its answer.
impl DriveWait {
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
}
