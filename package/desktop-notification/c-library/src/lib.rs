//! What:
//!     The functions a program in another language calls,
//!     in the form C uses.
//!     They only translate:
//!     every rule about notifications is in the crate `monochromatic-desktop-notification`.
//! Why:
//!     `@monochromatic-dev/desktop-notification-core` opens this library with `node:ffi`.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `answer_text.rs`:
//!   writes the outcome of a post as lines of text.
//! - `request.rs`:
//!   reads the JSON a caller hands over.
//! - `kept_notifications.rs`:
//!   keeps what may be withdrawn later,
//!   and withdraws it.
//! - `posting.rs`:
//!   posts one request and turns a panic into an answer.
//! - `functions_called_from_c.rs`:
//!   the functions in the form C uses,
//!   and the thread each post and each withdrawal runs on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { desktopNotificationStart, desktopNotificationStartWithdrawing, desktopNotificationTake, desktopNotificationFreeText };
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Writes the outcome of a post as lines of text.
mod answer_text;
/// The functions in the form C uses,
/// and the thread each post runs on.
mod functions_called_from_c;
/// Keeps what may be withdrawn later,
/// and withdraws it.
mod kept_notifications;
/// Posts one request and turns a panic into an answer.
mod posting;
/// Reads the JSON a caller hands over.
mod request;

/// What:
///     `pub use` offers names of one of this library's own files to whoever uses the library.
/// Why:
///     These are the whole of what another language sees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './functions_called_from_c.ts';
/// ```
pub use functions_called_from_c::{
    Ticket,
    desktop_notification_free_text,
    desktop_notification_start,
    desktop_notification_start_withdrawing,
    desktop_notification_take,
};
