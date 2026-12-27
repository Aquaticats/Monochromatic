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

/// What:
///     The old name `report_scores.rs` imports while another writer still owns that file,
///     now pointing at the shared step 6 people-facing cut-off instead of a check setting.
/// Why:
///     `report_scores.rs` must stay untouched in this branch,
///     and its dismissal check must read the same cut-off check now uses once the report branch lands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECK_SHOW_THRESHOLD = PLACE_RULE_SHOW_CUTOFF.peopleScore;
/// ```
pub(crate) const CHECK_SHOW_THRESHOLD: f64 = crate::place_rule::PLACE_RULE_SHOW_CUTOFF.people_score;
