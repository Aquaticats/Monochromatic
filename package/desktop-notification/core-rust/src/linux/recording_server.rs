//! A private D-Bus session bus and a recording `org.freedesktop.Notifications` service,
//! for tests only:
//! this crate's own,
//! and an app's through the feature `recording-server`.
//!
//! `PrivateBus::start` runs its own `dbus-daemon` on a socket in a scratch folder,
//! so no test ever reaches the user's session bus or notification service.
//! `Recorder` answers `Notify` and keeps every call,
//! so a test can assert the exact arguments.

/// Imports the path of the file a stand-in for a desktop looks for.
use std::path::PathBuf;
/// Imports the counter of the questions about what the service can do.
use std::sync::atomic::AtomicUsize;
/// Imports the shared ownership and lock types that share the recorded calls.
use std::sync::{
    Arc,
    Mutex,
};
/// Imports the duration type of the service's reply delay.
use std::time::Duration;

/// Imports the answering of calls,
/// and offers what it notes and how it misbehaves beside the service.
use crate::linux::answering_recorded_calls::answer_notify_calls;
/// Offers the types a test reads and sets.
pub use crate::linux::answering_recorded_calls::{
    Behavior,
    Calls,
    Closed,
    Questions,
};
/// Imports the private bus that the service is served on,
/// and offers it beside the service.
pub use crate::linux::private_bus::PrivateBus;
/// Offers one recorded call beside the service.
pub use crate::linux::recorded_call::Call;
/// Offers what such a service saw beside the service.
pub use crate::linux::recording_desktop::{
    Arrivals,
    Arrived,
};
/// Imports what makes the service stand for a desktop.
use crate::linux::recording_desktop::{
    Desktop,
    listen_for_changed_configuration,
};
/// Imports the connection,
/// message stream and variant types of the D-Bus client.
use zbus::{
    Connection,
    MessageStream,
};

/// Methods of `PrivateBus` that serve the notification service on it.
impl PrivateBus {
    /// Starts a recording notification service on this bus and returns its connection and calls.
    pub fn serve_notifications(
        &self,
        delay: Duration,
    ) -> (Connection, Calls) {
        return self.serve_notifications_with(Behavior {
            delay,
            refuse_first: 0,
        });
    }

    /// Starts a recording notification service that misbehaves as `behavior` says.
    pub fn serve_notifications_with(
        &self,
        behavior: Behavior,
    ) -> (Connection, Calls) {
        return self.serve_notifications_with_capabilities(behavior, &["actions"]);
    }

    /// Starts a recording notification service that also answers `GetCapabilities` with the given entries.
    pub fn serve_notifications_with_capabilities(
        &self,
        behavior: Behavior,
        capabilities: &[&str],
    ) -> (Connection, Calls) {
        let (connection, calls, _closed) = self.serve_recording_closes(behavior, capabilities);
        return (connection, calls);
    }

    /// The same service,
    /// which also gives the ids it was asked to close.
    pub fn serve_recording_closes(
        &self,
        behavior: Behavior,
        capabilities: &[&str],
    ) -> (Connection, Calls, Closed) {
        let (connection, calls, closed, _questions) =
            self.serve(behavior, Some(capabilities), false, None, Duration::ZERO);
        return (connection, calls, closed);
    }

    /// The same service,
    /// which records an accepted `Notify` call and then holds its reply for `after_recording`,
    /// so a test can see the call before its producer has the answer.
    pub fn serve_notifications_holding_reply_after_recording(
        &self,
        after_recording: Duration,
    ) -> (Connection, Calls) {
        let (connection, calls, _closed, _questions) = self.serve(
            Behavior::default(),
            Some(&["actions"]),
            false,
            None,
            after_recording,
        );
        return (connection, calls);
    }

    /// The same service,
    /// which also counts how often it is asked what it can do.
    /// `None` is a service that never answers that question and takes every other call.
    pub fn serve_counting_questions(
        &self,
        behavior: Behavior,
        capabilities: Option<&[&str]>,
    ) -> (Connection, Calls, Questions) {
        let (connection, calls, _closed, questions) =
            self.serve(behavior, capabilities, false, None, Duration::ZERO);
        return (connection, calls, questions);
    }

    /// A service that takes a new notification and every close,
    /// and refuses with an error reply each call that would replace a notification already up.
    pub fn serve_refusing_replacements(&self) -> (Connection, Calls, Closed) {
        let (connection, calls, closed, _questions) = self.serve(
            Behavior::default(),
            Some(&["actions"]),
            true,
            None,
            Duration::ZERO,
        );
        return (connection, calls, closed);
    }

    /// A service that says it is Plasma and keeps,
    /// in order,
    /// who asked it,
    /// KConfig's signals and the notifications,
    /// each with whether the file `watched` existed by then.
    pub fn serve_as_plasma(
        &self,
        watched: PathBuf,
    ) -> (Connection, Calls, Arrivals) {
        return self.serve_as_desktop(true, watched);
    }

    /// The same service saying that it is not Plasma.
    pub fn serve_as_another_desktop(
        &self,
        watched: PathBuf,
    ) -> (Connection, Calls, Arrivals) {
        return self.serve_as_desktop(false, watched);
    }

    /// The service of the two methods above.
    fn serve_as_desktop(
        &self,
        plasma: bool,
        watched: PathBuf,
    ) -> (Connection, Calls, Arrivals) {
        let (desktop, arrivals) = Desktop::new(plasma, watched);
        let (connection, calls, _closed, _questions) = self.serve(
            Behavior::default(),
            Some(&["actions"]),
            false,
            Some(desktop),
            Duration::ZERO,
        );
        return (connection, calls, arrivals);
    }

    /// Starts the recording service as the methods `serve_recording_closes`,
    /// `serve_counting_questions` and `serve_refusing_replacements` describe it.
    fn serve(
        &self,
        behavior: Behavior,
        capabilities: Option<&[&str]>,
        refuse_replacements: bool,
        desktop: Option<Desktop>,
        after_recording: Duration,
    ) -> (Connection, Calls, Closed, Questions) {
        let closed: Closed = Arc::new(Mutex::new(Vec::new()));
        let recorded_closed = Arc::clone(&closed);
        let questions: Questions = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&questions);
        let calls: Calls = Arc::new(Mutex::new(Vec::new()));
        let connection = crate::linux::dbus_step_bound::connect(
            zbus::connection::Builder::address(self.address.as_str())
                .name("org.freedesktop.Notifications"),
            crate::linux::dbus_step_bound::DBUS_STEP_BOUND,
        )
        .expect("the recording notification service starts");
        let serving = connection.clone();
        // The iterator is made here, before the thread starts: a call that arrives before an iterator exists is never
        // delivered to it, and a loaded host delayed the thread past the first call, which then timed out.
        let incoming = MessageStream::from(&connection);
        if desktop.is_some() {
            listen_for_changed_configuration(&connection);
        }
        let recorded = Arc::clone(&calls);
        let answered: Option<Vec<String>> = capabilities.map(|listed| {
            return listed
                .iter()
                .map(|capability| return (*capability).to_string())
                .collect();
        });
        std::thread::spawn(move || {
            answer_notify_calls(
                &serving,
                incoming,
                &recorded,
                &recorded_closed,
                behavior,
                after_recording,
                refuse_replacements,
                answered,
                &counted,
                desktop,
            )
        });
        return (connection, calls, closed, questions);
    }
}
