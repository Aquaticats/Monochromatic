//! The progress of a running job on macOS.
//! A notification there has no progress bar,
//! so one quiet notification says the count in its body and is replaced in place.
//! How often it is replaced is the app's pacing:
//! every changed count given to `update` is delivered.

/// Imports the shared pointer through which the board holds the forwarding function.
use std::sync::Arc;

/// Imports what the board reports and what it is given.
use crate::macos::board::{
    Board,
    Buttons,
    Heard,
};
/// Imports the seam's values.
use crate::macos::center::{
    Arrival,
    Request,
};
/// Imports the way to the board.
use crate::macos::shared_board::{
    Connect,
    new_name,
    shared_board,
};
/// Imports the button and the choices of a notification.
use crate::what_every_system_shares::notice::{
    AfterPress,
    Button,
    Sound,
};
/// Imports the reason a call can fail with.
use crate::what_every_system_shares::notification_error::NotificationError;
/// Imports the app's words,
/// what is shown,
/// how it ends and what the person did.
use crate::what_every_system_shares::progress_view::{
    ProgressAction,
    ProgressEnd,
    ProgressLook,
    ProgressView,
};

/// The key of the Pause button.
const PAUSE: &str = "pause";
/// The key of the Resume button.
const RESUME: &str = "resume";

/// Something heard about an indicator;
/// the app hands it to `read`.
#[derive(Clone, Debug)]
pub struct ProgressSignal {
    /// Which notification it was.
    identifier: String,
    /// What was done with it.
    heard: Heard,
}

/// The notification that is up.
struct Indicator {
    /// The name the system knows it by.
    identifier: String,
    /// The count it shows.
    text: String,
    /// Whether it shows the paused job.
    paused: bool,
}

/// The progress of a running job.
pub struct ProgressNotification {
    /// The app's words.
    look: ProgressLook,
    /// Hands out the board.
    connect: Connect,
    /// Given to the board for each delivery.
    forward: Arc<dyn Fn(ProgressSignal) -> bool + Send + Sync + 'static>,
    /// The notification,
    /// while one is up.
    up: Option<Indicator>,
}

/// Methods of `ProgressNotification`.
impl ProgressNotification {
    /// Build it with nothing shown.
    /// `forward` is called from a thread of the crate's with each signal.
    pub fn session(
        look: ProgressLook,
        forward: impl Fn(ProgressSignal) -> bool + Send + Sync + 'static,
    ) -> ProgressNotification {
        return ProgressNotification::on_board(look, Box::new(shared_board), forward);
    }

    /// The same on a board of the caller's choosing.
    pub(super) fn on_board(
        look: ProgressLook,
        connect: Connect,
        forward: impl Fn(ProgressSignal) -> bool + Send + Sync + 'static,
    ) -> ProgressNotification {
        return ProgressNotification {
            look,
            connect,
            forward: Arc::new(forward),
            up: None,
        };
    }

    /// Deliver `view` under `identifier`.
    fn deliver(
        &self,
        board: &Board,
        identifier: &str,
        view: &ProgressView,
    ) -> Result<(), NotificationError> {
        let request = Request {
            identifier: identifier.to_string(),
            title: self.look.title.clone(),
            body: view.text.clone(),
            arrival: Arrival::Quiet,
            sound: Sound::Silent,
            category: None,
        };
        let offered: Vec<Button> = self
            .look
            .pause
            .iter()
            .map(|words| {
                let (key, label) = if view.paused {
                    (RESUME, &words.resume)
                } else {
                    (PAUSE, &words.pause)
                };
                return Button {
                    key: key.to_string(),
                    label: label.clone(),
                };
            })
            .collect();
        let forward = Arc::clone(&self.forward);
        let named = identifier.to_string();
        // A dismissal is wanted also of a job with no Pause button.
        let buttons = Buttons {
            offered,
            after_press: AfterPress::Stays,
            reports_dismissal: true,
            hearer: Arc::new(move |heard| {
                let signal = ProgressSignal {
                    identifier: named.clone(),
                    heard,
                };
                if !forward(signal) {
                    tracing::debug!("progress answer dropped: nobody takes it");
                }
            }),
        };
        return board.put(request, Some(buttons));
    }

    /// Take the notification of `identifier` down.
    fn connect_and_withdraw(
        &self,
        identifier: &str,
    ) -> Result<(), NotificationError> {
        (self.connect)()?.withdraw(identifier);
        return Ok(());
    }

    /// Put the indicator up.
    ///
    /// # Errors
    /// `NoService`,
    /// `NotAskedYet`,
    /// `Refused`,
    /// `NoAnswer` or the system's refusal;
    /// nothing is shown then.
    pub fn open(
        &mut self,
        view: &ProgressView,
    ) -> Result<(), NotificationError> {
        let board = (self.connect)()?;
        board.allowed()?;
        // An indicator already up is replaced, not joined by a second one.
        let identifier = match self.up.as_ref() {
            Some(indicator) => indicator.identifier.clone(),
            None => new_name().1,
        };
        self.deliver(&board, &identifier, view)?;
        self.up = Some(Indicator {
            identifier,
            text: view.text.clone(),
            paused: view.paused,
        });
        return Ok(());
    }

    /// Show `view`.
    /// A view that reads the same as the one up is not delivered again:
    /// the percent has no place on this system.
    ///
    /// # Errors
    /// The system's refusal,
    /// or no answer in time.
    pub fn update(
        &mut self,
        view: &ProgressView,
    ) -> Result<(), NotificationError> {
        let Some(indicator) = self.up.as_ref() else {
            tracing::debug!("progress update dropped: no indicator is open");
            return Ok(());
        };
        if indicator.text == view.text && indicator.paused == view.paused {
            return Ok(());
        }
        let identifier = indicator.identifier.clone();
        let board = (self.connect)()?;
        self.deliver(&board, &identifier, view)?;
        self.up = Some(Indicator {
            identifier,
            text: view.text.clone(),
            paused: view.paused,
        });
        return Ok(());
    }

    /// Withdraw the indicator,
    /// however the job ended.
    /// A failure is then told:
    /// nobody asked for it,
    /// so it may not end without a word (D148).
    /// Its message is an ordinary notification of its own,
    /// also when no indicator is up
    /// (the person may have dismissed it).
    ///
    /// # Errors
    /// `NoService`;
    /// for a failure also `NotAskedYet`,
    /// `Refused`,
    /// `NoAnswer` or the system's refusal.
    pub fn close(
        &mut self,
        end: &ProgressEnd,
    ) -> Result<(), NotificationError> {
        // `.take()` moves the value out and leaves `None`.
        if let Some(indicator) = self.up.take() {
            self.connect_and_withdraw(&indicator.identifier)?;
        } else {
            tracing::debug!("progress close: no indicator is open");
        }
        // `if let` runs only for the `Failed` case and takes its message out.
        if let ProgressEnd::Failed(message) = end {
            return self.tell_failure(message);
        }
        return Ok(());
    }

    /// Post why the job failed under an identifier of its own;
    /// it is never replaced or withdrawn.
    fn tell_failure(
        &self,
        message: &str,
    ) -> Result<(), NotificationError> {
        let board = (self.connect)()?;
        board.allowed()?;
        let request = Request {
            identifier: new_name().1,
            title: self.look.title.clone(),
            body: message.to_string(),
            arrival: Arrival::Shown,
            sound: Sound::Allowed,
            category: None,
        };
        return board.put(request, None);
    }

    /// Forget the indicator without a call.
    pub fn forget(&mut self) {
        if let Some(indicator) = self.up.take()
            && let Ok(board) = (self.connect)()
        {
            board.forget(&indicator.identifier);
        }
    }

    /// What the person did,
    /// if it is about the indicator that is up.
    pub fn read(
        &mut self,
        signal: &ProgressSignal,
    ) -> Option<ProgressAction> {
        if !self.up.as_ref().is_some_and(|indicator| return indicator.identifier == signal.identifier) {
            tracing::debug!("answer ignored: not the indicator that is up");
            return None;
        }
        return match &signal.heard {
            Heard::Button(key) if key == PAUSE => Some(ProgressAction::PauseAsked),
            Heard::Button(key) if key == RESUME => Some(ProgressAction::ResumeAsked),
            Heard::Button(_) => None,
            Heard::Dismissed => {
                // An update may have delivered it again between the dismissal and this reading,
                // and `close` would no longer know of it.
                if let Err(error) = self.connect_and_withdraw(&signal.identifier) {
                    tracing::debug!(error = %error, "the dismissed indicator could not be withdrawn");
                }
                self.up = None;
                Some(ProgressAction::Dismissed)
            }
        };
    }
}

/// Tests of the indicator on a recording center.
#[cfg(test)]
#[path = "progress_tests.rs"]
mod tests;
