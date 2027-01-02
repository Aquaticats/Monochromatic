//! What:
//!     Answers the libvirt commands and runs virsh and the guest agent.
//! Why:
//!     One folder holds every libvirt file and no other folder uses it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `libvirt_list_reading.rs`:
//!   Reads one successful virsh list --all answer into the machines mvm owns,
//! - `libvirt_tool.rs`:
//!   Chooses the command that runs virsh on this host.
//!   Today's libvirt listing resolves its tool from...
//! - `libvirt_list_failure_texts.rs`:
//!   Builds the failure sentences today's libvirt listing prints for a failed,
//! - `guest_command_texts.rs`:
//!   Words every failure of a libvirt guest agent command in today's program's exact sentences.
//! - `running_virsh_for_libvirt.rs`:
//!   Asks whether libvirt's session daemon answers,
//!   and runs one virsh call with today's words,
//! - `guest_agent_call.rs`:
//!   Sends one request to a libvirt guest's QEMU guest agent and reads its answer,
//! - `libvirt_destroy_files.rs`:
//!   Reads and removes the local files of one libvirt machine:
//!   its templates folder check,
//! - `libvirt_destroy_texts.rs`:
//!   Builds the refusal sentences and step-failure diagnostics today's libvirt destroy prints,
//! - `libvirt_list_command.rs`:
//!   Runs one libvirt listing with today's question,
//!   words and deadline.
//!   Today's libvirt listing asks...
//! - `guest_command.rs`:
//!   Runs one shell command in a Linux libvirt guest through the QEMU guest agent,
//! - `libvirt_destroy_answer.rs`:
//!   Answers mvm --backend libvirt destroy <name> and its hidden rm alias without starting Node,
//! - `libvirt_list_answer.rs`:
//!   Answers mvm --backend libvirt list and its ls alias from one virsh list --all call,
//! - `libvirt_exec_answer.rs`:
//!   Answers mvm --backend libvirt exec <name> -- <command…> for a Linux machine,
//! - `answer_the_commands_it_names.rs`:
//!   Answers the commands this folder names and returns nothing for any other command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // libvirt/index.ts: one export per file in this folder.
//! ```

/// Answers the commands this folder names,
/// and returns nothing for any other command.
pub(crate) mod answer_the_commands_it_names;
/// Answers mvm --backend libvirt destroy <name> and its hidden rm alias without starting Node,
pub(crate) mod libvirt_destroy_answer;
/// Reads and removes the local files of one libvirt machine:
/// its templates folder check,
pub(crate) mod libvirt_destroy_files;
/// Builds the refusal sentences and step-failure diagnostics today's libvirt destroy prints,
pub(crate) mod libvirt_destroy_texts;
/// Answers mvm --backend libvirt exec <name> -- <command…> for a Linux machine,
pub(crate) mod libvirt_exec_answer;
/// Answers mvm --backend libvirt list and its ls alias from one virsh list --all call,
pub(crate) mod libvirt_list_answer;
/// Runs one libvirt listing with today's question,
/// words and deadline.
/// Today's libvirt listing asks...
pub(crate) mod libvirt_list_command;
/// Builds the failure sentences today's libvirt listing prints for a failed,
pub(crate) mod libvirt_list_failure_texts;
/// Reads one successful virsh list --all answer into the machines mvm owns,
pub(crate) mod libvirt_list_reading;
/// Chooses the command that runs virsh on this host.
/// Today's libvirt listing resolves its tool from...
pub(crate) mod libvirt_tool;
/// Asks whether libvirt's session daemon answers,
/// and runs one virsh call with today's words,
pub(crate) mod running_virsh_for_libvirt;
/// Answers the commands this folder names,
/// and returns nothing for any other command.
pub(crate) use answer_the_commands_it_names::answer;

/// Controls for two libvirt commands at once in one process.
#[cfg(test)]
#[path = "who_asked_tests.rs"]
mod who_asked_tests;
