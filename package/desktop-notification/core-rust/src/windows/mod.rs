//! Windows:
//! toast notifications through the `windows` crate,
//! for a program that was not installed as a package.
//! No process is started for a notification and no window is opened.
//!
//! An app is registered once with `register`,
//! and the registration is undone with `unregister`;
//! until then every post answers `NoService`.
//! Nothing here registers by itself.
//!
//! The files,
//! each using only those listed before it:
//! `toast_xml`,
//! `toast_errors`,
//! `registration`,
//! `posted_toast`,
//! `poster`,
//! `progress`.

/// The XML of a toast and what its presses say.
mod toast_xml;
/// What a failed call of Windows means to the caller.
mod toast_errors;
/// The app's registration and its undoing.
mod registration;
/// One toast:
/// shown,
/// shown again,
/// updated,
/// removed.
mod posted_toast;
/// Post,
/// replace and withdraw.
mod poster;
/// The progress of a running job.
mod progress;

/// Offers the registration,
/// which Windows alone needs.
pub use registration::{
    register,
    unregister,
};
/// Offers what every system has.
pub use poster::{
    Poster,
    Shown,
};
/// Offers the progress of a job.
pub use progress::{
    ProgressNotification,
    ProgressSignal,
};

/// Tests that show real toasts in a signed-in session.
#[cfg(test)]
#[path = "real_toast_tests.rs"]
mod real_toast_tests;
