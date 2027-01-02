//! What:
//!     Answers the host backends' list and destroy calls from hosts,
//!     notes and SSH.
//! Why:
//!     The three host backends share one list and destroy preflight.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `host_list_answering.rs`:
//!   Answers a host backend's list or ls call from the hosts file,
//!   the SSH layer and the shared row pr...
//! - `host_destroy_preflight.rs`:
//!   Reads the one name word and the guards every host destroy answer shares before one machine is ended:
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // answering_host_commands/index.ts: one export per file in this folder.
//! ```

/// Reads the one name word and the guards every host destroy answer shares before one machine is ended:
pub(crate) mod host_destroy_preflight;
/// Answers a host backend's list or ls call from the hosts file,
/// the SSH layer and the shared row pr...
pub(crate) mod host_list_answering;

/// Controls for two host commands at once in one process.
#[cfg(test)]
mod who_asked_tests;
