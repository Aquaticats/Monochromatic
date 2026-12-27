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
///     `Arc` is a shared owner across threads,
///     `Mutex` guards a value,
///     `Condvar` is the bell a waiting thread is woken by,
///     and `mpsc` carries what a stand-in answered.
/// Why:
///     The function takes the questions that way,
///     and the test waits for answers
///     while the silent drive is still held closed.
use std::sync::{
    Arc,
    Condvar,
    Mutex,
    mpsc,
    atomic::{
        AtomicUsize,
        Ordering,
    },
};
/// What:
///     `Duration`:
///     a length of time.
/// Why:
///     The deadline handed to the call and the hang limit of the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `performance.now()`.
/// ```
use std::time::Duration;

/// The one hang limit of this package.
#[path = "time_limits_for_tests.rs"]
mod time_limits_for_tests;
use self::time_limits_for_tests::A_HANG;

/// The two captures.
const MOUNTVOL: &str = include_str!("captured/windows-mountvol.txt");
const GET_VOLUME: &str = include_str!("captured/windows-get-volume.txt");

/// The deadline of the calls here.
const DEADLINE: Duration = Duration::from_millis(300);

/// A gate a stand-in waits at until the test opens it.
struct Gate {
    /// Whether it may go on.
    open: Mutex<bool>,
    /// Bell rung when it opens.
    bell: Condvar,
}

/// Holding a gate closed and opening it.
impl Gate {
    /// A closed gate.
    fn new() -> Arc<Gate> {
        return Arc::new(Gate {
            open: Mutex::new(false),
            bell: Condvar::new(),
        });
    }

    /// Wait until the test opens the gate.
    fn wait(&self) {
        let mut open = self.open.lock().expect("gate");
        while !*open {
            open = self.bell.wait(open).expect("gate");
        }
    }

    /// Whether the gate is open now.
    fn is_open(&self) -> bool {
        return *self.open.lock().expect("gate");
    }

    /// Let the stand-in go on.
    fn open(&self) {
        *self.open.lock().expect("gate") = true;
        self.bell.notify_all();
    }
}

/// A laptop that answers from the captures and has one network drive `Z:`
/// that either never answers or waits at a gate.
struct Laptop {
    /// The gate `Z:` waits at,
    /// when this laptop holds it.
    z_gate: Option<Arc<Gate>>,
    /// How many questions about `Z:` reached the stand-in.
    z_entered: Arc<AtomicUsize>,
    /// Where the answers of the other volumes are sent,
    /// when the test waits for them.
    answered: Option<Arc<Mutex<mpsc::Sender<OsString>>>>,
    /// Whether only the silent network drive `Z:` is listed.
    only_z: bool,
}

/// Building a laptop.
impl Laptop {
    /// A laptop with `Z:` silent and every volume listed.
    fn new() -> Laptop {
        return Laptop {
            z_gate: None,
            z_entered: Arc::new(AtomicUsize::new(0)),
            answered: None,
            only_z: false,
        };
    }

    /// A laptop with only the silent drive `Z:`.
    fn only_z() -> Laptop {
        return Laptop {
            only_z: true,
            ..Laptop::new()
        };
    }

    /// Tell the test,
    /// when one waits,
    /// that the volume at `root` answered.
    fn answer(&self, root: &OsString) {
        if let Some(answered) = &self.answered {
            let _ignored = answered.lock().expect("answered").send(root.clone());
        }
    }
}

impl WindowsQuestions for Laptop {
    /// `C`,
    /// `P` and `Z`,
    /// one bit each,
    /// or `Z` alone on the laptop that lists only it.
    fn drive_letters(&self) -> u32 {
        let letters: &[char] = if self.only_z {
            &['Z']
        } else {
            &['C', 'G', 'P', 'Z']
        };
        return letters
            .iter()
            // `fold` is `reduce`; the letter's distance from `A` is its bit.
            .fold(0, |bits, &letter| {
                return bits | 1 << (u32::from(letter) - u32::from('A'));
            });
    }

    /// The lines of `mountvol` that name a volume,
    /// or none on the laptop that lists only `Z:`.
    fn volume_names(&self) -> io::Result<Vec<OsString>> {
        if self.only_z {
            return Ok(Vec::new());
        }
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
            self.z_entered.fetch_add(1, Ordering::AcqRel);
            if let Some(gate) = &self.z_gate {
                gate.wait();
                return Ok(VolumeInformation {
                    file_system: OsString::from("NTFS"),
                    serial: 0x7a7a_7a7a,
                    read_only: false,
                });
            }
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
        let information = VolumeInformation {
            file_system: OsString::from(file_system),
            serial: 0xae19_26e4,
            read_only: false,
        };
        self.answer(root);
        return Ok(information);
    }
}

#[test]
fn a_silent_network_drive_does_not_hold_the_others() {
    let gate: Arc<Gate> = Gate::new();
    let z_entered = Arc::new(AtomicUsize::new(0));
    let (answered_out, answered) = mpsc::channel::<OsString>();
    let laptop = Laptop {
        z_gate: Some(Arc::clone(&gate)),
        z_entered: Arc::clone(&z_entered),
        answered: Some(Arc::new(Mutex::new(answered_out))),
        only_z: false,
    };
    let questions = Arc::new(laptop);
    let asking = {
        let questions = Arc::clone(&questions);
        std::thread::spawn(move || return windows_volumes(questions, A_HANG))
    };
    // Wait until the two volumes that answer have answered while `Z:` is still closed.
    let mut roots: Vec<OsString> = Vec::new();
    while roots.len() < 2 {
        roots.push(
            answered
                .recv_timeout(A_HANG)
                .expect("the other volumes answer while Z: is closed"),
        );
    }
    let end = std::time::Instant::now() + A_HANG;
    while z_entered.load(Ordering::Acquire) == 0 {
        assert!(
            std::time::Instant::now() < end,
            "the silent drive was asked"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(
        z_entered.load(Ordering::Acquire),
        1,
        "the silent drive was asked once"
    );
    assert!(
        !gate.is_open(),
        "Z: is still closed when the other volumes answered"
    );
    gate.open();
    let volumes: Vec<MountedVolume> = asking
        .join()
        .expect("the asking thread ends")
        .expect("the list is read");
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
    // `Z:` answered only after the open above; its answer is whole.
    assert_eq!(volumes[2].file_system.as_deref(), Some("NTFS".as_ref()));
    assert_eq!(volumes[2].read_only, Some(false));
    assert_eq!(volumes[2].silence, None);
    assert_eq!(
        volumes[2].details,
        SystemDetails::Windows(WindowsMount {
            kind: WindowsMountKind::Network,
            volume_serial: Some(0x7a7a_7a7a),
        })
    );
}

#[test]
fn a_silent_network_drive_is_given_up_at_the_deadline() {
    let questions = Arc::new(Laptop::only_z());
    let (volumes_out, volumes_rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ignored = volumes_out.send(windows_volumes(questions, DEADLINE));
    });
    let volumes: Vec<MountedVolume> = volumes_rx
        .recv_timeout(A_HANG)
        .expect("the deadline ends the wait for the silent drive")
        .expect("the list is read");
    let points: Vec<&Path> = volumes
        .iter()
        .map(|volume| return volume.mount_point.as_path())
        .collect();
    assert_eq!(points, [Path::new("Z:\\")]);
    assert_eq!(volumes[0].file_system, None);
    assert_eq!(volumes[0].read_only, None);
    assert_eq!(
        volumes[0].silence.as_deref(),
        Some("no answer within 300ms")
    );
    assert_eq!(
        volumes[0].details,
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
    let laptop = Laptop::new();
    let once: Vec<u8> = what_is_mounted_in(&laptop).expect("the laptop lists");
    assert_eq!(
        what_is_mounted_in(&laptop).expect("the laptop lists"),
        once,
        "nothing changed"
    );
    assert!(!once.is_empty(), "letters and names");
}
