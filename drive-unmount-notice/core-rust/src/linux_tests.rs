//! The Linux code against a private message bus on which the test itself plays UDisks.
//! The job,
//! its `Objects` and the mount point property are shaped as captured from UDisks 2.10.1
//! with `busctl monitor` while it unmounted a loop device.

// zbus's `interface` macro writes an `unwrap` of its own into the code it generates for the played UDisks,
// and only an allow on the whole module reaches that code.
#![allow(
    clippy::disallowed_methods,
    reason = "the unwrap is in the code zbus's macro generates"
)]

/// Import what is under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startOn } from './linux.ts'; import type { Notice } from './notice.ts';
/// ```
use crate::{
    linux::{
        Session,
        start_on,
    },
    notice::Notice,
};
/// Import the dictionary type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map();
/// ```
use std::collections::HashMap;
/// Import reading a program's output line by line.
/// What:
///     `BufRead` adds `read_line`;
/// `BufReader` adds the buffer it needs.
/// Why:
///     The bus program prints its address on one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as readline from 'node:readline';
/// ```
use std::io::{
    BufRead,
    BufReader,
};
/// Import paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Import starting programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    Stdio,
};
/// Import shared,
/// lockable values and the queue.
/// What:
///     `Arc<Mutex<T>>` is one value shared by threads,
/// changed by one at a time.
/// Why:
///     The test changes what the played UDisks answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shared = { value: initial };
/// ```
use std::sync::{
    Arc,
    Mutex,
    mpsc,
};
/// Import lengths of time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number;
/// ```
use std::time::Duration;
/// Import the D-Bus library and its value types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import dbus from 'dbus-next';
/// ```
use zbus::{
    Connection,
    OwnedObjectPath,
    OwnedVariant,
    Variant,
};

/// Longer than a message takes on a local bus,
/// so reaching it means nothing is coming.
const PATIENCE: Duration = Duration::from_secs(10);
/// How long to listen for a notice that must not come.
const SILENCE: Duration = Duration::from_millis(500);
/// Where the played drive is mounted.
pub(crate) const MOUNT_POINT: &str = "/media/root/TRIAL";
/// The played drive's block device.
const BLOCK: &str = "/org/freedesktop/UDisks2/block_devices/loop0";

/// Object,
/// interface,
/// property,
/// value:
/// what "list every object" answers.
type Objects = HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedVariant>>>;

/// The played UDisks:
/// whether the drive is mounted.
pub(crate) struct Udisks {
    /// Shared with the test,
    /// which flips it.
    pub(crate) mounted: Arc<Mutex<bool>>,
}

/// Turn any D-Bus value into an owned one.
fn owned(value: Variant<'_>) -> OwnedVariant {
    return value.try_into().expect("a value without file descriptors");
}

/// What:
///     `#[zbus::interface]` publishes the methods below on the bus under this interface name.
/// Why:
///     The code under test asks this one question.
#[zbus::interface(name = "org.freedesktop.DBus.ObjectManager")]
impl Udisks {
    /// One block device with a filesystem.
    fn get_managed_objects(&self) -> Objects {
        let mut points: Vec<Vec<u8>> = Vec::new();
        if *self.mounted.lock().expect("lock") {
            // What: `[..].concat()` joins runs of bytes. Why: UDisks ends a mount point with a zero byte.
            points.push([MOUNT_POINT.as_bytes(), &[0]].concat());
        }
        let block = HashMap::from([
            (String::from("IdUUID"), owned(Variant::from("8f0c"))),
            (
                String::from("Drive"),
                owned(Variant::from(OwnedObjectPath::try_from("/").expect("path"))),
            ),
        ]);
        let filesystem =
            HashMap::from([(String::from("MountPoints"), owned(Variant::from(points)))]);
        return HashMap::from([(
            OwnedObjectPath::try_from(BLOCK).expect("path"),
            HashMap::from([
                (String::from("org.freedesktop.UDisks2.Block"), block),
                (
                    String::from("org.freedesktop.UDisks2.Filesystem"),
                    filesystem,
                ),
            ]),
        )]);
    }
}

/// A private bus,
/// ended when the test is.
pub(crate) struct Bus {
    /// The running `dbus-daemon`.
    daemon: Child,
    /// How to connect to it.
    pub(crate) address: String,
}

/// Ending the program with the value.
impl Drop for Bus {
    /// Kill and reap the bus program.
    fn drop(&mut self) {
        // What: `is_err` checks the outcome. Why: a program that already ended needs nothing.
        if self.daemon.kill().is_err() || self.daemon.wait().is_err() {
            tracing::debug!("the private bus had already ended");
        }
    }
}

/// Start a `dbus-daemon` on an abstract socket,
/// which leaves no file.
pub(crate) fn private_bus() -> Bus {
    let mut daemon = Command::new("dbus-daemon")
        .args([
            "--session",
            "--nofork",
            "--print-address",
            "--address=unix:tmpdir=/tmp",
        ])
        .stdout(Stdio::piped())
        .spawn()
        .expect("dbus-daemon starts");
    let mut address = String::new();
    BufReader::new(daemon.stdout.take().expect("piped"))
        .read_line(&mut address)
        .expect("an address");
    return Bus {
        daemon,
        address: address.trim().to_string(),
    };
}

/// A new link to the private bus.
pub(crate) fn connect(address: &str) -> Connection {
    let built: zbus::Result<Connection> = zbus::block_on(async {
        return zbus::connection::Builder::address(address).build().await;
    });
    return built.expect("connects");
}

/// Everything one test needs.
struct Played {
    /// The played UDisks' link,
    /// for sending signals.
    udisks: Connection,
    /// Whether the drive is mounted.
    mounted: Arc<Mutex<bool>>,
    /// What the code under test says.
    notices: mpsc::Receiver<Notice>,
    /// Held so the watch goes on.
    _session: Session,
    /// Held so the bus goes on;
    /// dropped last.
    _bus: Bus,
}

/// Send one signal as the played UDisks.
impl Played {
    /// What:
    ///     `<B: ..>` is a type parameter:
    ///     any body D-Bus can carry.
    /// Why:
    ///     Each signal has its own body shape.
    fn emit<B>(
        &self,
        path: &str,
        interface: &str,
        member: &str,
        body: &B,
    ) where
        B: serde::Serialize + zbus::zvariant::DynamicType,
    {
        zbus::block_on(
            self.udisks
                .emit_signal(None::<&str>, path, interface, member, body),
        )
        .expect("signal");
    }

    /// Publish a job,
    /// as UDisks does just before it acts.
    fn job(
        &self,
        number: u32,
        operation: &str,
        object: &str,
    ) {
        let properties = HashMap::from([
            ("Operation", Variant::from(operation)),
            (
                "Objects",
                Variant::from(vec![OwnedObjectPath::try_from(object).expect("path")]),
            ),
        ]);
        let interfaces = HashMap::from([("org.freedesktop.UDisks2.Job", properties)]);
        let path = OwnedObjectPath::try_from(format!("/org/freedesktop/UDisks2/jobs/{number}"))
            .expect("path");
        self.emit(
            "/org/freedesktop/UDisks2",
            "org.freedesktop.DBus.ObjectManager",
            "InterfacesAdded",
            &(path, interfaces),
        );
    }

    /// Mount or unmount the played drive and say that a property changed.
    fn set_mounted(
        &self,
        now: bool,
    ) {
        *self.mounted.lock().expect("lock") = now;
        let changed: HashMap<&str, Variant<'_>> = HashMap::new();
        let dropped: Vec<&str> = vec!["MountPoints"];
        self.emit(
            BLOCK,
            "org.freedesktop.DBus.Properties",
            "PropertiesChanged",
            &("org.freedesktop.UDisks2.Filesystem", changed, dropped),
        );
    }

    /// The next notice as one word,
    /// or "nothing" after `wait`.
    fn next(
        &self,
        wait: Duration,
    ) -> &'static str {
        return match self.notices.recv_timeout(wait) {
            Ok(Notice::UnmountRequested {
                ..
            }) => "asked",
            Ok(Notice::RemovalCancelled {
                ..
            }) => "cancelled",
            Ok(Notice::Removed {
                ..
            }) => "removed",
            Ok(Notice::Mounted {
                ..
            }) => "mounted",
            Ok(_) => "another",
            Err(_) => "nothing",
        };
    }
}

/// A bus with the played UDisks on it and a watch of its drive.
fn played() -> Played {
    let bus = private_bus();
    let mounted = Arc::new(Mutex::new(true));
    let udisks = connect(&bus.address);
    let served: zbus::Result<Option<Udisks>> = zbus::block_on(udisks.object_server().at(
        "/org/freedesktop/UDisks2",
        Udisks {
            mounted: Arc::clone(&mounted),
        },
    ));
    assert!(served.expect("serves").is_none());
    zbus::block_on(udisks.request_name("org.freedesktop.UDisks2")).expect("the name");
    let (sender, notices) = mpsc::channel();
    let session = start_on(
        connect(&bus.address),
        PathBuf::from(MOUNT_POINT),
        PATIENCE,
        sender,
    )
    .expect("the watch starts");
    return Played {
        udisks,
        mounted,
        notices,
        _session: session,
        _bus: bus,
    };
}

/// The order of one ejection that is refused once,
/// retried,
/// done,
/// and undone.
#[test]
fn a_job_on_the_drive_asks_once_and_the_mount_points_tell_the_rest() {
    let test = played();
    test.job(1, "filesystem-mount", BLOCK);
    test.job(
        2,
        "filesystem-unmount",
        "/org/freedesktop/UDisks2/block_devices/loop1",
    );
    assert_eq!(test.next(SILENCE), "nothing");
    test.job(3, "filesystem-unmount", BLOCK);
    assert_eq!(test.next(PATIENCE), "asked");
    test.emit(
        "/org/freedesktop/UDisks2/jobs/3",
        "org.freedesktop.UDisks2.Job",
        "Completed",
        &(false, "target is busy"),
    );
    test.job(4, "filesystem-unmount", BLOCK);
    assert_eq!(test.next(SILENCE), "nothing");
    test.set_mounted(false);
    assert_eq!(test.next(PATIENCE), "removed");
    test.set_mounted(true);
    assert_eq!(test.next(PATIENCE), "mounted");
}

/// A refused unmount that is not retried is called off after the quiet while.
#[test]
fn a_refused_unmount_is_called_off_after_a_quiet_while() {
    let test = played();
    test.job(1, "filesystem-unmount", BLOCK);
    assert_eq!(test.next(PATIENCE), "asked");
    test.emit(
        "/org/freedesktop/UDisks2/jobs/1",
        "org.freedesktop.UDisks2.Job",
        "Completed",
        &(false, "target is busy"),
    );
    assert_eq!(test.next(PATIENCE), "cancelled");
}

/// A bus with nobody answering as UDisks makes the watch fail with a sentence.
#[test]
fn a_bus_without_udisks_cannot_tell() {
    let bus = private_bus();
    let (sender, _notices) = mpsc::channel();
    let started = start_on(
        connect(&bus.address),
        PathBuf::from(MOUNT_POINT),
        PATIENCE,
        sender,
    );
    // What: `err` keeps the failure and drops a success. Why: the text is what a caller sees.
    let reason = started.err().expect("must fail");
    assert!(reason.starts_with("UDisks does not answer"), "{reason}");
}

/// Dropping the watch ends both threads:
/// the queue's sending end goes with them.
#[test]
fn dropping_the_watch_ends_its_threads() {
    let test = played();
    let Played {
        notices,
        _session: session,
        _bus: bus,
        ..
    } = test;
    drop(session);
    // What: `Disconnected` is what a queue answers once no sender is left; `matches!` tests for that shape.
    // Why: the worker thread holds the only sender, so this shows that it ended.
    assert!(matches!(
        notices.recv_timeout(PATIENCE),
        Err(mpsc::RecvTimeoutError::Disconnected)
    ));
    drop(bus);
}
