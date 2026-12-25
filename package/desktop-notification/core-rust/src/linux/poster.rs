//! One app's line to the notification server:
//! post,
//! replace and withdraw,
//! Linux only.
//!
//! Every call here blocks its thread for a bounded time at most,
//! so an app calls it from a thread of its own (`notifier_thread.rs`).

/// Imports the map type that carries notification hints.
use std::collections::HashMap;
/// Imports the shared pointer through which a listener thread holds the callback and the id.
use std::sync::Arc;
/// Imports the number that the app's thread writes and a listener thread reads.
use std::sync::atomic::{
    AtomicU32,
    Ordering,
};
/// Imports the handle of a button listener's thread.
use std::thread::JoinHandle;

/// Imports the connection,
/// the proxy and the variant types of the D-Bus client.
use zbus::{
    Connection,
    Proxy,
    Variant,
};

/// Imports the sorting of a bus error into the reason a caller can act on.
use crate::linux::bus_errors::explain;
/// Imports the time-bounded step that stops a bus call from blocking its thread for ever.
use crate::linux::dbus_step_bound::step;
/// Imports the service's names,
/// its signals and the lookup of who owns it.
use crate::linux::freedesktop::{
    Backend,
    BusSignal,
    NOTIFICATIONS_INTERFACE,
    NOTIFICATIONS_NAME,
    NOTIFICATIONS_PATH,
    owner_of,
};
/// Imports the thread that reads the signals of a subscription.
use crate::linux::signal_listener::{
    spawn_listener_on_stream,
    subscriber_stream,
};
/// Imports what hears a click on a notification itself.
use crate::what_every_system_shares::body_clicks;
/// Imports what the app says of itself and of one notification.
use crate::what_every_system_shares::notice::{
    AfterPress,
    AppIdentity,
    Lifetime,
    Notice,
    Permission,
    Sound,
    Urgency,
};
/// Imports the reason a notification could not be had.
use crate::what_every_system_shares::notification_error::NotificationError;
/// Imports the one warning of a poster.
use crate::what_every_system_shares::one_warning::OneWarning;
/// Imports what a press calls.
use crate::what_every_system_shares::press::OnPress;

/// The action the specification calls when a notification itself is clicked;
/// no server draws a button for it.
pub(crate) const ACTION_OF_THE_BODY: &str = "default";

/// Its words,
/// for a server that lists it in a menu all the same.
pub(crate) const WORDS_FOR_THE_BODY: &str = "Open";

/// The expiry that means "never" in the specification;
/// `i32` is the signed type the call takes.
pub const EXPIRY_NEVER: i32 = 0;

/// The expiry that leaves the time to the server.
pub const EXPIRY_SERVER_DEFAULT: i32 = -1;

/// What:
///     `Connect` is the boxed function that opens a bus connection:
///     "any function of this shape,
///     owned,
///     that may move to another thread".
/// Why:
///     Production connects to the session bus and a test to a private one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Connect = () => Connection;
/// ```
pub type Connect = Box<dyn Fn() -> zbus::Result<Connection> + Send + 'static>;

/// A notification that is up,
/// as far as the app knows.
pub struct Shown {
    /// The server's id;
    /// shared with the listener so a replacement is heard too.
    id: Arc<AtomicU32>,
    /// What a press calls;
    /// `None` for a notification without buttons.
    on_press: Option<OnPress>,
    /// The thread that hears the buttons,
    /// when one was started.
    listener: Option<JoinHandle<()>>,
}

/// Methods of `Shown`.
impl Shown {
    /// The id the server gave,
    /// for log lines.
    pub fn id(&self) -> u32 {
        // `Ordering::SeqCst` asks for the strictest order between the threads.
        return self.id.load(Ordering::SeqCst);
    }

    /// Whether the button listener has ended;
    /// `None` when no listener was started.
    pub fn listener_finished(&self) -> Option<bool> {
        // `?` returns `None` at once when there is no listener; `Some(...)` marks the answer as present.
        return Some(self.listener.as_ref()?.is_finished());
    }
}

/// What:
///     `Poster` holds who the app is,
///     the way to connect,
///     the connection once made,
///     and whether a failure was reported.
/// Why:
///     A notifier connects when it first has something to say,
///     connects anew after a failure,
///     and warns once instead of once for every report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Poster = { identity: AppIdentity; connect: Connect; connection?: Connection; warned: boolean };
/// ```
pub struct Poster {
    /// The names with which the app introduces itself.
    identity: AppIdentity,
    /// Opens a connection when there is none.
    connect: Connect,
    /// The open connection;
    /// `None` before the first use and after a failure.
    connection: Option<Connection>,
    /// The one warning of this poster.
    warning: OneWarning,
}

/// Methods of `Poster`.
impl Poster {
    /// Build a poster that has not connected yet,
    /// so that starting an app never waits for the bus.
    ///
    /// Linux only:
    /// an app passes `session`,
    /// and a test the private bus.
    pub fn on_bus(
        identity: AppIdentity,
        connect: Connect,
    ) -> Poster {
        return Poster {
            identity,
            connect,
            // `None`: no connection yet.
            connection: None,
            // `default()` is the value that has not warned.
            warning: OneWarning::default(),
        };
    }

    /// The same on the user's session bus,
    /// which is what an app passes outside its tests.
    pub fn session(identity: AppIdentity) -> Poster {
        // `Box::new` puts the function on the heap so it fits the `Connect` type.
        return Poster::on_bus(
            identity,
            Box::new(crate::linux::dbus_step_bound::connect_session),
        );
    }

    /// Whether the person lets the app notify them:
    /// a Linux desktop has nothing to ask.
    pub fn permission(&self) -> Permission {
        return Permission::NothingToAsk;
    }

    /// Ask the person for the permission;
    /// there is nothing to ask on Linux.
    pub fn ask_permission(&mut self) -> Permission {
        return self.permission();
    }

    /// The open connection,
    /// or a new one.
    fn connection(&mut self) -> zbus::Result<Connection> {
        // `if let Some(existing)` runs when a connection is kept; `.clone()` copies the handle, not the socket.
        if let Some(existing) = self.connection.as_ref() {
            // `Ok` is the success case of `Result`.
            return Ok(existing.clone());
        }
        // `?` returns a failure to the caller.
        let made = (self.connect)()?;
        tracing::info!("notifier connected to the session bus");
        self.connection = Some(made.clone());
        return Ok(made);
    }

    /// Whether the one warning was logged.
    pub fn warned(&self) -> bool {
        return self.warning.warned();
    }

    /// Whether a connection is kept;
    /// Linux only,
    /// for an app's tests.
    pub fn connected(&self) -> bool {
        return self.connection.is_some();
    }

    /// Log the first failure as a warning and the later ones as debug lines.
    /// `what` says which notification could not be posted and what the person still has.
    pub fn failed(
        &mut self,
        // `&'static str` is a text built into the program.
        what: &'static str,
        // `&` lends the error for the log line.
        error: &NotificationError,
    ) {
        self.warning.failed(what, error);
    }

    /// What:
    ///     `post` puts up a new notification.
    ///     `on_press` is called from a listener thread when one of its buttons is pressed.
    /// Why:
    ///     The returned `Shown` is what a later replacement or withdrawal names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// post(notice: Notice, onPress?: (key: string) => void): Shown
    /// ```
    ///
    /// # Errors
    /// The bus's or the server's refusal,
    /// or a timed-out step;
    /// the connection is then dropped,
    /// so the next call connects anew.
    pub fn post(
        &mut self,
        notice: &Notice,
        on_press: Option<OnPress>,
    ) -> Result<Shown, NotificationError> {
        let mut shown = Shown {
            // `Arc::new` shares the number; `AtomicU32::new(0)` is "replace nothing".
            id: Arc::new(AtomicU32::new(0)),
            on_press,
            listener: None,
        };
        // `&mut shown` lends the record so the call can fill it in.
        self.replace(&mut shown, notice)?;
        return Ok(shown);
    }

    /// Put `notice` where `shown` is.
    /// A notification the person has dismissed comes back.
    ///
    /// # Errors
    /// As `post`.
    pub fn replace(
        &mut self,
        shown: &mut Shown,
        notice: &Notice,
    ) -> Result<(), NotificationError> {
        // `.map_err(explain)` turns the library's error into the caller's reason; `?` returns it.
        let connection = self.connection().map_err(explain)?;
        let outcome = self.notify(&connection, shown, notice);
        // A failed call drops the connection.
        if outcome.is_err() {
            self.connection = None;
        }
        return outcome.map_err(explain);
    }

    /// Take a notification down;
    /// the person may have closed it already.
    ///
    /// # Errors
    /// As `post`,
    /// except that the connection is kept.
    pub fn withdraw(
        &mut self,
        shown: &Shown,
    ) -> Result<(), NotificationError> {
        let connection = self.connection().map_err(explain)?;
        let proxy = notification_proxy(&connection).map_err(explain)?;
        // `&(x,)` is a one-element tuple, the arguments of the call.
        return step(proxy.call("CloseNotification", &(shown.id(),))).map_err(explain);
    }

    /// The `Notify` call with all that goes around it:
    /// ask what the server can do,
    /// subscribe when buttons are offered,
    /// post,
    /// and start the listener.
    /// The subscription comes before the post,
    /// so a quick press is not lost.
    fn notify(
        &self,
        connection: &Connection,
        shown: &mut Shown,
        notice: &Notice,
    ) -> zbus::Result<()> {
        let proxy = notification_proxy(connection)?;
        // `&&` is "and"; `!` is "not".
        let buttons_wanted = !notice.buttons.is_empty() && shown.on_press.is_some();
        let stays = notice.after_press == AfterPress::Stays;
        // A click on the notification itself is offered to the server as the action it calls "default".
        let click_wanted = body_clicks::somebody_hears();
        // The server is asked only when its answer changes what is sent.
        let actions = (buttons_wanted || stays || click_wanted) && offers_actions(&proxy);
        // A listener from an earlier post of the same notification goes on hearing it.
        let hearing = shown.listener_finished() == Some(false);
        let listen = if (buttons_wanted || click_wanted) && actions && !hearing {
            subscribe(connection)
        } else {
            None
        };
        // `Vec<&str>` is a list of borrowed texts, alternating key and label.
        let mut offered: Vec<&str> = Vec::new();
        if listen.is_some() || (hearing && actions) {
            // `for button in &...` walks the list without taking it.
            for button in &notice.buttons {
                offered.push(button.key.as_str());
                offered.push(button.label.as_str());
            }
            if click_wanted {
                offered.push(ACTION_OF_THE_BODY);
                offered.push(WORDS_FOR_THE_BODY);
            }
        }
        let id: u32 = step(proxy.call(
            "Notify",
            &(
                self.identity.app_name.as_str(),
                shown.id(),
                self.identity.app_icon.as_str(),
                notice.title.as_str(),
                notice.body.as_str(),
                offered,
                hints(&self.identity, notice, actions),
                expiry(notice.lifetime),
            ),
        ))?;
        shown.id.store(id, Ordering::SeqCst);
        // `if let Some((a, b))` takes the two values that are only useful together.
        if let Some((stream, owner)) = listen {
            // A notification without buttons has nothing to call; its click is heard all the same.
            // `Arc::clone` shares the callback and the id with the new thread.
            let call = shown.on_press.as_ref().map(Arc::clone);
            let number = Arc::clone(&shown.id);
            // Without a callback no button was offered, so none is one of ours.
            let keys: Vec<String> = match call {
                Some(_) => notice
                    .buttons
                    .iter()
                    .map(|button| return button.key.clone())
                    .collect(),
                None => Vec::new(),
            };
            // `move |signal|` is a closure that takes what it uses with it.
            let started = spawn_listener_on_stream(stream, Backend::Notification, move |signal| {
                return heard(
                    signal,
                    &owner,
                    number.load(Ordering::SeqCst),
                    &keys,
                    call.as_ref(),
                    stays,
                );
            });
            match started {
                Ok(handle) => shown.listener = Some(handle),
                // `Err` is the failure case: the notification is up and its buttons go unheard.
                Err(error) => {
                    tracing::debug!(%error, "the notification's button listener could not start")
                }
            }
        }
        return Ok(());
    }
}

/// The caller of the notification service's methods.
/// `<'_>` ties the proxy to the borrowed connection.
fn notification_proxy(connection: &Connection) -> zbus::Result<Proxy<'_>> {
    return step(Proxy::new(
        connection,
        NOTIFICATIONS_NAME,
        NOTIFICATIONS_PATH,
        NOTIFICATIONS_INTERFACE,
    ));
}

/// The server's own list of what it supports,
/// from `GetCapabilities`.
///
/// # Errors
/// As a bounded call.
pub fn capabilities(connection: &Connection) -> zbus::Result<Vec<String>> {
    let proxy = notification_proxy(connection)?;
    // `&()` is an empty argument list.
    return step(proxy.call("GetCapabilities", &()));
}

/// Whether the server draws buttons.
/// A server whose list cannot be read counts as one that draws none,
/// so it still gets the text.
fn offers_actions(proxy: &Proxy<'_>) -> bool {
    let listed: zbus::Result<Vec<String>> = step(proxy.call("GetCapabilities", &()));
    match listed {
        // `.iter().any(...)` is TypeScript's `.some(...)`.
        Ok(names) => return names.iter().any(|name| return name == "actions"),
        Err(error) => {
            tracing::debug!(%error, "the notification server's capabilities could not be read");
            return false;
        }
    }
}

/// The subscription and the service's unique name that a button listener needs,
/// or nothing when either cannot be had:
/// the text then stands alone.
fn subscribe(connection: &Connection) -> Option<(zbus::MessageStream, String)> {
    let asked = subscriber_stream(connection, Backend::Notification)
        // `.and_then` goes on only after a success, as `.then` does on a promise.
        .and_then(|stream| return Ok((stream, owner_of(connection, NOTIFICATIONS_NAME)?)));
    match asked {
        Ok(pair) => return Some(pair),
        Err(error) => {
            tracing::debug!(%error, "the notification's button could not be listened for; it is left out");
            return None;
        }
    }
}

/// The hints of one `Notify` call.
/// `<'a>` says the map borrows from `identity` and lives no longer than it.
fn hints<'a>(
    identity: &'a AppIdentity,
    notice: &Notice,
    actions: bool,
) -> HashMap<&'static str, Variant<'a>> {
    // `match` picks the byte the specification gives each level; `u8` because a wider number is refused.
    let urgency: u8 = match notice.urgency {
        Urgency::Low => 0,
        Urgency::Normal => 1,
    };
    let mut made: HashMap<&'static str, Variant<'a>> = HashMap::from([
        ("urgency", Variant::U8(urgency)),
        (
            "desktop-entry",
            Variant::from(identity.desktop_entry.as_str()),
        ),
    ]);
    if notice.sound == Sound::Silent {
        made.insert("suppress-sound", Variant::Bool(true));
    }
    if notice.after_press == AfterPress::Stays && actions {
        // A resident notification stays after its button was pressed.
        made.insert("resident", Variant::Bool(true));
    }
    return made;
}

/// The `expire_timeout` of a lifetime.
fn expiry(lifetime: Lifetime) -> i32 {
    return match lifetime {
        Lifetime::UntilWithdrawn => EXPIRY_NEVER,
        Lifetime::GoesByItself => EXPIRY_SERVER_DEFAULT,
    };
}

/// Look at one signal and return whether to keep listening.
/// Only a button of this notification,
/// from the service itself,
/// calls the app.
/// `&[String]` is a borrowed list.
fn heard(
    signal: BusSignal,
    owner: &str,
    notification_id: u32,
    keys: &[String],
    on_press: Option<&OnPress>,
    stays: bool,
) -> bool {
    return match signal {
        // `{ sender, id, key }` takes the named fields out of the signal.
        BusSignal::ActionInvoked {
            sender,
            id,
            key,
        } => {
            if sender != owner || id != notification_id {
                tracing::debug!(id, "action ignored: not our notification");
                return true;
            }
            if key == ACTION_OF_THE_BODY {
                body_clicks::clicked();
                return stays;
            }
            let Some(call) = on_press.filter(|_| return keys.contains(&key)) else {
                tracing::debug!(id, "action ignored: not a button of our notification");
                return true;
            };
            tracing::info!(id, "a notification's button was pressed");
            call(&key);
            stays
        }
        BusSignal::NotificationClosed {
            sender,
            id,
            ..
        // `..` ignores the other fields.
        } => !(sender == owner && id == notification_id),
        // `_` is every other signal.
        _ => true,
    };
}

/// Tests of the calls against a private bus.
#[cfg(test)]
#[path = "poster_tests.rs"]
mod tests;
