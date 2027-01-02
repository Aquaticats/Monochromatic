//! What:
//!     The one answer an unreadable index gives.
//! Why:
//!     A cut off file,
//!     another format version or a changed byte must never become a wrong place,
//!     so every reader returns this value instead.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index-error.ts
//! export class IndexUnreadable extends Error {}
//! ```

/// What:
///     `IndexUnreadable` reports that the bytes are no index this crate can read.
///     A unit struct holds no fields (its sibling tuple struct wraps values).
/// Why:
///     The caller builds the index anew on this answer,
///     and needs no reason to decide that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class IndexUnreadable extends Error {}
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IndexUnreadable;

/// What:
///     The message printed when an unreadable index is formatted.
/// Why:
///     One sentence tells a reader both that nothing was read and that rebuilding fixes it.
pub const UNREADABLE_INDEX_MESSAGE: &str = "this is no index I can read";

/// What:
///     `Display` prints the fixed message for an `IndexUnreadable` value.
/// Why:
///     `to_string` and error reporting use the `Display` trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Error subclasses carry their message in the constructor.
/// ```
impl std::fmt::Display for IndexUnreadable {
    /// What:
    ///     Writes `UNREADABLE_INDEX_MESSAGE` into the formatter.
    /// Why:
    ///     `Display` requires this method,
    ///     and every damaged index gives the same words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toString(): string { return 'this is no index I can read'; }
    /// ```
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter.write_str(UNREADABLE_INDEX_MESSAGE);
    }
}

/// What:
///     `Error` marks `IndexUnreadable` as a standard error value.
/// Why:
///     A caller can put it in `Box<dyn Error>` or use `?` across error types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Extending Error marks the class as an error.
/// ```
impl std::error::Error for IndexUnreadable {}
