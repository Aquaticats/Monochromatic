//! What the crate is on every system:
//! the words of a notification and of a job's progress,
//! the errors,
//! and the thread an app notifies from.
//!
//! The files,
//! each using only those listed before it:
//! `joining_no_longer_than`,
//! `notifier_thread`,
//! `notice`,
//! `progress_view`,
//! `notification_error`,
//! `press`,
//! `body_clicks`,
//! `one_warning`.

/// The bounded wait for a thread.
pub mod joining_no_longer_than;
/// A notifier's own thread and its queue.
pub mod notifier_thread;
/// What an app says of itself and of one notification.
pub mod notice;
/// What the progress of a job shows.
pub mod progress_view;
/// Why a notification could not be had.
pub mod notification_error;
/// What a press of a button calls.
pub mod press;
/// What a click on a notification itself calls.
pub mod body_clicks;
/// The one warning of a poster.
pub mod one_warning;
