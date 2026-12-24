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
/// Imports the line reader that reads the daemon's address.
use std::io::{
    BufRead,
    BufReader,
};
/// Imports the path types of the daemon's socket folder.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the process types that start the daemon.
use std::process::{
    Child,
    Command,
    Stdio,
};
/// Imports the counter that tells the folders of one test process apart.
use std::sync::atomic::{
    AtomicU32,
    Ordering,
};
/// Imports the shared ownership and lock types that share the recorded calls.
use std::sync::{
    Arc,
    Mutex,
};
/// Imports the duration type of the service's reply delay.
use std::time::Duration;

/// Imports the stream extension that reads messages one at a time.
use futures_util::StreamExt;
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
    capabilities: Vec<String>,
) {
    zbus::block_on(answer_notify_calls_async(
        connection,
        incoming,
        calls,
        closed,
        behavior,
        capabilities,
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
    capabilities: Vec<String>,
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
            if connection
                .reply(&header, &(capabilities.clone(),))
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

/// A `dbus-daemon` on a private socket,
/// killed and cleaned up on drop.
pub struct PrivateBus {
    /// The daemon process,
    /// killed on drop.
    child: Child,
    /// The private folder that holds the daemon's socket,
    /// removed on drop.
    folder: PathBuf,
    /// The bus address that clients connect to.
    pub address: String,
}

/// How many buses this process has started.
static STARTED: AtomicU32 = AtomicU32::new(0);

/// The folder of one bus under `runtime`.
/// Its name is short on purpose:
/// the daemon creates its socket inside it,
/// and a Unix socket's path holds at most 107 bytes.
fn socket_folder(
    runtime: &Path,
    process: u32,
    number: u32,
) -> PathBuf {
    return runtime.join(format!("bus-{process}-{number}"));
}

/// Methods of `PrivateBus` that start the daemon,
/// connect to it and serve the notification service on it.
impl PrivateBus {
    /// Starts the daemon and reads its address.
    ///
    /// # Panics
    /// When `dbus-daemon` is not installed or does not print an address,
    /// with what the daemon said;
    /// the tests need it and say so.
    pub fn start() -> PrivateBus {
        // The folder lives in the per-user runtime directory, because the build directory's path is already longer than
        // a socket's path may be.
        let runtime = std::env::var_os("XDG_RUNTIME_DIR")
            .expect("XDG_RUNTIME_DIR holds the short socket directory");
        return PrivateBus::start_in(Path::new(&runtime));
    }

    /// Starts the daemon with its socket folder under `runtime`.
    fn start_in(runtime: &Path) -> PrivateBus {
        let number = STARTED.fetch_add(1, Ordering::SeqCst);
        let folder = socket_folder(runtime, std::process::id(), number);
        std::fs::create_dir_all(&folder).expect("the scratch folder is made");
        let config = folder.join("bus.conf");
        let text = format!(
            "<!DOCTYPE busconfig PUBLIC \"-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN\" \
             \"http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd\">\n\
             <busconfig><type>session</type><listen>unix:dir={}</listen><auth>EXTERNAL</auth>\
             <policy context=\"default\"><allow send_destination=\"*\" eavesdrop=\"true\"/>\
             <allow eavesdrop=\"true\"/><allow own=\"*\"/></policy></busconfig>\n",
            folder.display()
        );
        std::fs::write(&config, text).expect("the bus config is written");
        let complaints = folder.join("stderr");
        let mut child = Command::new("dbus-daemon")
            .arg("--nofork")
            .arg("--print-address=1")
            .arg(format!("--config-file={}", config.display()))
            .stdout(Stdio::piped())
            .stderr(std::fs::File::create(&complaints).expect("the daemon's stderr file is made"))
            .spawn()
            .expect("dbus-daemon must be installed to run the notification bus tests");
        let stdout = child.stdout.take().expect("the daemon's stdout is piped");
        let mut printed = String::new();
        BufReader::new(stdout)
            .read_line(&mut printed)
            .expect("the daemon prints its address");
        let address = printed.trim().to_string();
        if !address.starts_with("unix:") {
            let said = std::fs::read_to_string(&complaints).unwrap_or_default();
            // The daemon has ended or is of no use; a failure to stop it changes nothing about what is reported.
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_dir_all(&folder);
            panic!(
                "dbus-daemon gave no address (it printed {address:?}) and said: {}",
                said.trim()
            );
        }
        return PrivateBus {
            child,
            folder,
            address,
        };
    }

    /// Connects a client to this bus with a bounded reply wait.
    pub fn connect(
        &self,
        timeout: Duration,
    ) -> zbus::Result<Connection> {
        return crate::dbus_step_bound::connect(
            zbus::connection::Builder::address(self.address.as_str()),
            timeout,
        );
    }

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
        let closed: Closed = Arc::new(Mutex::new(Vec::new()));
        let recorded_closed = Arc::clone(&closed);
        let calls: Calls = Arc::new(Mutex::new(Vec::new()));
        let connection = crate::dbus_step_bound::connect(
            zbus::connection::Builder::address(self.address.as_str())
                .name("org.freedesktop.Notifications"),
            crate::dbus_step_bound::DBUS_STEP_BOUND,
        )
        .expect("the recording notification service starts");
        let serving = connection.clone();
        // The iterator is made here, before the thread starts: a call that arrives before an iterator exists is never
        // delivered to it, and a loaded host delayed the thread past the first call, which then timed out.
        let incoming = MessageStream::from(&connection);
        let recorded = Arc::clone(&calls);
        let answered: Vec<String> = capabilities
            .iter()
            .map(|capability| return (*capability).to_string())
            .collect();
        std::thread::spawn(move || {
            answer_notify_calls(
                &serving,
                incoming,
                &recorded,
                &recorded_closed,
                behavior,
                answered,
            )
        });
        return (connection, calls, closed);
    }
}

/// Kills the daemon and removes its socket folder,
/// so that no test leaves a process behind.
impl Drop for PrivateBus {
    /// What:
    /// Kills the daemon and removes its socket folder.
    /// Why:
    /// A test that panics must still leave no process or folder behind.
    fn drop(&mut self) {
        if let Err(error) = self.child.kill() {
            tracing::debug!(error = %error, "the private bus daemon was already gone");
        }
        if let Err(error) = self.child.wait() {
            tracing::debug!(error = %error, "the private bus daemon could not be waited for");
        }
        if let Err(error) = std::fs::remove_dir_all(&self.folder) {
            tracing::debug!(error = %error, "the private bus folder could not be removed");
        }
    }
}

/// Tests of the daemon's start.
#[cfg(test)]
#[path = "recording_server_tests.rs"]
mod tests;
