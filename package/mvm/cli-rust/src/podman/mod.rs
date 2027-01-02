//! What:
//!     Answers the Podman commands and runs Podman.
//! Why:
//!     One folder holds every Podman file and no other folder uses it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `podman_create_disk_weight.rs`:
//!   Decides whether a Podman create carries the shared lowest disk-weight options.
//! - `words.rs`:
//!   Builds the sizes and the podman create words both programs give Podman.
//! - `handover_checks.rs`:
//!   Decides which plain create forms this program answers and which hand over to Node.
//!   It and `words.rs` are submodules of `podman_create_answer.rs`.
//! - `podman_command.rs`:
//!   Runs Podman commands with today's words,
//!   environment and deadlines.
//!   Podman's listing and destroy...
//! - `podman_list_reading.rs`:
//!   Reads Podman's listing answer into displayed machines,
//!   keeping today's failure wording and excerpt.
//! - `podman_create_answer.rs`:
//!   Answers mvm --backend podman create <name> for the plain image and sizes.
//! - `podman_destroy_answer.rs`:
//!   Answers mvm --backend podman destroy <name> from one podman rm --force,
//! - `podman_exec_answer.rs`:
//!   Answers mvm --backend podman exec <name> -- <command…> from one streaming podman exec call,
//! - `podman_list_answer.rs`:
//!   Answers mvm --backend podman list and its ls alias from one Podman listing call,
//! - `answer_the_commands_it_names.rs`:
//!   Answers the commands this folder names and returns nothing for any other command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // podman/index.ts: one export per file in this folder.
//! ```

/// Answers the commands this folder names,
/// and returns nothing for any other command.
pub(crate) mod answer_the_commands_it_names;
/// Runs Podman commands with today's words,
/// environment and deadlines.
/// Podman's listing and destroy...
pub(crate) mod podman_command;
/// Answers mvm --backend podman create <name> for the plain image and sizes.
pub(crate) mod podman_create_answer;
/// Decides whether a Podman create carries the shared lowest disk-weight options.
pub(crate) mod podman_create_disk_weight;
/// Answers mvm --backend podman destroy <name> from one podman rm --force,
pub(crate) mod podman_destroy_answer;
/// Answers mvm --backend podman exec <name> -- <command…> from one streaming podman exec call,
pub(crate) mod podman_exec_answer;
/// Answers mvm --backend podman list and its ls alias from one Podman listing call,
pub(crate) mod podman_list_answer;
/// Reads Podman's listing answer into displayed machines,
/// keeping today's failure wording and excerpt.
pub(crate) mod podman_list_reading;
/// Answers the commands this folder names,
/// and returns nothing for any other command.
pub(crate) use answer_the_commands_it_names::answer;

/// Controls for two Podman commands at once in one process.
#[cfg(test)]
#[path = "who_asked_tests.rs"]
mod who_asked_tests;
