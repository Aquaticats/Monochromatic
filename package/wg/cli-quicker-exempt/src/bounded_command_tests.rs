//! Verifies that a bounded command captures what it printed,
//! runs with a cleared environment and a fixed search path,
//! and is ended when it runs past its limit.

/// The command under test.
use crate::bounded_command::{
    SECURE_PATH,
    run_bounded,
};
/// Arguments that need not be text.
use std::ffi::OsString;
/// Building an argument from bytes.
use std::os::unix::ffi::OsStringExt;
/// The time limit.
use std::time::{
    Duration,
    Instant,
};

/// Builds arguments from words.
fn words(items: &[&str]) -> Vec<OsString> {
    return items.iter().map(OsString::from).collect();
}

/// What a command printed and how it ended are returned.
#[test]
fn what_the_command_printed_and_how_it_ended_are_returned() {
    let output = run_bounded(
        "sh",
        &words(&["-c", "echo out; echo err >&2; exit 3"]),
        Duration::from_secs(10),
    )
    .expect("the command ends in time");
    assert!(!output.success);
    assert!(output.status.contains('3'), "{}", output.status);
    assert_eq!(output.stdout.trim(), "out");
    assert_eq!(output.stderr.trim(), "err");
    let fine = run_bounded("sh", &words(&["-c", "exit 0"]), Duration::from_secs(10))
        .expect("the command ends in time");
    assert!(fine.success);
}

/// The environment holds only the fixed search path.
#[test]
fn the_environment_is_cleared_and_the_search_path_is_fixed() {
    let output = run_bounded(
        "sh",
        &words(&["-c", "echo \"home=[$HOME] path=[$PATH]\""]),
        Duration::from_secs(10),
    )
    .expect("the command ends in time");
    assert_eq!(
        output.stdout.trim(),
        format!("home=[] path=[{SECURE_PATH}]")
    );
}

/// A command that runs past its limit is ended and named.
#[test]
fn a_command_past_its_limit_is_ended() {
    let started = Instant::now();
    let error = run_bounded("sleep", &words(&["30"]), Duration::from_millis(200))
        .expect_err("the command is ended");
    assert!(error.contains("did not finish within"), "{error}");
    assert!(error.contains("sleep"), "{error}");
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "{:?}",
        started.elapsed()
    );
}

/// A program that does not exist is an error and not a hang.
#[test]
fn a_missing_program_is_an_error() {
    let error = run_bounded("no-such-program-for-the-test", &[], Duration::from_secs(5))
        .expect_err("the program is missing");
    assert!(!error.is_empty());
}

/// An argument that is not valid UTF-8 reaches the command byte for byte.
#[test]
fn an_argument_that_is_not_text_reaches_the_command_unchanged() {
    let mut arguments = words(&["-c", "printf %s \"$1\" | od -An -tx1 | tr -d ' \\n'", "sh"]);
    arguments.push(OsString::from_vec(vec![0xff, 0xfe, b'=']));
    let output =
        run_bounded("sh", &arguments, Duration::from_secs(10)).expect("the command ends in time");
    assert_eq!(output.stdout.trim(), "fffe3d");
}

/// A process the command left behind holding a pipe write end does not hold the caller past the limit:
/// the command exited in time,
/// so its status and the output already read are answered when the drain bound passes.
#[test]
fn a_pipe_held_open_by_a_grandchild_ends_at_the_limit() {
    let directory = crate::test_scratch::scratch_root()
        .join(format!("bounded-pipe-{}", std::process::id()));
    let _cleared = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("make the fixture directory");
    let pid_file = directory.join("grandchild.pid");
    let script = format!(
        "sleep 5 & echo $! > '{}'; echo out; echo err >&2",
        pid_file.display()
    );
    let started = Instant::now();
    let output = run_bounded("sh", &words(&["-c", &script]), Duration::from_millis(300))
        .expect("the command itself ended before the limit");
    let pid_text = std::fs::read_to_string(&pid_file).expect("the grandchild wrote its pid");
    if let Ok(pid) = pid_text.trim().parse::<i32>() {
        // SAFETY: the fixture wrote the pid of the process it started.
        let _killed = unsafe { libc::kill(pid, libc::SIGKILL) };
    }
    let elapsed = started.elapsed();
    let _removed = std::fs::remove_dir_all(&directory);
    assert!(
        elapsed < Duration::from_secs(2),
        "the call waited {elapsed:?} for the pipe holder"
    );
    assert!(output.success, "{}", output.status);
    assert_eq!(output.stdout.trim(), "out");
    assert_eq!(output.stderr.trim(), "err");
}
