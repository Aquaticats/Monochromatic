//! Controls of the detached start:
//! the process leaves the command's session and terminal,
//! its output goes to the file it was given,
//! and the middle process reports its number.

use super::*;

/// A folder of this control's own under the test fixtures.
fn folder(name: &str) -> PathBuf {
    let root: PathBuf = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_support_shared_by_both_test_targets::fixture_root()
        .join(format!("detached-{name}"));
    std::fs::create_dir_all(&root).expect("fixture folder");
    return root;
}

/// The field of `/proc/<pid>/stat` that names a process's session (field 6,
/// index 3 after the command name).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sessionOf(pid) // Number(stat.slice(stat.lastIndexOf(')') + 2).split(' ')[3])
/// ```
fn session_of(pid: i32) -> Option<u32> {
    let stat: String = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let after: &str = stat.get(stat.rfind(')')? + 2..)?;
    return after.split(' ').nth(3)?.parse().ok();
}

/// The field of `/proc/<pid>/stat` that names a process's process group (field 5,
/// index 2).
fn group_of(pid: i32) -> Option<u32> {
    let stat: String = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let after: &str = stat.get(stat.rfind(')')? + 2..)?;
    return after.split(' ').nth(2)?.parse().ok();
}

/// What:
///  The started process is in a session and a process group of its own,
///  and its output is in the file it was given.
/// Why:
///  A command's terminal,
///  its shell and the signal that ends them must not end the service;
///  the program is the one the control names and its own sleep keeps it there while the control reads.
#[test]
fn the_started_process_leaves_the_commands_session_and_writes_to_its_file() {
    let root: PathBuf = folder("detach");
    let log: PathBuf = root.join("out.log");
    let started: Option<i32> = spawn(&Detached {
        program: PathBuf::from("/usr/bin/env"),
        arguments: vec![
            OsStr::new("sh").to_os_string(),
            OsStr::new("-c").to_os_string(),
            OsStr::new("echo from-the-service; sleep 1").to_os_string(),
        ],
        log: log.clone(),
    })
    .expect("the start happens");
    let pid: i32 = started.expect("the middle process names the server");
    assert_eq!(
        session_of(pid),
        Some(u32::try_from(pid).expect("a process number")),
        "the server leads its own session"
    );
    assert_eq!(
        group_of(pid),
        Some(u32::try_from(pid).expect("a process number")),
        "and its own process group"
    );
    assert_ne!(
        session_of(pid),
        session_of(i32::try_from(std::process::id()).expect("a process number")),
        "the session of the control that started it is not the server's"
    );
    std::thread::sleep(std::time::Duration::from_millis(200));
    let written: String = std::fs::read_to_string(log.as_path()).expect("the output file is there");
    assert!(
        written.contains("from-the-service"),
        "the server's output is in its file: {written}"
    );
}

/// What:
///  A program that is not there costs a start that ends,
///  never a hang,
///  and leaves the file it was given.
/// Why:
///   The one failure left is a service that does not come up,
///  and its record is that file.
#[test]
fn a_program_that_is_not_there_ends_the_start_and_leaves_its_file() {
    let root: PathBuf = folder("missing");
    let log: PathBuf = root.join("out.log");
    let started: Option<i32> = spawn(&Detached {
        program: root.join("no-such-program"),
        arguments: Vec::new(),
        log: log.clone(),
    })
    .expect("the start happens");
    assert!(
        started.is_some(),
        "the middle process names the child it started"
    );
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert!(log.exists(), "the file the output was to go to is there");
}

/// What:
///  A log that is not a plain file is refused,
///  and nothing is started into it.
/// Why:
///  A named pipe at the log's name held every commit for ever:
///  the append waited for a reader that never came,
///  so the type is read before anything is opened or started.
#[test]
fn a_log_that_is_not_a_plain_file_is_refused() {
    let root: PathBuf = folder("pipe");
    let log: PathBuf = root.join("out.log");
    let made: std::io::Result<()> =
        std::os::unix::net::UnixListener::bind(log.as_path()).map(|_socket| ());
    made.expect("a socket file where the log goes");
    let refused: std::io::Error = spawn(&Detached {
        program: PathBuf::from("/bin/true"),
        arguments: Vec::new(),
        log: log.clone(),
    })
    .expect_err("a socket file is no log");
    assert!(
        refused.to_string().contains("is not a regular file"),
        "{refused}"
    );
}
