//! Controls for the real answers,
//! compared with what the system's own programs print.

/// Everything in the file under test.
use super::*;

/// A program every Unix system has.
#[cfg(unix)]
const SHELL: &str = "sh";

/// What a shell script prints,
/// asked through the function under test.
#[cfg(unix)]
fn script_output(script: &str) -> io::Result<String> {
    return ThisComputer.command_output(SHELL, &[OsStr::new("-c"), OsStr::new(script)]);
}

/// What `stat` prints for a path.
#[cfg(unix)]
fn stat_output(
    options: &[&str],
    path: &Path,
) -> String {
    // `map(OsStr::new)` turns each option into the system's text form, and `collect()` makes a list that can grow.
    let mut arguments: Vec<&OsStr> = options.iter().map(OsStr::new).collect();
    arguments.push(path.as_os_str());
    return ThisComputer
        .command_output("stat", &arguments)
        .expect("stat answers")
        .trim()
        .to_string();
}

/// The output of a program comes back whole.
#[cfg(unix)]
#[test]
fn output_comes_back() {
    assert_eq!(
        script_output("printf 'a b\\n'").expect("the shell runs"),
        "a b\n"
    );
}

/// A failure names the program,
/// how it ended and what it said.
#[cfg(unix)]
#[test]
fn a_failing_program_is_named_with_its_words() {
    let message: String = script_output("echo no such volume >&2; exit 3")
        .expect_err("exit 3")
        .to_string();
    assert!(
        message.starts_with("sh ended with") && message.contains('3'),
        "{message}"
    );
    assert!(message.ends_with("no such volume"), "{message}");
}

/// A program that is not installed is named too.
#[test]
fn a_missing_program_is_named() {
    let error: io::Error = ThisComputer
        .command_output("no-such-program-here", &[])
        .expect_err("not installed");
    assert!(
        error
            .to_string()
            .starts_with("no-such-program-here did not start"),
        "{error}"
    );
}

/// The kernel's type and number are the ones GNU `stat` prints,
/// on a disk and on filesystems that live in memory.
#[cfg(target_os = "linux")]
#[test]
fn the_kernel_answers_as_stat_does() {
    for path in [env!("CARGO_MANIFEST_DIR"), "/", "/proc", "/dev"].map(Path::new) {
        // `%T` is the name `stat` keeps for each type, so the test does not lean on the constant it checks.
        let printed: String = stat_output(&["--file-system", "--format=%i %T"], path);
        // `split_once` cuts the text at the first space into a pair, or gives `None` without one.
        let (number, name): (&str, &str) = printed.split_once(' ').expect("a number and a type");
        let kernel: KernelFilesystem = ThisComputer
            .kernel_filesystem(path)
            .expect("the kernel answers");
        assert_eq!(kernel.f_fsid, number, "{}", path.display());
        assert_eq!(kernel.is_zfs, name == "zfs", "{}", path.display());
    }
}

/// The device number is the one `stat` prints,
/// also for `/dev`,
/// whose number is negative on macOS.
#[cfg(unix)]
#[test]
fn the_device_number_is_the_one_stat_prints() {
    let options: &[&str] = if cfg!(target_os = "linux") {
        &["--format=%d"]
    } else {
        &["-f", "%d"]
    };
    for path in [env!("CARGO_MANIFEST_DIR"), "/", "/dev"].map(Path::new) {
        let printed: String = stat_output(options, path);
        assert_eq!(
            ThisComputer.device_number(path).expect("stat answers"),
            printed,
            "{}",
            path.display()
        );
    }
}

/// The serial of a drive is the one WMI prints for it,
/// which is what this package asked PowerShell for before it read the serial itself.
#[cfg(windows)]
#[test]
fn the_volume_serial_is_the_one_wmi_prints() {
    let folder: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let drive: String = crate::reading_command_output::windows_drive(&folder.to_string_lossy())
        .expect("the package is on a drive");
    let query: String = format!(
        "(Get-CimInstance Win32_LogicalDisk -Filter \"DeviceID='{drive}'\").VolumeSerialNumber"
    );
    // `map(OsStr::new)` turns each word into the system's text form.
    let printed: String = ThisComputer
        .command_output(
            "powershell.exe",
            &[
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                &query,
            ]
            .map(OsStr::new),
        )
        .expect("PowerShell answers");
    assert_eq!(
        ThisComputer.volume_serial(folder).expect("the serial"),
        printed.trim().to_lowercase()
    );
}

/// A file another program holds open for itself still names its volume,
/// because the path is opened with no rights to its contents.
#[cfg(windows)]
#[test]
fn a_file_held_open_elsewhere_names_its_volume() {
    // A folder of this package's own build output; `env!` is read while the program is built.
    let folder: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&folder).expect("a folder to write in");
    let path: PathBuf = folder.join(format!("fs-id-held-{}", std::process::id()));
    // `share_mode(0)` lets no other open of the file read or write it while `held` lives.
    let held: std::fs::File = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .share_mode(0)
        .open(&path)
        .expect("a new file in the temporary folder");
    let serial: io::Result<String> = ThisComputer.volume_serial(&path);
    // `drop` closes the file before it is removed.
    drop(held);
    std::fs::remove_file(&path).expect("the file goes again");
    assert_eq!(
        serial.expect("the serial of a held file"),
        ThisComputer
            .volume_serial(&folder)
            .expect("the serial of its folder")
    );
}

/// A resolved path starts with its root or its drive,
/// which on Windows means that the prefix is gone.
#[test]
fn a_resolved_path_starts_with_its_root() {
    let canonical: PathBuf = ThisComputer
        .canonical_path(Path::new("."))
        .expect("the current folder exists");
    assert!(canonical.is_absolute());
    assert!(
        !canonical.to_string_lossy().starts_with(r"\\?\"),
        "{}",
        canonical.display()
    );
}
