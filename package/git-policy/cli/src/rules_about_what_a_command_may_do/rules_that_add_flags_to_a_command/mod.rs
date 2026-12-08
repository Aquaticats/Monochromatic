//! Rules that add words to a command line before it runs.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `rule_add_names_explicitly.rs`:
//!   pure decision of the add-explicit policy.
//! - `adding_words_to_a_command_line.rs`:
//!   the shared result and builder of transforms that add tokens to a command line.
//! - `rule_push_all_or_nothing.rs`:
//!   pure decision of the atomic-push transform.
//! - `rule_status_hints.rs`:
//!   pure decision of the status-hints transform.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rules_that_add_flags_to_a_command/index.ts: one `export * from './file'` per module below.
//! ```
/// The shared result and builder of transforms that add tokens to a command line.
pub mod adding_words_to_a_command_line;

/// Pure decision of the atomic-push transform.
pub mod rule_push_all_or_nothing;

/// Pure decision of the status-hints transform.
pub mod rule_status_hints;

/// Pure decision of the add-explicit policy.
pub mod rule_add_names_explicitly;
