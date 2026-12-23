//! The D-Bus calls of the folder write notification (D147),
//! Linux only.
//!
//! What:
//! `capabilities` asks the notification server which features it offers,
//! `post` sends one `org.freedesktop.Notifications.Notify` call,
//! and `spawn_action_listener` hears the Learn more action and stops when the notification closes.
//! Why:
//! D147 asks for one notification with the design's title and paragraph and a Learn more action that
//! opens the help page,
//! and the action must work only for as long as the server keeps the notification pressable.

/// What:
/// `HashMap` carries the notification hints as a name-to-variant map.
/// Why:
/// the `Notify` call takes its `hints` argument as that map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS has Map built in; no import is needed.
/// ```
use std::collections::HashMap;
/// What:
/// `Arc` shares the opener callback with each action listener thread.
/// Why:
/// the listener thread runs separately from the notifier worker and must keep the callback alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // callbacks are garbage collected in TS; no import is needed.
/// ```
use std::sync::Arc;
/// What:
/// `JoinHandle` is the handle of the action listener thread.
/// Why:
/// the worker and tests keep it to see that the thread ended after the notification closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS has no thread handle; the caller keeps a Promise instead.
/// ```
use std::thread::JoinHandle;

/// What:
/// `Connection`,
/// `Proxy` and `Variant` are zbus's bus connection,
/// object proxy and dynamic value types.
/// Why:
/// this module opens no new connection,
/// calls the notification service through a proxy and types the hints as variants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Connection, Proxy, Variant } from "zbus";
/// ```
use zbus::{
    Connection,
    MessageStream,
    Proxy,
    Variant,
};

/// What:
/// `Identity` names the app to the notification service.
/// Why:
/// the notification shows the app's name and icon and is tied to its desktop entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Identity } from "./analysis_notification";
/// ```
use crate::analysis_notification::Identity;
/// What:
/// `Backend`,
/// `BusSignal`,
/// the notification service name,
/// path and interface,
/// the service owner lookup and the signal listener functions come from the existing notification code.
/// Why:
/// D147 takes the same freedesktop notification way as D107 and D122 instead of building a second one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Backend, BusSignal, NOTIFICATIONS_INTERFACE, NOTIFICATIONS_NAME, NOTIFICATIONS_PATH, owner_of, spawn_listener_on_stream, subscriber_stream } from "./analysis_notification_wire";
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
/// `step` bounds every bus call that waits for a reply.
/// Why:
/// a stalled notification server must not hold the notifier thread forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { step } from "./dbus_step_bound";
/// ```
use crate::dbus_step_bound::step;
/// What:
/// The notification rules and constants come from the pure logic module.
/// Why:
/// the words,
/// urgency,
/// action key and capability name live there and are tested without a bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ACTION_LEARN_MORE, EXPIRY_SERVER_DEFAULT, FolderWriteNotificationContent, URGENCY_LOW, notification_actions } from "./folder_write_notification_logic";
/// ```
use crate::folder_write_notification_logic::{
    ACTION_LEARN_MORE,
    EXPIRY_SERVER_DEFAULT,
    FolderWriteNotificationContent,
    URGENCY_LOW,
    notification_actions,
};

/// What:
/// `capabilities` asks the notification service for its `GetCapabilities` list.
/// Why:
/// D147 offers Learn more only when the server lists `actions`;
/// without it the text stands alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function capabilities(connection: Connection): Promise<string[]> { ... }
/// ```
pub fn capabilities(connection: &Connection) -> zbus::Result<Vec<String>> {
    // What:     `Proxy::new` builds a proxy for the notification service under the bounded step.
    // Why:      a proxy creation is a bus step and must not wait without a bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const proxy = await step(Proxy.new(connection, NOTIFICATIONS_NAME, NOTIFICATIONS_PATH, NOTIFICATIONS_INTERFACE));
    // ```
    let proxy = step(Proxy::new(
        connection,
        NOTIFICATIONS_NAME,
        NOTIFICATIONS_PATH,
        NOTIFICATIONS_INTERFACE,
    ))?;
    // What:     `proxy.call("GetCapabilities", &())` sends the method call with an empty argument body.
    // Why:      the reply is the server's own list of supported features.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const list: string[] = await step(proxy.call("GetCapabilities", []));
    // ```
    let listed: Vec<String> = step(proxy.call("GetCapabilities", &()))?;
    // What:     The server's capability list is the answer. Tail expression.
    // Why:      the caller checks it for the actions entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return listed;
    // ```
    return Ok(listed);
}

/// What:
/// `owner_of_notification_service` returns the unique bus name that owns the notification service.
/// Why:
/// action and close signals are trusted only when they come from the service that answered the request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownerOfNotificationService(connection: Connection): Promise<string> { return owner_of(connection, NOTIFICATIONS_NAME); }
/// ```
pub fn owner_of_notification_service(connection: &Connection) -> zbus::Result<String> {
    // What:     `owner_of` looks up the unique name of the well-known notification service. Tail expression.
    // Why:      the listener compares each signal's sender with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return owner_of(connection, NOTIFICATIONS_NAME);
    // ```
    return owner_of(connection, NOTIFICATIONS_NAME);
}

/// What:
/// `subscribe_signals` registers the notification signal subscription before the notification is posted.
/// Why:
/// an action or close signal that arrives right after `Notify` is buffered in the stream,
/// so the listener cannot miss it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function subscribeSignals(connection: Connection) { return subscriber_stream(connection, Backend.Notification); }
/// ```
pub fn subscribe_signals(connection: &Connection) -> zbus::Result<MessageStream> {
    // What:     `subscriber_stream` subscribes to the freedesktop notification interface. Tail expression.
    // Why:      the stream must exist before `Notify` is called.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return subscriber_stream(connection, Backend.Notification);
    // ```
    return subscriber_stream(connection, Backend::Notification);
}

/// What:
/// `notification_hints` builds the `Notify` hints for one folder write notification.
/// Why:
/// urgency is a byte,
/// the desktop entry names the app,
/// and low-weight messages suppress sound so only the three change messages may sound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notificationHints(identity: Identity, content: FolderWriteNotificationContent): Map<string, Variant> { ... }
/// ```
pub fn notification_hints<'a>(
    identity: &'a Identity,
    content: &FolderWriteNotificationContent,
) -> HashMap<&'static str, Variant<'a>> {
    // What:     This map starts with the urgency byte and the app's desktop entry.
    // Why:      every D147 notification carries both hints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hints = new Map([["urgency", content.urgency], ["desktop-entry", identity.desktopEntry]]);
    // ```
    let mut hints: HashMap<&'static str, Variant<'a>> = HashMap::from([
        ("urgency", Variant::U8(content.urgency)),
        (
            "desktop-entry",
            Variant::from(identity.desktop_entry.as_str()),
        ),
    ]);
    // What:     `if content.urgency == URGENCY_LOW` adds the silence hint for the low-weight messages.
    // Why:      D147 says only the three change messages may make a sound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (content.urgency === URGENCY_LOW) hints.set("suppress-sound", true);
    // ```
    if content.urgency == URGENCY_LOW {
        // What:     `insert` sets `suppress-sound` to true.
        // Why:      a low-weight notice stays silent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hints.set("suppress-sound", true);
        // ```
        hints.insert("suppress-sound", Variant::Bool(true));
    }
    // What:     The finished hints map. Tail expression.
    // Why:      the `Notify` call sends exactly these hints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return hints;
    // ```
    return hints;
}

/// What:
/// `post` sends one new folder write notification and returns the id the service gave it.
/// Why:
/// `replaces_id` is 0 because each folder and situation is a new notification,
/// the title is the bold design line,
/// the body the paragraph shown whole,
/// and the action is offered only when the server supports actions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function post(connection: Connection, identity: Identity, content: FolderWriteNotificationContent, actionsSupported: boolean): Promise<number> { ... }
/// ```
pub fn post(
    connection: &Connection,
    identity: &Identity,
    content: &FolderWriteNotificationContent,
    actions_supported: bool,
) -> zbus::Result<u32> {
    // What:     `Proxy::new` builds a proxy for the notification service under the bounded step.
    // Why:      creating the proxy is a bus call with a bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const proxy = await step(Proxy.new(connection, NOTIFICATIONS_NAME, NOTIFICATIONS_PATH, NOTIFICATIONS_INTERFACE));
    // ```
    let proxy = step(Proxy::new(
        connection,
        NOTIFICATIONS_NAME,
        NOTIFICATIONS_PATH,
        NOTIFICATIONS_INTERFACE,
    ))?;
    // What:     `notification_actions` builds the key and label list, or an empty list without action support.
    // Why:      a server without the actions capability gets the text alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actions = notificationActions(actionsSupported);
    // ```
    let actions = notification_actions(actions_supported);
    // What:     `notification_hints` builds the urgency and desktop-entry hints.
    // Why:      the notification carries its weight and belongs to the app.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hints = notificationHints(identity, content);
    // ```
    let hints = notification_hints(identity, content);
    // What:     `proxy.call("Notify", ...)` sends the method call with the nine arguments the specification gives.
    // Why:      the service returns the notification id that action and close signals use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const id: number = await step(proxy.call("Notify", [identity.appName, 0, identity.appIcon, content.title, content.body, actions, hints, -1]));
    // ```
    let id: u32 = step(proxy.call(
        "Notify",
        &(
            identity.app_name.as_str(),
            0_u32,
            identity.app_icon.as_str(),
            content.title.as_str(),
            content.body.as_str(),
            actions,
            hints,
            EXPIRY_SERVER_DEFAULT,
        ),
    ))?;
    tracing::info!(id, "folder write notification posted");
    // What:     The id the service returned. Tail expression.
    // Why:      the action listener matches signals against it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return id;
    // ```
    return Ok(id);
}

/// What:
/// `spawn_action_listener` starts the thread that hears the Learn more action for one notification.
/// Why:
/// the thread opens the help page when the person presses Learn more and ends when that notification closes,
/// so it never waits forever after the notification can no longer be pressed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnActionListener(stream, owner: string, id: number, helpUrl: string, openHelp: (url: string) => void): JoinHandle { ... }
/// ```
pub fn spawn_action_listener(
    stream: MessageStream,
    owner: String,
    notification_id: u32,
    help_url: String,
    open_help: Arc<dyn Fn(&str) + Send + Sync + 'static>,
) -> zbus::Result<JoinHandle<()>> {
    // What:     `spawn_listener_on_stream` starts a notification-interface listener with our callback. Tail expression.
    // Why:      the callback filters this notification's id and sender and stops on action or close.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return spawn_listener_on_stream(stream, Backend.Notification, (signal) => handleNotificationSignal(...));
    // ```
    return spawn_listener_on_stream(stream, Backend::Notification, move |signal| {
        // What:     `handle_notification_signal` decides whether this signal concerns our notification.
        // Why:      the callback holds the filter in one named function with explicit returns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return handleNotificationSignal(signal, owner, notificationId, helpUrl, openHelp);
        // ```
        return handle_notification_signal(
            signal,
            &owner,
            notification_id,
            &help_url,
            &open_help,
        );
    });
}

/// What:
/// `handle_notification_signal` decides whether one bus signal concerns our notification.
/// Why:
/// only our service and our notification id may open the help page or stop the listener,
/// and the helper keeps those explicit returns out of the closure.
fn handle_notification_signal(
    signal: BusSignal,
    owner: &str,
    notification_id: u32,
    help_url: &str,
    open_help: &Arc<dyn Fn(&str) + Send + Sync + 'static>,
) -> bool {
    // What:     `match signal` checks whether a bus signal concerns this notification.
    // Why:      only our service and our notification id may open the help page or stop the listener.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (signal.kind) { ... }
    // ```
    return match signal {
        // What:     `BusSignal::ActionInvoked { sender, id, key }` is an action button press.
        // Why:      Learn more opens the help page, and an action press ends this listener.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case "actionInvoked": { ... }
        // ```
        BusSignal::ActionInvoked {
            sender,
            id,
            key,
        } => {
            // What:     `sender == owner && id == notification_id` checks that the press is for ours.
            // Why:      another notification's id or another peer's signal must be ignored.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (sender !== owner || id !== notificationId) return true;
            // ```
            if sender != owner || id != notification_id {
                tracing::debug!(id, "folder write action ignored: not our notification");
                return true;
            }
            // What:     `key == ACTION_LEARN_MORE` checks that the Learn more action was pressed.
            // Why:      only Learn more opens the help page.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (key !== ACTION_LEARN_MORE) return true;
            // ```
            if key != ACTION_LEARN_MORE {
                tracing::debug!(action = %key, "folder write action ignored: unknown key");
                return true;
            }
            tracing::info!("folder write Learn more opened the help page");
            // What:     `(open_help)(help_url)` calls the injected opener with the release-pinned address.
            // Why:      the notification action opens the app's own help page.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // openHelp(helpUrl);
            // ```
            (open_help)(help_url);
            // What:     `false` ends the listener thread after the action press.
            // Why:      the notification cannot be pressed again once its action was chosen.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // false;
            // ```
            false
        }
        // What:     `BusSignal::NotificationClosed { sender, id, .. }` says the notification is gone.
        // Why:      the listener must not wait forever after it was closed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case "notificationClosed": { ... }
        // ```
        BusSignal::NotificationClosed {
            sender,
            id,
            reason,
        } => {
            // What:     `sender == owner && id == notification_id` checks that our notification closed.
            // Why:      another notification's close must not stop our listener.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (sender !== owner || id !== notificationId) return true;
            // ```
            if sender == owner && id == notification_id {
                tracing::debug!(id, reason, "folder write action listener stopped after close");
                false
            } else {
                true
            }
        }
        // What:     Any other notification signal is ignored and listening continues.
        // Why:      only action and close signals concern this listener.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: true;
        // ```
        _ => true,
    };
}

/// Unit tests in `folder_write_notification_wire_tests.rs`.
#[cfg(test)]
#[path = "folder_write_notification_wire_tests.rs"]
mod tests;
