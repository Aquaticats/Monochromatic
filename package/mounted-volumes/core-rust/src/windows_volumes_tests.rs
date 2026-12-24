//! What:
//!     The controls of `windows_volumes.rs`,
//!     on answers copied from what `mountvol` and `Get-Volume` printed on a Windows laptop,
//!     with its volume numbers replaced.
//! Why:
//!     The calls exist only on Windows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('windowsVolumes', () => { ... });
//! ```

/// The code under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type VolumeInformation, type WindowsQuestions, windowsVolumes } from './windows_volumes.ts';
/// ```
use super::{
    VolumeInformation,
    WindowsQuestions,
    what_is_mounted_in,
    windows_volumes,
};
/// The records.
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
/// What:
///     `OsString` is owned operating-system text.
/// Why:
///     The trait speaks it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string.
/// ```
use std::ffi::OsString;
/// What:
///     `io` holds the file errors.
/// Why:
///     The trait's questions can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
use std::io;
/// What:
///     `Path` is a borrowed path.
/// Why:
///     Mount points are compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string.
/// ```
use std::path::Path;
/// What:
///     `Arc` is a shared owner across threads.
/// Why:
///     The function takes the questions that way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A reference.
/// ```
use std::sync::Arc;
/// What:
///     `Duration` and `Instant`:
///     a length of time and a point in time.
/// Why:
///     The test measures the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `performance.now()`.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// The two captures.
const MOUNTVOL: &str = include_str!("captured/windows-mountvol.txt");
const GET_VOLUME: &str = include_str!("captured/windows-get-volume.txt");

/// The deadline of the calls here.
const DEADLINE: Duration = Duration::from_millis(300);

/// A laptop that answers from the captures and has one network drive `Z:` that never answers.
struct Laptop;

impl WindowsQuestions for Laptop {
    /// `C`,
    /// `P` and `Z`,
    /// one bit each.
    fn drive_letters(&self) -> u32 {
        return ['C', 'G', 'P', 'Z']
            .iter()
            // `fold` is `reduce`; the letter's distance from `A` is its bit.
            .fold(0, |bits, &letter| {
                return bits | 1 << (u32::from(letter) - u32::from('A'));
            });
    }

    /// The lines of `mountvol` that name a volume.
    fn volume_names(&self) -> io::Result<Vec<OsString>> {
        return Ok(MOUNTVOL
            .lines()
            .map(str::trim)
            .filter(|line| return line.starts_with("\\\\?\\Volume"))
            .map(OsString::from)
            .collect());
    }

    /// The line after the volume's name,
    /// unless it says there is none.
    fn mount_paths(
        &self,
        volume: &OsString,
    ) -> io::Result<Vec<OsString>> {
        return Ok(MOUNTVOL
            .lines()
            .map(str::trim)
            .skip_while(|line| return volume != line)
            .skip(1)
            .take_while(|line| return !line.is_empty() && !line.starts_with('*'))
            .map(OsString::from)
            .collect());
    }

    fn kind_of_letter(
        &self,
        _root: &OsString,
    ) -> WindowsMountKind {
        return WindowsMountKind::Network;
    }

    fn letter_target(
        &self,
        _root: &OsString,
    ) -> io::Result<OsString> {
        return Ok(OsString::from("\\\\server\\music"));
    }

    /// The file system of the block of `Get-Volume` with this drive letter.
    fn volume_information(
        &self,
        root: &OsString,
    ) -> io::Result<VolumeInformation> {
        if root == "Z:\\" {
            // The stand-in for a silent server: this thread waits and never answers.
            loop {
                std::thread::park();
            }
        }
        if root == "G:\\" {
            // A disk taken away a moment ago: its letter is still there, its device is not.
            return Err(io::Error::from_raw_os_error(433));
        }
        let letter: String = root.to_string_lossy().chars().take(1).collect();
        let file_system: &str = GET_VOLUME
            .split("\n\n")
            .find(|block| return block.contains(&format!("DriveLetter : {letter}\n")))
            .and_then(|block| {
                return block
                    .lines()
                    .find_map(|line| return line.strip_prefix("FileSystem  : "));
            })
            .ok_or_else(|| return io::Error::from(io::ErrorKind::NotFound))?;
        return Ok(VolumeInformation {
            file_system: OsString::from(file_system),
            serial: 0xae19_26e4,
            read_only: false,
        });
    }
}

#[test]
fn a_silent_network_drive_does_not_hold_the_others() {
    let started: Instant = Instant::now();
    let volumes: Vec<MountedVolume> =
        windows_volumes(Arc::new(Laptop), DEADLINE).expect("the list is read");
    // Ten deadlines leave room for a loaded computer and still tell "ended" from "hung".
    assert!(started.elapsed() < DEADLINE * 10);
    let points: Vec<&Path> = volumes
        .iter()
        .map(|volume| return volume.mount_point.as_path())
        .collect();
    // Volumes without a mount path are not mounted, and `G:` has no device behind it.
    assert_eq!(
        points,
        [Path::new("C:\\"), Path::new("P:\\"), Path::new("Z:\\")]
    );
    assert_eq!(volumes[0].file_system.as_deref(), Some("NTFS".as_ref()));
    assert_eq!(
        volumes[0].source,
        "\\\\?\\Volume{7d6bd7c3-0000-0000-0000-000000000003}\\"
    );
    assert_eq!(volumes[0].read_only, Some(false));
    assert_eq!(volumes[0].silence, None);
    assert_eq!(volumes[1].file_system.as_deref(), Some("exFAT".as_ref()));
    assert_eq!(volumes[2].file_system, None);
    assert_eq!(volumes[2].read_only, None);
    assert_eq!(
        volumes[2].silence.as_deref(),
        Some("no answer within 300ms")
    );
    assert_eq!(
        volumes[2].details,
        SystemDetails::Windows(WindowsMount {
            kind: WindowsMountKind::Network,
            volume_serial: None,
        })
    );
}

/// `Z:` of this laptop never answers a question about itself,
/// so a listing that asked any volume would never return.
#[test]
fn what_is_mounted_is_told_without_asking_a_volume() {
    let once: Vec<u8> = what_is_mounted_in(&Laptop).expect("the laptop lists");
    assert_eq!(
        what_is_mounted_in(&Laptop).expect("the laptop lists"),
        once,
        "nothing changed"
    );
    assert!(!once.is_empty(), "letters and names");
}
