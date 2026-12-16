//! Talks to the per-person service manager over the session bus:
//! connects and authenticates as the current user,
//! names the manager's own name,
//! object path,
//! interface,
//! job mode and error names,
//! writes the call and reads the reply in the bus's wire format,
//! finds the address the session bus listens on,
//! and answers a refused exchange as the error the caller acts on.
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
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // talking_to_the_per_person_service_manager_over_the_session_bus/index.ts: one `export * from './file'` per module below.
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
