//! Starts the wrapper's own push and fetch:
//! where the real Git is and with which environment,
//! the command line each of its children gets,
//! the read-only questions it asks through,
//! and the stale lock files judged and cleared before it runs.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `clearing_locks_around_a_push.rs`:
//!   the wrapper's own fetch and push,
//!   started after the stale reference locks of their repository are cleared,
//!   and the two faces a caller starts one of them with.
//! - `running_one_push_at_a_time.rs`:
//!   the real Git of a push and its query runner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // starting_our_own_push_and_clearing_the_locks_before_it/index.ts: one `export * from './file'` per module below.
//! ```
/// The wrapper's own fetch and push,
/// started after the stale reference locks of their repository are cleared.
pub mod clearing_locks_around_a_push;

/// Controls for stopping a push on no progress,
/// with real Git and a local remote.
#[cfg(test)]
mod push_patience_tests;

/// Controls for a push whose server runs a silent check after the pack is sent,
/// over HTTP and over a local path.
#[cfg(test)]
mod push_slow_server_tests;

/// Controls for the least traffic that counts as progress,
/// on real sockets and through the push's own clock.
#[cfg(test)]
mod push_minimum_rate_socket_tests;

/// The real Git of a push and its query runner.
pub mod running_one_push_at_a_time;
