//! One app's way to post notifications on macOS.
//! Every call blocks its thread for a bounded time at most,
//! so an app calls it from a thread of its own (`notifier_thread.rs`).

/// Imports the shared pointer through which the callback is held.
use std::sync::Arc;

/// Imports the board,
/// what it reports and what it is given.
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
/// Imports what the app says of itself and of one notification.
use crate::what_every_system_shares::notice::{
    AppIdentity,
    Notice,
    Permission,
    Urgency,
};
/// Imports the reason a call can fail with.
use crate::what_every_system_shares::notification_error::NotificationError;
/// Imports the one warning of a poster.
use crate::what_every_system_shares::one_warning::OneWarning;
/// Imports what a press calls.
use crate::what_every_system_shares::press::OnPress;

/// A notification that is up.
pub struct Shown {
    /// The number the log names it by.
    id: u32,
    /// The name the system knows it by.
    identifier: String,
    /// What a press calls;
    /// `None` for a notification whose presses nobody hears.
    on_press: Option<OnPress>,
}

/// Methods of `Shown`.
impl Shown {
    /// The number the log names it by.
    pub fn id(&self) -> u32 {
        return self.id;
    }
}

/// One app's way to post notifications.
pub struct Poster {
    /// Hands out the board.
    connect: Connect,
    /// The one warning of this poster.
    warning: OneWarning,
}

/// Methods of `Poster`.
impl Poster {
    /// Build a poster;
    /// nothing is asked of the system yet.
    /// macOS takes the app's name and icon from its bundle,
    /// so nothing of `_identity` is sent.
    pub fn session(_identity: AppIdentity) -> Poster {
        return Poster::on_board(Box::new(shared_board));
    }

    /// The same on a board of the caller's choosing.
    pub(super) fn on_board(connect: Connect) -> Poster {
        return Poster {
            connect,
            warning: OneWarning::default(),
        };
    }

    /// Whether the person lets the app notify them;
    /// asks nothing.
    /// `NothingToAsk` when the system cannot say:
    /// there is no center,
    /// or it does not answer.
    pub fn permission(&self) -> Permission {
        return (self.connect)()
            .and_then(|board| return board.permission())
            .unwrap_or_else(|error| {
                tracing::debug!(error = %error, "the notification permission could not be read");
                return Permission::NothingToAsk;
            });
    }

    /// Ask the person for the permission;
    /// the only call that asks.
    /// An answer that takes longer than a step may is read by a later `permission`.
    pub fn ask_permission(&mut self) -> Permission {
        let asked = (self.connect)().and_then(|board| return board.ask_permission());
        return asked.unwrap_or_else(|error| {
            tracing::debug!(error = %error, "the notification permission question was not answered");
            return self.permission();
        });
    }

    /// Whether the one warning was logged.
    pub fn warned(&self) -> bool {
        return self.warning.warned();
    }

    /// Log the first failure as a warning and the later ones as debug lines.
    pub fn failed(
        &mut self,
        what: &'static str,
        error: &NotificationError,
    ) {
        self.warning.failed(what, error);
    }

    /// Put up a new notification.
    /// `on_press` is called from a thread of the crate's when one of its buttons is pressed.
    ///
    /// # Errors
    /// `NoService`,
    /// `NotAskedYet`,
    /// `Refused`,
    /// `NoAnswer` or the system's refusal;
    /// nothing is shown then.
    pub fn post(
        &mut self,
        notice: &Notice,
        on_press: Option<OnPress>,
    ) -> Result<Shown, NotificationError> {
        let (id, identifier) = new_name();
        let mut shown = Shown {
            id,
            identifier,
            on_press,
        };
        self.replace(&mut shown, notice)?;
        return Ok(shown);
    }

    /// Put `notice` where `shown` is.
    /// A notification the person has dismissed comes back.
    ///
    /// # Errors
    /// As `post`.
    pub fn replace(
        &mut self,
        shown: &mut Shown,
        notice: &Notice,
    ) -> Result<(), NotificationError> {
        let board: Arc<Board> = (self.connect)()?;
        board.allowed()?;
        let request = Request {
            identifier: shown.identifier.clone(),
            title: notice.title.clone(),
            body: notice.body.clone(),
            // Low urgency waits in the list; `Lifetime` has no counterpart, the person's alert style rules.
            arrival: match notice.urgency {
                Urgency::Low => Arrival::Quiet,
                Urgency::Normal => Arrival::Shown,
            },
            sound: notice.sound,
            category: None,
        };
        // Buttons nobody would hear are left out.
        let buttons = shown.on_press.as_ref().filter(|_| return !notice.buttons.is_empty()).map(|on_press| {
            let call = Arc::clone(on_press);
            return Buttons {
                offered: notice.buttons.clone(),
                after_press: notice.after_press,
                reports_dismissal: false,
                hearer: Arc::new(move |heard| {
                    if let Heard::Button(key) = heard {
                        call(&key);
                    }
                }),
            };
        });
        return board.put(request, buttons);
    }

    /// Take a notification down;
    /// the person may have closed it already.
    ///
    /// # Errors
    /// `NoService`.
    pub fn withdraw(
        &mut self,
        shown: &Shown,
    ) -> Result<(), NotificationError> {
        (self.connect)()?.withdraw(&shown.identifier);
        return Ok(());
    }
}

/// Tests of the poster on a recording center.
#[cfg(test)]
#[path = "poster_tests.rs"]
mod tests;
