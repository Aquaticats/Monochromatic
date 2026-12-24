//! The names and signals of `org.freedesktop.Notifications` and Plasma's job server,
//! and the two questions put to the bus about who serves them,
//! Linux only.
//!
//! The signal listener is in `signal_listener.rs`.

/// Imports the bus-daemon proxy through which the module asks the bus about a service.
use zbus::fdo::DBusProxy;
/// Imports the bus name type that addresses the services the module calls.
use zbus::names::BusName;
/// Imports the connection of the D-Bus client.
use zbus::Connection;

/// Imports the time-bounded step that stops a bus call from blocking its thread for ever.
use crate::linux::dbus_step_bound::step;

/// What:
/// `KUISERVER` is the bus name of Plasma's job server.
/// Why:
/// its presence on the bus selects the job indicator.
pub const KUISERVER: &str = "org.kde.kuiserver";

/// What:
/// `JOB_SERVER_PATH` is the object path of the job server.
/// Why:
/// `requestView` is called there.
pub const JOB_SERVER_PATH: &str = "/JobViewServer";

/// What:
/// `JOB_SERVER_INTERFACE` is the interface that hands out job views.
/// Why:
/// V2 takes a desktop entry and a hints dictionary,
/// which V1 does not.
pub const JOB_SERVER_INTERFACE: &str = "org.kde.JobViewServerV2";

/// What:
/// `JOB_VIEW_INTERFACE` is the interface of one job view.
/// Why:
/// V3 names its properties (`title`,
/// `infoMessage`,
/// `percent`,
/// `suspended`) instead of using positional setters.
pub const JOB_VIEW_INTERFACE: &str = "org.kde.JobViewV3";

/// What:
/// `NOTIFICATIONS_NAME` is the bus name of the freedesktop notification service.
/// Why:
/// the fallback indicator is posted there.
pub const NOTIFICATIONS_NAME: &str = "org.freedesktop.Notifications";

/// What:
/// `NOTIFICATIONS_PATH` is the object path of the notification service.
/// Why:
/// `Notify` and `CloseNotification` are called there.
pub const NOTIFICATIONS_PATH: &str = "/org/freedesktop/Notifications";

/// What:
/// `NOTIFICATIONS_INTERFACE` is the notification interface.
/// Why:
/// its methods and signals are used.
pub const NOTIFICATIONS_INTERFACE: &str = "org.freedesktop.Notifications";

/// What:
/// `CLOSED_BY_EXPIRY` is the `NotificationClosed` reason for an expired notification.
/// Why:
/// the spec's reason 1;
/// with an expiry of zero a server should not send it,
/// but it also means the user lost it.
pub const CLOSED_BY_EXPIRY: u32 = 1;

/// What:
/// `CLOSED_BY_USER` is the `NotificationClosed` reason for a dismissal.
/// Why:
/// the spec's reason 2.
pub const CLOSED_BY_USER: u32 = 2;

/// What:
/// `BusSignal` is one signal the indicator listens for,
/// with who sent it.
/// Why:
/// the thread matches the sender and the path or id against its own job or notification before acting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BusSignal {
    /// The job's Pause button was pressed.
    JobSuspend {
        /// Unique name of the bus peer that sent the signal.
        sender: String,
        /// Object path of the job that was suspended.
        path: String,
    },
    /// The job's Resume button was pressed.
    JobResume {
        /// Unique name of the bus peer that sent the signal.
        sender: String,
        /// Object path of the job that was resumed.
        path: String,
    },
    /// A notification action button was pressed.
    ActionInvoked {
        /// Unique name of the bus peer that sent the signal.
        sender: String,
        /// Identifier of the notification whose button was pressed.
        id: u32,
        /// Key of the action that was pressed.
        key: String,
    },
    /// A notification closed for `reason`.
    NotificationClosed {
        /// Unique name of the bus peer that sent the signal.
        sender: String,
        /// Identifier of the notification that closed.
        id: u32,
        /// Reason code that the service gave.
        reason: u32,
    },
}

/// What:
/// `Backend` names the two protocols.
/// Why:
/// the thread keeps the one that opened,
/// and the listener is started once per protocol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    /// A Plasma job view.
    Job,
    /// A freedesktop notification.
    Notification,
}

/// What:
/// `has_owner` asks the bus whether `name` is owned,
/// without starting its service.
/// Why:
/// a plain method call to an activatable name could start a stray process;
/// this only reads the bus.
pub fn has_owner(
    connection: &Connection,
    name: &str,
) -> zbus::Result<bool> {
    let bus = step(DBusProxy::new(connection))?;
    let bus_name = BusName::try_from(name)?;
    return Ok(step(async {
        return Ok(bus.name_has_owner(bus_name).await?);
    })?);
}

/// What:
/// `owner_of` returns the unique name that owns `name`.
/// Why:
/// signals are trusted only from the process that answered the request.
pub fn owner_of(
    connection: &Connection,
    name: &str,
) -> zbus::Result<String> {
    let bus = step(DBusProxy::new(connection))?;
    let bus_name = BusName::try_from(name)?;
    return Ok(step(async { return Ok(bus.get_name_owner(bus_name).await?) })?.to_string());
}
