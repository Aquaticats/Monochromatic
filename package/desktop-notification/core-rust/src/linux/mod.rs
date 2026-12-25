//! Linux:
//! `org.freedesktop.Notifications` and Plasma's job view over the session bus.
//! What is public here beyond `Poster`,
//! `Shown`,
//! `ProgressNotification` and `ProgressSignal` speaks D-Bus and exists on Linux only.
//!
//! The files,
//! each using only those listed before it:
//! `bus_errors`,
//! `dbus_step_bound`,
//! `freedesktop`,
//! `signal_listener`,
//! `presses_on_a_notification`,
//! `poster`,
//! `progress_messages`,
//! `progress_calls`,
//! `progress`,
//! `private_bus`,
//! `recording_server`.

/// Tests of a click on a notification itself and of a failed job.
#[cfg(test)]
mod body_click_tests;
/// What a failed bus step means to the caller.
mod bus_errors;
/// The time bound on every D-Bus step a synchronous thread takes.
pub mod dbus_step_bound;
/// The bus names and signals of the notification service and of Plasma's job server.
pub mod freedesktop;
/// Post,
/// replace and withdraw.
mod poster;
/// What is heard of a press on a shown notification.
mod presses_on_a_notification;
/// A `dbus-daemon` of its own on a private socket,
/// for tests.
#[cfg(any(test, feature = "recording-server"))]
pub mod private_bus;
/// The progress of a running job.
mod progress;
/// The calls on the job view and on the progress notification.
mod progress_calls;
/// The messages of a job's progress.
mod progress_messages;
/// A private bus and a recording notification service,
/// for tests.
#[cfg(any(test, feature = "recording-server"))]
pub mod recording_server;
/// The thread that reads a subscription's signals.
mod signal_listener;

/// Offers what every system has,
/// and what Linux adds to it.
pub use poster::{
    Connect,
    EXPIRY_NEVER,
    EXPIRY_SERVER_DEFAULT,
    Poster,
    Shown,
    capabilities,
};
/// Offers the progress of a job.
pub use progress::{
    ConnectOnce,
    ProgressNotification,
    ProgressSignal,
};
