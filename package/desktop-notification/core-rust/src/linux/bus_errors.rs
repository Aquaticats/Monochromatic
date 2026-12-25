//! What a failed D-Bus step means to the caller.

/// Imports the kind that tells a timed-out step from a missing socket.
use std::io::ErrorKind;

/// Imports the errors the bus daemon itself defines.
use zbus::fdo;

/// Imports the reason handed to the app.
use crate::what_every_system_shares::notification_error::NotificationError;

/// The error names with which the bus says nobody serves the call.
const NOBODY_SERVES: [&str; 2] = [
    "org.freedesktop.DBus.Error.ServiceUnknown",
    "org.freedesktop.DBus.Error.NameHasNoOwner",
];

/// The error names with which the bus says no reply came.
const NO_REPLY: [&str; 3] = [
    "org.freedesktop.DBus.Error.NoReply",
    "org.freedesktop.DBus.Error.Timeout",
    "org.freedesktop.DBus.Error.TimedOut",
];

/// The error name with which a policy of the system refuses a call.
const DENIED: &str = "org.freedesktop.DBus.Error.AccessDenied";

/// What:
///     `explain` sorts a `zbus::Error` into the reason a caller can act on,
///     keeping the library's words.
/// Why:
///     No D-Bus type is part of the crate's portable interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const explain = (error: DBusError): NotificationError => ...;
/// ```
pub fn explain(error: zbus::Error) -> NotificationError {
    // `.to_string()` makes an owned text of the error's words.
    let words = error.to_string();
    // `match` looks at which kind of error this is; `&` only lends it.
    let name: Option<String> = match &error {
        // What:     `A(x) | B(x, _)` matches either case and gives the value the same name in both.
        // Why:      zbus names a socket that cannot be connected to apart from a failure of an open one,
        //           and both say the same to the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error.kind === 'inputOutput' || error.kind === 'connection') { ... }
        // ```
        zbus::Error::InputOutput(io) | zbus::Error::Connection(io, _) => {
            // A step that ran out of time; any other failure of the socket means there is no bus to talk to.
            if io.kind() == ErrorKind::TimedOut {
                return NotificationError::NoAnswer(words);
            }
            return NotificationError::NoService(words);
        }
        zbus::Error::Address(_) => return NotificationError::NoService(words),
        // `Some` marks a name as present; `.as_str()` lends its text.
        zbus::Error::MethodError(name, _, _) => Some(name.as_str().to_string()),
        zbus::Error::FDO(inner) => {
            // `.as_ref()` looks at the boxed error without taking it.
            match inner.as_ref() {
                fdo::Error::ServiceUnknown(_) | fdo::Error::NameHasNoOwner(_) => {
                    return NotificationError::NoService(words);
                }
                fdo::Error::AccessDenied(_) => return NotificationError::Refused(words),
                fdo::Error::NoReply(_) | fdo::Error::Timeout(_) | fdo::Error::TimedOut(_) => {
                    return NotificationError::NoAnswer(words);
                }
                _ => None,
            }
        }
        // `_` is every other kind.
        _ => None,
    };
    // `if let Some(replied)` runs when the reply carried an error name.
    if let Some(replied) = name {
        if NOBODY_SERVES.contains(&replied.as_str()) {
            return NotificationError::NoService(words);
        }
        if NO_REPLY.contains(&replied.as_str()) {
            return NotificationError::NoAnswer(words);
        }
        if replied == DENIED {
            return NotificationError::Refused(words);
        }
    }
    return NotificationError::Other(words);
}

/// Tests of the sorting.
#[cfg(test)]
#[path = "bus_errors_tests.rs"]
mod tests;
