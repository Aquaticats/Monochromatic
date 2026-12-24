//! The seam between this crate and `UNUserNotificationCenter`:
//! a `trait` (TypeScript's `interface`) with the calls the crate makes,
//! and the plain values it hands over.
//! The system sits behind it in `system_center.rs`,
//! and a recording stand-in in the tests,
//! so the order of calls,
//! the errors and the presses are tested without the system.

/// What:
///     `Button` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     A set of buttons is registered with the center.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Button } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Button;

/// What:
///     `Permission` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     Reading the settings answers with one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Permission } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Permission;

/// What:
///     `Sound` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     A request says whether it may be heard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Sound } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Sound;

/// What:
///     `NotificationError` is this crate's closed set of reasons a notification could not be had.
/// Why:
///     The calls in this file fail with one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NotificationError } from '../what_every_system_shares/notification_error';
/// ```
use crate::what_every_system_shares::notification_error::NotificationError;

/// How a notification arrives.
///
/// What:
///     `#[derive(...)]` has the compiler write the named abilities for the type below:
///     `Clone` and `Copy`
///     (may be duplicated),
///     `Debug` (printable in logs and tests),
///     `PartialEq` and `Eq` (comparable with `==`).
///     `pub` makes it visible outside this file.
///     An `enum` is a type with a closed set of cases.
/// Why:
///     Two ways of arriving,
///     and no third.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Arrival = 'quiet' | 'shown';
/// ```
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
///
/// What:
///     A `struct` is a record with named fields.
///     `String` is a text this value owns;
///     its sibling `&str`
///     is a borrowed view of someone else's text.
/// Why:
///     A request is kept after the call that made it,
///     so it owns its texts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Request = { identifier: string; title: string; body: string; arrival: Arrival; sound: Sound; category?: string };
/// ```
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
    ///
    /// What:
    ///     `Option<String>` is a text or nothing:
    ///     the case `Some(text)` or the case `None`.
    /// Why:
    ///     A notification may have no buttons.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// category: string | undefined;
    /// ```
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
    ///
    /// What:
    ///     `Vec<Button>` is a growable list;
    ///     its siblings are the borrowed `&[Button]` and the fixed `[Button; N]`.
    /// Why:
    ///     The list is owned,
    ///     because the category outlives the call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// buttons: Button[];
    /// ```
    pub buttons: Vec<Button>,
    /// Whether the person's dismissing the notification is reported too.
    pub reports_dismissal: bool,
}

/// What the crate asks of the system's notification center.
/// `Send + Sync` says one center may be used from several threads.
///
/// What:
///     A `trait` is an interface.
///     `: Send + Sync` demands that whoever implements it may be handed to another
///     thread (`Send`) and used by several at once (`Sync`);
///     the compiler checks both.
/// Why:
///     Posts come from an app's notifier thread and presses are handled on another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Center { /* the methods below */ }
/// ```
pub trait Center: Send + Sync {
    /// Read the permission;
    /// asks the person nothing.
    ///
    /// # Errors
    /// No answer in time.
    ///
    /// What:
    ///     `fn` declares a method;
    ///     `&self` lends the object to it for reading.
    ///     `Result<T, E>` is either `Ok(value)`
    ///     or `Err(reason)`:
    ///     Rust has no `throw`,
    ///     so a failure is a returned value.
    /// Why:
    ///     The caller has to look at the failure to get at the permission.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// permission(): Permission; // may throw NotificationError
    /// ```
    fn permission(&self) -> Result<Permission, NotificationError>;

    /// Put the permission question to the person and wait a bounded time for the answer.
    ///
    /// # Errors
    /// No answer in time,
    /// or the system's refusal to ask.
    // `()` is "no value", TS's `void`.
    fn request_authorization(&self) -> Result<(), NotificationError>;

    /// Register every set of buttons;
    /// the call replaces what was registered before.
    /// `&[Category]` lends the list.
    fn set_categories(
        &self,
        // What:
        //     `&[Category]` borrows a list: it can be read, not kept or changed.
        // Why:
        //     The center copies what it needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // categories: readonly Category[]
        // ```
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
        // What:
        //     `&str` borrows a text; `String` would hand over an owned one.
        // Why:
        //     Only read during the call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // identifier: string
        // ```
        identifier: &str,
    );
}
