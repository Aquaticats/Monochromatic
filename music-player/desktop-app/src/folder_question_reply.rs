//! Where the thread of a question sends its answers

/// Import the question's answer.
/// What:
///     it is part of this crate or the standard library.
/// Why:
///     it is what is sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer } from './folder_question';
/// ```
use super::Answer;
/// Import the shared,
/// counted pointer.
/// What:
///     it is part of this crate or the standard library.
/// Why:
///     the flag is shared with the controller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
use std::sync::Arc;
/// Import the flag that needs no lock.
/// What:
///     it is part of this crate or the standard library.
/// Why:
///     the folder may be closed meanwhile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // { closed: boolean }
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// Import the sending end of a queue.
/// What:
///     it is part of this crate or the standard library.
/// Why:
///     answers go to the controller through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A message port.
/// ```
use std::sync::mpsc::Sender;
/// Import a thread's handle.
/// What:
///     it is part of this crate or the standard library.
/// Why:
///     the controller is woken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent.
/// ```
use std::thread::Thread;

/// Where the thread sends its answers.
pub(crate) struct Reply {
    /// What a walk tells the watcher of the folder.
    pub(crate) known: Option<monochromatic_debounced_folder_watch::KnownFolders>,
    /// The channel to the controller.
    /// `Sender<T>` is the sending end of a queue between threads.
    pub(crate) answers: Sender<Answer>,
    /// The controller's thread,
    /// woken after each send.
    pub(crate) wake: Thread,
    /// Set when the folder was closed:
    /// the thread then tells the cache nothing more.
    pub(crate) abandoned: Arc<AtomicBool>,
}

/// Sending to the controller.
impl Reply {
    /// Send one answer.
    /// A failed send means the controller dropped the question,
    /// so there is nobody to tell.
    pub(crate) fn send(
        &self,
        answer: Answer,
    ) {
        if self.answers.send(answer).is_ok() {
            self.wake.unpark();
        }
    }

    /// Whether the folder was closed meanwhile or the player is quitting:
    /// either cuts a walk short,
    /// and the cache must not take what it found for the whole folder.
    pub(super) fn is_abandoned(&self) -> bool {
        return self.abandoned.load(Ordering::Acquire)
            || crate::sweep_gate::SweepGate::shared().is_quitting();
    }
}
