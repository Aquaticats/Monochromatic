//! What:
//!  The names the user manager is reached by on the session bus:
//! its own name,
//! its object path and interface,
//! the interfaces a unit and its properties are read through,
//! the job mode of a stop that leaves other units alone,
//! and the error names the manager answers with.
//! Why:
//!  A bus call is a name and a body (`systemd_dbus.rs`),
//! so the names sit beside the client that sends them and not in it:
//! a reader looking for what the stop of a unit is asked on finds one list.
//!  The error names matter as much as the calls:
//! a unit the manager does not hold and an object that is gone by the time its property is read
//!  are two states of one read,
//! and the client answers both as a unit that is not running.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const manager = { destination: 'org.freedesktop.systemd1', path: '/org/freedesktop/systemd1', interface: 'org.freedesktop.systemd1.Manager' };
//! ```

use std::time::Duration;

/// The manager's object path.
pub const MANAGER_PATH: &str = "/org/freedesktop/systemd1";

/// The manager's interface.
pub const MANAGER_INTERFACE: &str = "org.freedesktop.systemd1.Manager";

/// How long the whole exchange (connect,
/// authenticate,
/// say hello,
/// make the calls) may take;
/// a stuck bus never holds a
///  commit longer.
pub const EXCHANGE_WAIT: Duration = Duration::from_secs(20);

/// The manager's bus name.
pub const MANAGER_NAME: &str = "org.freedesktop.systemd1";

/// The job mode that applies a stop to the named unit only,
/// leaving the units that require it running.
pub const STOP_ALONE_MODE: &str = "ignore-dependencies";

/// The interface whose `Get` reads one property of an object.
pub(crate) const PROPERTIES_INTERFACE: &str = "org.freedesktop.DBus.Properties";

/// The interface that holds a unit's `ActiveState`.
pub(crate) const UNIT_INTERFACE: &str = "org.freedesktop.systemd1.Unit";

/// The error name of a unit the manager does not hold (never loaded,
/// or unloaded after it stopped).
pub const NO_SUCH_UNIT: &str = "org.freedesktop.systemd1.NoSuchUnit";

/// The error name of an object that is gone by the time a property is read.
pub(crate) const UNKNOWN_OBJECT: &str = "org.freedesktop.DBus.Error.UnknownObject";
