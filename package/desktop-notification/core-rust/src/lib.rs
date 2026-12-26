//! System notifications for a desktop app:
//! post one,
//! replace it,
//! withdraw it;
//! lasting or going by itself;
//! with buttons that call back;
//! and the progress of a running job.
//! A server that is silent,
//! refuses or is missing holds nobody up:
//! every step is bounded,
//! and the app is warned once.
//! Nothing takes the place of a notification that cannot appear.
//!
//! `Poster`,
//! `Shown`,
//! `ProgressNotification` and `ProgressSignal` exist on Linux,
//! macOS and Windows with the same functions.
//! Linux,
//! macOS and Windows are built.
//! `README.md` says what each does.
//!
//! The folders,
//! each using only those listed before it:
//! `what_every_system_shares`,
//! then the one of this system (`linux`,
//! `macos` or `windows`).

/// What is the same on every system.
mod what_every_system_shares;

// The one place where a system is chosen: `#[cfg(...)]` compiles the next item for that system only,
// and `as this_system` gives the chosen folder one name.

/// Linux;
/// public,
/// because what speaks D-Bus is offered here and nowhere else.
#[cfg(target_os = "linux")]
pub mod linux;
/// The Linux folder under the one name.
#[cfg(target_os = "linux")]
use linux as this_system;

/// macOS.
#[cfg(target_os = "macos")]
mod macos;
/// The macOS folder under the one name.
#[cfg(target_os = "macos")]
use macos as this_system;

/// Windows;
/// public,
/// because the registration that Windows alone needs is offered here.
#[cfg(windows)]
pub mod windows;
/// The Windows folder under the one name;
/// `self::` says the folder,
/// not the library of the same name.
#[cfg(windows)]
use self::windows as this_system;

/// Offers what the running system has.
pub use this_system::{
    Poster,
    ProgressNotification,
    ProgressSignal,
    Shown,
};
/// The COM class id Windows activates when a toast is clicked.
pub const WINDOWS_TOAST_ACTIVATOR_CLASS_ID: &str = "{6530226E-3368-47D6-8C3E-A6292772AEC8}";

/// Offers what every system shares.
pub use what_every_system_shares::{
    body_clicks::hear_body_clicks,
    joining_no_longer_than,
    notice,
    notification_error::NotificationError,
    notifier_thread,
    press::{
        OnPress,
        on_press,
    },
    progress_view,
};
