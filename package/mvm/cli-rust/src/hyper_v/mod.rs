//! What:
//!     Answers the Hyper-V commands and runs them on Windows hosts over SSH and PowerShell.
//! Why:
//!     One folder holds every Hyper-V file and no other folder uses it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `cleanup.rs`:
//!   Cleans up a ready note whose machine the host no longer lists,
//!   and removes the note only after cl...
//! - `host_upload.rs`:
//!   Uploads one file into a Hyper-V host's folder through scp,
//!   and names the local data folder and co...
//! - `hyper_v_deadline_task_script.rs`:
//!   Builds the PowerShell that removes one machine's deadline task on a Windows host.
//! - `linux_relay.rs`:
//!   Starts and stops the PowerShell TCP relay that carries a Linux Hyper-V machine's guest ssh.
//! - `powershell_scripts.rs`:
//!   The PowerShell scripts the Hyper-V exec command writes on the Windows computer:
//! - `signals_asking_a_hyper_v_exec_to_end.rs`:
//!   Records the first ending signal a person or a script sends to a Hyper-V exec,
//! - `states.rs`:
//!   Builds the one Hyper-V state question from a host's notes,
//!   parses its STATE lines and maps Hyper-...
//! - `hyper_v_list_answer.rs`:
//!   Answers mvm --backend hyper-v list and its ls alias from the notes and states read over SSH,
//! - `windows_exec_attempt_bounds.rs`:
//!   Reads the start bound and whole-number progress markers of one Windows exec attempt.
//! - `destroy_script.rs`:
//!   Builds the PowerShell that ends the machines one note names on a Windows host
//! - `hyper_v_destroy_answer.rs`:
//!   Answers mvm --backend hyper-v destroy <name> and its hidden rm alias without starting Node,
//! - `linux_machine_exec.rs`:
//!   Runs one command in a ready Linux Hyper-V machine through the PowerShell TCP relay and the local...
//! - `windows_guest_scripts.rs`:
//!   Builds the PowerShell guest scripts for a Windows Hyper-V machine:
//!   credentials,
//! - `windows_exec_attempt.rs`:
//!   Runs one attempt of a Windows Hyper-V machine's exec script and reads its progress lines.
//! - `windows_machine_stop.rs`:
//!   Reads a Windows machine's marker and ends one guest process after an interrupt.
//! - `windows_machine_exec.rs`:
//!   Runs one command in a ready Windows Hyper-V machine through PowerShell Direct,
//! - `hyper_v_exec_answer.rs`:
//!   Answers mvm --backend hyper-v exec <name> -- <command…> itself for a Linux or Windows machine,
//! - `answer_the_commands_it_names.rs`:
//!   Answers the commands this folder names and returns nothing for any other command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // hyper_v/index.ts: one export per file in this folder.
//! ```

/// Answers the commands this folder names,
/// and returns nothing for any other command.
pub(crate) mod answer_the_commands_it_names;
/// Builds the PowerShell that removes one machine's deadline task on a Windows host.
pub(crate) mod hyper_v_deadline_task_script;
/// Answers mvm --backend hyper-v destroy <name> and its hidden rm alias without starting Node,
pub(crate) mod hyper_v_destroy_answer;
/// Answers mvm --backend hyper-v exec <name> -- <command…> itself for a Linux or Windows machine,
pub(crate) mod hyper_v_exec_answer;
/// Answers mvm --backend hyper-v list and its ls alias from the notes and states read over SSH,
pub(crate) mod hyper_v_list_answer;
/// Reads the start bound and whole-number progress markers of one Windows exec attempt.
pub(crate) mod windows_exec_attempt_bounds;
/// Answers the commands this folder names,
/// and returns nothing for any other command.
pub(crate) use answer_the_commands_it_names::answer;

/// Controls for two Hyper-V commands at once in one process.
#[cfg(test)]
#[path = "who_asked_tests.rs"]
mod who_asked_tests;
