//! What:
//!  Starts a server that keeps running after the command that needed it has ended:
//!  as a process of its own,
//!  with its output in a file,
//!  and,
//!  where the computer has a service manager that can be asked,
//!  as something that manager looks after.
//! Why:
//!  One folder of the server life library,
//!  holding the files that answer one thing a caller asks it,
//!  so a reader finds a file by the question it answers.
//!  A server started here is apart from the command that asks for it:
//!  a command that exits,
//!  a terminal that closes or a shell that is killed must not take the server along.
//!  The two starts make the process exist and wait for no answer;
//!  `server_start_that_waits_until_the_server_answers.rs` puts them in the one order a caller wants them
//!  and waits,
//!  asking the caller what an answer of its server is.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `server_start_as_a_process_of_its_own.rs`:
//!   what a start is handed,
//!   and the plain start,
//!   which needs no service manager.
//! - `server_start_through_the_service_manager.rs`:
//!   the enhancement of that start where there is a service manager to ask.
//! - `server_start_that_waits_until_the_server_answers.rs`:
//!   both starts in their order,
//!   with the wait for the server to answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // starting_a_background_server_apart_from_the_command_that_needs_it/index.ts: one `export * from './file'` per module below.
//! ```

//region The files of this folder

/// What a start is handed,
/// and the server started as a process of its own,
/// in a session of its own and with its output in a file.
pub mod server_start_as_a_process_of_its_own;

/// The enhancement of that start:
/// where there is a service manager that can be asked,
/// the server is started as something that manager looks after.
#[cfg(unix)]
pub mod server_start_through_the_service_manager;

/// Both starts in the order a caller wants them,
/// with the wait for the server to answer:
/// the manager first where one can be asked,
/// and the plain start in every other case.
#[cfg(unix)]
pub mod server_start_that_waits_until_the_server_answers;

//endregion The files of this folder
