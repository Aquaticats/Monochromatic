//! The names UDisks answers to,
//! and its one answer that lists every object with its properties.
//! `linux.rs` watches through it and `linux_sandbox.rs` finds a drive in it.

/// Import the dictionary type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: new Map();
/// ```
use std::collections::HashMap;
/// Import turning bytes into a path.
/// What:
///     `OsStrExt` adds `from_bytes` to operating system text.
/// Why:
///     UDisks sends mount points as bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new TextDecoder().decode(bytes);
/// ```
use std::os::unix::ffi::OsStrExt;
/// Import paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::PathBuf;
/// Import a link to a message bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import dbus from 'dbus-next';
/// ```
use zbus::Connection;
/// Import the address of an object on the bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ObjectPath } from 'dbus-next';
/// ```
use zbus::OwnedObjectPath;
/// Import a value of any D-Bus type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Variant } from 'dbus-next';
/// ```
use zbus::OwnedVariant;

/// The bus name of UDisks.
pub(crate) const UDISKS: &str = "org.freedesktop.UDisks2";

/// The object whose children are every drive,
/// block device and job.
pub(crate) const UDISKS_ROOT: &str = "/org/freedesktop/UDisks2";

/// The interface of a mountable filesystem,
/// which carries the mount points.
pub(crate) const FILESYSTEM: &str = "org.freedesktop.UDisks2.Filesystem";

/// What:
///     A nested map:
///     object,
///     then interface name,
///     then property name,
///     to value.
///     `type` only gives it a shorter name.
/// Why:
///     This is the shape of the answer to "list every object".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Properties = Map<string, unknown>; type Objects = Map<string, Map<string, Properties>>;
/// ```
pub(crate) type Properties = HashMap<String, OwnedVariant>;

/// Every object UDisks publishes.
pub(crate) type Objects = HashMap<OwnedObjectPath, HashMap<String, Properties>>;

/// The mount points of an object,
/// as paths.
/// UDisks ends each with a zero byte.
pub(crate) fn mount_points(interfaces: &HashMap<String, Properties>) -> Vec<PathBuf> {
    let mut points: Vec<PathBuf> = Vec::new();
    // What: `let ... else` takes the value out, or runs the block, which leaves the function.
    // Why: an object without a filesystem is mounted nowhere.
    let Some(value) = interfaces.get(FILESYSTEM).and_then(mount_points_property) else {
        return points;
    };
    // What: `Vec<Vec<u8>>` is a list of byte strings, which the property converts into or not.
    // Why: that is how D-Bus sends paths that need not be text.
    let Ok(raw) = Vec::<Vec<u8>>::try_from(value) else {
        return points;
    };
    for bytes in raw {
        // What: `match` picks by shape; `strip_suffix` gives nothing when there is no zero byte.
        // Why: callers compare paths, which have none.
        let bare = match bytes.strip_suffix(&[0]) {
            Some(without) => without,
            None => bytes.as_slice(),
        };
        points.push(PathBuf::from(std::ffi::OsStr::from_bytes(bare)));
    }
    return points;
}

/// A copy of the mount point property,
/// if the filesystem has one.
fn mount_points_property(filesystem: &Properties) -> Option<OwnedVariant> {
    return filesystem.get("MountPoints")?.try_clone().ok();
}

/// Ask UDisks for every object.
/// What:
///     `async fn` returns a promise.
/// `zbus::Result<X>` is "an X or a bus error",
/// and `?` returns the error to the caller at once.
/// `()` is an empty argument list.
/// Why:
///     The standard object manager answers everything in one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function managedObjects(bus: Bus): Promise<Objects>
/// ```
pub(crate) async fn managed_objects(connection: &Connection) -> zbus::Result<Objects> {
    let reply = connection
        .call_method(
            Some(UDISKS),
            UDISKS_ROOT,
            Some("org.freedesktop.DBus.ObjectManager"),
            "GetManagedObjects",
            &(),
        )
        .await?;
    // What: `body().deserialize()` decodes the answer into the type named by the return type.
    // Why: that is the nested map.
    return reply.body().deserialize();
}
