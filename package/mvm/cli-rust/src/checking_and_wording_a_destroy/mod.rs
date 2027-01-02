//! What:
//!     Holds the shared destroy checks,
//!     destroy lines and machine-name rules.
//! Why:
//!     Every provider shares the destroy checks and lines.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `destroy_checks.rs`:
//!   Decides whether a destroy call is the plain case this program answers
//! - `destroy_text.rs`:
//!   Builds the lines,
//!   refusal sentences and answer shape that today's destroy commands print.
//! - `machine_name_validation.rs`:
//!   Checks one machine name against the shared name rule and words its refusal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // checking_and_wording_a_destroy/index.ts: one export per file in this folder.
//! ```

/// Decides whether a destroy call is the plain case this program answers
pub(crate) mod destroy_checks;
/// Builds the lines,
/// refusal sentences and answer shape that today's destroy commands print.
pub(crate) mod destroy_text;
/// Checks one machine name against the shared name rule and words its refusal.
pub(crate) mod machine_name_validation;
