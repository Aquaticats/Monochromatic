//! What:
//! The cleaning of Podman's leftovers that starts with a call of `podman` and ends when nobody used it for three hours.
//! It is started on demand through the account's user manager,
//! never installed,
//! and makes hourly passes while it lives.
//! Why:
//! The owner asked on 2026-12-27 for the cleaning to become a part of the shadow,
//! as Bazel's server starts with the first command and ends after a while without use.
//! The design is in `doc/planning/a-podman-of-ours-in-front.md`,
//! section "Cleaning up becomes a part of it".
//!
//! The files of this folder:
//! the state files and their protocol,
//! the start of the transient service,
//! the service loop and its pass schedule,
//! and the one-time removal of the older installed units.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './automatic_cleaning/service_state.ts';
//! // ...one line per module...
//! ```

/// The one-time removal of the units an older installed program wrote.
pub mod old_installed_units;
/// The loop of the service,
/// its hourly pass and its end after three hours without use.
pub mod service_loop;
/// The state files,
/// the lock of the service and the protocol that keeps one service and starts a new one at its end.
pub mod service_state;
/// The transient unit the account's manager starts,
/// with the limits measured for the old installed unit.
pub mod start_of_the_service;

/// The tests of the starting protocol and of the end protocol.
#[cfg(test)]
#[path = "automatic_cleaning/protocol_tests.rs"]
mod protocol_tests;

/// The tests of the pass schedule and the start command.
#[cfg(test)]
#[path = "automatic_cleaning/service_loop_tests.rs"]
mod service_loop_tests;

/// The tests of taking the old installed units away once.
#[cfg(test)]
#[path = "automatic_cleaning/old_installed_units_tests.rs"]
mod old_installed_units_tests;
