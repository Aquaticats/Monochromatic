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
/// The app's registration and its undoing.
mod registration;
/// What a failed call of Windows means to the caller.
mod toast_errors;
/// What:
///     The XML of a toast and what its presses say.
///     `mod name;` takes in the file `name.rs` as a part of this folder;
///     it is private unless `pub`.
/// Why:
///     The XML is built apart from the calls into Windows,
///     so it can be tested alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './name';
/// ```
mod toast_xml;

/// What:
///     Offers what every system has.
///     `pub use` passes a name on,
///     so callers reach it from here and not from the file that declares it.
/// Why:
///     `lib.rs` passes on the names every system has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { name } from './file';
/// ```
pub use poster::{
    Poster,
    Shown,
};
/// Offers the progress of a job.
pub use progress::{
    ProgressNotification,
    ProgressSignal,
};
/// What:
///     Offers the registration,
///     which Windows alone needs.
///     `pub use` passes a name on,
///     so callers reach it from here and not from the file that declares it.
/// Why:
///     Windows alone needs a registration,
///     so it is offered under `windows::`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { name } from './file';
/// ```
pub use registration::{
    register,
    register_toast_body_scheme,
    unregister,
    unregister_toast_body_scheme,
};
/// Offers the toast click scheme's name and the test that recognizes it.
pub use toast_xml::{
    TOAST_BODY_ADDRESS,
    TOAST_BODY_SCHEME,
    names_toast_body_scheme,
};

/// What:
///     Tests that show real toasts in a signed-in session.
///     `#[cfg(test)]` compiles the next item only for tests;
///     `#[path]` names the file the module is read from.
/// Why:
///     These tests show real toasts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // progress.test.ts beside progress.ts
/// ```
#[cfg(test)]
#[path = "real_toast_tests.rs"]
mod real_toast_tests;
