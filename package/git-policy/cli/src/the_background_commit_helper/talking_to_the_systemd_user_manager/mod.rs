//! Talks to the per-person service manager that starts and stops background programs, over the channel those programs use to call each other, naming the calls it makes and the errors it answers with.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `systemd_dbus_wire_format.rs`:
//!   the D-Bus wire format of the user manager client:
//!   calls written,
//!   replies read.
//! - `systemd_dbus_manager_calls_and_error_names.rs`:
//!   the names the user manager is reached by on the session bus,
//!   and the error names a bus or the manager answers with.
//! - `systemd_dbus_failures.rs`:
//!   the failures of a bus exchange as the call's own error.
//! - `systemd_dbus_session_address.rs`:
//!   where the session bus of this user listens.
//! - `systemd_dbus.rs`:
//!   a minimal D-Bus client for the user session bus,
//!   for the calls a stop of a unit makes.
//! - `systemd_dbus_the_calls_a_stop_asks.rs`:
//!   the two calls a stop of a unit asks the session bus for,
//!   and the manager that answers them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // talking_to_the_systemd_user_manager/index.ts: one `export * from './file'` per module below.
//! ```
/// The names the user manager is reached by on the session bus,
/// and the error names a bus or the manager answers with.
pub mod systemd_dbus_manager_calls_and_error_names;

/// The failures of a bus exchange as the call's own error.
pub mod systemd_dbus_failures;

/// Where the session bus of this user listens.
pub mod systemd_dbus_session_address;

/// A minimal D-Bus client for the user session bus,
/// for the provisioning's two calls.
pub mod systemd_dbus;

/// The D-Bus wire format of the user manager client:
/// calls written,
/// replies read.
pub mod systemd_dbus_wire_format;

pub mod systemd_dbus_the_calls_a_stop_asks;
