//! What:
//!     Answers the Podman commands and runs Podman.
//! Why:
//!     One folder holds every Podman file and no other folder uses it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `podman_command.rs`:
//!   Runs Podman commands with today's words,
//!   environment and deadlines.
//!   Podman's listing and destroy...
//! - `podman_list_reading.rs`:
//!   Reads Podman's listing answer into displayed machines,
//!   keeping today's failure wording and excerpt.
//! - `podman_destroy_answer.rs`:
//!   Answers mvm --backend podman destroy <name> from one podman rm --force,
//! - `podman_exec_answer.rs`:
//!   Answers mvm --backend podman exec <name> -- <command…> from one streaming podman exec call,
//! - `podman_list_answer.rs`:
//!   Answers mvm --backend podman list and its ls alias from one Podman listing call,
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // podman/index.ts: one export per file in this folder.
//! ```

/// Runs Podman commands with today's words,
/// environment and deadlines.
/// Podman's listing and destroy...
pub(crate) mod podman_command;
/// Answers mvm --backend podman destroy <name> from one podman rm --force,
pub(crate) mod podman_destroy_answer;
/// Answers mvm --backend podman exec <name> -- <command…> from one streaming podman exec call,
pub(crate) mod podman_exec_answer;
/// Answers mvm --backend podman list and its ls alias from one Podman listing call,
pub(crate) mod podman_list_answer;
/// Reads Podman's listing answer into displayed machines,
/// keeping today's failure wording and excerpt.
pub(crate) mod podman_list_reading;
