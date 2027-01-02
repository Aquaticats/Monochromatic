//! What:
//!     Answers the Windows Sandbox commands and runs their tasks on a Windows host.
//! Why:
//!     One folder holds every Windows Sandbox file and no other folder uses it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `cleanup_scripts.rs`:
//!   Writes the PowerShell that ends a cut-off create's maker task and process,
//! - `sandbox_task_scripts.rs`:
//!   Writes the PowerShell scripts one Windows Sandbox task runs and answers with:
//! - `sandbox_task.rs`:
//!   Runs one Windows Sandbox list or stop task in the signed-in session of the Windows host
//! - `sandbox_identifiers.rs`:
//!   Parses the identifiers wsb list --raw answers and asks the host for the open ones.
//! - `states.rs`:
//!   Asks the Windows host once which sandboxes are open and maps each Windows Sandbox note to running...
//! - `windows_sandbox_list_answer.rs`:
//!   Answers mvm --backend windows-sandbox list and its ls alias from the notes and open sandboxes rea...
//! - `end_sandbox.rs`:
//!   Ends exactly the sandbox one note names:
//!   its maker task and process,
//!   every task in its attempt fo...
//! - `windows_sandbox_destroy_answer.rs`:
//!   Answers mvm --backend windows-sandbox destroy <name> and its hidden rm alias without starting Node,
//! - `answer_the_commands_it_names.rs`:
//!   Answers the commands this folder names and returns nothing for any other command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // windows_sandbox/index.ts: one export per file in this folder.
//! ```

/// Answers the commands this folder names,
/// and returns nothing for any other command.
pub(crate) mod answer_the_commands_it_names;
/// Answers mvm --backend windows-sandbox destroy <name> and its hidden rm alias without starting Node,
pub(crate) mod windows_sandbox_destroy_answer;
/// Answers mvm --backend windows-sandbox list and its ls alias from the notes and open sandboxes rea...
pub(crate) mod windows_sandbox_list_answer;
/// Answers the commands this folder names,
/// and returns nothing for any other command.
pub(crate) use answer_the_commands_it_names::answer;
