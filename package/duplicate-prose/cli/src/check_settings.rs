//! What:
//!     The named setting of the `check` command:
//!     the default base revision.
//! Why:
//!     The brief and the accepted plan name this value,
//!     so tests and code read it from a named constant instead of repeating `main`.
//!     The place rule's shared cut-offs live beside the rule in `place_rule.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // checkSettings.ts
//! export const CHECK_DEFAULT_BASE = 'main';
//! ```

/// What:
///     The revision a check compares the working tree with when `--base` is absent.
/// Why:
///     The brief names `main` as the default base revision of a change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECK_DEFAULT_BASE = 'main';
/// ```
pub const CHECK_DEFAULT_BASE: &str = "main";
