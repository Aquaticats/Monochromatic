//! Why a notification could not be had,
//! the same on every system.

/// What:
///     `NotificationError` is one of a closed set of reasons;
///     an `enum` is TypeScript's union of named cases,
///     and a `String` in brackets is a value the case carries.
/// Why:
///     A caller can act on the reason,
///     and the log gets the system's own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NotificationError = { kind: 'noService' | 'refused' | 'noAnswer' | 'other'; words: string }
///   | { kind: 'notAskedYet' | 'notBuilt' };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotificationError {
    /// Nothing on this system takes notifications.
    NoService(
        /// The system's words.
        String,
    ),
    /// The person,
    /// or a rule of the system,
    /// does not let this app notify.
    Refused(
        /// The system's words.
        String,
    ),
    /// The person has not been asked for the permission yet:
    /// call `ask_permission` first.
    NotAskedYet,
    /// No answer came in the time a step may take.
    NoAnswer(
        /// The system's words.
        String,
    ),
    /// This crate cannot notify on this system yet.
    NotBuilt,
    /// Anything else.
    Other(
        /// The system's words.
        String,
    ),
}

/// The words for a log line;
/// `Display` is Rust's `toString`.
impl std::fmt::Display for NotificationError {
    /// Writes the words of the case.
    fn fmt(
        &self,
        // `&mut` lends the output to be written into; `'_` leaves its lifetime to the compiler.
        out: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        // `match` picks the words of each case; `write!` writes them.
        return match self {
            NotificationError::NoService(words) => write!(out, "no notification service: {words}"),
            NotificationError::Refused(words) => write!(out, "notifications are refused: {words}"),
            NotificationError::NotAskedYet => {
                write!(out, "the permission to notify was not asked for yet")
            }
            NotificationError::NoAnswer(words) => write!(out, "no answer in time: {words}"),
            NotificationError::NotBuilt => {
                write!(out, "notifications are not built for this system yet")
            }
            NotificationError::Other(words) => write!(out, "{words}"),
        };
    }
}

/// Makes it an error like any other,
/// so it passes through `?` into general error types.
impl std::error::Error for NotificationError {}
