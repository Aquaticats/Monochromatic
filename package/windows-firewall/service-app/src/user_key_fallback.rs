//! What:
//!     A unique connection key for a client whose user identity could not be read.
//! Why:
//!     Clients without an identity must not share places with honest users or with each other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function unknownUserKey(sequence: number): string
//! ```

/// What:
///     `unknown_user_key` names one connection's fallback bucket.
/// Why:
///     Every unidentified connection gets its own bucket instead of one shared "unknown" bucket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unknownUserKey(sequence: number): string
/// ```
pub fn unknown_user_key(sequence: u64) -> String {
    return format!("anonymous-{sequence}");
}

/// What:
///     `mod tests` declares the sidecar fallback key controls.
/// Why:
///     The uniqueness rule is pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `user_key_fallback_tests.rs` beside `user_key_fallback.rs`.
/// ```
#[cfg(test)]
#[path = "user_key_fallback_tests.rs"]
mod tests;
