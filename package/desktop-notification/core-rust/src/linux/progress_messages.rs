//! The messages of a running job's progress:
//! a Plasma job (`org.kde.kuiserver`),
//! or else one freedesktop notification replaced in place,
//! Linux only.
//!
//! - **Plasma job**:
//!   `org.kde.JobViewServerV2.requestView` returns the path of an `org.kde.JobViewV3` object;
//!   `update` and `terminate` on it are `NoReply` calls,
//!   and the server answers a button with the `suspendRequested` and `resumeRequested` signals.
//!   Plasma shows the app's name and icon from the request's hints,
//!   a determinate bar,
//!   and a Pause button when the job is suspendable.
//!   It never changes the button by itself:
//!   the app reports `suspended` in an `update`.
//!   Sources:
//!   `libnotificationmanager/dbus/org.kde.JobViewV3.xml`,
//!   `org.kde.JobViewServerV2.xml`,
//!   `jobsmodel_p.cpp` and `job_p.cpp` in `KDE/plasma-workspace`.
//! - **freedesktop notification**:
//!   one `Notify` replaced in place by its returned id,
//!   with the de-facto `value` hint as the bar.
//!   Plasma's own server ignores that hint,
//!   which is why the job comes first on KDE.
//!
//! The calls made on the two bus objects are in `progress_calls.rs`.

/// Imports the map type that carries notification hints.
use std::collections::HashMap;

/// Imports the proxy and the variant types of the D-Bus client.
use zbus::{
    Proxy,
    Variant,
};

/// Imports the identity that names the app to the desktop.
use crate::what_every_system_shares::notice::AppIdentity;
/// Imports the app's words,
/// the view that is shown and the way a job ends.
use crate::what_every_system_shares::progress_view::{
    PauseWords,
    ProgressEnd,
    ProgressView,
};

/// The action key of the notification's Pause button,
/// which `ActionInvoked` reports back.
pub const ACTION_PAUSE: &str = "pause";

/// The action key of the notification's Resume button:
/// the same button swaps its key and label while paused.
pub const ACTION_RESUME: &str = "resume";

/// What:
/// `CAPABILITY_SUSPENDABLE` is the `requestView` capability bit for a Pause button.
/// Why:
/// KJob::Suspendable is 2 and Plasma shows Pause and Resume for it;
/// Killable (1) is never offered because D84 makes analysis non-optional.
pub const CAPABILITY_SUSPENDABLE: i32 = 2;

/// What:
/// `JOB_ERROR_NONE` is the `terminate` code for success.
/// Why:
/// Plasma shows a finished job;
/// with the `transient` hint it removes it without notice.
pub(crate) const JOB_ERROR_NONE: u32 = 0;

/// What:
/// `JOB_ERROR_KILLED` is the `terminate` code for a job that was stopped.
/// Why:
/// KJob::KilledJobError (KIO::ERR_USER_CANCELED);
/// Plasma removes it without notice.
pub(crate) const JOB_ERROR_KILLED: u32 = 1;

/// What:
/// `JOB_ERROR_USER` is the `terminate` code for a failure with a message.
/// Why:
/// KJob::UserDefinedError;
/// Plasma shows the message as a failed job.
pub(crate) const JOB_ERROR_USER: u32 = 2;

/// What:
/// `JobView` is an open Plasma job.
/// Why:
/// it keeps the proxy of the view object,
/// its path,
/// and the unique name of the server that owns it.
#[derive(Debug)]
pub struct JobView {
    /// Proxy of the job object on the bus.
    pub(crate) proxy: Proxy<'static>,
    /// Object path of the job on the bus.
    pub(crate) path: String,
    /// Unique name of the server that owns the job,
    /// which signals are checked against.
    pub(crate) owner: String,
    /// Whether that server reads the count and the reason of a failure as markup,
    /// as Plasma's does.
    /// `bool` is TypeScript's `boolean`.
    pub(crate) reads_markup: bool,
}

/// What:
/// `FdoNotification` is an open freedesktop notification.
/// Why:
/// it keeps the proxy of the service,
/// the id every replacement reuses,
/// and the service's unique name.
#[derive(Debug)]
pub struct FdoNotification {
    /// Proxy of the notification service.
    pub(crate) proxy: Proxy<'static>,
    /// Identifier that the service gave the notification,
    /// which later calls and signals use.
    pub(crate) id: u32,
    /// The identifier before the service last answered a replacement with another one,
    /// which it may do for a notification that was gone;
    /// `Option<u32>` is "one or none".
    /// A dismissal of that one can still be on its way.
    pub(crate) former: Option<u32>,
    /// Unique name of the service,
    /// which signals are checked against.
    pub(crate) owner: String,
}

/// What:
/// `job_request_hints` builds the `requestView` hints.
/// Why:
/// `application-display-name` and `application-icon-name` give the header its name and icon,
/// because the request names no desktop entry they could come from (`JobView::open` says why),
/// and `transient` makes Plasma remove a finished job without notice.
pub fn job_request_hints(identity: &AppIdentity) -> HashMap<&'static str, Variant<'_>> {
    return HashMap::from([
        (
            "application-display-name",
            Variant::from(identity.app_name.as_str()),
        ),
        (
            "application-icon-name",
            Variant::from(identity.app_icon.as_str()),
        ),
        ("transient", Variant::from(true)),
    ]);
}

/// What:
/// `job_update_properties` builds an `update` dictionary for `view`.
/// Why:
/// `percent` is the bar,
/// `infoMessage` the count,
/// and `suspended` flips Plasma's Pause and Resume button,
/// which Plasma never does itself.
/// The title is sent only at the open.
pub fn job_update_properties<'a>(
    view: &'a ProgressView,
    title: Option<&'a str>,
) -> HashMap<&'static str, Variant<'a>> {
    let mut properties = HashMap::from([
        ("infoMessage", Variant::from(view.text.as_str())),
        ("percent", Variant::from(view.percent)),
        ("suspended", Variant::from(view.paused)),
    ]);
    // `if let Some(words)` runs only when a title was given: the first update carries it.
    if let Some(words) = title {
        properties.insert("title", Variant::from(words));
    }
    return properties;
}

/// What:
/// `terminate_arguments` maps an end to the `terminate` error code and message.
/// Why:
/// success and a stop show nothing;
/// only a failure carries text.
pub fn terminate_arguments(end: &ProgressEnd) -> (u32, String) {
    return match end {
        ProgressEnd::Finished => (JOB_ERROR_NONE, String::new()),
        ProgressEnd::Stopped => (JOB_ERROR_KILLED, String::new()),
        ProgressEnd::Failed(message) => (JOB_ERROR_USER, message.clone()),
    };
}

/// What:
/// `notification_hints` builds the `Notify` hints for `view`.
/// Why:
/// `value` draws the bar on servers that support it;
/// urgency 0 (a byte) is low;
/// `suppress-sound` keeps it silent;
/// `category` is the spec's generic `transfer` because it defines no progress category;
/// `desktop-entry` names the app;
/// `resident` keeps the notification when its action button is pressed,
/// which the spec says removes it otherwise.
pub fn notification_hints<'a>(
    identity: &'a AppIdentity,
    view: &ProgressView,
) -> HashMap<&'static str, Variant<'a>> {
    let percent = i32::try_from(view.percent).unwrap_or(i32::MAX);
    return HashMap::from([
        ("value", Variant::I32(percent)),
        ("urgency", Variant::U8(0)),
        ("suppress-sound", Variant::Bool(true)),
        ("category", Variant::from("transfer")),
        (
            "desktop-entry",
            Variant::from(identity.desktop_entry.as_str()),
        ),
        ("resident", Variant::Bool(true)),
    ]);
}

/// What:
/// `notification_actions` lists the action key and label pairs for `view`.
/// Why:
/// a suspendable indicator offers Pause,
/// or Resume while paused;
/// otherwise there is no button.
pub fn notification_actions<'a>(
    pause: Option<&'a PauseWords>,
    view: &ProgressView,
) -> Vec<&'a str> {
    // `let Some(words) = pause else` returns early when the job cannot be paused.
    let Some(words) = pause else {
        return Vec::new();
    };
    if view.paused {
        // `.as_str()` lends the `String`'s text as `&str`.
        return vec![ACTION_RESUME, words.resume.as_str()];
    }
    return vec![ACTION_PAUSE, words.pause.as_str()];
}
