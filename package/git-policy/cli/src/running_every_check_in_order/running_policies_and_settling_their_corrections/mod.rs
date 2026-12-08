//! What:
//! What one lifecycle offers the content policies,
//! the event kinds a pass produces and the points at which policies run,
//! the engine that runs the shipped policies in order
//! and settles the corrections they make,
//! and the scripted facts provider the policies’ own controls hand them.
//! Why:
//! The engine and the pieces every pass speaks are one subject,
//! so a change to what a pass offers a policy is a change here.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `repository_path_in_an_event.rs`:
//!   a pathname as events report it:
//!   text,
//!   plus base64 `pathBytes` when it is not UTF-8.
//! - `messages_as_json_lines.rs`:
//!   the JSON string escaping and field writing a JSONL line is built from,
//!   the spelling of each engine-failure code,
//!   and the hint the line of an engine failure or a configuration warning carries.
//! - `hints_after_a_finding.rs`:
//!   the intent-guessing hint that follows a finding,
//!   an engine failure or a notice.
//! - `points_at_which_policies_run.rs`:
//!   lifecycle triggers and the trigger set of every shipped policy.
//! - `policy_events_kinds.rs`:
//!   the kinds of event one policy pass produces,
//!   their fields and the hints they carry.
//! - `events_of_a_policy_pass.rs`:
//!   the JSON Lines rendering of those events,
//!   numbered in emission order.
//! - `running_policies_in_order.rs`:
//!   ordered policy execution for one lifecycle point.
//! - `content_offered_to_policies.rs`:
//!   what a lifecycle offers content policies,
//!   and its candidates once prepared.
//! - `fixed_changes_to_a_command.rs`:
//!   the fixed argument transforms of a forwarded command,
//!   in order.
//! - `may_a_fix_change_an_unselected_file.rs`:
//!   whether a commit or a direct fix may change a tracked file it did not select,
//!   and the sentences it refuses with.
//! - `policy_content_the_corrections_of_a_pass.rs`:
//!   the corrections of a fixing lifecycle,
//!   and the corrected bytes a later pass reads.
//! - `repeating_a_pass_until_it_settles.rs`:
//!   the bounded loop that repeats a pass after corrections changed candidate content.
//! - `work_not_ported_yet.rs`:
//!   the work of the installed monochromatic-git-policy-cli that is not ported,
//!   and the refusal notice.
//!
//! In TS you’d write (pseudocode):
//! ```ts
//! // running_policies_and_settling_their_corrections/index.ts: one `export * from './file'` per module below.
//! ```

/// A pathname as events report it:
///  text,
///  plus base64 `pathBytes` when it is not UTF-8.
pub mod repository_path_in_an_event;

/// JSONL event rendering for wrapper-made diagnostics,
///  and the hint the line of an engine failure or a configuration warning carries.
pub mod messages_as_json_lines;

/// The intent-guessing hint that follows a finding,
/// an engine failure or a notice.
pub mod hints_after_a_finding;

/// Lifecycle triggers and the trigger set of every shipped policy.
pub mod points_at_which_policies_run;

/// The kinds of event one policy pass produces,
///  their fields and the hints they carry.
pub mod policy_events_kinds;

/// The JSON Lines rendering of those events,
///  numbered in emission order.
pub mod events_of_a_policy_pass;

/// Ordered policy execution for one lifecycle point.
pub mod running_policies_in_order;

/// What a lifecycle offers content policies,
///  and its candidates once prepared.
pub mod content_offered_to_policies;

/// The fixed argument transforms of a forwarded command,
///  in order.
pub mod fixed_changes_to_a_command;

/// Whether a commit or a direct fix may change a tracked file it did not select.
pub mod may_a_fix_change_an_unselected_file;

/// The corrections of a fixing lifecycle:
///  what a policy proposes,
///  and the corrections a later pass reads.
pub mod policy_content_the_corrections_of_a_pass;

/// A scripted repository-facts provider for unit tests;
///  never in the release build.
#[cfg(test)]
pub(crate) mod policy_test_support;

/// The scripted provider's answers to the facts interface;
///  never in the release build.
#[cfg(test)]
pub(crate) mod policy_test_support_answers;

/// The bounded loop that repeats a pass after corrections changed candidate content.
pub mod repeating_a_pass_until_it_settles;

/// The work of the installed monochromatic-git-policy-cli that is not ported,
///  and the refusal notice.
pub mod work_not_ported_yet;
