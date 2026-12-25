//! What:
//!     Writes the outcome of a post or a withdrawal as lines of text:
//!     the word `shown`,
//!     and for a notification that can be withdrawn its number;
//!     the word `withdrawn`;
//!     or the word `failed`,
//!     then one word for the reason,
//!     then the words of the error.
//! Why:
//!     Text is the one thing every language reads from C without agreeing on a memory layout first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! 'shown'
//! 'shown\n1'
//! 'withdrawn'
//! 'failed\nno-service\nno notification service: ...'
//! ```

/// What:
///     `NotificationError` is the crate's list of reasons a notification could not be had.
/// Why:
///     This file only puts each reason into a word the other language can read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type NotificationError } from 'monochromatic-desktop-notification';
/// ```
use monochromatic_desktop_notification::NotificationError;
/// What:
///     Text as C keeps it,
///     which ends at the first zero byte.
///     `CString` owns such text;
///     Rust's own `String` knows its length instead and may hold zero bytes.
/// Why:
///     The answer crosses to the other language in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain string; `node:ffi` converts it.
/// ```
use std::ffi::CString;

/// What:
///     `&str` is a borrowed view of text (its sibling `String` owns one),
///     and `const` is a value built into the program.
/// Why:
///     The whole answer of a post that reached the screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHOWN = 'shown';
/// ```
pub(crate) const SHOWN: &str = "shown";

/// The whole answer of a withdrawal the notification server took.
pub(crate) const WITHDRAWN: &str = "withdrawn";

/// What:
///     The answer of a post that can be withdrawn.
///     `u32` is a whole number from zero up (its sibling `i32` has negative ones,
///     and `u64` reaches further than anyone posts).
/// Why:
///     The caller names the notification by this number when it withdraws it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shownAndKept = (number: number): string => `shown\n${number}`;
/// ```
pub(crate) fn shown_and_kept(number: u32) -> String {
    // `format!` builds a new owned text, as a template literal does.
    return format!("{SHOWN}\n{number}");
}

/// What:
///     The text of a failure.
///     `pub(crate)` lets the other files of this library call it and nothing outside.
/// Why:
///     The words may hold any character,
///     so they come last and run to the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failed(reason: string, words: string): string
/// ```
pub(crate) fn failed(
    reason: &str,
    words: &str,
) -> String {
    // `format!` again builds the text.
    return format!("failed\n{reason}\n{words}");
}

/// What:
///     The text of a failure the crate reported.
///     `&` borrows the error:
///     this function only reads it.
/// Why:
///     A caller can act on the reason,
///     and reads the crate's own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notificationFailed(error: NotificationError): string
/// ```
pub(crate) fn notification_failed(error: &NotificationError) -> String {
    // What:     `match` looks at which case the error is; `(_)` ignores the words the case carries.
    // Why:      Each case gets the word the TypeScript package knows it by.
    //           A case the crate adds stops this file from compiling until it has a word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reason = reasonByKind[error.kind];
    // ```
    let reason: &str = match error {
        NotificationError::NoService(_) => "no-service",
        NotificationError::Refused(_) => "refused",
        NotificationError::NotAskedYet => "not-asked-yet",
        NotificationError::NoAnswer(_) => "no-answer",
        NotificationError::NotBuilt => "not-built",
        NotificationError::Other(_) => "other",
    };
    // What:     `.to_string()` writes the error as the crate words it, and `&` lends that text.
    // Why:      The caller reads why, in the crate's words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return failed(reason, String(error));
    // ```
    return failed(reason, &error.to_string());
}

/// What:
///     A text in the form C uses,
///     with a replacement mark for every zero byte inside.
/// Why:
///     A zero byte would end the text early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cText = (text: string): string => text.replaceAll('\0', '\uFFFD');
/// ```
pub(crate) fn c_text(text: &str) -> CString {
    // `CString::new` fails only for a zero byte, which the replacement removes; `unwrap_or_default`
    // therefore never gives its empty text.
    return CString::new(text.replace('\0', "\u{fffd}")).unwrap_or_default();
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "answer_text_tests.rs"]
mod tests;
