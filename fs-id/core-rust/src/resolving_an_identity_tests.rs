//! Controls for the order of the questions,
//! ported from `resolve-fs-id.unit.test.ts` of the TypeScript package.
//! All three operating systems are played on whichever one runs the tests.

/// Everything in the file under test.
use super::*;
/// A cell whose content can change behind a shared borrow,
/// which is all the trait's `&self` gives a fixture.
use std::cell::RefCell;
/// A queue,
/// for answers given in order.
use std::collections::VecDeque;
/// File errors,
/// for the answers that fail.
use std::io;

/// A computer that answers from lists and remembers the commands it was asked to run.
struct PlayedComputer {
    /// The operating system to play.
    operating_system: &'static str,
    /// What each command prints,
    /// or the words it fails with.
    outputs: RefCell<VecDeque<Result<&'static str, &'static str>>>,
    /// The `f_fsid` of every path.
    f_fsid: Result<&'static str, &'static str>,
    /// Whether the kernel names every path's filesystem ZFS.
    is_zfs: bool,
    /// The Windows volume serial of every path.
    volume_serial: Result<&'static str, &'static str>,
    /// The device number of every path.
    device_number: Result<&'static str, &'static str>,
    /// Each command with its arguments,
    /// joined by spaces.
    commands: RefCell<Vec<String>>,
}

/// Building a played computer.
impl PlayedComputer {
    /// A computer whose commands give `outputs` in order and whose numbers cannot be read.
    fn new(
        operating_system: &'static str,
        outputs: &[Result<&'static str, &'static str>],
    ) -> PlayedComputer {
        return PlayedComputer {
            operating_system,
            // `iter()` walks the list, `copied()` copies each answer and `collect()` puts them into the queue.
            outputs: RefCell::new(outputs.iter().copied().collect()),
            f_fsid: Err("f_fsid failed"),
            is_zfs: false,
            volume_serial: Err("no serial"),
            device_number: Err("stat failed"),
            commands: RefCell::new(Vec::new()),
        };
    }

    /// The resolution of a path with the default choices.
    fn resolve(
        &self,
        path: &str,
    ) -> Result<FsIdResolution, FsIdError> {
        return resolve_on(self, Path::new(path), ResolveOptions::default());
    }
}

/// An owned answer from a listed one.
fn answer(listed: Result<&'static str, &'static str>) -> io::Result<String> {
    // `map` changes a success and `map_err` a failure; each leaves the other side alone.
    return listed.map(String::from).map_err(io::Error::other);
}

/// The answers from the lists.
impl Computer for PlayedComputer {
    /// The played system.
    fn operating_system(&self) -> &'static str {
        return self.operating_system;
    }

    /// `/alias` is a link to `/repo`;
    /// every other path is its own answer.
    fn canonical_path(
        &self,
        path: &Path,
    ) -> io::Result<PathBuf> {
        if path == Path::new("/missing") {
            return Err(io::Error::from(io::ErrorKind::NotFound));
        }
        if path == Path::new("/alias") {
            return Ok(PathBuf::from("/repo"));
        }
        return Ok(path.to_path_buf());
    }

    /// The next listed output.
    fn command_output(
        &self,
        program: &str,
        arguments: &[&OsStr],
    ) -> io::Result<String> {
        // `vec![...]` is a growable list, and `mut` lets it change. `|argument| { ... }` is an arrow function.
        let mut words: Vec<String> = vec![program.to_string()];
        words.extend(arguments.iter().map(|argument: &&OsStr| {
            return argument.to_string_lossy().into_owned();
        }));
        // `borrow_mut()` opens the cell for writing until the end of the line.
        self.commands.borrow_mut().push(words.join(" "));
        return answer(
            self.outputs
                .borrow_mut()
                .pop_front()
                .expect("no more commands than listed"),
        );
    }

    /// The listed type and number.
    fn kernel_filesystem(
        &self,
        _path: &Path,
    ) -> io::Result<KernelFilesystem> {
        return Ok(KernelFilesystem {
            is_zfs: self.is_zfs,
            f_fsid: answer(self.f_fsid)?,
        });
    }

    /// The listed number.
    fn device_number(
        &self,
        _path: &Path,
    ) -> io::Result<String> {
        return answer(self.device_number);
    }

    /// The listed serial.
    fn volume_serial(
        &self,
        _path: &Path,
    ) -> io::Result<String> {
        return answer(self.volume_serial);
    }
}

/// Linux asks `findmnt` once,
/// about the resolved path.
// `#[test]` hands the function to the test runner, and a failing `assert!` or `expect` fails it.
#[test]
fn linux_takes_the_uuid_of_findmnt() {
    let computer: PlayedComputer = PlayedComputer::new("linux", &[Ok("ABCD-1234\n")]);
    let resolution: FsIdResolution = computer.resolve("/alias").expect("a UUID");
    assert_eq!(resolution.value.as_str(), "fs-uuid_abcd-1234");
    assert!(resolution.is_stable());
    assert_eq!(resolution.reason, None);
    // `borrow()` opens the cell for reading, and `*` reaches the list inside.
    assert_eq!(
        *computer.commands.borrow(),
        ["findmnt --target /repo --output=UUID --noheadings"]
    );
}

/// A filesystem without a UUID,
/// two UUIDs and a missing `findmnt` all lead to `f_fsid`,
/// and the reason says what happened.
#[test]
fn linux_falls_back_to_f_fsid() {
    for output in [
        Ok("\n"),
        Ok("-\n"),
        Ok("A\nB\n"),
        Err("findmnt did not start"),
    ] {
        let mut computer: PlayedComputer = PlayedComputer::new("linux", &[output]);
        computer.f_fsid = Ok("a281dfd5d0534daf");
        let resolution: FsIdResolution = computer.resolve("/repo").expect("an f_fsid");
        assert_eq!(resolution.value.as_str(), "f-fsid_a281dfd5d0534daf");
        assert!(!resolution.is_stable());
        assert!(resolution.reason.is_some_and(|reason: String| {
            return reason.starts_with("no fs-uuid: ");
        }));
    }
}

/// An empty line from `findmnt` is named in the reason,
/// rather than shown as the quoted empty text.
#[test]
fn linux_says_when_findmnt_prints_no_uuid() {
    for output in [Ok(""), Ok("\n"), Ok("  \n")] {
        let mut computer: PlayedComputer = PlayedComputer::new("linux", &[output]);
        computer.f_fsid = Ok("a281dfd5d0534daf");
        let resolution: FsIdResolution = computer.resolve("/repo").expect("an f_fsid");
        assert_eq!(
            resolution.reason.as_deref(),
            Some("no fs-uuid: findmnt printed no UUID for this filesystem")
        );
    }
}

/// ZFS stores the number on the dataset,
/// so it is stable and nothing is started for it.
#[test]
fn linux_takes_the_number_zfs_stores() {
    let mut computer: PlayedComputer = PlayedComputer::new("linux", &[]);
    computer.is_zfs = true;
    computer.f_fsid = Ok("9979e8b900c1ddb3");
    let resolution: FsIdResolution = computer.resolve("/repo").expect("a dataset number");
    assert_eq!(resolution.value.as_str(), "zfs-fsid_9979e8b900c1ddb3");
    assert!(resolution.is_stable());
    assert_eq!(resolution.reason, None);
    assert!(computer.commands.borrow().is_empty());
}

/// ZFS without a usable number goes on to `findmnt` and the runtime number,
/// as any other filesystem does.
#[test]
fn linux_zfs_without_a_number_goes_on() {
    let mut unreadable: PlayedComputer = PlayedComputer::new("linux", &[Ok("ABCD\n")]);
    unreadable.is_zfs = true;
    assert_eq!(
        unreadable.resolve("/repo").expect("a UUID").value.as_str(),
        "fs-uuid_abcd"
    );
    let mut zero: PlayedComputer = PlayedComputer::new("linux", &[Ok("\n")]);
    zero.is_zfs = true;
    zero.f_fsid = Ok("0");
    zero.device_number = Ok("71");
    let resolution: FsIdResolution = zero.resolve("/repo").expect("a device number");
    assert_eq!(resolution.value.as_str(), "device-number_71");
    assert!(!resolution.is_stable());
}

/// Every FUSE mount has the `f_fsid` zero,
/// so the device number tells them apart.
#[test]
fn linux_does_not_take_zero_for_an_identity() {
    let mut computer: PlayedComputer = PlayedComputer::new("linux", &[Ok("\n")]);
    computer.f_fsid = Ok("0");
    computer.device_number = Ok("71");
    let resolution: FsIdResolution = computer.resolve("/mnt/cloud").expect("a device number");
    assert_eq!(resolution.value.as_str(), "device-number_71");
    assert!(!resolution.is_stable());
}

/// macOS asks `df` for the device and `diskutil` for its UUID.
#[test]
fn macos_takes_the_volume_uuid_of_the_mounted_device() {
    let computer: PlayedComputer = PlayedComputer::new(
        "macos",
        &[
            Ok(
                "Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/disk3s5 1 1 0 100% /repo\n",
            ),
            Ok("<key>VolumeUUID</key><string>ABCD-1234</string>"),
        ],
    );
    let resolution: FsIdResolution = computer.resolve("/repo").expect("a Volume UUID");
    assert_eq!(resolution.value.as_str(), "volume-uuid_abcd-1234");
    assert!(resolution.is_stable());
    assert_eq!(
        *computer.commands.borrow(),
        ["df -P /repo", "diskutil info -plist /dev/disk3s5"]
    );
}

/// macOS falls back to the device number when either program gives nothing usable.
#[test]
fn macos_falls_back_to_the_device_number() {
    let outputs: [&[Result<&str, &str>]; 3] = [
        &[Err("df failed")],
        &[Ok("map auto_home 0 0 0 100% /home\n")],
        &[Ok("/dev/disk3s5 1 1 0 100% /\n"), Ok("<plist></plist>")],
    ];
    for listed in outputs {
        let mut computer: PlayedComputer = PlayedComputer::new("macos", listed);
        computer.device_number = Ok("2049");
        let resolution: FsIdResolution = computer.resolve("/repo").expect("a device number");
        assert_eq!(resolution.value.as_str(), "device-number_2049");
        assert!(!resolution.is_stable());
    }
}

/// Windows reads the serial of the volume that holds the path itself,
/// also for a volume mounted in a folder of another drive,
/// and starts no program for it.
#[test]
fn windows_takes_the_volume_serial_of_the_path() {
    for path in [r"c:\repo' & calc", r"C:\mnt\volume\repo"] {
        let mut computer: PlayedComputer = PlayedComputer::new("windows", &[]);
        computer.volume_serial = Ok("2a794519");
        let resolution: FsIdResolution = computer.resolve(path).expect("a serial");
        assert_eq!(resolution.value.as_str(), "volume-serial_2a794519");
        assert!(resolution.is_stable());
        assert!(computer.commands.borrow().is_empty());
    }
}

/// A serial of zero names no volume,
/// so it is not taken for an identity.
#[test]
fn windows_does_not_take_a_zero_serial() {
    let mut computer: PlayedComputer = PlayedComputer::new("windows", &[]);
    computer.volume_serial = Ok("00000000");
    computer.device_number = Ok("0");
    let message: String = computer
        .resolve(r"C:\repo")
        .expect_err("no usable serial")
        .to_string();
    assert!(message.contains("the volume serial is zero"), "{message}");
}

/// A network share has no drive,
/// so nothing is started for it and the device number answers.
#[test]
fn windows_falls_back_to_the_device_number() {
    let mut computer: PlayedComputer = PlayedComputer::new("windows", &[]);
    computer.device_number = Ok("439041101");
    let resolution: FsIdResolution = computer
        .resolve(r"\\server\share")
        .expect("a device number");
    assert_eq!(resolution.value.as_str(), "device-number_439041101");
    assert!(computer.commands.borrow().is_empty());
}

/// With nothing usable left,
/// the error names the path and both failures.
#[test]
fn a_total_failure_names_both_attempts() {
    for operating_system in ["linux", "macos", "windows"] {
        let mut computer: PlayedComputer =
            PlayedComputer::new(operating_system, &[Err("the program failed")]);
        computer.f_fsid = Ok("0");
        computer.device_number = Ok("0");
        computer.volume_serial = Err("the program failed");
        let message: String = computer
            .resolve(r"C:\repo")
            .expect_err("nothing usable")
            .to_string();
        assert!(message.contains(r"C:\repo"), "{message}");
        assert!(message.contains("the program failed"), "{message}");
        assert!(message.contains("the device number is zero"), "{message}");
    }
}

/// An unknown system is refused before anything is started.
#[test]
fn an_unknown_system_starts_nothing() {
    let computer: PlayedComputer = PlayedComputer::new("freebsd", &[]);
    let error: FsIdError = computer.resolve("/repo").expect_err("no mechanism");
    assert!(
        matches!(error, FsIdError::UnsupportedOperatingSystem("freebsd")),
        "{error}"
    );
    assert!(computer.commands.borrow().is_empty());
}

/// A path that cannot be resolved is an error of its own,
/// with the system's error behind it.
#[test]
fn a_missing_path_is_its_own_error() {
    let computer: PlayedComputer = PlayedComputer::new("linux", &[]);
    let error: FsIdError = computer.resolve("/missing").expect_err("no such path");
    assert!(
        error
            .to_string()
            .starts_with("cannot read the path /missing: "),
        "{error}"
    );
    assert!(std::error::Error::source(&error).is_some());
}

/// A path that names an open file is asked about without canonicalizing it.
#[test]
fn a_preserved_path_is_not_canonicalized() {
    let computer: PlayedComputer = PlayedComputer::new("linux", &[Ok("ABCD\n")]);
    // `..` takes the fields not named here from another value, like `{ ...defaults, preserveTargetPath: true }`.
    let options: ResolveOptions = ResolveOptions {
        preserve_target_path: true,
        ..ResolveOptions::default()
    };
    resolve_on(&computer, Path::new("/alias"), options).expect("a UUID");
    // `std::path::absolute` is the same platform call the library makes:
    // it keeps `/alias` where that is already absolute and adds the current drive on Windows.
    let absolute: PathBuf =
        std::path::absolute(Path::new("/alias")).expect("the current folder is readable");
    assert_eq!(
        *computer.commands.borrow(),
        [format!(
            "findmnt --target {} --output=UUID --noheadings",
            absolute.display()
        )]
    );
}

/// A relative path is made absolute without resolving links when canonicalizing is skipped.
#[test]
fn a_preserved_relative_path_is_made_absolute() {
    let computer: PlayedComputer = PlayedComputer::new("linux", &[Ok("ABCD\n")]);
    let options: ResolveOptions = ResolveOptions {
        preserve_target_path: true,
        ..ResolveOptions::default()
    };
    resolve_on(&computer, Path::new("relative"), options).expect("a UUID");
    // `std::path::absolute` is the same platform call the library makes, so the expected target is runnable here.
    let absolute: PathBuf =
        std::path::absolute(Path::new("relative")).expect("the current folder is readable");
    assert_eq!(
        *computer.commands.borrow(),
        [format!(
            "findmnt --target {} --output=UUID --noheadings",
            absolute.display()
        )]
    );
}

/// A volume swapped at the same path gets its own identity,
/// and a failure does not stick.
#[test]
fn every_call_asks_again() {
    let computer: PlayedComputer =
        PlayedComputer::new("linux", &[Ok("A\n"), Err("busy"), Ok("B\n")]);
    assert_eq!(
        computer
            .resolve("/mnt")
            .expect("the first volume")
            .value
            .as_str(),
        "fs-uuid_a"
    );
    assert!(computer.resolve("/mnt").is_err());
    assert_eq!(
        computer
            .resolve("/mnt")
            .expect("the second volume")
            .value
            .as_str(),
        "fs-uuid_b"
    );
}

/// The real computer names the folder of this package,
/// the same way on every call.
#[test]
fn this_computer_names_the_folder_of_this_package() {
    let folder: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let resolution: FsIdResolution = resolve_fs_id(folder).expect("an identity");
    assert_eq!(
        resolution.value.as_str().parse::<FsId>().as_ref(),
        Ok(&resolution.value)
    );
    assert_eq!(resolution.is_stable(), resolution.reason.is_none());
    assert_eq!(
        resolve_fs_id(folder).expect("the same identity"),
        resolution
    );
    assert!(resolve_fs_id(&folder.join("no-such-entry")).is_err());
}
