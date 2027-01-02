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
//! `channel_file`,
//! `hints_of_a_notify_call`,
//! `what_the_server_can_do`,
//! `channel_folders`,
//! `config_lock`,
//! `files_written_whole`,
//! `switching_a_pop_up_off`,
//! `creating_a_channel`,
//! `notification_calls`,
//! `poster`,
//! `progress_messages`,
//! `progress_calls`,
//! `progress`,
//! `private_bus`,
//! `recorded_call`,
//! `recording_desktop`,
//! `answering_recorded_calls`,
//! `recording_server`,
//! `recording_job_server`.

/// How a recording service answers the calls it notes.
#[cfg(any(test, feature = "recording-server"))]
mod answering_recorded_calls;
/// Tests of a click on a notification itself and of a failed job.
#[cfg(test)]
mod body_click_tests;
/// Tests of what a notification's body looks like on the bus.
#[cfg(test)]
mod body_markup_tests;
/// What a failed bus step means to the caller.
mod bus_errors;
/// A channel's name and what its file holds.
mod channel_file;
/// Where a person's channels are kept.
mod channel_folders;
/// KConfig's lock of a configuration file.
mod config_lock;
/// A channel is there before its first notification.
mod creating_a_channel;
/// The time bound on every D-Bus step a synchronous thread takes.
pub mod dbus_step_bound;
/// A file that appears whole or not at all.
mod files_written_whole;
/// The bus names and signals of the notification service and of Plasma's job server.
pub mod freedesktop;
/// The hints of one `Notify` call.
mod hints_of_a_notify_call;
/// Tests of what the texts of a job view look like on the bus.
#[cfg(test)]
mod job_view_text_tests;
/// The notification service's calls and its button signals.
mod notification_calls;
/// Post,
/// replace and withdraw.
mod poster;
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
/// One call as a recording service keeps it.
#[cfg(any(test, feature = "recording-server"))]
mod recorded_call;
/// What makes a recording service stand for a desktop.
#[cfg(any(test, feature = "recording-server"))]
mod recording_desktop;
/// A stand-in for a job server,
/// for tests.
#[cfg(test)]
mod recording_job_server;
/// A private bus and a recording notification service,
/// for tests.
#[cfg(any(test, feature = "recording-server"))]
pub mod recording_server;
/// The thread that reads a subscription's signals.
mod signal_listener;
/// A channel starts without a pop-up.
mod switching_a_pop_up_off;
/// What the server can do,
/// and the form a body and a job view's texts take for it.
mod what_the_server_can_do;

/// Offers where channels are kept,
/// for a test that gives folders of its own.
pub use channel_folders::{
    CHANNEL_CREATION_BOUND,
    ChannelFolders,
};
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
