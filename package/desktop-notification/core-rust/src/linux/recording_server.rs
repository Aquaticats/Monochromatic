//! A private D-Bus session bus and a recording `org.freedesktop.Notifications` service,
//! for tests only:
//! this crate's own,
//! and an app's through the feature `recording-server`.
//!
//! `PrivateBus::start` runs its own `dbus-daemon` on a socket in a scratch folder,
//! so no test ever reaches the user's session bus or notification service.
//! `Recorder` answers `Notify` and keeps every call,
//! so a test can assert the exact arguments.

/// Imports the map type of the hints that a recorded call carries.
use std::collections::HashMap;
/// Imports the shared ownership and lock types that share the recorded calls.
use std::sync::{
    Arc,
    Mutex,
};
/// Imports the counter of the questions about what the service can do.
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
/// Imports the duration type of the service's reply delay.
use std::time::Duration;

/// Imports the stream extension that reads messages one at a time.
use futures_util::StreamExt;
/// Imports the private bus that the service is served on,
/// and offers it beside the service.
pub use crate::linux::private_bus::PrivateBus;
/// Imports the connection,
/// message stream and variant types of the D-Bus client.
use zbus::{
    Connection,
    MessageStream,
    OwnedVariant,
};

/// One recorded `Notify` call,
/// reduced to what the tests assert.
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    /// Application name that the caller gave.
    pub app_name: String,
    /// Identifier of the notification that the call replaces,
    /// zero for a new one.
    pub replaces_id: u32,
    /// Icon name or path.
    pub app_icon: String,
    /// Headline of the notification.
    pub summary: String,
    /// Body text of the notification.
    pub body: String,
    /// Action keys and labels,
    /// alternating,
    /// as the call sends them.
    pub actions: Vec<String>,
    /// The names of the hints that the call carried,
    /// in sorted order.
    pub hint_names: Vec<String>,
    /// The urgency hint,
    /// when the call carried one.
    pub urgency: Option<u8>,
    /// The desktop entry hint,
    /// when the call carried one.
    pub desktop_entry: Option<String>,
    /// The `x-kde-appname` hint,
    /// which names the notification's channel,
    /// when the call carried one.
    pub channel: Option<String>,
    /// Milliseconds until the notification expires,
    /// or the server default.
    pub expire_timeout: i32,
}

/// The calls a recorder has seen,
/// shared with the test.
pub type Calls = Arc<Mutex<Vec<Call>>>;

/// The ids a recorder was asked to close,
/// shared with the test.
pub type Closed = Arc<Mutex<Vec<u32>>>;

/// How many times a recorder was asked what it can do (`GetCapabilities`),
/// shared with the test.
/// `AtomicUsize` is a whole number that the service's thread adds to while the test reads it.
pub type Questions = Arc<AtomicUsize>;

/// What the `Notify` call carries on the wire,
/// in the order the specification gives.
type NotifyBody = (
    String,
    u32,
    String,
    String,
    String,
    Vec<String>,
    HashMap<String, OwnedVariant>,
    i32,
);

/// Reduces a decoded `Notify` body to the fields the tests assert.
fn record(body: NotifyBody) -> Call {
    let (app_name, replaces_id, app_icon, summary, text, actions, hints, expire_timeout) = body;
    let mut hint_names: Vec<String> = hints.keys().cloned().collect();
    hint_names.sort();
    let urgency = hints
        .get("urgency")
        .and_then(|value| return u8::try_from(value).ok());
    let desktop_entry = hints
        .get("desktop-entry")
        .and_then(|value| return String::try_from(value.clone()).ok());
    let channel = hints
        .get("x-kde-appname")
        .and_then(|value| return String::try_from(value.clone()).ok());
    return Call {
        app_name,
        replaces_id,
        app_icon,
        summary,
        body: text,
        actions,
        hint_names,
        urgency,
        desktop_entry,
        channel,
        expire_timeout,
    };
}

/// How a recording service misbehaves:
/// a delay before every reply (a wedged service when long),
/// and a number of calls at the start that it refuses with an error reply and does not record.
#[derive(Clone, Copy, Debug, Default)]
pub struct Behavior {
    /// How long the service waits before it answers each call.
    pub delay: Duration,
    /// How many of the first calls the service refuses with an error reply.
    pub refuse_first: usize,
}

/// Answers `Notify` calls on `connection` until the bus goes away,
/// recording each and replying with the call count
/// after the delay of `behavior`;
/// the first `refuse_first` calls get an error reply instead.
fn answer_notify_calls(
    connection: &Connection,
    incoming: MessageStream,
    calls: &Calls,
    closed: &Closed,
    behavior: Behavior,
    refuse_replacements: bool,
    capabilities: Option<Vec<String>>,
    questions: &Questions,
) {
    zbus::block_on(answer_notify_calls_async(
        connection,
        incoming,
        calls,
        closed,
        behavior,
        refuse_replacements,
        capabilities,
        questions,
    ));
}

/// The body of `answer_notify_calls`,
/// run inside one `zbus::block_on` call on the service thread.
/// The delay is a blocking sleep on purpose:
/// it stands for a service that stopped answering.
async fn answer_notify_calls_async(
    connection: &Connection,
    mut incoming: MessageStream,
    calls: &Calls,
    closed: &Closed,
    behavior: Behavior,
    refuse_replacements: bool,
    capabilities: Option<Vec<String>>,
    questions: &Questions,
) {
    let mut refused = 0;
    while let Some(received) = incoming.next().await {
        let Ok(message) = received else {
            return;
        };
        let header = message.header();
        let member = header.member().map(ToString::to_string);
        // `GetCapabilities` is the freedesktop method through which a caller asks whether the server offers
        // action buttons ("actions") and other features. The recording service answers with the configured list.
        if member.as_deref() == Some("GetCapabilities") {
            questions.fetch_add(1, Ordering::SeqCst);
            // `None` is a service that never answers this question.
            let Some(listed) = capabilities.as_ref() else {
                continue;
            };
            if connection
                .reply(&header, &(listed.clone(),))
                .await
                .is_err()
            {
                return;
            }
            continue;
        }
        if member.as_deref() == Some("CloseNotification") {
            if let Ok(id) = message.body().deserialize::<u32>() {
                closed
                    .lock()
                    .expect("the closed ids lock is not poisoned")
                    .push(id);
            }
            if connection.reply(&header, &()).await.is_err() {
                return;
            }
            continue;
        }
        if member.as_deref() != Some("Notify") {
            continue;
        }
        let Ok(body) = message.body().deserialize::<NotifyBody>() else {
            continue;
        };
        std::thread::sleep(behavior.delay);
        // The second field of the body is the id of the notification to replace, zero for a new one.
        if refuse_replacements && body.1 != 0 {
            if connection
                .reply_error(
                    &header,
                    "org.freedesktop.DBus.Error.Failed",
                    &("replacement refused on purpose",),
                )
                .await
                .is_err()
            {
                return;
            }
            continue;
        }
        if refused < behavior.refuse_first {
            refused += 1;
            if connection
                .reply_error(
                    &header,
                    "org.freedesktop.DBus.Error.Failed",
                    &("refused on purpose",),
                )
                .await
                .is_err()
            {
                return;
            }
            continue;
        }
        let id = {
            let mut recorded = calls
                .lock()
                .expect("the recorded calls lock is not poisoned");
            recorded.push(record(body));
            u32::try_from(recorded.len()).expect("a test makes few calls")
        };
        if connection.reply(&header, &(id,)).await.is_err() {
            return;
        }
    }
    tracing::debug!("the recording notification service stopped reading its connection");
}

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
        let (connection, calls, closed, _questions) = self.serve(behavior, Some(capabilities), false);
        return (connection, calls, closed);
    }

    /// The same service,
    /// which also counts how often it is asked what it can do.
    /// `None` is a service that never answers that question and takes every other call.
    pub fn serve_counting_questions(
        &self,
        behavior: Behavior,
        capabilities: Option<&[&str]>,
    ) -> (Connection, Calls, Questions) {
        let (connection, calls, _closed, questions) = self.serve(behavior, capabilities, false);
        return (connection, calls, questions);
    }

    /// A service that takes a new notification and every close,
    /// and refuses with an error reply each call that would replace a notification already up.
    pub fn serve_refusing_replacements(&self) -> (Connection, Calls, Closed) {
        let (connection, calls, closed, _questions) = self.serve(Behavior::default(), Some(&["actions"]), true);
        return (connection, calls, closed);
    }

    /// Starts the recording service as the methods `serve_recording_closes`,
    /// `serve_counting_questions` and `serve_refusing_replacements` describe it.
    fn serve(
        &self,
        behavior: Behavior,
        capabilities: Option<&[&str]>,
        refuse_replacements: bool,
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
                refuse_replacements,
                answered,
                &counted,
            )
        });
        return (connection, calls, closed, questions);
    }
}
