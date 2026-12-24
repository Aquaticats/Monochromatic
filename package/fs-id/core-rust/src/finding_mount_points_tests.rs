//! What:
//!     The controls of `finding_mount_points.rs`:
//!     a computer of each system played from captures,
//!     with stand-ins that never answer.
//! Why:
//!     All three systems are tested on whichever one runs the tests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('mountPointsOf', () => { ... });
//! ```

/// The public call,
/// which only the control on a real Linux uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mountPointsOf } from './finding_mount_points.ts';
/// ```
#[cfg(target_os = "linux")]
use super::mount_points_of;
/// The code under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mountPointsOf, mountPointsOn, ... } from './finding_mount_points.ts';
/// ```
use super::mount_points_on;
/// The trait a test answers and the types of the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type MountedComputer, type MountPoints, MountPointsError } from './finding_mount_points.ts';
/// ```
use crate::asking_about_mounted_volumes::MountedComputer;
/// The identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type FsId } from './identity_text.ts';
/// ```
use crate::identity_text::FsId;
/// The answer and the error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type MountPoints, MountPointsError } from './the_answer_about_mount_points.ts';
/// ```
use crate::the_answer_about_mount_points::{
    MountPoints,
    MountPointsError,
};
/// The list of volumes and the readers that build it from captures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from 'monochromatic-mounted-volumes';
/// ```
use monochromatic_mounted_volumes::a_mounted_volume::{
    MountedVolume,
    SystemDetails,
    WindowsMount,
    WindowsMountKind,
};
/// The parser of a Linux mount table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { volumesInTheMountTable } from 'monochromatic-mounted-volumes';
/// ```
use monochromatic_mounted_volumes::linux_mount_table::volumes_in_the_mount_table;
/// The conversion of a macOS record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { volumeOfTheRecord } from 'monochromatic-mounted-volumes';
/// ```
use monochromatic_mounted_volumes::macos_mounts::{
    MacosRecord,
    volume_of_the_record,
};
/// What:
///     `OsStr` is borrowed and `OsString` owned operating-system text.
/// Why:
///     The trait speaks them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Strings.
/// ```
use std::ffi::{
    OsStr,
    OsString,
};
/// What:
///     `io` holds the file errors.
/// Why:
///     The questions fail that way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
use std::io;
/// What:
///     A borrowed path and an owned one.
/// Why:
///     Expected mount points.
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
///     `Arc` shares across threads and `Mutex` lets one thread at a time change a value.
/// Why:
///     The played computer counts the programs started on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain array.
/// ```
use std::sync::{
    Arc,
    Mutex,
};
/// What:
///     `Duration` is a length of time and `Instant` a point in time.
/// Why:
///     The deadline of a call and how long it took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// The deadline of the calls here.
const DEADLINE: Duration = Duration::from_millis(300);

/// A mount table:
/// a ZFS root,
/// one ext4 volume mounted twice,
/// a silent ZFS dataset,
/// and a mount point where a later mount hides an earlier one.
const TABLE: &str = "\
36 2 0:32 / / rw - zfs pool/root rw
40 36 8:1 / /mnt/first rw - ext4 /dev/sda1 rw
41 36 8:1 /sub /mnt/second\\040place rw - ext4 /dev/sda1 rw
42 36 0:50 / /mnt/silent rw - zfs pool/silent rw
43 36 8:1 / /mnt/hidden rw - ext4 /dev/sda1 rw
44 36 8:2 / /mnt/hidden rw - ext4 /dev/sda2 rw
";

/// What `findmnt --raw --noheadings --output=MAJ:MIN,UUID` prints:
/// a UUID or nothing.
const FINDMNT: &str = "\
0:32 
8:1 3f1b2c4d-0000-4000-8000-00000000000a
8:2 3f1b2c4d-0000-4000-8000-00000000000b
0:50 
";

/// The key and value of `diskutil info -plist` as a Mac printed them,
/// the number replaced.
const PLIST: &str = "<dict>\n\t<key>VolumeUUID</key>\n\t<string>4FF632A6-0000-4000-8000-00000000000C</string>\n</dict>";

/// A computer that answers from the captures above.
struct Played {
    /// Which system it plays.
    system: &'static str,
    /// Every program started on it.
    started: Mutex<Vec<String>>,
    /// Whether reading the mount list fails.
    unreadable: bool,
}

impl Played {
    /// A readable computer of a system.
    fn of(system: &'static str) -> Arc<Played> {
        return Arc::new(Played {
            system,
            started: Mutex::new(Vec::new()),
            unreadable: false,
        });
    }

    /// The programs started so far.
    fn programs(&self) -> Vec<String> {
        // `lock` waits for its turn; `expect` fails the test if another holder crashed.
        return self.started.lock().expect("the list").clone();
    }
}

/// One volume of Windows.
fn windows(
    mount_point: &str,
    kind: WindowsMountKind,
    volume_serial: Option<u32>,
) -> MountedVolume {
    return MountedVolume {
        mount_point: PathBuf::from(mount_point),
        source: OsString::new(),
        file_system: None,
        options: Vec::new(),
        read_only: None,
        details: SystemDetails::Windows(WindowsMount {
            kind,
            volume_serial,
        }),
        silence: volume_serial
            .is_none()
            .then(|| return String::from("no answer within 300ms")),
    };
}

impl MountedComputer for Played {
    fn operating_system(&self) -> &'static str {
        return self.system;
    }

    fn mounted_volumes(
        &self,
        _deadline: Duration,
    ) -> io::Result<Vec<MountedVolume>> {
        if self.unreadable {
            return Err(io::Error::from(io::ErrorKind::PermissionDenied));
        }
        if self.system == "linux" {
            return volumes_in_the_mount_table(TABLE.as_bytes());
        }
        if self.system == "macos" {
            // Device, mount point; the third one never answers.
            return Ok([
                ("/dev/disk3s5", "/System/Volumes/Data"),
                ("/dev/disk4s1", "/Volumes/Drive A"),
                ("/dev/disk9s1", "/Volumes/Silent"),
                ("//person@server/music", "/Volumes/music"),
            ]
            .map(|(from, on)| {
                return volume_of_the_record(MacosRecord {
                    mounted_on: on.into(),
                    mounted_from: from.into(),
                    file_system: "apfs".into(),
                    flags: 0,
                });
            })
            .to_vec());
        }
        return Ok(vec![
            windows("C:\\", WindowsMountKind::LocalVolume, Some(0xae19_26e4)),
            windows(
                "C:\\music\\",
                WindowsMountKind::LocalVolume,
                Some(0x0b0b_0001),
            ),
            windows("E:\\", WindowsMountKind::LocalVolume, None),
            // A share that reports the same number is another thing.
            windows("Z:\\", WindowsMountKind::Network, Some(0x0b0b_0001)),
        ]);
    }

    fn command_output_within(
        &self,
        program: &str,
        arguments: &[&OsStr],
        _deadline: Duration,
    ) -> io::Result<String> {
        self.started
            .lock()
            .expect("the list")
            .push(program.to_string());
        if program == "findmnt" {
            return Ok(FINDMNT.to_string());
        }
        // `last` is the device name.
        if arguments.last() == Some(&OsStr::new("/dev/disk9s1")) {
            // A stand-in that never answers, past every deadline.
            loop {
                std::thread::park();
            }
        }
        return Ok(PLIST.to_string());
    }

    fn zfs_number(
        &self,
        path: &Path,
    ) -> io::Result<Option<String>> {
        if path == Path::new("/mnt/silent") {
            loop {
                std::thread::park();
            }
        }
        return Ok(Some(String::from("1a2b3c4d5e6f")));
    }
}

/// Reads an identity written out in a test.
fn identity(text: &str) -> FsId {
    return text.parse::<FsId>().expect("a test identity");
}

#[test]
fn linux_finds_every_reachable_mount_of_a_uuid_with_one_program() {
    let computer: Arc<Played> = Played::of("linux");
    let answer: MountPoints = mount_points_on(
        // `Arc::clone` keeps a handle here to count programs afterwards.
        Arc::clone(&computer),
        &identity("fs-uuid_3f1b2c4d-0000-4000-8000-00000000000a"),
        DEADLINE,
    )
    .expect("an answer");
    // `/mnt/hidden` is not in the list: a later mount hides that one.
    assert_eq!(
        answer.found,
        [Path::new("/mnt/first"), Path::new("/mnt/second place")]
    );
    assert_eq!(answer.unanswered, []);
    assert_eq!(computer.programs(), ["findmnt"]);
}

#[test]
fn linux_asks_only_zfs_mounts_for_a_zfs_number_and_a_silent_one_holds_nothing() {
    let computer: Arc<Played> = Played::of("linux");
    let started: Instant = Instant::now();
    let answer: MountPoints = mount_points_on(
        Arc::clone(&computer),
        &identity("zfs-fsid_1a2b3c4d5e6f"),
        DEADLINE,
    )
    .expect("an answer");
    assert!(started.elapsed() < DEADLINE * 10);
    assert_eq!(answer.found, [Path::new("/")]);
    assert_eq!(answer.unanswered.len(), 1);
    assert_eq!(answer.unanswered[0].mount_point, Path::new("/mnt/silent"));
    assert!(computer.programs().is_empty());
}

#[test]
fn macos_matches_a_volume_uuid_and_reports_the_device_that_never_answers() {
    let computer: Arc<Played> = Played::of("macos");
    let started: Instant = Instant::now();
    let answer: MountPoints = mount_points_on(
        Arc::clone(&computer),
        &identity("volume-uuid_4ff632a6-0000-4000-8000-00000000000c"),
        DEADLINE,
    )
    .expect("an answer");
    assert!(started.elapsed() < DEADLINE * 10);
    assert_eq!(
        answer.found,
        [
            Path::new("/System/Volumes/Data"),
            Path::new("/Volumes/Drive A")
        ]
    );
    assert_eq!(answer.unanswered.len(), 1);
    assert_eq!(
        answer.unanswered[0].mount_point,
        Path::new("/Volumes/Silent")
    );
    // The share is not asked at all.
    assert_eq!(computer.programs().len(), 3);
}

#[test]
fn windows_matches_the_serial_of_a_volume_in_a_folder_and_starts_nothing() {
    let computer: Arc<Played> = Played::of("windows");
    let answer: MountPoints = mount_points_on(
        Arc::clone(&computer),
        &identity("volume-serial_0b0b0001"),
        DEADLINE,
    )
    .expect("an answer");
    assert_eq!(answer.found, [Path::new("C:\\music\\")]);
    assert_eq!(answer.unanswered.len(), 1);
    assert_eq!(answer.unanswered[0].mount_point, Path::new("E:\\"));
    assert!(computer.programs().is_empty());
}

#[test]
fn an_identity_that_does_not_last_is_refused_with_its_reason() {
    for text in ["f-fsid_1a2b", "device-number_2049"] {
        // `expect_err` takes the error or fails the test.
        let error: MountPointsError =
            mount_points_on(Played::of("linux"), &identity(text), DEADLINE).expect_err("a refusal");
        assert!(
            matches!(error, MountPointsError::NotLasting { .. }),
            "{error}"
        );
        assert!(error.to_string().contains("after a restart"), "{error}");
    }
}

#[test]
fn an_identity_of_another_system_is_refused_not_answered_as_absent() {
    let error: MountPointsError = mount_points_on(
        Played::of("linux"),
        &identity("volume-serial_0b0b0001"),
        DEADLINE,
    )
    .expect_err("a refusal");
    assert!(
        matches!(error, MountPointsError::OfAnotherSystem { .. }),
        "{error}"
    );
}

#[test]
fn an_unreadable_mount_list_is_an_error_and_not_an_empty_answer() {
    let computer: Arc<Played> = Arc::new(Played {
        system: "linux",
        started: Mutex::new(Vec::new()),
        unreadable: true,
    });
    let error: MountPointsError =
        mount_points_on(computer, &identity("fs-uuid_abc"), DEADLINE).expect_err("an error");
    assert!(matches!(error, MountPointsError::MountTable(_)), "{error}");
}

/// The forward answer for this package's folder leads back to a mount point that holds it.
#[cfg(target_os = "linux")]
#[test]
fn the_identity_of_this_folder_leads_back_to_a_mount_point_above_it() {
    let folder: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .canonicalize()
        .expect("the package folder");
    let resolution = crate::resolve_fs_id(&folder).expect("an identity");
    // A computer whose checkout has no lasting identity can only check the refusal.
    let answer: Result<MountPoints, MountPointsError> =
        mount_points_of(&resolution.value, Duration::from_secs(20));
    if !resolution.is_stable() {
        assert!(answer.is_err());
        return;
    }
    let found: Vec<PathBuf> = answer.expect("an answer").found;
    assert!(
        found.iter().any(|point| return folder.starts_with(point)),
        "{found:?} holds no parent of {folder:?}"
    );
}
