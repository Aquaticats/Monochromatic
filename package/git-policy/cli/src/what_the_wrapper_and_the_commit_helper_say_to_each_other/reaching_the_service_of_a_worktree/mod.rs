//! Connects to a worktree's service within a bound, reads and writes its lines, asks an older one to retire, and keeps the runtime folder, the note beside the socket and the address facts a command reaches that service by.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `session_runtime_directory_and_bus_address.rs`:
//!   the one place this crate reads this session's runtime directory and its session-bus address,
//!   which a build made for tests takes from what a control handed in and never from the environment
//!   the test process inherited.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reaching_the_service_of_a_worktree/index.ts: one `export * from './file'` per module below.
//! ```
/// The one place this crate reads this session's runtime directory and its session-bus address,
/// which a build made for tests takes from what a control handed in and never from the environment
/// the test process inherited.
pub mod session_runtime_directory_and_bus_address;
