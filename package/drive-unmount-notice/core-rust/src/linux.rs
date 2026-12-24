//! Linux:
//! UDisks on the system bus.
//! UDisks publishes a "job" object just before it unmounts or ejects,
//! and does not wait for anybody.
//! A plain `umount` or a pulled cable makes no job:
//! UDisks only notices afterwards.
//! Two threads serve a watch:
//! one only moves bus messages into a queue,
//! so that the other may ask the bus questions without the message stream filling up.

/// Import the reader of `mountinfo`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mountPointOf } from './linux_mount_table.ts';
/// ```
use crate::linux_mount_table::mount_point_of;
/// Import what a caller is told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Notice } from './notice.ts';
/// ```
use crate::notice::Notice;
/// Import the record of the watched drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Watched } from './state.ts';
/// ```
use crate::state::Watched;
/// Import "take the next item of a stream".
/// What:
///     `futures-util` is the usual companion of Rust's asynchronous code;
/// `StreamExt` adds `next`.
/// Why:
///     zbus delivers bus messages as a stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for await (const message of stream) { }
/// ```
use futures_util::StreamExt;
/// Import the dictionary type.
/// What:
///     `HashMap<K, V>` is TypeScript's `Map<K, V>`.
/// Why:
///     D-Bus answers with maps of objects,
/// interfaces and properties.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map<string, unknown>();
/// ```
use std::collections::HashMap;
/// Import the view of OS text as bytes.
/// What:
///     `OsStrExt` adds `as_bytes` to paths on Unix.
/// Why:
///     UDisks sends mount points as bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(path);
/// ```
use std::os::unix::ffi::OsStrExt;
/// Import paths.
/// What:
///     `Path` is borrowed,
/// `PathBuf` owned.
/// Why:
///     The caller names a path;
/// the state keeps a mount point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the queue between threads.
/// What:
///     `mpsc` is a channel;
/// `RecvTimeoutError` says why a timed wait ended without a message.
/// Why:
///     The worker sleeps until a message or a pending cancellation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new MessageChannel();
/// ```
use std::sync::mpsc::{
    self,
    RecvTimeoutError,
    Sender,
};
/// Import points and lengths of time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now();
/// ```
use std::time::{
    Duration,
    Instant,
};
/// Import the D-Bus library.
/// What:
///     `zbus` is the most used pure Rust D-Bus library.
///     `Connection` is one link to a bus,
/// `MessageStream` the incoming messages that match a rule,
///     `MatchRule` that rule,
/// `Message` one message.
/// Why:
///     UDisks is only reachable over the system bus,
/// and reading it needs no permission.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import dbus from 'dbus-next';
/// ```
use zbus::{
    Connection,
    MatchRule,
    Message,
    MessageStream,
};
/// Import the D-Bus value types.
/// What:
///     `OwnedObjectPath` is the address of a D-Bus object;
/// `OwnedVariant` a value of any D-Bus type.
///     "Owned" means it does not borrow from the message it came in.
/// Why:
///     Properties arrive as values whose type is only known from their name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ObjectPath = string; type Variant = unknown;
/// ```
use zbus::{
    OwnedObjectPath,
    OwnedVariant,
};

/// The bus name of UDisks.
const UDISKS: &str = "org.freedesktop.UDisks2";
/// The object whose children are every drive,
/// block device and job.
const UDISKS_ROOT: &str = "/org/freedesktop/UDisks2";
/// The interface of a job.
const JOB: &str = "org.freedesktop.UDisks2.Job";
/// The interface of a block device,
/// which carries the filesystem's UUID and its drive.
const BLOCK: &str = "org.freedesktop.UDisks2.Block";
/// The interface of a mountable filesystem,
/// which carries the mount points.
const FILESYSTEM: &str = "org.freedesktop.UDisks2.Filesystem";
/// How long after a failed unmount a next try is waited for before the removal counts as called off.
/// GNOME's "volume is busy" dialog retries every two seconds (gvfsudisks2mount.c,
/// lines 747 to 768),
/// so this spans two retries;
/// a shorter time would make the caller reopen files just before a retry.
const RETRY_QUIET: Duration = Duration::from_secs(5);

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
type Properties = HashMap<String, OwnedVariant>;
/// Every object UDisks publishes.
type Objects = HashMap<OwnedObjectPath, HashMap<String, Properties>>;

/// How the watched volume is recognized among UDisks' objects.
struct Volume {
    /// Its block device object.
    block: OwnedObjectPath,
    /// Its drive object,
    /// which an eject names;
    /// `None` for a loop device,
    /// which has no drive.
    drive: Option<OwnedObjectPath>,
    /// Its filesystem UUID,
    /// empty when it has none.
    /// It survives a replug,
    /// the object path may not.
    uuid: String,
}

/// One property as a text,
/// or nothing when absent or of another type.
/// What:
///     `Option<String>`:
/// an owned text or nothing.
/// `?` returns `None` at once when there is none.
///     `try_clone` copies a value (it can fail for file descriptors),
/// `try_into` converts it to the wanted type.
/// Why:
///     A missing property must not end the watch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = (p: Properties, name: string) => p.get(name) as string | undefined;
/// ```
fn text(
    properties: &Properties,
    name: &str,
) -> Option<String> {
    return properties.get(name)?.try_clone().ok()?.try_into().ok();
}

/// One property as an object path.
fn object(
    properties: &Properties,
    name: &str,
) -> Option<OwnedObjectPath> {
    return properties.get(name)?.try_clone().ok()?.try_into().ok();
}

/// The mount points of an object,
/// as paths.
/// UDisks ends each with a zero byte.
fn mount_points(interfaces: &HashMap<String, Properties>) -> Vec<PathBuf> {
    // What: `and_then` chains steps that may give nothing; `Vec<Vec<u8>>` is a list of byte strings.
    // `unwrap_or_default` gives an empty list when there is none.
    // Why: an object without a filesystem is mounted nowhere.
    let raw: Vec<Vec<u8>> = interfaces
        .get(FILESYSTEM)
        .and_then(|filesystem| return filesystem.get("MountPoints"))
        .and_then(|value| return value.try_clone().ok())
        .and_then(|value| return value.try_into().ok())
        .unwrap_or_default();
    // What: `into_iter().map(..).collect()` is `array.map(..)`. `strip_suffix` removes the zero byte if there.
    // Why: callers compare paths.
    return raw
        .into_iter()
        .map(|bytes| {
            let bare = bytes.strip_suffix(&[0]).unwrap_or(&bytes);
            return PathBuf::from(std::ffi::OsStr::from_bytes(bare));
        })
        .collect();
}

/// The volume mounted at `mount_point`,
/// if UDisks has one.
fn volume_mounted_at(
    objects: &Objects,
    mount_point: &Path,
) -> Option<Volume> {
    for (path, interfaces) in objects {
        if mount_points(interfaces)
            .iter()
            .any(|at| return at == mount_point)
        {
            let block = interfaces.get(BLOCK)?;
            // What: `filter` drops the value unless it passes; UDisks writes "/" for "no drive".
            // Why: two loop devices must not count as one drive.
            return Some(Volume {
                block: path.clone(),
                drive: object(block, "Drive").filter(|drive| return drive.as_str() != "/"),
                uuid: text(block, "IdUUID").unwrap_or_default(),
            });
        }
    }
    return None;
}

/// Where the watched volume is mounted now.
/// It keeps the known mount point while that is still listed,
/// so a second mount of the same drive changes nothing.
fn now_at(
    objects: &Objects,
    volume: &Volume,
    known: Option<&PathBuf>,
) -> Option<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    for (path, interfaces) in objects {
        let same = if volume.uuid.is_empty() {
            *path == volume.block
        } else {
            interfaces
                .get(BLOCK)
                .and_then(|block| return text(block, "IdUUID"))
                .is_some_and(|uuid| return uuid == volume.uuid)
        };
        if same {
            // What: `extend` appends a whole list, like `push(...list)`.
            // Why: a byte copy of a drive has the same UUID, so several objects may match.
            found.extend(mount_points(interfaces));
        }
    }
    if let Some(at) = known
        && found.contains(at)
    {
        return Some(at.clone());
    }
    // What: `min` is the smallest item or nothing.
    // Why: a map has no order, and the answer should not change from run to run.
    return found.into_iter().min();
}

/// Whether a new job is about to take the watched volume away.
fn job_takes_it_away(
    job: &Properties,
    volume: &Volume,
) -> bool {
    // What: `matches!` is true when the value is one of the listed patterns.
    // Why: only these operations end a mount.
    if !matches!(
        text(job, "Operation").as_deref(),
        Some("filesystem-unmount" | "drive-eject")
    ) {
        return false;
    }
    let objects: Vec<OwnedObjectPath> = job
        .get("Objects")
        .and_then(|value| return value.try_clone().ok())
        .and_then(|value| return value.try_into().ok())
        .unwrap_or_default();
    return objects
        .iter()
        .any(|named| return *named == volume.block || Some(named) == volume.drive.as_ref());
}

/// Ask UDisks for every object.
/// What:
///     `async fn` returns a promise.
/// `zbus::Result<X>` is "an X or a bus error",
/// and `?` returns the error
///     to the caller at once.
/// `()` is an empty argument list.
/// Why:
///     The standard object manager answers everything in one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function managedObjects(bus: Bus): Promise<Objects>
/// ```
async fn managed_objects(connection: &Connection) -> zbus::Result<Objects> {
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

/// Ask the bus to hand over every signal UDisks sends.
/// What:
///     A match rule is the bus's filter;
/// its builder sets one condition per call.
/// Why:
///     Nothing else on the system bus concerns this watch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function subscribe(bus: Bus): Promise<AsyncIterable<Message>>
/// ```
async fn subscribe(connection: &Connection) -> zbus::Result<MessageStream> {
    let rule = MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender(UDISKS)
        .build()?;
    return MessageStream::for_match_rule(rule, connection, None).await;
}

/// The open link to the bus.
/// Dropping it ends both threads.
pub(crate) struct Session {
    /// The connection the threads share.
    connection: Connection,
}

/// What:
///     `Drop` is code run when a value goes away,
///     like a `finally` tied to the value.
/// Why:
///     Closing the connection ends the message stream,
///     which ends the reader and then the worker.
impl Drop for Session {
    /// Close the connection.
    fn drop(&mut self) {
        // What: `block_on` runs a promise to its end on this thread.
        // Why: `drop` cannot be async.
        if let Err(error) = zbus::block_on(self.connection.clone().close()) {
            tracing::debug!(tag = "driveUnmountNotice", %error, "closing the bus connection");
        }
    }
}

/// Start watching the drive that holds `path`.
/// The error text becomes [`Notice::CannotTell`].
/// What:
///     `Result<Session, String>` is a session or a failure text.
///     `map_err` rewrites the failure;
/// `?` returns it at once.
/// Why:
///     Every failure ends in one plain sentence for the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function start(path: string, deadline: number, notices: Port): Session // throws
/// ```
pub(crate) fn start(
    path: &Path,
    deadline: Duration,
    notices: Sender<Notice>,
) -> Result<Session, String> {
    // What: `canonicalize` resolves links without opening the file. `format!` builds text; `{}` is filled in.
    // Why: the mount table holds real paths.
    let real = std::fs::canonicalize(path).map_err(|error| {
        return format!("cannot resolve {}: {error}", path.display());
    })?;
    let table = std::fs::read("/proc/self/mountinfo")
        .map_err(|error| return format!("cannot read the mount table: {error}"))?;
    // What: `ok_or_else` turns "nothing" into a failure with the given text.
    // Why: without a mount point there is nothing to match.
    let mount_point = mount_point_of(&table, &real)
        .ok_or_else(|| return format!("no mount holds {}", real.display()))?;
    let connection = zbus::block_on(Connection::system())
        .map_err(|error| return format!("cannot reach the system bus: {error}"))?;
    return start_on(connection, mount_point, deadline, notices);
}

/// The rest of [`start`] on a given bus,
/// which a test chooses.
pub(crate) fn start_on(
    connection: Connection,
    mount_point: PathBuf,
    deadline: Duration,
    notices: Sender<Notice>,
) -> Result<Session, String> {
    // What: `async { .. }` is an immediately built promise. The rule takes every signal UDisks sends.
    // Why: subscribing before the first listing means no change falls between them.
    let mut stream = zbus::block_on(subscribe(&connection))
        .map_err(|error| return format!("cannot listen on the bus: {error}"))?;
    let objects = zbus::block_on(managed_objects(&connection))
        .map_err(|error| return format!("UDisks does not answer: {error}"))?;
    let volume = volume_mounted_at(&objects, &mount_point).ok_or_else(|| {
        return format!(
            "UDisks has no filesystem mounted at {}",
            mount_point.display()
        );
    })?;
    let (incoming, messages) = mpsc::channel::<Message>();
    // What: `thread::spawn(move || ..)` starts a thread; `move` hands it the variables it uses.
    // Why: this thread only drains the stream.
    std::thread::spawn(move || {
        // What: `while let` loops as long as the pattern matches: a next item that is not an error.
        // Why: the stream ends when the connection closes.
        while let Some(Ok(message)) = zbus::block_on(stream.next()) {
            if incoming.send(message).is_err() {
                break;
            }
        }
    });
    let watched = Watched::new(notices, deadline, mount_point);
    let asking = connection.clone();
    std::thread::spawn(move || return follow(&asking, &volume, watched, &messages));
    return Ok(Session {
        connection,
    });
}

/// The worker thread:
/// turn bus messages into changes of the watched drive until the stream ends.
fn follow(
    connection: &Connection,
    volume: &Volume,
    mut watched: Watched,
    messages: &mpsc::Receiver<Message>,
) {
    // The jobs that are taking the volume away.
    let mut jobs: Vec<String> = Vec::new();
    loop {
        // What: `match` picks a branch by the shape of the value.
        // Why: with a cancellation pending the wait has to end in time for it.
        let received = match watched.wait_for(Instant::now()) {
            Some(wait) => messages.recv_timeout(wait),
            None => messages
                .recv()
                .map_err(|_| return RecvTimeoutError::Disconnected),
        };
        let message = match received {
            Ok(message) => message,
            Err(RecvTimeoutError::Timeout) => {
                watched.time_passed(Instant::now());
                continue;
            }
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let header = message.header();
        // What: `map_or` gives the fallback for nothing and otherwise converts.
        // Why: a signal without a name is none of these.
        let member = header.member().map_or("", |name| return name.as_str());
        let from = header.path().map_or("", |path| return path.as_str());
        if member == "InterfacesAdded" {
            let added: zbus::Result<(OwnedObjectPath, HashMap<String, Properties>)> =
                message.body().deserialize();
            if let Ok((path, interfaces)) = added
                && let Some(job) = interfaces.get(JOB)
                && job_takes_it_away(job, volume)
            {
                jobs.push(path.as_str().to_string());
                watched.removal_asked(false);
            }
        } else if member == "Completed" && jobs.iter().any(|job| return job == from) {
            // What: `retain` keeps only the items that pass, in place.
            // Why: the job is over.
            jobs.retain(|job| return job != from);
            let outcome: zbus::Result<(bool, String)> = message.body().deserialize();
            if let Ok((false, why)) = outcome {
                tracing::info!(tag = "driveUnmountNotice", why, "UDisks could not do it");
                watched.expect_gone_within(RETRY_QUIET, Instant::now());
            }
        }
        match zbus::block_on(managed_objects(connection)) {
            Ok(objects) => {
                let at = now_at(&objects, volume, watched.mounted_at());
                watched.seen_at(at);
            }
            Err(error) => {
                tracing::warn!(tag = "driveUnmountNotice", %error, "UDisks stopped answering");
            }
        }
    }
}
