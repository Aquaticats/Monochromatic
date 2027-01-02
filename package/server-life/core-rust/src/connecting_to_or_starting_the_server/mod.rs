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
//! - `the_build_the_client_asks_for.rs`:
//!   the protocol number and identity a connection asks for,
//!   and the send of the build message.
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
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts: one `export * from './file'` per module below.
//! ```

//region The files of this folder

/// The build the client asks for.
pub mod the_build_the_client_asks_for;

/// The starter claim and the bounded build answer.
#[cfg(unix)]
mod the_starter_claim_and_the_build_answer;

/// The Unix work of reaching or starting a server.
#[cfg(unix)]
mod connecting_on_unix;

/// The one call that connects or starts the server.
pub mod connect_or_start;

/// The one call a program's command uses.
pub use connect_or_start::connect_or_start;

/// The build a server and its client compare.
pub use the_build_the_client_asks_for::Build;

//endregion The files of this folder
