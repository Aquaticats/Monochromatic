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

/// What:
///     The questions of the other direction;
///     `Computer` is used for the one about ZFS.
/// Why:
///     The number of a ZFS dataset is read the same way in both directions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Computer, thisComputer } from './asking_this_computer.ts';
/// ```
use crate::asking_this_computer::{
    Computer,
    ThisComputer,
};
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
/// import { answersWithin, outputWithin, type Question } from 'monochromatic-mounted-volumes';
/// ```
use monochromatic_mounted_volumes::answering_within_a_deadline::{
    ProgramOutput,
    Question,
    answers_within,
    output_within,
};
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
///     `Display` and `Formatter` are what printing with `{}` uses.
/// Why:
///     The error is shown to people.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `toString()`.
/// ```
use std::fmt::{
    Display,
    Formatter,
};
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
use std::path::{
    Path,
    PathBuf,
};
/// What:
///     `Command` describes a program to start.
/// Why:
///     `findmnt` and `diskutil` are programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;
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

/// A volume that did not say which it is,
/// so it may or may not be the one asked for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Unanswered {
    /// Where it is mounted.
    pub mount_point: PathBuf,
    /// Why it said nothing.
    pub reason: String,
}

/// What:
///     The answer:
///     where the volume is mounted,
///     in the order of the system's list,
///     and which volumes could not be asked.
/// Why:
///     An empty `found` means "not mounted" only when `unanswered` is empty too.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MountPoints {
    /// Every mount point of a volume with the identity.
    pub found: Vec<PathBuf>,
    /// The volumes that stayed silent or failed to answer.
    pub unanswered: Vec<Unanswered>,
}

/// Why no answer could be given at all.
#[derive(Debug)]
pub enum MountPointsError {
    /// The identity changes at a restart,
    /// so another volume may carry it by now.
    NotLasting {
        /// The refused identity.
        identity: FsId,
    },
    /// This operating system never names a volume by that mechanism.
    OfAnotherSystem {
        /// The refused identity.
        identity: FsId,
        /// The system asked,
        /// as `std::env::consts::OS` spells it.
        operating_system: &'static str,
    },
    /// The list of mounted volumes could not be read.
    MountTable(
        /// What failed.
        io::Error,
    ),
    /// The one program that names all volumes failed.
    Question(
        /// What failed.
        io::Error,
    ),
}

/// The messages of the errors.
impl Display for MountPointsError {
    /// `match` picks the arm of the variant,
    /// like an exhaustive `switch`.
    fn fmt(
        &self,
        output: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        match self {
            MountPointsError::NotLasting {
                identity,
            } => {
                return write!(
                    output,
                    "{identity} is a number of the running system, which another volume may carry after a restart: keep a path instead, or a mark stored on the volume"
                );
            }
            MountPointsError::OfAnotherSystem {
                identity,
                operating_system,
            } => {
                return write!(
                    output,
                    "{identity} was not made on {operating_system}, which names volumes another way: ask on the system that made it, or resolve the folder again here"
                );
            }
            MountPointsError::MountTable(source) => {
                return write!(output, "cannot read which volumes are mounted: {source}");
            }
            MountPointsError::Question(source) => {
                return write!(output, "cannot ask which volumes these are: {source}");
            }
        }
    }
}

/// Marks the type as an error,
/// and hands out the error behind it.
impl std::error::Error for MountPointsError {
    /// `Option<&(dyn Error)>` lends some error or nothing.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            MountPointsError::MountTable(source) | MountPointsError::Question(source) => {
                return Some(source);
            }
            MountPointsError::NotLasting {
                ..
            }
            | MountPointsError::OfAnotherSystem {
                ..
            } => return None,
        }
    }
}

/// What:
///     The questions to the computer.
///     `Send + Sync + 'static` lets the asking threads share the value for as long as they live.
/// Why:
///     A test answers from captures and never answers where it plays a silent drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface MountedComputer { ... }
/// ```
pub(crate) trait MountedComputer: Send + Sync + 'static {
    /// As `std::env::consts::OS` spells it.
    fn operating_system(&self) -> &'static str;

    /// The list of mounted volumes.
    fn mounted_volumes(
        &self,
        deadline: Duration,
    ) -> io::Result<Vec<MountedVolume>>;

    /// What a program prints,
    /// or an error when it fails or outlasts the deadline.
    fn command_output_within(
        &self,
        program: &str,
        arguments: &[&OsStr],
        deadline: Duration,
    ) -> io::Result<String>;

    /// The number ZFS stores for the dataset at a path,
    /// or nothing when it is no ZFS.
    /// It may wait for as long as the file system does.
    fn zfs_number(
        &self,
        path: &Path,
    ) -> io::Result<Option<String>>;
}

/// The answers of the computer the program runs on.
impl MountedComputer for ThisComputer {
    /// Fixed when the program is built.
    fn operating_system(&self) -> &'static str {
        return std::env::consts::OS;
    }

    /// The call of the crate beside this one.
    fn mounted_volumes(
        &self,
        deadline: Duration,
    ) -> io::Result<Vec<MountedVolume>> {
        return monochromatic_mounted_volumes::mounted_volumes(deadline);
    }

    /// Runs a program that is stopped at the deadline.
    fn command_output_within(
        &self,
        program: &str,
        arguments: &[&OsStr],
        deadline: Duration,
    ) -> io::Result<String> {
        // `?` returns the error at once; `&mut` lends the command for changing.
        let output: ProgramOutput =
            output_within(Command::new(program).args(arguments), deadline)?;
        if !output.status.success() {
            // `from_utf8_lossy` reads bytes as text; `Err` is the failure side of a result.
            return Err(io::Error::other(format!(
                "{program} ended with {}: {}",
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }

    /// The same two kernel questions the forward direction asks.
    fn zfs_number(
        &self,
        path: &Path,
    ) -> io::Result<Option<String>> {
        let kernel = Computer::kernel_filesystem(self, path)?;
        // `then_some` gives `Some(value)` when the condition holds and `None` otherwise.
        return Ok(kernel.is_zfs.then_some(kernel.f_fsid));
    }
}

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
///     a later mount at the same point hides an earlier one.
///     `Vec<MountedVolume>` is taken over and a shorter one returned.
/// Why:
///     The path of a hidden mount leads to another volume.
fn reachable(volumes: Vec<MountedVolume>) -> Vec<MountedVolume> {
    // Which position holds the last mount of each point. `enumerate` counts, like `entries()`.
    let mut last: HashMap<PathBuf, usize> = HashMap::new();
    for (position, volume) in volumes.iter().enumerate() {
        last.insert(volume.mount_point.clone(), position);
    }
    return volumes
        .into_iter()
        .enumerate()
        .filter(|(position, volume)| return last.get(&volume.mount_point) == Some(position))
        .map(|(_, volume)| return volume)
        .collect();
}

/// Whether what a volume answered is the identity asked for.
/// A refused text names nothing.
fn names(
    identity: &FsId,
    answered: &str,
) -> bool {
    return FsId::from_output(identity.source(), answered)
        .is_ok_and(|named| return named == *identity);
}

/// What:
///     Asks every candidate at once and sorts the answers.
///     `Question<io::Result<bool>>` is a closure that says whether its volume is the one.
/// Why:
///     The silent ones are reported without holding the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askEach(candidates: [string, () => boolean][], deadline: number): MountPoints
/// ```
fn ask_each(
    candidates: Vec<(PathBuf, Question<io::Result<bool>>)>,
    deadline: Duration,
) -> MountPoints {
    // `unzip` splits a list of pairs into two lists.
    let (points, questions): (Vec<PathBuf>, Vec<Question<io::Result<bool>>>) =
        candidates.into_iter().unzip();
    let mut result: MountPoints = MountPoints::default();
    // `zip` walks the two lists side by side.
    for (mount_point, answer) in points.into_iter().zip(answers_within(questions, deadline)) {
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
    let started: Instant = Instant::now();
    check_the_identity(identity, computer.operating_system())?;
    // `map_err` turns the file error into this function's error before `?` returns it.
    let volumes: Vec<MountedVolume> = reachable(
        computer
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
    // `filter_map` keeps the lines that split into two; a file system without a UUID has none.
    let uuids: HashMap<&str, &str> = printed
        .lines()
        .filter_map(|line| return line.trim().split_once(' '))
        .collect();
    let found: Vec<PathBuf> = volumes
        .into_iter()
        .filter(|volume| {
            // `let ... else` takes the Linux variant apart or leaves the closure.
            let SystemDetails::Linux(details) = &volume.details else {
                return false;
            };
            let device: String = format!("{}:{}", details.device_major, details.device_minor);
            // A ZFS dataset is never named by UUID in the forward direction.
            return volume.file_system.as_deref() != Some(OsStr::new("zfs"))
                && uuids
                    .get(device.as_str())
                    .is_some_and(|uuid| return names(identity, uuid));
        })
        .map(|volume| return volume.mount_point)
        .collect();
    return Ok(MountPoints {
        found,
        unanswered: Vec::new(),
    });
}

/// Linux:
/// asks the kernel about each ZFS mount,
/// and about no other file system.
fn by_zfs_number(
    computer: Arc<impl MountedComputer>,
    identity: &FsId,
    volumes: Vec<MountedVolume>,
    deadline: Duration,
) -> MountPoints {
    let mut candidates: Vec<(PathBuf, Question<io::Result<bool>>)> = Vec::new();
    for volume in volumes {
        if volume.file_system.as_deref() != Some(OsStr::new("zfs")) {
            continue;
        }
        // `Arc::clone` adds an owner for the thread.
        let own: Arc<_> = Arc::clone(&computer);
        let point: PathBuf = volume.mount_point.clone();
        let wanted: FsId = identity.clone();
        // `move || ...` is an arrow function that takes what it uses with it.
        candidates.push((
            volume.mount_point,
            Box::new(move || {
                let number: Option<String> = own.zfs_number(&point)?;
                return Ok(number.is_some_and(|text| return names(&wanted, &text)));
            }),
        ));
    }
    return ask_each(candidates, deadline);
}

/// macOS:
/// asks `diskutil` about each mounted device.
/// A share or `devfs` has no device under `/dev`.
fn by_volume_uuid(
    computer: Arc<impl MountedComputer>,
    identity: &FsId,
    volumes: Vec<MountedVolume>,
    deadline: Duration,
) -> MountPoints {
    let mut candidates: Vec<(PathBuf, Question<io::Result<bool>>)> = Vec::new();
    for volume in volumes {
        if !volume.source.as_encoded_bytes().starts_with(b"/dev/") {
            continue;
        }
        let own: Arc<_> = Arc::clone(&computer);
        let wanted: FsId = identity.clone();
        let device = volume.source;
        candidates.push((
            volume.mount_point,
            Box::new(move || {
                let plist: String = own.command_output_within(
                    "diskutil",
                    &[OsStr::new("info"), OsStr::new("-plist"), device.as_os_str()],
                    deadline,
                )?;
                // `map_err` turns the parser's message into a file error, which `?` returns.
                let uuid: &str = volume_uuid(&plist).map_err(io::Error::other)?;
                return Ok(names(&wanted, uuid));
            }),
        ));
    }
    return ask_each(candidates, deadline);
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
        result.unanswered.push(Unanswered {
            mount_point: volume.mount_point,
            // `unwrap_or_else` makes the fallback only when there is no reason.
            reason: volume
                .silence
                .unwrap_or_else(|| return String::from("the volume gave no serial number")),
        });
    }
    return result;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "finding_mount_points_tests.rs"]
mod tests;
