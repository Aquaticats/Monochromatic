//! What:
//!     Answers the UTM commands and runs them on a Mac over SSH.
//! Why:
//!     One folder holds every UTM file and no other folder uses it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `starter_note.rs`:
//!   Tells a note of a machine run by mvm's Mac starter from a Linux machine's note by its attempt fol...
//! - `failure_detail.rs`:
//!   Answers the text a failed host command said,
//!   JavaScript-trimmed,
//!   or `no output` when both streams are blank.
//! - `utm_settings.rs`:
//!   Reads the utmctl command,
//!   its call bound and this computer's UTM data folder from the environment.
//! - `guest_call.rs`:
//!   Runs one command in a Linux guest on the Mac over ssh,
//!   giving ssh today's jump and key arguments...
//! - `utmctl.rs`:
//!   Runs one bounded utmctl call on the Mac over the kept SSH connection.
//! - `utm_list.rs`:
//!   Asks UTM for its machine list on one Mac and parses its printed rows.
//!   A listing matches each note...
//! - `mac_process.rs`:
//!   Reads and checks Mac process records and attempt folders,
//!   and ends a recorded process with TERM a...
//! - `utm_end.rs`:
//!   Ends what one UTM note's identity names:
//!   the maker process,
//!   the UTM machine by UUID,
//! - `utm_on_a_mac.rs`:
//!   Reads UTM's settings and machine list on one Mac,
//!   runs bounded utmctl calls and the address quest...
//! - `mac_end.rs`:
//!   Ends a Mac starter machine a ready note names,
//!   removes its attempt folder and local key folder,
//! - `mac_states.rs`:
//!   Answers the state of every noted machine on one Mac and clears ready starter notes
//! - `end_machine.rs`:
//!   Ends one Linux UTM machine a note names the way today's destroy does:
//!   ends a recorded maker process,
//! - `utm_destroy_answer.rs`:
//!   Answers mvm --backend utm destroy <name> and its hidden rm alias without starting Node,
//! - `utm_list_answer.rs`:
//!   Answers mvm --backend utm list and its ls alias from the notes and states read over SSH to the Mac,
//! - `utm_exec_answer.rs`:
//!   Answers mvm --backend utm exec <name> -- <command…> for a Linux guest of a Mac,
//! - `answer_the_commands_it_names.rs`:
//!   Answers the commands this folder names and returns nothing for any other command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // utm/index.ts: one export per file in this folder.
//! ```

/// Answers the commands this folder names,
/// and returns nothing for any other command.
pub(crate) mod answer_the_commands_it_names;
/// Answers the text a failed host command said.
pub(crate) mod failure_detail;
/// Reads the utmctl command,
/// its call bound and this computer's UTM data folder from the environment.
pub(crate) mod utm_settings;
/// Answers mvm --backend utm destroy <name> and its hidden rm alias without starting Node,
pub(crate) mod utm_destroy_answer;
/// Answers mvm --backend utm exec <name> -- <command…> for a Linux guest of a Mac,
pub(crate) mod utm_exec_answer;
/// Answers mvm --backend utm list and its ls alias from the notes and states read over SSH to the Mac,
pub(crate) mod utm_list_answer;
/// Reads UTM's settings and machine list on one Mac,
/// runs bounded utmctl calls and the address quest...
pub(crate) mod utm_on_a_mac;
/// Answers the commands this folder names,
/// and returns nothing for any other command.
pub(crate) use answer_the_commands_it_names::answer;

/// Controls for two UTM commands at once in one process.
#[cfg(test)]
#[path = "who_asked_tests.rs"]
mod who_asked_tests;
