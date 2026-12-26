//! What:
//!     The named settings of the `check` command:
//!     the default base revision,
//!     the first model's threshold for asking the second model,
//!     and the second model's threshold for showing a pair.
//! Why:
//!     The brief and the accepted plan name each value,
//!     so tests and code read them from named constants instead of repeating numbers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // checkSettings.ts
//! export const CHECK_DEFAULT_BASE = 'main';
//! export const CHECK_SECOND_MODEL_THRESHOLD = 0.55;
//! export const CHECK_SHOW_THRESHOLD = 0.62;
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

/// What:
///     The averaged `rerank-3-lite` score from which a check asks `rerank-2.5`.
/// Why:
///     The accepted plan's "Which pairs the second model reads" section says the first value was 0.55
///     and that the check looks at few passages,
///     so it can use the lower value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECK_SECOND_MODEL_THRESHOLD = 0.55;
/// ```
pub const CHECK_SECOND_MODEL_THRESHOLD: f64 = 0.55;

/// What:
///     The averaged `rerank-2.5` score from which a check shows a pair.
/// Why:
///     The accepted plan's "Which score decides" section says the check of a change shows pairs from 0.62 up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECK_SHOW_THRESHOLD = 0.62;
/// ```
pub const CHECK_SHOW_THRESHOLD: f64 = 0.62;
