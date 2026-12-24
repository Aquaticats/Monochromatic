//! Linux:
//! UDisks on the system bus.
//! UDisks publishes a "job" object just before it unmounts or ejects,
//! and does not wait for anybody.
//! A plain `umount` or a pulled cable makes no job:
//! UDisks only notices afterwards.
//! Two threads serve a watch:
//! one only moves bus messages into a queue,
//! so that the other may ask the bus questions without the message stream filling up.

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
use crate::state::{
    RETRY_QUIET,
    Watched,
};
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
/// Import the list of mounted volumes and the choice of the one that holds a path.
/// What:
///     A library of this repository;
/// on Linux it reads `/proc/self/mountinfo` and opens nothing on any drive.
/// Why:
///     The watch is for the drive that holds the given path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mountedVolumes, volumeHolding } from 'monochromatic-mounted-volumes';
/// ```
use monochromatic_mounted_volumes::{
    mounted_volumes,
    volume_holding,
};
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
/// Import the set type.
/// What:
///     `HashSet<T>` is TypeScript's `Set<T>`.
/// Why:
///     The jobs being followed are looked up by their object path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Set<string>();
/// ```
use std::collections::HashSet;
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

/// The volume mounted at `mount_point`,
/// if UDisks has one.
fn volume_mounted_at(
    objects: &Objects,
    mount_point: &Path,
) -> Option<Volume> {
    for (path, interfaces) in objects {
        if mount_points(interfaces).contains(&mount_point.to_path_buf()) {
            let block = interfaces.get(BLOCK)?;
            // What: `match` with a condition (`if`) keeps the drive only when it is not "/", UDisks' "no drive".
            // Why: two loop devices must not count as one drive.
            let drive = match object(block, "Drive") {
                Some(named) if named.as_str() != "/" => Some(named),
                _ => None,
            };
            return Some(Volume {
                block: path.clone(),
                drive,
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
            let uuid = match interfaces.get(BLOCK) {
                Some(block) => text(block, "IdUUID"),
                None => None,
            };
            uuid.as_ref() == Some(&volume.uuid)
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
    let Some(Ok(named)) = job.get("Objects").map(OwnedVariant::try_clone) else {
        return false;
    };
    let Ok(objects) = Vec::<OwnedObjectPath>::try_from(named) else {
        return false;
    };
    for taken in &objects {
        if *taken == volume.block || Some(taken) == volume.drive.as_ref() {
            return true;
        }
    }
    return false;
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
    // What: `canonicalize` resolves links without opening the file. `match` takes the success or returns the
    // failure as a sentence; `format!` builds text and `{}` is filled in.
    // Why: the mount table holds real paths.
    let real = match std::fs::canonicalize(path) {
        Ok(found) => found,
        Err(error) => return Err(format!("cannot resolve {}: {error}", path.display())),
    };
    // What: the deadline bounds questions to a volume, which this list asks only on Windows.
    // Why: the call takes it on every system.
    let volumes = match mounted_volumes(deadline) {
        Ok(listed) => listed,
        Err(error) => return Err(format!("cannot read the mount table: {error}")),
    };
    // What: `let ... else` takes the value or runs the block, which leaves the function.
    // `clone` makes a copy of the path that outlives the list.
    // Why: without a mount point there is nothing to match.
    let Some(holder) = volume_holding(&volumes, &real) else {
        return Err(format!("no mount holds {}", real.display()));
    };
    let mount_point: PathBuf = holder.mount_point.clone();
    let connection = match zbus::block_on(Connection::system()) {
        Ok(connected) => connected,
        Err(error) => return Err(format!("cannot reach the system bus: {error}")),
    };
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
    let mut stream = match zbus::block_on(subscribe(&connection)) {
        Ok(listening) => listening,
        Err(error) => return Err(format!("cannot listen on the bus: {error}")),
    };
    let objects = match zbus::block_on(managed_objects(&connection)) {
        Ok(listed) => listed,
        Err(error) => return Err(format!("UDisks does not answer: {error}")),
    };
    let Some(volume) = volume_mounted_at(&objects, &mount_point) else {
        return Err(format!(
            "UDisks has no filesystem mounted at {}",
            mount_point.display()
        ));
    };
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
    let mut jobs: HashSet<String> = HashSet::new();
    loop {
        // What: `match` picks a branch by the shape of the value.
        // Why: with a cancellation pending the wait has to end in time for it.
        let received = match watched.wait_for(Instant::now()) {
            Some(wait) => messages.recv_timeout(wait),
            None => match messages.recv() {
                Ok(message) => Ok(message),
                Err(_) => Err(RecvTimeoutError::Disconnected),
            },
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
        // What: `match` gives empty text when the message names none.
        // Why: a signal without a name is none of these.
        let member = match header.member() {
            Some(name) => name.as_str(),
            None => "",
        };
        let from = match header.path() {
            Some(path) => path.as_str(),
            None => "",
        };
        if member == "InterfacesAdded" {
            let added: zbus::Result<(OwnedObjectPath, HashMap<String, Properties>)> =
                message.body().deserialize();
            if let Ok((path, interfaces)) = added
                && let Some(job) = interfaces.get(JOB)
                && job_takes_it_away(job, volume)
            {
                jobs.insert(path.as_str().to_string());
                watched.removal_asked(false);
            }
        } else if member == "Completed" && jobs.contains(from) {
            // What: `retain` keeps only the items that pass, in place.
            // Why: the job is over.
            jobs.remove(from);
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
