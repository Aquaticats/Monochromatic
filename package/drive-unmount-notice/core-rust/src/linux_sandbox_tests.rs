//! Finding the drive of a folder seen from a sandbox,
//! against a private bus on which the test plays UDisks
//! and the document portal.

// zbus's `interface` macro writes an `unwrap` of its own into the code it generates for the played portal,
// and only an allow on the whole module reaches that code.
#![allow(
    clippy::disallowed_methods,
    reason = "the unwrap is in the code zbus's macro generates"
)]

/// Import what is under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mountPointToWatch } from './linux_sandbox.ts';
/// ```
use crate::linux_sandbox::mount_point_to_watch;
/// Import the private bus and the played UDisks of the other tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Udisks, privateBus, connect, MOUNT_POINT } from './linux_tests.ts';
/// ```
use crate::linux_tests::{
    Bus,
    MOUNT_POINT,
    Udisks,
    connect,
    private_bus,
};
/// Import the dictionary type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: new Map();
/// ```
use std::collections::HashMap;
/// Import comparing with the name of a file system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a string.
/// ```
use std::ffi::OsStr;
/// Import paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the shared,
/// lockable value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shared = { value: true };
/// ```
use std::sync::{
    Arc,
    Mutex,
};
/// Import a link to a message bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import dbus from 'dbus-next';
/// ```
use zbus::Connection;

/// Where the portal's folder is inside Flatpak.
const PORTAL: &str = "/run/flatpak/doc";

/// The played document portal:
/// one shared folder,
/// number `f5d45348`.
struct Documents;

/// The one question the code under test asks the portal.
#[zbus::interface(name = "org.freedesktop.portal.Documents")]
impl Documents {
    /// The system's path of each shared folder that is known,
    /// ended with a zero byte as the portal ends it.
    fn get_host_paths(
        &self,
        numbers: Vec<String>,
    ) -> HashMap<String, Vec<u8>> {
        // What: `HashMap::new` makes an empty table.
        let mut known: HashMap<String, Vec<u8>> = HashMap::new();
        for number in numbers {
            if number == "f5d45348" {
                // What: `[..].concat()` joins runs of bytes.
                known.insert(number, [MOUNT_POINT.as_bytes(), b"/Tunes", &[0]].concat());
            }
        }
        return known;
    }
}

/// A bus with both played services,
/// and the link the code under test uses.
/// What:
///     `(Bus, Connection, Connection)` is three values handed back together.
fn played() -> (Bus, Connection, Connection) {
    let bus = private_bus();
    let services = connect(&bus.address);
    // What: `Arc::new(Mutex::new(true))` is the shared flag that says the played drive is mounted.
    let udisks = Udisks {
        mounted: Arc::new(Mutex::new(true)),
    };
    // What: `expect` ends the test with this sentence on a failure.
    zbus::block_on(
        services
            .object_server()
            .at("/org/freedesktop/UDisks2", udisks),
    )
    .expect("serves");
    zbus::block_on(
        services
            .object_server()
            .at("/org/freedesktop/portal/documents", Documents),
    )
    .expect("serves");
    zbus::block_on(services.request_name("org.freedesktop.UDisks2")).expect("the name");
    zbus::block_on(services.request_name("org.freedesktop.portal.Documents")).expect("the name");
    let asking = connect(&bus.address);
    return (bus, services, asking);
}

/// The answer for `real`,
/// a path below the mount `holder` of file system `kind`.
fn watched(
    holder: &str,
    kind: &str,
    real: &str,
    sandboxed: bool,
) -> Result<PathBuf, String> {
    let (bus, _services, asking) = played();
    return mount_point_to_watch(
        &asking,
        || return Ok(connect(&bus.address)),
        Path::new(holder),
        Some(OsStr::new(kind)),
        Path::new(real),
        sandboxed,
    );
}

/// A folder shared by the file dialog is on the drive the portal says it is on.
#[test]
fn a_folder_of_the_portal_is_watched_where_the_system_has_it() {
    let found = watched(
        PORTAL,
        "fuse.portal",
        "/run/flatpak/doc/f5d45348/Tunes/Album",
        true,
    );
    assert_eq!(found, Ok(PathBuf::from(MOUNT_POINT)));
}

/// A folder the sandbox shows under its own path is on the drive UDisks lists above it.
#[test]
fn a_folder_inside_a_drive_seen_from_a_sandbox_is_watched_at_the_drive() {
    let inside = format!("{MOUNT_POINT}/Tunes");
    let found = watched(&inside, "ext4", &inside, true);
    assert_eq!(found, Ok(PathBuf::from(MOUNT_POINT)));
}

/// Outside a sandbox the program's own mount table is believed.
#[test]
fn outside_a_sandbox_the_mount_that_holds_the_folder_is_watched() {
    let found = watched("/elsewhere", "ext4", "/elsewhere/Tunes", false);
    assert_eq!(found, Ok(PathBuf::from("/elsewhere")));
}

/// A folder on no drive of UDisks has no notice.
#[test]
fn a_folder_above_which_udisks_has_nothing_cannot_tell() {
    let reason = watched("/elsewhere", "ext4", "/elsewhere/Tunes", true).expect_err("must fail");
    assert!(
        reason.starts_with("UDisks has no filesystem mounted above"),
        "{reason}"
    );
}

/// A number the portal does not know has no path on the system.
#[test]
fn a_shared_folder_the_portal_does_not_know_cannot_tell() {
    let reason =
        watched(PORTAL, "fuse.portal", "/run/flatpak/doc/0000/Tunes", true).expect_err("must fail");
    assert_eq!(reason, "the document portal knows no folder 0000");
}
