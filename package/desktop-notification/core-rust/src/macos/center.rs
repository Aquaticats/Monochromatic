//! The seam between this crate and `UNUserNotificationCenter`:
//! a `trait` (TypeScript's `interface`) with the calls the crate makes,
//! and the plain values it hands over.
//! The system sits behind it in `system_center.rs`,
//! and a recording stand-in in the tests,
//! so the order of calls,
//! the errors and the presses are tested without the system.

/// Imports one button,
/// the sound choice and the permission.
use crate::what_every_system_shares::notice::{
    Button,
    Permission,
    Sound,
};
/// Imports the reason a call can fail with.
use crate::what_every_system_shares::notification_error::NotificationError;

/// How a notification arrives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrival {
    /// Into Notification Center alone:
    /// no banner,
    /// no sound,
    /// the screen stays dark.
    Quiet,
    /// As the person's alert style shows notifications.
    Shown,
}

/// One notification as the center is given it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    /// The name by which a later request replaces it and a removal takes it down.
    pub identifier: String,
    /// The bold line.
    pub title: String,
    /// The text under it.
    pub body: String,
    /// Whether it shows a banner.
    pub arrival: Arrival,
    /// Whether it may make a sound.
    pub sound: Sound,
    /// The name of its set of buttons;
    /// `None` (TypeScript's `undefined`) for none.
    pub category: Option<String>,
}

/// A registered set of buttons;
/// macOS calls it a category.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Category {
    /// The name a request picks it by.
    pub identifier: String,
    /// The buttons;
    /// `Vec` is a growable list.
    pub buttons: Vec<Button>,
    /// Whether the person's dismissing the notification is reported too.
    pub reports_dismissal: bool,
}

/// What the crate asks of the system's notification center.
/// `Send + Sync` says one center may be used from several threads.
pub trait Center: Send + Sync {
    /// Read the permission;
    /// asks the person nothing.
    ///
    /// # Errors
    /// No answer in time.
    fn permission(&self) -> Result<Permission, NotificationError>;

    /// Put the permission question to the person and wait a bounded time for the answer.
    ///
    /// # Errors
    /// No answer in time,
    /// or the system's refusal to ask.
    fn request_authorization(&self) -> Result<(), NotificationError>;

    /// Register every set of buttons;
    /// the call replaces what was registered before.
    /// `&[Category]` lends the list.
    fn set_categories(
        &self,
        categories: &[Category],
    );

    /// Deliver a request now;
    /// one with a known identifier replaces its notification.
    ///
    /// # Errors
    /// The system's refusal,
    /// or no answer in time.
    fn add(
        &self,
        request: &Request,
    ) -> Result<(), NotificationError>;

    /// Take the notification of an identifier out of Notification Center.
    fn remove(
        &self,
        identifier: &str,
    );
}
