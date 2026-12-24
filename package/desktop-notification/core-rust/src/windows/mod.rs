//! Windows:
//! not built yet.
//! Every function is here,
//! with the same shape as Linux's,
//! and answers `NotificationError::NotBuilt`,
//! which is logged as a debug line and never as a warning.
//! The run that builds Windows changes this folder only.

/// Imports what the app says of itself and of one notification.
use crate::what_every_system_shares::notice::{
    AppIdentity,
    Notice,
    Permission,
};
/// Imports the reason every call answers with.
use crate::what_every_system_shares::notification_error::NotificationError;
/// Imports the one warning of a poster.
use crate::what_every_system_shares::one_warning::OneWarning;
/// Imports what a press calls.
use crate::what_every_system_shares::press::OnPress;
/// Imports the app's words,
/// what is shown,
/// how it ends and what the person did.
use crate::what_every_system_shares::progress_view::{
    ProgressAction,
    ProgressEnd,
    ProgressLook,
    ProgressView,
};

/// A notification that is up.
/// None can exist yet.
pub struct Shown {
    /// The number the log names it by.
    id: u32,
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
    /// The one warning of this poster.
    warning: OneWarning,
}

/// Methods of `Poster`.
impl Poster {
    /// Build a poster;
    /// nothing is asked of the system yet.
    /// `_identity` begins with `_` because nothing reads it yet.
    pub fn session(_identity: AppIdentity) -> Poster {
        // `default()` is the value that has not warned.
        return Poster {
            warning: OneWarning::default(),
        };
    }

    /// Whether the person lets the app notify them.
    pub fn permission(&self) -> Permission {
        return Permission::NothingToAsk;
    }

    /// Ask the person for the permission.
    pub fn ask_permission(&mut self) -> Permission {
        return self.permission();
    }

    /// Whether the one warning was logged.
    pub fn warned(&self) -> bool {
        return self.warning.warned();
    }

    /// Log a failure.
    pub fn failed(
        &mut self,
        what: &'static str,
        error: &NotificationError,
    ) {
        self.warning.failed(what, error);
    }

    /// Put up a new notification.
    ///
    /// # Errors
    /// Always `NotBuilt`.
    pub fn post(
        &mut self,
        _notice: &Notice,
        _on_press: Option<OnPress>,
    ) -> Result<Shown, NotificationError> {
        // `Err` is the failure case of `Result`.
        return Err(NotificationError::NotBuilt);
    }

    /// Put `notice` where `shown` is.
    ///
    /// # Errors
    /// Always `NotBuilt`.
    pub fn replace(
        &mut self,
        _shown: &mut Shown,
        _notice: &Notice,
    ) -> Result<(), NotificationError> {
        return Err(NotificationError::NotBuilt);
    }

    /// Take a notification down.
    ///
    /// # Errors
    /// Always `NotBuilt`.
    pub fn withdraw(
        &mut self,
        _shown: &Shown,
    ) -> Result<(), NotificationError> {
        return Err(NotificationError::NotBuilt);
    }
}

/// Something heard about an indicator.
/// An `enum` with no case has no value:
/// nothing is heard yet.
#[derive(Clone, Debug)]
pub enum ProgressSignal {}

/// The progress of a running job.
pub struct ProgressNotification {}

/// Methods of `ProgressNotification`.
impl ProgressNotification {
    /// Build it with nothing shown;
    /// `_forward` is what a signal will be handed to.
    pub fn session(
        _look: ProgressLook,
        _forward: impl Fn(ProgressSignal) -> bool + Send + Sync + 'static,
    ) -> ProgressNotification {
        return ProgressNotification {};
    }

    /// Put the indicator up.
    ///
    /// # Errors
    /// Always `NotBuilt`.
    pub fn open(
        &mut self,
        _view: &ProgressView,
    ) -> Result<(), NotificationError> {
        return Err(NotificationError::NotBuilt);
    }

    /// Show `view`;
    /// with nothing up there is nothing to do.
    ///
    /// # Errors
    /// None.
    pub fn update(
        &mut self,
        _view: &ProgressView,
    ) -> Result<(), NotificationError> {
        // `Ok(())` is success with nothing to hand back.
        return Ok(());
    }

    /// Take the indicator down;
    /// with nothing up there is nothing to do.
    ///
    /// # Errors
    /// None.
    pub fn close(
        &mut self,
        _end: &ProgressEnd,
    ) -> Result<(), NotificationError> {
        return Ok(());
    }

    /// Forget the indicator.
    pub fn forget(&mut self) {}

    /// What the person did.
    pub fn read(
        &mut self,
        signal: &ProgressSignal,
    ) -> Option<ProgressAction> {
        // A `match` with no case is allowed because no value of the type exists.
        match *signal {}
    }
}
