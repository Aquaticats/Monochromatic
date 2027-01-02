//! What:
//!     Reads a command line,
//!     chooses the backend that answers it and hands other calls to today's program.
//! Why:
//!     Only this folder names the provider folders that answer a command.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `which_backend_answers_a_command.rs`:
//!   Names,
//!   for each command and each backend,
//!   the module of this program that answers it,
//! - `auto_exec_answer.rs`:
//!   Answers mvm --backend auto exec <name> -- <command…> from this computer's provider...
//! - `backend_refusal.rs`:
//!   Builds today's sentence for a missing,
//!   retired or unknown backend word,
//! - `handing_over_to_the_typescript_program.rs`:
//!   Hands one command line to today's TypeScript program in this checkout.
//!   Every command this program...
//! - `scan_a_branch_arguments.rs`:
//!   Reads the words of mvm scan-a-branch and prints its usage.
//!   A handed listing answers without Node,
//! - `scan_a_branch_git_reads.rs`:
//!   Reads what one branch adds and what its tree holds through Git.
//!   The scan needs the branch's added...
//! - `spot_providers_answer.rs`:
//!   Prints mvm spot-providers from the spot-machine log without starting Node.
//! - `scan_a_branch_answer.rs`:
//!   Answers mvm scan-a-branch from a listing the caller handed,
//!   or hands the call over to today's Typ...
//! - `client_ending.rs`:
//!   Turns a client's ending signal into one message on its connection and ends the client by it.
//! - `request_message.rs`:
//!   Encodes and decodes one request's words,
//!   environment,
//!   folder and terminal width,
//!   and splits the two or three open files it passed,
//! - `server_client_answer.rs`:
//!   Finds or starts the account's server and passes one request's words,
//!   environment and folder,
//! - `the_answer_of_a_command.rs`:
//!   Holds the answer one command line gets:
//!   help,
//!   a refusal,
//!   an answer of this program or a hand-over,
//! - `shutdown_answer.rs`:
//!   Answers mvm shutdown by asking the account's server to end and refusing words without meaning for it,
//! - `command_line_answer.rs`:
//!   Reads one issued command line into text words and the stripped infrastructure flags,
//! - `server_answer.rs`:
//!   Serves the account's server and answers each client's request through the command dispatcher,
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // answering_commands/index.ts: one export per file in this folder.
//! ```

/// Answers mvm --backend auto exec <name> -- <command…> from this computer's provider...
pub(crate) mod auto_exec_answer;
/// Builds today's sentence for a missing,
/// retired or unknown backend word,
pub(crate) mod backend_refusal;
/// Turns a client's ending signal into one message on its connection and ends the client by it.
pub(crate) mod client_ending;
/// Reads one issued command line into text words and the stripped infrastructure flags,
pub(crate) mod command_line_answer;
/// Hands one command line to today's TypeScript program in this checkout.
/// Every command this program...
pub(crate) mod handing_over_to_the_typescript_program;
/// Encodes and decodes one request's words,
/// environment,
/// folder and terminal width,
/// and splits the two or three open files it passed,
pub(crate) mod request_message;
/// Answers mvm scan-a-branch from a listing the caller handed,
/// or hands the call over to today's Typ...
pub(crate) mod scan_a_branch_answer;
/// Reads the words of mvm scan-a-branch and prints its usage.
/// A handed listing answers without Node,
pub(crate) mod scan_a_branch_arguments;
/// Reads what one branch adds and what its tree holds through Git.
/// The scan needs the branch's added...
pub(crate) mod scan_a_branch_git_reads;
/// Serves the account's server and answers each client's request through the command dispatcher.
pub(crate) mod server_answer;
/// Finds or starts the account's server and passes one request to it.
pub(crate) mod server_client_answer;
/// Answers mvm shutdown by asking the account's server to end and refusing words without meaning for it.
pub(crate) mod shutdown_answer;
/// Prints mvm spot-providers from the spot-machine log without starting Node.
pub(crate) mod spot_providers_answer;
/// Holds the answer one command line gets:
/// help,
/// a refusal,
/// an answer of this program or a hand-over.
pub(crate) mod the_answer_of_a_command;
/// Names,
/// for each command and each backend,
/// the module of this program that answers it,
pub(crate) mod which_backend_answers_a_command;

/// Controls for two commands at once in one process.
#[cfg(test)]
#[path = "who_asked_tests.rs"]
mod who_asked_tests;
