//! The notifier thread of the notifications for states and events,
//! Linux only.
//!
//! It keeps which lasting states hold and the id of each one's notification,
//! posts,
//! takes back,
//! and listens for the Unlock button.

/// What:
///     `BTreeMap` is the standard library's map kept in key order;
///     its sibling `HashMap` has no order.
///     `HashMap` carries the hints of one call.
/// Why:
///     Taking all notifications back at the end goes in a fixed order,
///     so a test can name it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Map`.
/// ```
use std::collections::{
    BTreeMap,
    HashMap,
};
/// What:
///     `Arc` is a pointer to one value that several owners share,
///     also across threads.
/// Why:
///     Each listener thread calls the same Unlock callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: functions are shared by reference.
/// ```
use std::sync::Arc;
/// What:
///     `Receiver` is the reading end of the standard library's queue.
/// Why:
///     The thread waits on it for the next report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// port.on('message', handle);
/// ```
use std::sync::mpsc::Receiver;

/// What:
///     `Connection` of `zbus` is one open bus line,
///     `Proxy` calls methods on one remote object,
///     and `Variant` is a value that carries its own type,
///     as the hints of a notification do.
/// Why:
///     Posting and taking back are two method calls on the notification service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sessionBus, Variant } from 'dbus-next';
/// ```
use zbus::{
    Connection,
    Proxy,
    Variant,
};

/// What:
///     `Identity` names the app to the desktop.
/// Why:
///     The notification shows the app's name and icon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Identity } from './analysis_notification';
/// ```
use crate::analysis_notification::Identity;
/// What:
///     The notification service's bus names,
///     the signal subscription and the thread that reads it,
///     shared with the analysis indicator.
/// Why:
///     The Unlock button arrives as a signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from './analysis_notification_wire';
/// ```
use crate::analysis_notification_wire::{
    Backend,
    BusSignal,
    NOTIFICATIONS_INTERFACE,
    NOTIFICATIONS_NAME,
    NOTIFICATIONS_PATH,
    owner_of,
    spawn_listener_on_stream,
    subscriber_stream,
};
/// What:
///     `step` waits for one bus call for a stated time at most.
/// Why:
///     A silent server must not hold this thread for good.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { step } from './dbus_step_bound';
/// ```
use crate::dbus_step_bound::step;
/// What:
///     `ServerLine` is the line to the notification server that every such notifier shares.
/// Why:
///     It connects on first use,
///     forgets a failed connection and warns once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServerLine } from './notification_server_line';
/// ```
use crate::notification_server_line::ServerLine;

/// What:
///     The types of the handle's side.
/// Why:
///     The thread is told in them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ... } from './state_and_event_notification';
/// ```
use super::{
    LastingState,
    NotificationWords,
    StateAndEventNotificationConfig,
};

/// The action key of the Unlock button.
pub(super) const ACTION_UNLOCK: &str = "unlock";

/// The label of the Unlock button.
const ACTION_LABEL_UNLOCK: &str = "Unlock";

/// What:
///     `u8` is an unsigned byte,
///     the type the notification specification gives the urgency
///     (its siblings `u32` and `i32` would be refused by a server).
/// Why:
///     1 is "normal".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const URGENCY_NORMAL = 1;
/// ```
pub(super) const URGENCY_NORMAL: u8 = 1;

/// "critical",
/// which a server should not let expire.
pub(super) const URGENCY_CRITICAL: u8 = 2;

/// The expiry that means "never" in the specification;
/// `i32` is the signed type the call takes.
pub(super) const EXPIRY_NEVER: i32 = 0;

/// The expiry that leaves the time to the server.
pub(super) const EXPIRY_SERVER_DEFAULT: i32 = -1;

/// One message to the notifier thread.
pub(crate) enum Input {
    /// A lasting state holds.
    Began(
        /// The state.
        LastingState,
        /// What its notification says.
        NotificationWords,
    ),
    /// A lasting state does not hold.
    Ended(
        /// The state.
        LastingState,
    ),
    /// Something happened once.
    Happened(
        /// What its notification says.
        NotificationWords,
    ),
    /// Take everything lasting back and end.
    Stop,
}

/// What:
///     `Worker` is the thread's state.
///     `Option<u32>` is "a notification id or nothing":
///     nothing when the post failed.
/// Why:
///     A state is in the map while it holds,
///     so it is posted once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Worker = { identity: Identity; line: ServerLine; unlock: () => void; holding: Map<LastingState, number | undefined> };
/// ```
pub(super) struct Worker {
    /// The names with which the player introduces itself.
    identity: Identity,
    /// The line to the notification server.
    line: ServerLine,
    /// Called when the person presses Unlock.
    unlock: Arc<dyn Fn() + Send + Sync + 'static>,
    /// The states that hold,
    /// each with the id of its notification.
    holding: BTreeMap<LastingState, Option<u32>>,
}

/// Methods of `Worker`.
impl Worker {
    /// Build the thread's state with nothing shown.
    pub(super) fn new(config: StateAndEventNotificationConfig) -> Worker {
        return Worker {
            identity: config.identity,
            line: ServerLine::new(config.connect),
            unlock: config.unlock,
            // `BTreeMap::new()` is an empty map.
            holding: BTreeMap::new(),
        };
    }

    /// What:
    ///     `run` handles one message after another until told to stop,
    ///     then takes back what still shows.
    ///     `mut self` means the thread owns the state and may change it.
    /// Why:
    ///     A notification about a state must not outlive the player.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for await (const input of receiver) { ... } withdrawAll();
    /// ```
    pub(super) fn run(
        mut self,
        // `&` lends the receiving end.
        receiver: &Receiver<Input>,
    ) {
        loop {
            // `match` picks the branch by the kind of message; `Err` means every handle is gone.
            match receiver.recv() {
                Ok(Input::Began(state, words)) => self.began(state, &words),
                Ok(Input::Ended(state)) => self.ended(state),
                Ok(Input::Happened(words)) => {
                    // `let _` discards the id: an event is never taken back.
                    let _ = self.post(&words, false);
                }
                Ok(Input::Stop) | Err(_) => break,
            }
        }
        // What:     `std::mem::take` moves the map out and leaves an empty one.
        // Why:      Each entry is closed once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shown = this.holding; this.holding = new Map();
        // ```
        let shown = std::mem::take(&mut self.holding);
        // `.into_values().flatten()` walks the values and skips the states that have no id.
        for id in shown.into_values().flatten() {
            self.close(id);
        }
    }

    /// Post the notification of a state that did not hold before.
    fn began(
        &mut self,
        state: LastingState,
        words: &NotificationWords,
    ) {
        // `&state` lends the key for the lookup.
        if self.holding.contains_key(&state) {
            return;
        }
        let id = self.post(words, true);
        self.holding.insert(state, id);
    }

    /// Take back the notification of a state that is over.
    fn ended(
        &mut self,
        state: LastingState,
    ) {
        // What:     `if let Some(Some(id))` runs when the state held and its post had given an id.
        // Why:      There is nothing to close otherwise.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const id = this.holding.get(state); this.holding.delete(state); if (id !== undefined) close(id);
        // ```
        if let Some(Some(id)) = self.holding.remove(&state) {
            self.close(id);
        }
    }

    /// What:
    ///     `post` posts `words` and returns the id,
    ///     or `None` after a failure.
    /// Why:
    ///     A failed post is logged once and not tried again:
    ///     the message goes out once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// post(words, lasting): number | undefined
    /// ```
    fn post(
        &mut self,
        words: &NotificationWords,
        lasting: bool,
    ) -> Option<u32> {
        // What:     `match` posts when there is a connection and passes a failure on otherwise.
        // Why:      Both failures are handled in one place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { return this.notify(this.line.connection(), words, lasting); } catch (error) { ... }
        // ```
        let outcome = match self.line.connection() {
            // `&` lends the connection.
            Ok(connection) => self.notify(&connection, words, lasting),
            // `Err` is the failure case.
            Err(error) => Err(error),
        };
        match outcome {
            // `Some` is the present case.
            Ok(id) => return Some(id),
            Err(error) => {
                self.line.disconnect();
                self.line.failed("notification about a state of the player could not be posted", &error);
                return None;
            }
        }
    }

    /// What:
    ///     `notify` asks what the server can do,
    ///     subscribes when a button is offered,
    ///     posts,
    ///     and starts the button's listener.
    /// Why:
    ///     The subscription comes before the post,
    ///     so a quick press is not lost.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// notify(connection, words, lasting): number
    /// ```
    fn notify(
        &self,
        connection: &Connection,
        words: &NotificationWords,
        lasting: bool,
    ) -> zbus::Result<u32> {
        // `?` returns a failure to the caller.
        let proxy = notification_proxy(connection)?;
        // What:     `.unwrap_or_default()` takes the listed capabilities, or an empty list after a failure.
        // Why:      A server whose list cannot be read still gets the text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listed: string[] = await capabilities().catch(() => []);
        // ```
        let listed: Vec<String> = step(proxy.call("GetCapabilities", &())).unwrap_or_default();
        // `&listed` lends the list to the lookup.
        let persistence = lists(&listed, "persistence");
        let actions = lists(&listed, "actions");
        let listen = if words.unlock && actions {
            // `Some((a, b))` holds two values that are only useful together.
            Some((
                subscriber_stream(connection, Backend::Notification)?,
                owner_of(connection, NOTIFICATIONS_NAME)?,
            ))
        } else {
            None
        };
        // `let mut` because the button is added below; `Vec<&str>` is a list of borrowed texts.
        let mut offered: Vec<&str> = Vec::new();
        if listen.is_some() {
            offered.push(ACTION_UNLOCK);
            offered.push(ACTION_LABEL_UNLOCK);
        }
        // Critical is the last lever on a server that does not promise to keep a notification.
        let urgency = if lasting && !persistence {
            URGENCY_CRITICAL
        } else {
            URGENCY_NORMAL
        };
        // `HashMap::from([...])` builds the map from pairs; `.as_str()` borrows the `String` as `&str`.
        let mut hints: HashMap<&str, Variant<'_>> = HashMap::from([
            ("urgency", Variant::U8(urgency)),
            (
                "desktop-entry",
                Variant::from(self.identity.desktop_entry.as_str()),
            ),
        ]);
        if lasting && actions {
            // A resident notification stays after its button was pressed.
            hints.insert("resident", Variant::Bool(true));
        }
        let expiry = if lasting {
            EXPIRY_NEVER
        } else {
            EXPIRY_SERVER_DEFAULT
        };
        // `0_u32` is the number 0 as an unsigned 32-bit integer: "replace no earlier notification".
        let id: u32 = step(proxy.call(
            "Notify",
            &(
                self.identity.app_name.as_str(),
                0_u32,
                self.identity.app_icon.as_str(),
                words.title.as_str(),
                words.body.as_str(),
                offered,
                hints,
                expiry,
            ),
        ))?;
        tracing::info!(id, lasting, "notification about a state of the player posted");
        if let Some((stream, owner)) = listen {
            // `Arc::clone` shares the callback with the listener thread.
            let unlock = Arc::clone(&self.unlock);
            // `move |signal|` is a closure that takes `owner` and `unlock` with it.
            if let Err(error) = spawn_listener_on_stream(stream, Backend::Notification, move |signal| {
                return handle_signal(signal, &owner, id, unlock.as_ref());
            }) {
                tracing::debug!(%error, "the Unlock button's listener could not start");
            }
        }
        // `Ok` is the success case.
        return Ok(id);
    }

    /// Ask the server to close the notification `id`;
    /// a person may have closed it already.
    fn close(
        &mut self,
        id: u32,
    ) {
        let outcome: zbus::Result<()> = match self.line.connection() {
            Ok(connection) => close_on(&connection, id),
            Err(error) => Err(error),
        };
        if let Err(error) = outcome {
            tracing::debug!(id, %error, "notification could not be closed");
        }
    }
}

/// What:
///     `lists` says whether the server's capability list names `capability`.
///     `&[String]` is a borrowed list of owned texts.
/// Why:
///     The server's capabilities decide the form of a notification.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lists = (listed: string[], capability: string): boolean => listed.includes(capability);
/// ```
fn lists(
    listed: &[String],
    capability: &str,
) -> bool {
    for name in listed {
        if name == capability {
            return true;
        }
    }
    return false;
}

/// Ask the service on `connection` to close the notification `id`.
fn close_on(
    connection: &Connection,
    id: u32,
) -> zbus::Result<()> {
    let proxy = notification_proxy(connection)?;
    // `&(id,)` is a one-element tuple, the arguments of the call.
    return step(proxy.call("CloseNotification", &(id,)));
}

/// What:
///     `notification_proxy` builds the caller of the notification service's methods.
///     `<'_>` ties the proxy to the borrowed connection.
/// Why:
///     Posting and closing go to the same object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notificationProxy = (connection) => connection.getProxyObject(NAME, PATH);
/// ```
fn notification_proxy(connection: &Connection) -> zbus::Result<Proxy<'_>> {
    // The call is the tail expression, so its result is returned.
    return step(Proxy::new(
        connection,
        NOTIFICATIONS_NAME,
        NOTIFICATIONS_PATH,
        NOTIFICATIONS_INTERFACE,
    ));
}

/// What:
///     `handle_signal` looks at one signal of the service and returns whether to keep listening.
///     `&dyn Fn()` is a borrowed function of any concrete type.
/// Why:
///     Only the Unlock button of this notification,
///     from the service itself,
///     asks to unlock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handleSignal = (signal, owner, id, unlock): boolean => ...;
/// ```
fn handle_signal(
    signal: BusSignal,
    owner: &str,
    notification_id: u32,
    unlock: &(dyn Fn() + Send + Sync),
) -> bool {
    return match signal {
        // `{ sender, id, key }` takes the named fields out of the signal.
        BusSignal::ActionInvoked {
            sender,
            id,
            key,
        } => {
            if sender == owner && id == notification_id && key == ACTION_UNLOCK {
                tracing::info!("Unlock was pressed on the notification");
                unlock();
            }
            true
        }
        BusSignal::NotificationClosed {
            sender,
            id,
            ..
        // `..` ignores the other fields. The listener ends with its notification.
        } => !(sender == owner && id == notification_id),
        // `_` is every other signal.
        _ => true,
    };
}
