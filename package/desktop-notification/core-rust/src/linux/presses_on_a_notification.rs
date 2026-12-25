//! What is heard of a press on a shown notification:
//! the action a click on the notification itself carries,
//! and what a signal of the service means for the app.

/// Imports the signal of the service a listener is handed.
use crate::linux::freedesktop::BusSignal;
/// Imports what hears a click on a notification itself.
use crate::what_every_system_shares::body_clicks;
/// Imports what a press calls.
use crate::what_every_system_shares::press::OnPress;

/// The action the specification calls when a notification itself is clicked;
/// no server draws a button for it.
pub(crate) const ACTION_OF_THE_BODY: &str = "default";

/// Its words,
/// for a server that lists it in a menu all the same.
pub(crate) const WORDS_FOR_THE_BODY: &str = "Open";

/// Look at one signal and return whether to keep listening.
/// Only a button of this notification,
/// from the service itself,
/// calls the app.
/// `&[String]` is a borrowed list.
pub(crate) fn heard(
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
