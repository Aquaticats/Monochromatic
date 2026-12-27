//! What:
//!     Gathers the mounted volumes of Windows from questions put behind a trait
//!     (a list of methods a type promises to have,
//!     like a TypeScript interface).
//! Why:
//!     The calls exist only on Windows;
//!     the order of the questions and the deadline are tested on any system.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function windowsVolumes(questions: WindowsQuestions, deadline: number): MountedVolume[]
//! ```

/// The records this file builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type MountedVolume, ... } from './a_mounted_volume.ts';
/// ```
use crate::a_mounted_volume::{
    MountedVolume,
    SystemDetails,
    WindowsMount,
    WindowsMountKind,
};
/// The questions that must not wait for each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answersWithin } from './answering_within_a_deadline.ts';
/// ```
use crate::answering_within_a_deadline::answers_within;
/// What:
///     `OsString` is owned operating-system text.
/// Why:
///     Windows names are 16-bit units that need not be Unicode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string.
/// ```
use std::ffi::OsString;
/// What:
///     `io` holds the file errors.
/// Why:
///     Every question can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
use std::io;
/// What:
///     `PathBuf` is an owned path.
/// Why:
///     Mount points are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string.
/// ```
use std::path::PathBuf;
/// What:
///     `Arc` is a shared owner that threads may hold together;
///     its sibling `Rc` may not cross threads and `Box` has one owner.
/// Why:
///     Every asking thread uses the same questions,
///     also one that outlives the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain reference.
/// ```
use std::sync::Arc;
/// What:
///     `Duration` is a length of time.
/// Why:
///     The caller says how long a volume may stay silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Milliseconds.
/// ```
use std::time::Duration;

/// `ERROR_NO_SUCH_DEVICE` of `winerror.h`,
/// "A device which does not exist was specified".
/// Windows answers it for a mount path whose disk was just taken away but is still listed,
/// seen on a Windows computer right after a virtual disk was detached.
const NO_SUCH_DEVICE: i32 = 433;

/// How many drive letters there are.
const DRIVE_LETTERS: u8 = 26;

/// What a volume says about itself.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VolumeInformation {
    /// The name of its file system,
    /// such as `NTFS`.
    pub file_system: OsString,
    /// Its serial number.
    pub serial: u32,
    /// Whether it is read only.
    pub read_only: bool,
}

/// What:
///     The questions to Windows.
///     `Send + Sync + 'static` lets the threads that ask share the value for as long as they live.
/// Why:
///     The real answers and a test's answers stand behind the same list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface WindowsQuestions { ... }
/// ```
pub trait WindowsQuestions: Send + Sync + 'static {
    /// One bit for each drive letter in use,
    /// `A` lowest.
    /// Asks no volume.
    fn drive_letters(&self) -> u32;

    /// The `\\?\Volume{...}\` name of every volume of this computer.
    fn volume_names(&self) -> io::Result<Vec<OsString>>;

    /// The drive letters and folders a volume is mounted at.
    fn mount_paths(
        &self,
        volume: &OsString,
    ) -> io::Result<Vec<OsString>>;

    /// Whether a letter is a network drive or a `subst` one.
    /// Asks no server.
    fn kind_of_letter(
        &self,
        root: &OsString,
    ) -> WindowsMountKind;

    /// The share or folder behind a network or `subst` letter.
    fn letter_target(
        &self,
        root: &OsString,
    ) -> io::Result<OsString>;

    /// What the volume at a mount path says.
    /// This one can wait for a silent server or a stuck disk.
    fn volume_information(
        &self,
        root: &OsString,
    ) -> io::Result<VolumeInformation>;
}

/// A mount path before its volume is asked anything.
struct Found {
    /// The mount path,
    /// ending in a backslash.
    path: OsString,
    /// What stands behind it.
    kind: WindowsMountKind,
    /// The volume name,
    /// for a local volume.
    volume: Option<OsString>,
}

/// What the thread of one mount path brought back.
struct Asked {
    /// The share or folder behind a letter.
    target: Option<OsString>,
    /// What the volume said,
    /// or why it said nothing.
    information: io::Result<VolumeInformation>,
}

/// Whether a path is already among the mounts.
fn is_listed(
    found: &[Found],
    path: &OsString,
) -> bool {
    for mount in found {
        if mount.path == *path {
            return true;
        }
    }
    return false;
}

/// What one thread needs to ask about one mount path.
struct Subject<Questions> {
    /// The questions,
    /// shared with the other threads.
    questions: Arc<Questions>,
    /// The mount path.
    root: OsString,
    /// What stands behind it.
    kind: WindowsMountKind,
}

/// Asks what stands behind one mount path.
/// Runs on a thread of its own.
fn ask_about_a_mount<Questions: WindowsQuestions>(subject: Subject<Questions>) -> Asked {
    let target: Option<OsString> = match subject.kind {
        // `.ok()` keeps the text and drops the error: the information below says enough.
        WindowsMountKind::Network | WindowsMountKind::Substituted => {
            subject.questions.letter_target(&subject.root).ok()
        }
        WindowsMountKind::LocalVolume | WindowsMountKind::Other => None,
    };
    return Asked {
        target,
        information: subject.questions.volume_information(&subject.root),
    };
}

/// What:
///     Every mount path:
///     of the volumes first,
///     then the letters no volume claimed.
///     `&dyn`/`&impl` borrows any value with the trait's methods.
/// Why:
///     Network and `subst` letters have no volume name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountPaths(questions: WindowsQuestions): Found[] // throws
/// ```
fn found_mounts(questions: &impl WindowsQuestions) -> io::Result<Vec<Found>> {
    let mut found: Vec<Found> = Vec::new();
    // `?` returns the error when the volumes cannot be listed at all.
    for volume in questions.volume_names()? {
        // A volume that left between the two questions is not mounted.
        // `let Ok(paths) = ... else` takes the success value or goes on with the next one.
        let Ok(paths) = questions.mount_paths(&volume) else {
            continue;
        };
        for path in paths {
            found.push(Found {
                path,
                kind: WindowsMountKind::LocalVolume,
                // `clone` copies the name for each of its paths.
                volume: Some(volume.clone()),
            });
        }
    }
    let letters: u32 = questions.drive_letters();
    // `0..N` counts from zero up to but not including N.
    for index in 0..DRIVE_LETTERS {
        // `1 << index` is the number with only that bit set.
        if letters & (1 << index) == 0 {
            continue;
        }
        // `b'A' + index` is the letter's byte, and `char::from` makes it a character.
        let root: OsString = OsString::from(format!("{}:\\", char::from(b'A' + index)));
        if is_listed(&found, &root) {
            continue;
        }
        let kind: WindowsMountKind = questions.kind_of_letter(&root);
        found.push(Found {
            path: root,
            kind,
            volume: None,
        });
    }
    return Ok(found);
}

/// What:
///     The drive letters in use,
///     each volume's name and the paths it is mounted at,
///     as bytes.
///     No volume is asked about itself:
///     these three questions are answered by Windows.
/// Why:
///     Comparing this with an earlier answer tells whether asking the volumes is worth it.
///
/// # Errors
///
/// When the volumes cannot be listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatIsMountedIn(questions: WindowsQuestions): Uint8Array // throws
/// ```
pub fn what_is_mounted_in(questions: &impl WindowsQuestions) -> io::Result<Vec<u8>> {
    // `to_le_bytes` gives the number's bytes; `to_vec` copies them into a growable list.
    let mut mounted: Vec<u8> = questions.drive_letters().to_le_bytes().to_vec();
    // `?` returns a failure to list at once.
    for volume in questions.volume_names()? {
        // `as_encoded_bytes` lends the name's bytes, and `push(0)` ends it.
        mounted.extend_from_slice(volume.as_encoded_bytes());
        mounted.push(0);
        // `if let Ok(..)`: a volume with no answer adds its name alone.
        if let Ok(paths) = questions.mount_paths(&volume) {
            for path in paths {
                mounted.extend_from_slice(path.as_encoded_bytes());
                mounted.push(0);
            }
        }
        mounted.push(0);
    }
    return Ok(mounted);
}

/// What:
///     Every mounted volume,
///     each asked on a thread of its own.
///     `Arc<impl WindowsQuestions>` is the shared owner of the questions.
/// Why:
///     A silent network drive delays the answer by at most `deadline`
///     and leaves the others whole.
///
/// # Errors
///
/// When the volumes of this computer cannot be listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsVolumes(questions: WindowsQuestions, deadline: number): MountedVolume[]
/// ```
pub fn windows_volumes<Questions: WindowsQuestions>(
    questions: Arc<Questions>,
    deadline: Duration,
) -> io::Result<Vec<MountedVolume>> {
    // `as_ref` borrows what the `Arc` holds.
    let mut found: Vec<Found> = found_mounts(questions.as_ref())?;
    found.retain(|mount| return mount.kind != WindowsMountKind::Network);
    let mut subjects: Vec<Subject<Questions>> = Vec::new();
    for mount in &found {
        subjects.push(Subject {
            // `Arc::clone` adds an owner without copying the questions.
            questions: Arc::clone(&questions),
            root: mount.path.clone(),
            kind: mount.kind,
        });
    }
    let answers: Vec<Option<Asked>> = answers_within(subjects, ask_about_a_mount, deadline);
    let mut volumes: Vec<MountedVolume> = Vec::new();
    // `zip` walks the two lists side by side.
    for (mount, answer) in found.into_iter().zip(answers) {
        // A path with no device behind it is not mounted, so it is left out rather than called silent.
        // `&answer` lends the value to look into it; `raw_os_error` is the system's error number.
        if let Some(Asked {
            information: Err(error),
            ..
        }) = &answer
            && error.raw_os_error() == Some(NO_SUCH_DEVICE)
        {
            continue;
        }
        let (target, information, silence) = match answer {
            Some(Asked {
                target,
                information: Ok(information),
            }) => (target, Some(information), None),
            Some(Asked {
                target,
                information: Err(error),
            }) => (target, None, Some(error.to_string())),
            None => (None, None, Some(format!("no answer within {deadline:?}"))),
        };
        let mut file_system: Option<OsString> = None;
        let mut options: Vec<OsString> = Vec::new();
        let mut read_only: Option<bool> = None;
        let mut volume_serial: Option<u32> = None;
        // `if let Some(said)` runs only when the volume answered.
        if let Some(said) = information {
            let word: &str = if said.read_only { "ro" } else { "rw" };
            options.push(OsString::from(word));
            file_system = Some(said.file_system);
            read_only = Some(said.read_only);
            volume_serial = Some(said.serial);
        }
        volumes.push(MountedVolume {
            mount_point: PathBuf::from(mount.path),
            // `or` takes the first present of the two; `unwrap_or_default` gives empty text otherwise.
            source: mount.volume.or(target).unwrap_or_default(),
            file_system,
            options,
            read_only,
            details: SystemDetails::Windows(WindowsMount {
                kind: mount.kind,
                volume_serial,
            }),
            silence,
        });
    }
    return Ok(volumes);
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "windows_volumes_tests.rs"]
mod tests;
