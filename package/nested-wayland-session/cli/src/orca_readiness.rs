//! Watches the accessibility bus until Orca has registered its event listeners.
//!
//! Orca calls `org.a11y.atspi.Registry.RegisterEvent` once for each event type its scripts
//!  listen to,
//!  then closes the registration step with a `GetRegisteredEvents` call from the same
//!  connection.
//! The session must not start the hosted command on Orca's D-Bus name alone:
//!  before those calls the screen reader receives no events and every speech read would be silent.
//! A monitor connection with a `method_call` match rule observes both calls from outside,
//!  and records the unique bus name of the connection that registered,
//!  which also identifies Orca's own application root in the registry later.

/// Imports the channel the monitor thread reports through and the thread handle.
use std::{
    collections::HashSet,
    sync::{
        Arc,
        Mutex,
        MutexGuard,
        PoisonError,
        atomic::{
            AtomicBool,
            Ordering,
        },
    },
    thread::JoinHandle,
    time::Duration,
};

/// Imports error context and the result channel.
use anyhow::{
    Context,
    Result,
};

/// Imports the message stream type and the match rule type.
use zbus::{
    MessageStream,
    connection::Builder,
    message::{
        Message,
        Type,
    },
};

/// Imports `StreamExt` for `next` on the message stream.
use futures_util::StreamExt;

/// Imports the bounded bus step helpers.
use crate::{
    bus_step_bound::{
        block_on_bounded,
        build_bounded,
        within,
    },
    lazy_error_text::with_message,
};

/// The interface of the real registry daemon.
///
/// What:
///      `const REGISTRY_INTERFACE: &str = "org.a11y.atspi.Registry"`.
/// Why:
///       The monitor only looks at method calls on this interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REGISTRY_INTERFACE = "org.a11y.atspi.Registry";
/// ```
const REGISTRY_INTERFACE: &str = "org.a11y.atspi.Registry";

/// How long one monitor read waits before checking the stop flag again.
///
/// What:
///      `const MONITOR_POLL: Duration = Duration::from_millis(100)`.
/// Why:
///       The stream read must end periodically so dropping the monitor stops its thread promptly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MONITOR_POLL_MS = 100;
/// ```
const MONITOR_POLL: Duration = Duration::from_millis(100);

/// How long callers sleep between checks of the monitor's recorded state.
///
/// What:
///      `const STATE_POLL_INTERVAL: Duration = Duration::from_millis(10)`.
/// Why:
///       Orca registers listeners within a second;
///  a short poll catches that without busy spinning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATE_POLL_INTERVAL_MS = 10;
/// ```
const STATE_POLL_INTERVAL: Duration = Duration::from_millis(10);

/// What the monitor thread has observed so far.
///
/// What:
///      `pub struct OrcaReadinessState { ... }`.
///  The connection that completed listener registration with GetRegisteredEvents,
///  and a monitor failure if the bus closed.
/// Why:
///       The startup wait reads these fields from the compositor thread while the monitor
///  thread records them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OrcaReadinessState = { readySender?: string; error?: string };
/// ```
#[derive(Debug, Default)]
pub struct OrcaReadinessState {
    /// The connection that sent `GetRegisteredEvents` after registering listeners.
    pub ready_sender: Option<String>,
    /// A failure that stopped the monitor before readiness.
    pub error: Option<String>,
}

/// A running monitor for Orca's listener registration.
///
/// What:
///      `pub struct OrcaReadinessMonitor { ... }`.
///  Owns the shared state,
///  the stop flag,
///  and the monitor thread.
/// Why:
///       Dropping the value stops and joins the thread,
///  so no monitor connection outlives the session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OrcaReadinessMonitor {
///   state: SharedOrcaReadinessState; stop: SharedFlag; thread: Thread;
/// }
/// ```
pub struct OrcaReadinessMonitor {
    /// State shared with the monitor thread.
    state: Arc<Mutex<OrcaReadinessState>>,
    /// Setting this stops the monitor loop on its next poll.
    stop: Arc<AtomicBool>,
    /// The thread running the monitor loop.
    thread: Option<JoinHandle<()>>,
}

/// Locks the readiness state,
/// recovering the value if an earlier lock panicked.
fn lock_state(state: &Mutex<OrcaReadinessState>) -> MutexGuard<'_, OrcaReadinessState> {
    return state.lock().unwrap_or_else(PoisonError::into_inner);
}

/// Notes one observed registry call and returns the sender when readiness is reached.
///
/// What:
///      `fn record_registry_call(message: &Message, registered: &mut HashSet<String>) -> Option<String>`.
///  On a method call to the registry interface,
///  `RegisterEvent` adds the sender to `registered`,
///  and `GetRegisteredEvents` from a sender already in `registered` reports readiness with that
///  sender's unique name.
/// Why:
///       The same connection registers every listener and then asks for the registered list,
///  so its name identifies both readiness and Orca's later application root entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordRegistryCall(message: Message, registered: Set<string>): string | undefined {
///   if (message.type !== "method_call") return undefined;
///   if (message.interface !== REGISTRY_INTERFACE) return undefined;
///   const sender = message.sender;
///   if (message.member === "RegisterEvent") { registered.add(sender); return undefined; }
///   if (message.member === "GetRegisteredEvents" && registered.has(sender)) return sender;
///   return undefined;
/// }
/// ```
fn record_registry_call(
    message: &Message,
    registered: &mut HashSet<String>,
) -> Option<String> {
    if message.message_type() != Type::MethodCall {
        return None;
    }
    let header = message.header();
    let interface = header.interface()?;
    if interface.as_str() != REGISTRY_INTERFACE {
        return None;
    }
    let member = header.member()?;
    let sender = header.sender()?;
    let sender_name: String = sender.as_str().to_owned();
    if member.as_str() == "RegisterEvent" {
        registered.insert(sender_name);
        return None;
    }
    if member.as_str() == "GetRegisteredEvents" && registered.contains(&sender_name) {
        return Some(sender_name);
    }
    return None;
}

/// Runs the monitor loop on its thread until readiness,
/// bus closure,
/// or the stop flag.
///
/// What:
///      `fn run_monitor(messages: MessageStream, state: &Arc<Mutex<OrcaReadinessState>>, stop: &Arc<AtomicBool>)`.
///  Reads the monitored messages inside `zbus::block_on`,
///  polls the stop flag every `MONITOR_POLL`,
///  and records readiness or bus closure in the shared state.
/// Why:
///       The monitor connection needs one runtime thread of its own;
///  this function is the whole lifetime of that thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runMonitor(messages: MessageStream, state, stop): void {
///   zbus.blockOn(async () => {
///     const registered = new Set<string>();
///     while (!stop.value) {
///       const message = await nextWithin(messages, 100);
///       if (!message) return;
///       const sender = recordRegistryCall(message, registered);
///       if (sender) { state.readySender = sender; return; }
///     }
///   });
/// }
/// ```
fn run_monitor(
    mut messages: MessageStream,
    state: &Arc<Mutex<OrcaReadinessState>>,
    stop: &Arc<AtomicBool>,
) {
    zbus::block_on(async move {
        // What: `HashSet<String>` remembers every sender that registered an event type.
        // Why:  GetRegisteredEvents only proves readiness when the same sender registered first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const registered = new Set<string>();
        // ```
        let mut registered: HashSet<String> = HashSet::new();
        loop {
            if stop.load(Ordering::Relaxed) {
                return;
            }
            let next = within(
                MONITOR_POLL,
                "waiting for an accessibility registry method call",
                async {
                    return Ok::<Option<Result<Message, zbus::Error>>, anyhow::Error>(
                        messages.next().await,
                    );
                },
            )
            .await;
            match next {
                Ok(Some(Ok(message))) => {
                    if let Some(sender) = record_registry_call(&message, &mut registered) {
                        lock_state(state).ready_sender = Some(sender);
                        return;
                    }
                }
                Ok(Some(Err(error))) => {
                    lock_state(state).error = Some(format!(
                        "reading the accessibility bus while waiting for Orca's listeners failed: {error}"
                    ));
                    return;
                }
                Ok(None) => {
                    lock_state(state).error = Some(
                        "the accessibility bus closed before Orca registered its event listeners"
                            .to_string(),
                    );
                    return;
                }
                Err(_timeout_or_read) => {
                    // A timeout just rechecks the stop flag; a read error ends the bus stream next.
                }
            }
        }
    });
}

/// Starting the monitor and reading its observations.
impl OrcaReadinessMonitor {
    /// Opens a monitor connection on the accessibility bus and starts its thread.
    ///
    /// What:
    ///      `pub fn start(accessibility_address: &str) -> Result<Self>`.
    ///  Connects to the accessibility bus,
    ///  calls `org.freedesktop.DBus.Monitoring.BecomeMonitor` with a `method_call` rule for the
    ///  registry interface,
    ///  and starts the thread that reads matching messages.
    /// Why:
    ///       The connection must be monitoring before Orca starts,
    ///  or the registration calls are missed and the startup wait never ends.
    ///
    /// # Errors
    ///
    /// Fails when the bus connection,
    ///  the monitor call,
    ///  or the thread cannot be started.
    pub fn start(accessibility_address: &str) -> Result<Self> {
        let connection = build_bounded(
            Builder::address(accessibility_address),
            "connecting the Orca readiness monitor to the accessibility bus",
        )?;
        let rules: Vec<String> =
            vec!["type='method_call',interface='org.a11y.atspi.Registry'".to_string()];
        let monitor_body = (rules, 0_u32);
        let monitor_builder = connection.call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus.Monitoring"),
            "BecomeMonitor",
            &monitor_body,
        );
        with_message(
            block_on_bounded(
                "making the Orca readiness connection a bus monitor",
                monitor_builder,
            ),
            format_args!("making the readiness connection a monitor on the accessibility bus"),
        )?;
        let messages = MessageStream::from(connection);
        let state = Arc::new(Mutex::new(OrcaReadinessState::default()));
        let stop = Arc::new(AtomicBool::new(false));
        let thread_state = Arc::clone(&state);
        let thread_stop = Arc::clone(&stop);
        let thread = std::thread::Builder::new()
            .name("nws-orca-ready".to_owned())
            .spawn(move || run_monitor(messages, &thread_state, &thread_stop))
            .context("starting the Orca readiness monitor thread")?;
        return Ok(Self {
            state,
            stop,
            thread: Some(thread),
        });
    }

    /// The connection name that completed Orca's listener registration,
    ///  if observed yet.
    ///
    /// What:
    ///      `pub fn ready_sender(&self) -> Option<String>`.
    /// Why:
    ///       The startup wait polls this,
    ///  and the screen reader keeps the name to recognize Orca's own registry entry.
    #[must_use]
    pub fn ready_sender(&self) -> Option<String> {
        return lock_state(&self.state).ready_sender.clone();
    }

    /// A failure that stopped the monitor before readiness,
    /// if any.
    ///
    /// What:
    ///      `pub fn error(&self) -> Option<String>`.
    /// Why:
    ///       A closed accessibility bus must fail startup with its cause instead of a bare timeout.
    #[must_use]
    pub fn error(&self) -> Option<String> {
        return lock_state(&self.state).error.clone();
    }

    /// Waits up to `bound` for Orca's listener registration and returns the connection name.
    ///
    /// What:
    ///      `pub fn wait_ready(&self, bound: Duration) -> Result<String>`.
    ///  Polls the shared state every `STATE_POLL_INTERVAL` until a sender appears,
    ///  a monitor error is recorded,
    ///  or the deadline passes.
    /// Why:
    ///       Callers start Orca right after this monitor and then wait here for its readiness proof.
    ///
    /// # Errors
    ///
    /// Fails when the monitor recorded an error or the registration did not finish in `bound`.
    pub fn wait_ready(
        &self,
        bound: Duration,
    ) -> Result<String> {
        let deadline = std::time::Instant::now() + bound;
        loop {
            if let Some(sender) = self.ready_sender() {
                return Ok(sender);
            }
            if let Some(message) = self.error() {
                anyhow::bail!("{message}");
            }
            if std::time::Instant::now() >= deadline {
                anyhow::bail!(
                    "Orca did not register its accessibility event listeners on the accessibility bus within {bound:?}"
                );
            }
            std::thread::sleep(STATE_POLL_INTERVAL);
        }
    }
}

/// Stopping the monitor thread when the value goes away.
impl Drop for OrcaReadinessMonitor {
    /// Sets the stop flag and joins the monitor thread.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take()
            && thread.join().is_err()
        {
            tracing::warn!("the Orca readiness monitor thread panicked");
        }
    }
}

/// Unit tests for the readiness monitor and its message classification.
#[cfg(test)]
#[path = "orca_readiness_tests.rs"]
mod tests;
