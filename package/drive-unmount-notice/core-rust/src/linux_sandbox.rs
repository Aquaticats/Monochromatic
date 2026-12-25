//! Where the drive of a folder lies when the path a program holds is not the system's own:
//! a folder that a file dialog shared with a sandboxed program,
//! and any folder seen from inside Flatpak.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function mountPointToWatch(system, openSession, holder, holderFileSystem, real, sandboxed): string
//! ```

/// Import the question that lists every object of UDisks,
/// and the mount points of one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { managedObjects, mountPoints } from './linux_udisks_list.ts';
/// ```
use crate::linux_udisks_list::{
    managed_objects,
    mount_points,
};
/// Import the dictionary type.
/// What:
///     `HashMap` is the standard library's key to value table.
/// Why:
///     The portal answers with one,
/// from a shared folder's number to its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: new Map();
/// ```
use std::collections::HashMap;
/// Import comparing with the name of a file system.
/// What:
///     `OsStr` is text as the operating system gives it,
/// which need not be UTF-8.
/// Why:
///     The mount table names file systems in this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a string.
/// ```
use std::ffi::OsStr;
/// Import turning bytes into a path.
/// What:
///     `OsStringExt` adds `from_vec`,
/// which makes text of the operating system from raw bytes.
/// Why:
///     The portal sends paths as bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new TextDecoder().decode(bytes);
/// ```
use std::os::unix::ffi::OsStringExt;
/// Import paths.
/// What:
///     `Path` is a borrowed file path and `PathBuf` an owned one.
/// Why:
///     Paths are compared part by part,
/// not as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import a link to a message bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import dbus from 'dbus-next';
/// ```
use zbus::Connection;

/// The file system of the folder where the portal shows the folders a person shared.
const PORTAL_FILE_SYSTEM: &str = "fuse.portal";
/// The portal's name on the session bus.
const DOCUMENTS: &str = "org.freedesktop.portal.Documents";
/// The portal's object,
/// which is also asked through this path.
const DOCUMENTS_PATH: &str = "/org/freedesktop/portal/documents";

/// The path on the system of a file below the portal's folder.
/// What:
///     `below` is the path inside that folder:
/// the shared folder's number,
/// its name,
/// then the rest.
///     `Result<PathBuf, String>` is a path,
/// or the sentence saying why there is none.
/// Why:
///     UDisks knows only the system's paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathOnTheSystem(session: Bus, below: string): string
/// ```
fn path_on_the_system(
    session: &Connection,
    below: &Path,
) -> Result<PathBuf, String> {
    // What: `components` walks the parts of the path one by one.
    let mut parts = below.components();
    // What: `match` picks by whether there is a part. `as_os_str().to_str()` reads it as UTF-8 text.
    let first: Option<&str> = match parts.next() {
        Some(part) => part.as_os_str().to_str(),
        None => None,
    };
    // What: `let ... else` leaves early when there is no text.
    let Some(number) = first else {
        // What: `Err` is the failure kind of `Result`, and `format!` builds text.
        return Err(format!("{} names no shared folder", below.display()));
    };
    // The shared folder's own name, which its path on the system already ends with.
    parts.next();
    // What: `block_on` waits for the answer on this thread. `&(vec![number],)` lends the one argument, a list.
    // Why: the portal takes a list of numbers.
    let reply = zbus::block_on(session.call_method(
        // What: `Some` says there is a value: the name to send to.
        Some(DOCUMENTS),
        DOCUMENTS_PATH,
        Some(DOCUMENTS),
        "GetHostPaths",
        &(vec![number],),
    ));
    let answered: zbus::Result<HashMap<String, Vec<u8>>> = match reply {
        // What: `Ok` is the success kind of `Result`; `body().deserialize()` reads the answer as the declared type.
        Ok(message) => message.body().deserialize(),
        Err(error) => Err(error),
    };
    let mut paths = match answered {
        Ok(listed) => listed,
        Err(error) => {
            return Err(format!(
                "the document portal does not say where the folder is: {error}"
            ));
        }
    };
    // What: `remove` takes the value out of the table, if there is one.
    let Some(mut bytes) = paths.remove(number) else {
        return Err(format!("the document portal knows no folder {number}"));
    };
    // The portal ends a path with a zero byte.
    if bytes.last() == Some(&0) {
        bytes.pop();
    }
    // What: `OsString::from_vec` makes operating system text of the bytes; `PathBuf::from` a path of that.
    let mut found = PathBuf::from(std::ffi::OsString::from_vec(bytes));
    // What: `as_path` views what the walk has not yet given.
    let rest = parts.as_path();
    if !rest.as_os_str().is_empty() {
        found.push(rest);
    }
    return Ok(found);
}

/// The deepest mount point of UDisks that holds `path`,
/// a path on the system.
/// What:
///     A mount point holds a path when the path starts with all its parts.
/// Why:
///     Inside a sandbox the mount table does not show the system's drives,
/// so UDisks' own list is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountPointAbove(system: Bus, path: string): string
/// ```
fn mount_point_above(
    system: &Connection,
    path: &Path,
) -> Result<PathBuf, String> {
    let objects = match zbus::block_on(managed_objects(system)) {
        Ok(listed) => listed,
        Err(error) => return Err(format!("UDisks does not answer: {error}")),
    };
    // What: `Option<PathBuf>` is a path or `None`, the empty kind.
    let mut deepest: Option<PathBuf> = None;
    // What: `values` walks the table's values without its keys.
    for interfaces in objects.values() {
        for point in mount_points(interfaces) {
            // What: `match` picks by whether something was found yet; `&deepest` lends it.
            let deeper: bool = match &deepest {
                Some(held) => point.starts_with(held),
                None => true,
            };
            if path.starts_with(&point) && deeper {
                deepest = Some(point);
            }
        }
    }
    return match deepest {
        Some(point) => Ok(point),
        None => Err(format!(
            "UDisks has no filesystem mounted above {}",
            path.display()
        )),
    };
}

/// The mount point to watch for the folder at `real`.
/// What:
///     `holder` and `holder_file_system` are the mount that holds `real` as this program sees it.
///     `impl FnOnce() -> ..` is a function that is called at most once.
/// Why:
///     Outside a sandbox the program's own mount table names the drive.
///     Below the portal's folder and inside Flatpak it does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountPointToWatch(system, openSession, holder, holderFileSystem, real, sandboxed): string
/// ```
pub(crate) fn mount_point_to_watch(
    system: &Connection,
    open_session: impl FnOnce() -> zbus::Result<Connection>,
    holder: &Path,
    holder_file_system: Option<&OsStr>,
    real: &Path,
    sandboxed: bool,
) -> Result<PathBuf, String> {
    if holder_file_system == Some(OsStr::new(PORTAL_FILE_SYSTEM)) {
        let session = match open_session() {
            Ok(connected) => connected,
            Err(error) => return Err(format!("cannot reach the session bus: {error}")),
        };
        // What: `strip_prefix` gives the part of the path below the folder.
        let Ok(below) = real.strip_prefix(holder) else {
            return Err(format!(
                "{} is not below {}",
                real.display(),
                holder.display()
            ));
        };
        // What: `?` hands a failure to the caller and otherwise gives the path.
        let on_the_system = path_on_the_system(&session, below)?;
        return mount_point_above(system, &on_the_system);
    }
    if sandboxed {
        return mount_point_above(system, real);
    }
    // What: `to_path_buf` copies the borrowed path into an owned one.
    return Ok(holder.to_path_buf());
}
