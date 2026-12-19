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

/// The kernel's number is spelled as GNU `stat` spells it,
/// on a disk and on filesystems that live in memory.
#[cfg(target_os = "linux")]
#[test]
fn f_fsid_is_spelled_as_stat_spells_it() {
    for path in [env!("CARGO_MANIFEST_DIR"), "/", "/proc", "/dev"].map(Path::new) {
        let printed: String = stat_output(&["--file-system", "--format=%i"], path);
        assert_eq!(
            ThisComputer.f_fsid(path).expect("statvfs answers"),
            printed,
            "{}",
            path.display()
        );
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
