//! What:
//!     Writes an answer as lines of text:
//!     one word that says what happened,
//!     then what belongs to it.
//! Why:
//!     Text is the one thing every language reads from C without agreeing on a memory layout first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! 'stable\nfs-uuid\nfs-uuid_1bb3d23e\n' // an empty reason
//! 'runtime\ndevice-number\ndevice-number_82\nno fs-uuid: ...'
//! 'unsupported\nfreebsd'
//! 'failed\ncannot read the path /missing: ...'
//! ```

/// What:
///     The two things a resolution can end with.
/// Why:
///     This file only puts them into words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FsIdError, type FsIdResolution } from 'monochromatic-fs-id';
/// ```
use monochromatic_fs_id::{
    FsIdError,
    FsIdResolution,
};

/// What:
///     The text of one outcome.
///     `Result` holds either the answer or the error,
///     and `&` borrows it.
/// Why:
///     The part that may hold any character,
///     a reason or a message,
///     comes last and runs to the end,
///     so line breaks inside it need no escaping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerText(outcome: FsIdResolution | FsIdError): string
/// ```
pub(crate) fn answer_text(outcome: &Result<FsIdResolution, FsIdError>) -> String {
    // `match` looks inside: `Ok` is the answer and `Err` the error.
    match outcome {
        Ok(resolution) => {
            return format!(
                "{}\n{}\n{}\n{}",
                if resolution.is_stable() {
                    "stable"
                } else {
                    "runtime"
                },
                resolution.source.name(),
                resolution.value,
                // `as_deref` lends the reason as `&str`, and `unwrap_or_default` makes a missing one empty.
                resolution.reason.as_deref().unwrap_or_default()
            );
        }
        Err(FsIdError::UnsupportedOperatingSystem(name)) => return format!("unsupported\n{name}"),
        Err(error) => return format!("failed\n{error}"),
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "answer_text_tests.rs"]
mod tests;
