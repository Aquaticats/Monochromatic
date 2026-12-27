//! The notifier thread of the true-peak analysis indicator (D107).
//!
//! What:
//!  `Input` is the message the app and the signal listeners send the thread,
//!  and `Worker` is the thread's state and body:
//!  it waits for an input or the held view's deadline,
//!  feeds the state machine of `analysis_notification_logic`,
//!  and carries out the effects with the indicator of the desktop notification crate.
//! Why:
//!  The handle and its configuration in `analysis_notification.rs` stay small and readable,
//!  and the thread body,
//! which is the part that talks to the bus,
//!  lives in one file of its own.

/// Imports the queue that holds the indicator updates waiting for the next send slot.
use std::collections::VecDeque;

/// Imports the channel ends and the receive error through which the worker thread takes its inputs.
use std::sync::mpsc::{
    Receiver,
    RecvTimeoutError,
    Sender,
};

/// Imports the instant type that paces the indicator updates.
use std::time::Instant;

/// Imports the player's words and what the person did with the indicator.
use monochromatic_desktop_notification::progress_view::{
    PauseWords,
    ProgressAction,
    ProgressLook,
};
/// Imports the indicator itself,
/// what its listeners hear and why a step of it failed.
use monochromatic_desktop_notification::{
    NotificationError,
    ProgressNotification,
    ProgressSignal,
};

/// Imports the configuration that the thread is started from.
use crate::analysis_notification::NotifierConfig;

/// Imports the pure state machine and the effects,
/// views and outcomes it exchanges with this thread.
use crate::analysis_notification_logic::{
    Effect,
    IndicatorView,
    Machine,
    Outcome,
};

/// What:
/// `TITLE` is the indicator's title.
/// Why:
/// D107 names it;
/// American spelling is the human's choice for this label.
pub(crate) const TITLE: &str = "Analyzing true peak";

/// What:
/// `Input` is one message to the notifier thread.
/// Why:
/// the app side and the signal listeners speak to the thread through one channel,
/// so it has one wait point.
pub(crate) enum Input {
    /// The sweep reported progress.
    Progress {
        /// Tracks visited so far.
        done: usize,
        /// Tracks the sweep will visit.
        total: usize,
    },
    /// The engine failed.
    Fail(
        /// The message to show the user.
        String,
    ),
    /// A listener read a bus signal.
    Signal(
        /// The signal that the listener read.
        ProgressSignal,
    ),
    /// The notification permission differs from what it was,
    /// so a given-up indicator is tried again.
    TryAgain,
    /// Close the indicator and end the thread.
    Stop,
}

/// What:
/// `Worker` is the notifier thread's state.
/// Why:
/// the machine,
/// the indicator and the pause callback live together on that thread.
pub(crate) struct Worker {
    /// Pauses (`true`) or resumes (`false`) the engine's analysis when the user presses the indicator's button.
    on_pause: Box<dyn Fn(bool) + Send + 'static>,
    /// The pure state machine that decides what the indicator shows and when.
    machine: Machine,
    /// The indicator on the desktop.
    shown: ProgressNotification,
}

/// Methods of `Worker`.
impl Worker {
    /// What:
    /// `new` builds the thread's state from the configuration and the sender into its own queue.
    /// Why:
    /// the fields are private to this file,
    /// so the handle in `analysis_notification.rs` starts the thread through this one call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const worker = new Worker(config, events);
    /// ```
    pub(crate) fn new(
        config: NotifierConfig,
        events: Sender<Input>,
    ) -> Worker {
        // `if` is an expression here; `Some` marks the words as present and `None` as absent.
        let pause = if config.suspendable {
            // `.to_string()` copies a text of the program into an owned one.
            Some(PauseWords {
                pause: "Pause".to_string(),
                resume: "Resume".to_string(),
            })
        } else {
            None
        };
        let look = ProgressLook {
            identity: config.identity,
            title: TITLE.to_string(),
            pause,
        };
        // `move |signal|` is a closure that takes the sender along; `: ProgressSignal` names what it is given.
        // Linux hands the connection through, so a test can aim it at a private bus.
        #[cfg(target_os = "linux")]
        let shown =
            ProgressNotification::on_bus(look, config.connect, move |signal: ProgressSignal| {
                return events.send(Input::Signal(signal)).is_ok();
            });
        #[cfg(not(target_os = "linux"))]
        let shown = ProgressNotification::session(look, move |signal: ProgressSignal| {
            return events.send(Input::Signal(signal)).is_ok();
        });
        return Worker {
            on_pause: config.on_pause,
            machine: Machine::new(config.suspendable),
            shown,
        };
    }

    /// What:
    /// `run` is the thread body:
    /// wait for an input or the held view's deadline,
    /// apply it,
    /// repeat.
    /// Why:
    /// one wait point serves progress,
    /// signals and the rate limit's trailing flush.
    pub(crate) fn run(
        mut self,
        receiver: &Receiver<Input>,
    ) {
        tracing::debug!("analysis notifier thread running");
        loop {
            let received = match self.machine.deadline() {
                Some(due) => receiver.recv_timeout(due.saturating_duration_since(Instant::now())),
                None => match receiver.recv() {
                    Ok(input) => Ok(input),
                    Err(_disconnected) => Err(RecvTimeoutError::Disconnected),
                },
            };
            let now = Instant::now();
            let effects = match received {
                Ok(Input::Progress {
                    done,
                    total,
                }) => self.machine.progress(now, done, total),
                Ok(Input::Fail(message)) => self.machine.failed(message),
                Ok(Input::Signal(signal)) => self.on_signal(now, &signal),
                Ok(Input::TryAgain) => {
                    self.machine.allow_again();
                    Vec::new()
                }
                Err(RecvTimeoutError::Timeout) => self.machine.tick(now),
                Ok(Input::Stop) | Err(RecvTimeoutError::Disconnected) => {
                    let closing = self.machine.stop();
                    self.apply(closing);
                    break;
                }
            };
            self.apply(effects);
        }
        // The connection is not closed explicitly: closing it while a listener holds a message stream makes zbus log a
        // warning about the match rule it can no longer remove, and the process is about to exit anyway.
        tracing::debug!("analysis notifier thread stopped");
    }

    /// What:
    /// `on_signal` turns a button press or a dismissal into machine input.
    /// Why:
    /// only a signal about the indicator this thread opened may act on the analysis,
    /// which `read` decides.
    fn on_signal(
        &mut self,
        now: Instant,
        signal: &ProgressSignal,
    ) -> Vec<Effect> {
        // `match` picks the machine input for what the person did.
        return match self.shown.read(signal) {
            Some(ProgressAction::PauseAsked) => self.machine.set_paused(now, true),
            Some(ProgressAction::ResumeAsked) => self.machine.set_paused(now, false),
            Some(ProgressAction::Dismissed) => self.machine.dismissed(),
            // `None`: the signal was about something else.
            None => Vec::new(),
        };
    }

    /// What:
    /// `apply` carries out effects in order;
    /// a bus failure drops the rest and disables the indicator.
    /// Why:
    /// once a call fails the remaining ones would fail the same way,
    /// and only the pause release still matters.
    fn apply(
        &mut self,
        effects: Vec<Effect>,
    ) {
        let mut queue: VecDeque<Effect> = VecDeque::from(effects);
        while let Some(effect) = queue.pop_front() {
            let outcome = match effect {
                Effect::SetEnginePause(paused) => {
                    tracing::debug!(paused, "asking the engine to change the analysis pause");
                    (self.on_pause)(paused);
                    Ok(())
                }
                Effect::Open(view) => self.open(&view),
                Effect::Update(view) => self.shown.update(&view),
                Effect::Close(result) => self.close(&result),
            };
            if let Err(error) = outcome {
                // A system the crate cannot notify on yet is not warned about.
                // A missing permission is said as such: no service is missing then.
                // This runs once per failed try, because the indicator is then given up until the permission changes.
                if error == NotificationError::NotBuilt {
                    tracing::debug!(error = %error, "analysis runs without a progress indicator");
                } else if error == NotificationError::NotAskedYet {
                    tracing::warn!(
                        "analysis progress indicator not shown: the person was not asked yet to allow notifications; analysis runs without one until the notification permission changes"
                    );
                // `matches!` asks whether the error is that case, whatever words it carries.
                } else if matches!(error, NotificationError::Refused(_)) {
                    tracing::warn!(
                        error = %error,
                        "analysis progress indicator not shown: notifications from the player are turned off; analysis runs without one until the notification permission changes"
                    );
                } else {
                    tracing::warn!(
                        error = %error,
                        "analysis progress indicator unavailable (no notification service answered, or a call failed); analysis runs without one until the notification permission changes"
                    );
                }
                // An indicator that can no longer be brought up to date would stay with an old count and buttons that
                // do nothing, so it is taken away as far as the system still answers. With none up this does nothing.
                // `if let Err(..)` runs only when the system refuses that too, or no longer answers.
                if let Err(withdrawal) = self.shown.close(&Outcome::Stopped) {
                    tracing::debug!(error = %withdrawal, "the progress indicator could not be taken away either");
                }
                // Where the call above failed, what is held about the indicator is dropped here.
                self.shown.forget();
                let mut kept: VecDeque<Effect> = VecDeque::new();
                for left in queue {
                    if matches!(left, Effect::SetEnginePause(_)) {
                        kept.push_back(left);
                    }
                }
                kept.extend(self.machine.bus_failed());
                queue = kept;
            }
        }
    }

    /// Put the indicator up.
    fn open(
        &mut self,
        view: &IndicatorView,
    ) -> Result<(), NotificationError> {
        // Windows shows nothing for a player it does not know.
        crate::windows_notification_registration::register_before_a_notification();
        return self.shown.open(view);
    }

    /// Take the indicator down.
    fn close(
        &mut self,
        outcome: &Outcome,
    ) -> Result<(), NotificationError> {
        return self.shown.close(outcome);
    }
}
