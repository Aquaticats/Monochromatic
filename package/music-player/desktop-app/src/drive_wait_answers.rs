//! Waiting for an answer of the drive without blocking a newer command.

use super::{
    DriveWait,
    WaitTicket,
};
use std::sync::mpsc::{
    self,
    TryRecvError,
};
use std::sync::{
    Arc,
    PoisonError,
};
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
