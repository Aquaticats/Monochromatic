//! One `Notify` call as a recording service keeps it,
//! for tests only.

/// Imports the map type of the hints that a call carries.
use std::collections::HashMap;

/// Imports the variant type of a hint's value as it arrives.
use zbus::OwnedVariant;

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

/// What the `Notify` call carries on the wire,
/// in the order the specification gives.
pub(super) type NotifyBody = (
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
pub(super) fn record(body: NotifyBody) -> Call {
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
