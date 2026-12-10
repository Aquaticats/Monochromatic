//! Holds the two closed lists the wrapper's own lines and its policy runs are keyed by:
//! the causes of an engine failure,
//! each with the wire code,
//! the JSON line and the hint its event carries,
//! and the points at which policies run,
//! which policy runs at each point,
//! and which of those points this program serves.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `messages_as_json_lines.rs`:
//!   JSONL event rendering for wrapper-made diagnostics,
//!   and the hint the line of an engine failure or a configuration warning carries.
//! - `points_at_which_policies_run.rs`:
//!   lifecycle triggers and the trigger set of every shipped policy.
//!
//! In TS you’d write (pseudocode):
//! ```ts
//! // why_the_engine_failed_and_where_a_policy_runs/index.ts: one `export * from './file'` per module below.
//! ```
/// JSONL event rendering for wrapper-made diagnostics,
///  and the hint the line of an engine failure or a configuration warning carries.
pub mod messages_as_json_lines;

/// Lifecycle triggers and the trigger set of every shipped policy.
pub mod points_at_which_policies_run;
