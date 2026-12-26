//! The notification service's D-Bus calls and the signals it sends back.
//!
//! What:
//! this module holds the proxy that names the service's methods,
//! its capability list call,
//! the subscription helper a button listener needs,
//! the mapping of a lifetime to an expiry,
//! the handler of a button signal,
//! and the action and expiry constants they share.
//! Why:
//! the poster keeps its own methods readable and each file stays within the code-line budget;
//! the action and expiry constants live with the code that reads them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Implementation detail of poster.ts.
//! ```

/// Import the connection and the proxy of the D-Bus client.
/// What:
///     `Connection` is an open link to the session bus,
///     and `Proxy` is a typed caller of one service's methods on it.
/// Why:
///     Every call here goes through a proxy made on an open connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Connection, Proxy } from "zbus";
/// ```
use zbus::{
    Connection,
    Proxy,
};

/// Import the time-bounded step that stops a bus call from blocking its thread for ever.
use crate::linux::dbus_step_bound::step;

/// Import the service's names,
/// its signal type and the lookup of who owns it.
/// What:
///     `Backend` chooses the notification interface,
///     `BusSignal` is one caught signal,
///     `owner_of` reads the service's unique bus name,
///     and the constants name the service and its methods.
/// Why:
///     The calls,
///     the subscription and the signal handler need those names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Backend, BusSignal, NOTIFICATIONS_INTERFACE, NOTIFICATIONS_NAME, NOTIFICATIONS_PATH, ownerOf } from "./freedesktop";
/// ```
use crate::linux::freedesktop::{
    Backend,
    BusSignal,
    NOTIFICATIONS_INTERFACE,
    NOTIFICATIONS_NAME,
    NOTIFICATIONS_PATH,
    owner_of,
};

/// Import the thread helper that subscribes to the service's signals.
use crate::linux::signal_listener::subscriber_stream;

/// Import what hears a click on a notification itself.
use crate::what_every_system_shares::body_clicks;

/// Import one notification's lifetime.
use crate::what_every_system_shares::notice::Lifetime;

/// Import what a press calls.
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

/// The caller of the notification service's methods.
/// `<'_>` ties the proxy to the borrowed connection.
pub(super) fn notification_proxy(connection: &Connection) -> zbus::Result<Proxy<'_>> {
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

/// The subscription and the service's unique name that a button listener needs,
/// or nothing when either cannot be had:
/// the text then stands alone.
pub(super) fn subscribe(connection: &Connection) -> Option<(zbus::MessageStream, String)> {
    // `match` runs the owner lookup only after the subscription succeeded, as `.and_then` would.
    let asked = match subscriber_stream(connection, Backend::Notification) {
        Ok(stream) => match owner_of(connection, NOTIFICATIONS_NAME) {
            Ok(owner) => Ok((stream, owner)),
            Err(error) => Err(error),
        },
        Err(error) => Err(error),
    };
    match asked {
        Ok(pair) => return Some(pair),
        Err(error) => {
            tracing::debug!(%error, "the notification's button could not be listened for; it is left out");
            return None;
        }
    }
}

/// The `expire_timeout` of a lifetime.
pub(super) fn expiry(lifetime: Lifetime) -> i32 {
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
pub(super) fn heard(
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
            let Some(call) = on_press else {
                tracing::debug!(id, "action ignored: not a button of our notification");
                return true;
            };
            if !keys.contains(&key) {
                tracing::debug!(id, "action ignored: not a button of our notification");
                return true;
            }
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
