//! System notifications for a desktop app:
//! post one,
//! replace it,
//! withdraw it;
//! lasting or going by itself;
//! with buttons that call back;
//! and the progress of a running job.
//! A server that is silent,
//! refuses or is missing holds nobody up:
//! every bus step is bounded,
//! and the app is warned once.
//! Nothing takes the place of a notification that cannot appear.
//!
//! Linux only so far.
//! `README.md` says how macOS and Windows will answer each function.
//!
//! The files,
//! each using only those listed before it:
//! `joining_no_longer_than`,
//! `notifier_thread`,
//! `notice`,
//! `progress_view`,
//! `dbus_step_bound`,
//! `freedesktop`,
//! `signal_listener`,
//! `poster`,
//! `progress_messages`,
//! `progress_calls`,
//! `progress`,
//! `private_bus`,
//! `recording_server`.

/// The bounded wait for a thread.
pub mod joining_no_longer_than;
/// A notifier's own thread and its queue.
pub mod notifier_thread;
/// What an app says of itself and of one notification.
pub mod notice;
/// What the progress of a job shows.
pub mod progress_view;
/// The time bound on every D-Bus step a synchronous thread takes.
#[cfg(target_os = "linux")]
pub mod dbus_step_bound;
/// The bus names and signals of the notification service and of Plasma's job server.
#[cfg(target_os = "linux")]
pub mod freedesktop;
/// The thread that reads a subscription's signals.
#[cfg(target_os = "linux")]
pub mod signal_listener;
/// Post,
/// replace and withdraw.
#[cfg(target_os = "linux")]
pub mod poster;
/// The messages of a job's progress.
#[cfg(target_os = "linux")]
pub mod progress_messages;
/// The calls on the job view and on the progress notification.
#[cfg(target_os = "linux")]
mod progress_calls;
/// The progress of a running job.
#[cfg(target_os = "linux")]
pub mod progress;
/// A `dbus-daemon` of its own on a private socket,
/// for tests.
#[cfg(all(target_os = "linux", any(test, feature = "recording-server")))]
pub mod private_bus;
/// A private bus and a recording notification service,
/// for tests.
#[cfg(all(target_os = "linux", any(test, feature = "recording-server")))]
pub mod recording_server;
