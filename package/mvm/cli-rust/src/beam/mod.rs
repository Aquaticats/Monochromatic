//! What:
//!     Answers the Beam commands and runs the Beam CLI.
//! Why:
//!     One folder holds every Beam file and no other folder uses it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `beam_new_call.rs`:
//!   Runs one `beam vm new` call that its deadline and an ending signal can end.
//! - `beam_list_command.rs`:
//!   Runs Beam calls with today's configured command,
//!   words and deadlines.
//!   Beam's listing is one beam...
//! - `beam_list_reading.rs`:
//!   Reads Beam's machine list answer into owned machines,
//!   keeping today's failure wording and incompl...
//! - `beam_create_text.rs`:
//!   Builds the lines.
//! - `beam_create_quota.rs`:
//!   Builds the words and processor counts a Beam create prints while it waits for room.
//! - `beam_create_quota_holders.rs`:
//!   Counts the running processors Beam's listing holds and names that listing's failure.
//! - `beam_create_template_reading.rs`:
//!   Reads Beam's stored template listing into rows and stored dev-tools template views.
//! - `beam_create_template_choice.rs`:
//!   Splits stored templates into fresh and expired.
//! - `beam_remove_template_answer.rs`:
//!   Answers mvm --backend beam remove-template <name> from Beam's template.
//! - `beam_sizes_answer.rs`:
//!   Answers mvm --backend beam sizes from the dated Beam price list the program keeps on disk,
//! - `beam_create_setup.rs`:
//!   Reads a Beam create's kept price list.
//! - `beam_create_plan.rs`:
//!   Checks one Beam create call before anything is asked and prepares its allocation.
//! - `beam_streamed_stderr.rs`:
//!   Strips the guest script's end marker from one streaming Beam exec's standard error,
//! - `beam_destroy_waiting.rs`:
//!   Reads Beam's machine listing in a loop until two reads in a row find the machine gone,
//! - `beam_exec_words.rs`:
//!   The deadline,
//!   wrapper script and gone or broke sentences of one Beam exec.
//! - `beam_exec_answer.rs`:
//!   Answers mvm --backend beam exec <name> -- <command…> from one streaming Beam call,
//! - `beam_command_sending.rs`:
//!   Sends one guest script once to a Beam machine and answers what came of it,
//! - `beam_list_answer.rs`:
//!   Answers mvm --backend beam list and its ls alias from one beam vm list call,
//! - `beam_destroy_answer.rs`:
//!   Answers mvm --backend beam destroy <name> from one Beam listing,
//!   one beam vm rm call,
//! - `beam_create_cleanup.rs`:
//!   Lists Beam's machines for a create's cleanup and removes what a failed create left.
//! - `beam_create_quota_wait.rs`:
//!   Waits for room under Beam's account processor quota and retries the same tier.
//! - `beam_create_attempts.rs`:
//!   Tries Beam's tiers for one create.
//! - `beam_create_answer.rs`:
//!   Answers mvm --backend beam create <name> from Beam's create answers.
//! - `beam_leftovers_templates.rs`:
//!   Reads Beam's template listing into records and stored-image facts,
//!   keeping today's digest,
//!   age and expiry words.
//! - `beam_leftovers_answer.rs`:
//!   Answers mvm --backend beam leftovers from Beam's machine and template listings.
//! - `beam_run_commit_port.rs`:
//!   Answers the run-commit core's template and machine questions through Beam.
//! - `answer_the_commands_it_names.rs`:
//!   Answers the commands this folder names and returns nothing for any other command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // beam/index.ts: one export per file in this folder.
//! ```

/// Answers the commands this folder names,
/// and returns nothing for any other command.
pub(crate) mod answer_the_commands_it_names;
/// Sends one guest script once to a Beam machine and answers what came of it.
/// Nothing calls it yet:
/// the start watch and resend that call it are the second half of this work,
/// and its tests call it until then.
#[allow(dead_code)]
pub(crate) mod beam_command_sending;
/// Answers mvm --backend beam create <name> from Beam's create answers.
pub(crate) mod beam_create_answer;
/// Tries Beam's tiers for one create.
pub(crate) mod beam_create_attempts;
/// Lists Beam's machines for a create's cleanup and removes what a failed create left.
pub(crate) mod beam_create_cleanup;
/// Checks one Beam create call before anything is asked and prepares its allocation.
pub(crate) mod beam_create_plan;
/// Builds the words and processor counts a Beam create prints while it waits for room.
pub(crate) mod beam_create_quota;
/// Counts the running processors Beam's listing holds and names that listing's failure.
pub(crate) mod beam_create_quota_holders;
/// Waits for room under Beam's account processor quota and retries the same tier.
pub(crate) mod beam_create_quota_wait;
/// Reads a Beam create's kept price list.
pub(crate) mod beam_create_setup;
/// Splits stored templates into fresh and expired.
pub(crate) mod beam_create_template_choice;
/// Reads Beam's stored template listing into rows and stored dev-tools template views.
pub(crate) mod beam_create_template_reading;
/// Builds the lines.
pub(crate) mod beam_create_text;
/// Answers mvm --backend beam destroy <name> from one Beam listing,
/// one beam vm rm call,
pub(crate) mod beam_destroy_answer;
/// Reads Beam's machine listing in a loop until two reads in a row find the machine gone,
pub(crate) mod beam_destroy_waiting;
/// Answers mvm --backend beam exec <name> -- <command…> from one streaming Beam call,
pub(crate) mod beam_exec_answer;
/// The deadline,
/// wrapper script and gone or broke sentences of one Beam exec.
pub(crate) mod beam_exec_words;
/// Answers mvm --backend beam leftovers from Beam's machine and template listings.
pub(crate) mod beam_leftovers_answer;
/// Answers mvm --backend beam list and its ls alias from one beam vm list call,
pub(crate) mod beam_list_answer;
/// Runs Beam calls with today's configured command,
/// words and deadlines.
/// Beam's listing is one beam...
pub(crate) mod beam_list_command;
/// Reads Beam's machine list answer into owned machines,
/// keeping today's failure wording and incompl...
pub(crate) mod beam_list_reading;
/// Runs one `beam vm new` call that its deadline and an ending signal can end.
pub(crate) mod beam_new_call;
/// Answers mvm --backend beam remove-template <name> from Beam's template.
pub(crate) mod beam_remove_template_answer;
/// Answers the run-commit core's template and machine questions through Beam.
pub(crate) mod beam_run_commit_port;
/// Answers mvm --backend beam sizes from the dated Beam price list the program keeps on disk,
pub(crate) mod beam_sizes_answer;
/// Strips the guest script's end marker from one streaming Beam exec's standard error,
pub(crate) mod beam_streamed_stderr;
/// Answers the commands this folder names,
/// and returns nothing for any other command.
pub(crate) use answer_the_commands_it_names::answer;

/// Controls for two Beam commands at once in one process.
#[cfg(test)]
#[path = "who_asked_tests.rs"]
mod who_asked_tests;
