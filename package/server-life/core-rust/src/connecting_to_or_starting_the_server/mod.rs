//! What:
//!  Connects to a server that is running,
//!  or starts one when nobody answers,
//!  and returns a connection of the caller's build.
//! Why:
//!  A program's every command asks whether its server is there before its work can reach it.
//!  The build the client asks for is the first message,
//!  so a server of another build can give way after its running work.
//!  The call keeps the caller's bound and needs no service manager.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `the_starter_claim_and_the_build_answer.rs`:
//!   the claim one starter takes on a kernel lock beside the log,
//!   and the bounded read of the server's build answer.
//! - `connecting_on_unix.rs`:
//!   the Unix attempt to reach a server,
//!   the bounded build answer,
//!   the starter claim and the start-and-wait.
//! - `connect_or_start.rs`:
//!   the one call a program's command uses,
//!   choosing the Unix body or the connection library's Windows answer.
//! - `ask_the_server_to_end.rs`:
//!   the call that asks a running server to end.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts: one `export * from './file'` per module below.
//! ```

//region The files of this folder

/// The starter claim and the bounded build answer.
#[cfg(unix)]
mod the_starter_claim_and_the_build_answer;

/// The Unix work of reaching or starting a server.
#[cfg(unix)]
mod connecting_on_unix;

/// The one call that connects or starts the server.
pub mod connect_or_start;

/// The call that asks a running server to end.
pub mod ask_the_server_to_end;

/// The one call a program's command uses.
pub use connect_or_start::connect_or_start;

/// The call that asks a running server to end.
pub use ask_the_server_to_end::ask_the_server_to_end;

//endregion The files of this folder
