//! What:
//!     Answers the Beam commands and runs the Beam CLI.
//! Why:
//!     One folder holds every Beam file and no other folder uses it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `beam_remove_template_answer.rs`:
//!   Answers mvm --backend beam remove-template <name> from Beam's template.
//! - `beam_leftovers_answer.rs`:
//!   Answers mvm --backend beam leftovers from Beam's machine and template listings.
//! - `beam_list_command.rs`:
//!   Runs Beam calls with today's configured command,
//!   words and deadlines.
//!   Beam's listing is one beam...
//! - `beam_list_reading.rs`:
//!   Reads Beam's machine list answer into owned machines,
//!   keeping today's failure wording and incompl...
//! - `beam_sizes_answer.rs`:
//!   Answers mvm --backend beam sizes from the dated Beam price list the program keeps on disk,
//! - `beam_streamed_stderr.rs`:
//!   Strips the guest script's end marker from one streaming Beam exec's standard error,
//! - `beam_destroy_waiting.rs`:
//!   Reads Beam's machine listing in a loop until two reads in a row find the machine gone,
//! - `beam_exec_answer.rs`:
//!   Answers mvm --backend beam exec <name> -- <command…> from one streaming Beam call,
//! - `beam_list_answer.rs`:
//!   Answers mvm --backend beam list and its ls alias from one beam vm list call,
//! - `beam_destroy_answer.rs`:
//!   Answers mvm --backend beam destroy <name> from one Beam listing,
//!   one beam vm rm call,
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // beam/index.ts: one export per file in this folder.
//! ```

/// Answers mvm --backend beam destroy <name> from one Beam listing,
/// one beam vm rm call,
pub(crate) mod beam_destroy_answer;
/// Reads Beam's machine listing in a loop until two reads in a row find the machine gone,
pub(crate) mod beam_destroy_waiting;
/// Answers mvm --backend beam exec <name> -- <command…> from one streaming Beam call,
pub(crate) mod beam_exec_answer;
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
/// Answers mvm --backend beam remove-template <name> from Beam's template.
pub(crate) mod beam_remove_template_answer;
/// Answers mvm --backend beam sizes from the dated Beam price list the program keeps on disk,
pub(crate) mod beam_sizes_answer;
/// Strips the guest script's end marker from one streaming Beam exec's standard error,
pub(crate) mod beam_streamed_stderr;
