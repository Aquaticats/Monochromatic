//! Talks to the per-person service manager that starts and stops background programs,
//! over the channel those programs use to call each other,
//! naming the calls it makes and the errors it answers with.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `systemd_dbus_the_calls_a_stop_asks.rs`:
//!   the two calls a stop of a unit asks the session bus for,
//!   and the manager that answers them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // talking_to_the_systemd_user_manager/index.ts: one `export * from './file'` per module below.
//! ```
pub mod systemd_dbus_the_calls_a_stop_asks;
