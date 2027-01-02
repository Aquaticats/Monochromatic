//! What:
//!     Spawns one program in its own process group and waits for the stand-in's hold file or signal end.
//! Why:
//!     The stop cases send signals to the whole group and read the signal that ended the child.

/// Import the process-group extension for a spawned program.
/// What:
///     `CommandExt::process_group` puts the child in a new process group.
///     Its sibling `pre_exec` would run before exec instead.
/// Why:
///     The stop cases signal the whole group of the program they start.
use std::os::unix::process::CommandExt as _;
/// Import the signal number reader for a finished child.
/// What:
///     `ExitStatusExt::signal` answers the signal that ended a process.
///     Its sibling `code` answers an exit status.
/// Why:
///     These cases assert the program died by the signal the test sent.
use std::os::unix::process::ExitStatusExt as _;
/// Import the owned path type for the hold marker.
/// What:
///     `PathBuf` owns a filesystem path.
///     Its sibling `Path` borrows one.
/// Why:
///     The hold marker is built by joining the state folder.
use std::path::PathBuf;
/// Import the child process types and stream wiring.
/// What:
///     `Child` is a running process,
///     `Command` describes one to start,
///     and `Stdio` names how each stream is wired.
///     Their sibling `Output` holds what a finished child wrote.
/// Why:
///     A held program runs with its streams nulled until the test signals it.
use std::process::{
    Child,
    Command,
    Stdio,
};
/// Import the clock span types.
/// What:
///     `Duration` is a span and `Instant` a monotonic moment.
///     Their sibling `SystemTime` is wall-clock time and can step.
/// Why:
///     Both waits end after fifteen seconds instead of hanging.
use std::time::{
    Duration,
    Instant,
};

/// Import the sandbox whose state folder holds the marker.
/// What:
///     `Sandbox` holds one case's disposable folders and stand-in state path.
///     Its sibling is the comparison helper in the same module.
/// Why:
///     The wait reads the hold file under the sandbox's state folder.
use crate::support::Sandbox;

/// Spawn one program in its own process group and wait for the stand-in's hold file.
pub(crate) fn spawn_held(
    mut command: Command,
    sandbox: &Sandbox,
    hold_file: &str,
) -> Child {
    command.process_group(0);
    let child: Child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the program must start");
    let marker: PathBuf = sandbox.state.join(hold_file);
    let deadline: Instant = Instant::now() + Duration::from_secs(15);
    while Instant::now() < deadline && !marker.exists() {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(marker.exists(), "the stand-in must reach {hold_file}");
    return child;
}

/// Wait for a child with a deadline and answer the signal number that ended it.
pub(crate) fn wait_for_signal(child: &mut Child) -> i32 {
    let deadline: Instant = Instant::now() + Duration::from_secs(15);
    while Instant::now() < deadline {
        if let Some(status) = child.try_wait().expect("the child status must be readable") {
            return status
                .signal()
                .expect("the stopped program must have died by the signal sent");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("the signaled program did not end before its deadline");
}

/// Send one signal to a started program's whole process group.
pub(crate) fn signal_group(
    pid: u32,
    signal: i32,
) {
    // SAFETY: `kill` only sends a signal to the process group this test started.
    let result = unsafe { libc::kill(-(pid as i32), signal) };
    assert_eq!(result, 0, "the process group must accept signal {signal}");
}
