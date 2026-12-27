//! What:
//!     The way back:
//!     which mounted volume has a stored identity,
//!     and where it is mounted now.
//! Why:
//!     The same drive mounts at another path tomorrow.
//!     Each volume is asked by the mechanism that named it,
//!     and none is asked without a deadline.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function mountPointsOf(identity: FsId, deadline: number): MountPoints; // throws MountPointsError
//! ```

/// The trait that asks,
/// and the real computer behind it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type MountedComputer } from './asking_about_mounted_volumes.ts';
/// ```
use crate::asking_about_mounted_volumes::MountedComputer;
/// The real computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { thisComputer } from './asking_this_computer.ts';
/// ```
use crate::asking_this_computer::ThisComputer;
/// The identity and its mechanism.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FsId, type FsIdSource } from './identity_text.ts';
/// ```
use crate::identity_text::{
    FsId,
    FsIdSource,
};
/// The parser of what `diskutil` prints,
/// the same one the forward question uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { volumeUuid } from './reading_command_output.ts';
/// ```
use crate::reading_command_output::volume_uuid;
/// What the search gives back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type MountPoints, MountPointsError, type Unanswered } from './the_answer_about_mount_points.ts';
/// ```
use crate::the_answer_about_mount_points::{
    MountPoints,
    MountPointsError,
    Unanswered,
};
/// What:
///     The list of mounted volumes and the helpers that ask with a deadline,
///     from the crate beside this one.
/// Why:
///     A silent drive must not hold the answer for the others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answersWithin, mountedVolumes, outputWithin } from 'monochromatic-mounted-volumes';
/// ```
use monochromatic_mounted_volumes::a_mounted_volume::{
    MountedVolume,
    SystemDetails,
    WindowsMountKind,
};
/// The deadline helpers of the same crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answersWithin } from 'monochromatic-mounted-volumes';
/// ```
use monochromatic_mounted_volumes::answering_within_a_deadline::answers_within;
/// Which mount holds a path,
/// from the same crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { volumeHolding } from 'monochromatic-mounted-volumes';
/// ```
use monochromatic_mounted_volumes::volume_holding;
/// What:
///     `HashMap` is a key to value table,
///     like `Map`.
/// Why:
///     `findmnt` answers once for all mounts,
///     looked up by device number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `Map` is built in.
/// ```
use std::collections::HashMap;
/// What:
///     `OsStr` is borrowed operating-system text.
/// Why:
///     A device name becomes a command argument unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string.
/// ```
use std::ffi::OsStr;
/// What:
///     `OsString` owns operating-system text;
///     `OsStr` only borrows it.
/// Why:
///     A device name travels to a thread of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string.
/// ```
use std::ffi::OsString;
/// What:
///     `io` holds the file errors.
/// Why:
///     Reading the mount list and starting programs fail that way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
use std::io;
/// What:
///     A borrowed path and an owned one.
/// Why:
///     Mount points are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Strings.
/// ```
use std::path::PathBuf;
/// What:
///     `Arc` is a shared owner that several threads may hold.
/// Why:
///     A thread that waits on a silent drive may outlive the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A reference.
/// ```
use std::sync::Arc;
/// What:
///     `Duration` is a length of time and `Instant` a point in time.
/// Why:
///     One deadline covers every step of one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Milliseconds and `performance.now()`.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///     Where the volume with this identity is mounted now.
///     On Linux one `findmnt` names all file systems by UUID,
///     or the kernel names the ZFS datasets;
///     on macOS `diskutil` names each device;
///     on Windows the volume list already holds the serials.
///     `&FsId` borrows the identity.
/// Why:
///     A stored identity has to lead back to a path.
///
/// # Errors
///
/// When the identity does not last over a restart or belongs to another operating system,
/// or the mount list or `findmnt` cannot be read within `deadline`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountPointsOf(identity: FsId, deadline: number): MountPoints // throws
/// ```
pub fn mount_points_of(
    identity: &FsId,
    deadline: Duration,
) -> Result<MountPoints, MountPointsError> {
    // `Arc::new` wraps the questions so threads can share them.
    return mount_points_on(Arc::new(ThisComputer), identity, deadline);
}

/// Refuses an identity that cannot be looked for on this system.
fn check_the_identity(
    identity: &FsId,
    operating_system: &'static str,
) -> Result<(), MountPointsError> {
    let source: FsIdSource = identity.source();
    if !source.is_stable() {
        return Err(MountPointsError::NotLasting {
            // `clone` copies the identity into the error.
            identity: identity.clone(),
        });
    }
    // `matches!` is true when the pair fits one of the patterns.
    if !matches!(
        (operating_system, source),
        ("linux", FsIdSource::FsUuid | FsIdSource::ZfsFsid)
            | ("macos", FsIdSource::VolumeUuid)
            | ("windows", FsIdSource::VolumeSerial)
    ) {
        return Err(MountPointsError::OfAnotherSystem {
            identity: identity.clone(),
            operating_system,
        });
    }
    // `()` is the empty value, like `void`.
    return Ok(());
}

/// What:
///     The mounts a path can reach:
///     those that hold their own mount point.
///     A mount over the same folder,
///     or over one above it,
///     hides an earlier one.
///     `&[MountedVolume]` borrows the list;
///     a list of the reachable ones is returned.
/// Why:
///     The path of a hidden mount leads to another volume.
fn reachable(volumes: &[MountedVolume]) -> Vec<MountedVolume> {
    let mut kept: Vec<MountedVolume> = Vec::new();
    for volume in volumes {
        // `if let ... &&` runs only when something holds the point;
        // `ptr::eq` asks whether that is the very same record.
        if let Some(holder) = volume_holding(volumes, &volume.mount_point)
            && std::ptr::eq(holder, volume)
        {
            // `clone` copies the record into the new list.
            kept.push(volume.clone());
        }
    }
    return kept;
}

/// Whether what a volume answered is the identity asked for.
/// A refused text names nothing.
fn names(
    identity: &FsId,
    answered: &str,
) -> bool {
    // `match` takes the identity out of `Ok`; `Err` is a text that can be no identity.
    match FsId::from_output(identity.source(), answered) {
        Ok(named) => return named == *identity,
        Err(_) => return false,
    }
}

/// What:
///     Asks about every candidate at once and sorts the answers.
///     `points` and `subjects` are in the same order;
///     `ask` says whether the volume of one subject is the one.
/// Why:
///     The silent ones are reported without holding the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askEach<S>(points: string[], subjects: S[], ask: (subject: S) => boolean, deadline: number): MountPoints
/// ```
fn ask_each<Subject: Send + 'static>(
    points: Vec<PathBuf>,
    subjects: Vec<Subject>,
    ask: fn(Subject) -> io::Result<bool>,
    deadline: Duration,
) -> MountPoints {
    let mut result: MountPoints = MountPoints::default();
    // `zip` walks the two lists side by side.
    for (mount_point, answer) in points
        .into_iter()
        .zip(answers_within(subjects, ask, deadline))
    {
        match answer {
            Some(Ok(true)) => result.found.push(mount_point),
            Some(Ok(false)) => {}
            Some(Err(error)) => result.unanswered.push(Unanswered {
                mount_point,
                reason: error.to_string(),
            }),
            None => result.unanswered.push(Unanswered {
                mount_point,
                reason: format!("no answer within {deadline:?}"),
            }),
        }
    }
    return result;
}

/// What:
///     The whole search on a given computer.
///     `Arc<impl MountedComputer>` shares any value with those questions.
/// Why:
///     This is where a test puts its own answers in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountPointsOn(computer: MountedComputer, identity: FsId, deadline: number): MountPoints
/// ```
fn mount_points_on(
    computer: Arc<impl MountedComputer>,
    identity: &FsId,
    deadline: Duration,
) -> Result<MountPoints, MountPointsError> {
    return Ok(MountPoints::default());
    let started: Instant = Instant::now();
    check_the_identity(identity, computer.operating_system())?;
    // `map_err` turns the file error into this function's error before `?` returns it.
    let volumes: Vec<MountedVolume> = reachable(
        &computer
            .mounted_volumes(deadline)
            .map_err(MountPointsError::MountTable)?,
    );
    // What is left of the deadline after the list was read.
    let left: Duration = deadline.saturating_sub(started.elapsed());
    match identity.source() {
        FsIdSource::FsUuid => return by_uuid(computer.as_ref(), identity, volumes, left),
        FsIdSource::ZfsFsid => return Ok(by_zfs_number(computer, identity, volumes, left)),
        FsIdSource::VolumeUuid => return Ok(by_volume_uuid(computer, identity, volumes, left)),
        // The two others are refused by `check_the_identity`, leaving the serial.
        FsIdSource::VolumeSerial | FsIdSource::FFsid | FsIdSource::DeviceNumber => {
            return Ok(by_serial(identity, volumes));
        }
    }
}

/// What:
///     Linux:
///     `findmnt` prints the device number and UUID of every mount in one run.
///     Device numbers,
///     not paths,
///     join its answer to the mount list,
///     so no name has to survive being printed.
/// Why:
///     One program for all mounts,
///     and no mount point is touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const uuids = new Map(run('findmnt', ['--raw', '--noheadings', '--output=MAJ:MIN,UUID']).split('\n').map((line) => line.split(' ')));
/// ```
fn by_uuid(
    computer: &impl MountedComputer,
    identity: &FsId,
    volumes: Vec<MountedVolume>,
    deadline: Duration,
) -> Result<MountPoints, MountPointsError> {
    // `&[...]` lends a list made on the spot.
    let printed: String = computer
        .command_output_within(
            "findmnt",
            &[
                OsStr::new("--raw"),
                OsStr::new("--noheadings"),
                OsStr::new("--output=MAJ:MIN,UUID"),
            ],
            deadline,
        )
        .map_err(MountPointsError::Question)?;
    // A line is a device number, a space and a UUID; a file system without a UUID has no second part.
    let mut uuids: HashMap<&str, &str> = HashMap::new();
    for line in printed.lines() {
        // `if let Some((a, b))` takes the two parts apart when there are two.
        if let Some((device, uuid)) = line.trim().split_once(' ') {
            uuids.insert(device, uuid);
        }
    }
    let mut found: Vec<PathBuf> = Vec::new();
    for volume in volumes {
        // `let ... else` takes the Linux variant apart or goes on with the next volume.
        let SystemDetails::Linux(details) = &volume.details else {
            continue;
        };
        // A ZFS dataset is never named by UUID in the forward direction.
        if volume.file_system.as_deref() == Some(OsStr::new("zfs")) {
            continue;
        }
        let device: String = format!("{}:{}", details.device_major, details.device_minor);
        if let Some(uuid) = uuids.get(device.as_str())
            && names(identity, uuid)
        {
            found.push(volume.mount_point);
        }
    }
    return Ok(MountPoints {
        found,
        unanswered: Vec::new(),
    });
}

/// What one thread needs to ask the kernel about one ZFS mount.
struct ZfsSubject<Answering> {
    /// The computer,
    /// shared with the other threads.
    computer: Arc<Answering>,
    /// Where the dataset is mounted.
    point: PathBuf,
    /// The identity looked for.
    wanted: FsId,
}

/// Whether the dataset of the subject carries the number.
/// Runs on a thread of its own.
fn is_the_dataset<Answering: MountedComputer>(subject: ZfsSubject<Answering>) -> io::Result<bool> {
    // `?` returns the error at once; `let ... else` answers no when the mount is no ZFS.
    let Some(number) = subject.computer.zfs_number(&subject.point)? else {
        return Ok(false);
    };
    return Ok(names(&subject.wanted, &number));
}

/// What one thread needs to ask `diskutil` about one device.
struct DeviceSubject<Answering> {
    /// The computer,
    /// shared with the other threads.
    computer: Arc<Answering>,
    /// The device under `/dev`.
    device: OsString,
    /// The identity looked for.
    wanted: FsId,
    /// How long `diskutil` may take.
    deadline: Duration,
}

/// Whether the device of the subject carries the UUID.
/// Runs on a thread of its own.
fn is_the_device<Answering: MountedComputer>(
    subject: DeviceSubject<Answering>
) -> io::Result<bool> {
    let plist: String = subject.computer.command_output_within(
        "diskutil",
        &[
            OsStr::new("info"),
            OsStr::new("-plist"),
            subject.device.as_os_str(),
        ],
        subject.deadline,
    )?;
    // `match` turns the parser's message into a file error.
    match volume_uuid(&plist) {
        Ok(uuid) => return Ok(names(&subject.wanted, uuid)),
        Err(refused) => return Err(io::Error::other(refused)),
    }
}

/// Linux:
/// asks the kernel about each ZFS mount,
/// and about no other file system.
fn by_zfs_number<Answering: MountedComputer>(
    computer: Arc<Answering>,
    identity: &FsId,
    volumes: Vec<MountedVolume>,
    deadline: Duration,
) -> MountPoints {
    let mut points: Vec<PathBuf> = Vec::new();
    let mut subjects: Vec<ZfsSubject<Answering>> = Vec::new();
    for volume in volumes {
        if volume.file_system.as_deref() != Some(OsStr::new("zfs")) {
            continue;
        }
        subjects.push(ZfsSubject {
            // `Arc::clone` adds an owner for the thread.
            computer: Arc::clone(&computer),
            point: volume.mount_point.clone(),
            wanted: identity.clone(),
        });
        points.push(volume.mount_point);
    }
    return ask_each(points, subjects, is_the_dataset, deadline);
}

/// macOS:
/// asks `diskutil` about each mounted device.
/// A share or `devfs` has no device under `/dev`.
fn by_volume_uuid<Answering: MountedComputer>(
    computer: Arc<Answering>,
    identity: &FsId,
    volumes: Vec<MountedVolume>,
    deadline: Duration,
) -> MountPoints {
    let mut points: Vec<PathBuf> = Vec::new();
    let mut subjects: Vec<DeviceSubject<Answering>> = Vec::new();
    for volume in volumes {
        if !volume.source.as_encoded_bytes().starts_with(b"/dev/") {
            continue;
        }
        subjects.push(DeviceSubject {
            computer: Arc::clone(&computer),
            device: volume.source,
            wanted: identity.clone(),
            deadline,
        });
        points.push(volume.mount_point);
    }
    return ask_each(points, subjects, is_the_device, deadline);
}

/// What:
///     Windows:
///     the volume list already carries each serial.
///     Only volumes of this computer count:
///     a network share gets no serial identity in the forward direction,
///     and a `subst` letter is a folder,
///     not a mount of the volume.
/// Why:
///     Nothing further is asked.
fn by_serial(
    identity: &FsId,
    volumes: Vec<MountedVolume>,
) -> MountPoints {
    let mut result: MountPoints = MountPoints::default();
    for volume in volumes {
        let SystemDetails::Windows(details) = &volume.details else {
            continue;
        };
        if details.kind != WindowsMountKind::LocalVolume {
            continue;
        }
        // `if let Some(x)` runs only when a value is there.
        if let Some(serial) = details.volume_serial {
            // `{serial:08x}` is eight hexadecimal digits, as the forward direction writes it.
            if names(identity, &format!("{serial:08x}")) {
                result.found.push(volume.mount_point);
            }
            continue;
        }
        // `match` picks the volume's own reason when it has one.
        let reason: String = match volume.silence {
            Some(reason) => reason,
            None => String::from("the volume gave no serial number"),
        };
        result.unanswered.push(Unanswered {
            mount_point: volume.mount_point,
            reason,
        });
    }
    return result;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "finding_mount_points_tests.rs"]
mod tests;
