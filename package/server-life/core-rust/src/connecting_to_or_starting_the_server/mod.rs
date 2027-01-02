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
//!   and the two answers a server gives.
//! - `connect_or_start.rs`:
//!   one connection to a running server or one started by this call,
//!   with one starter claim and the build sent first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts: one `export * from './file'` per module below.
//! ```

//region The files of this folder

/// The build and its two answers.
pub mod the_build_the_client_asks_for;

/// The one call that connects or starts the server.
pub mod connect_or_start;

/// The one call a program's command uses.
pub use connect_or_start::connect_or_start;

/// The build a server and its client compare.
pub use the_build_the_client_asks_for::Build;

//endregion The files of this folder
