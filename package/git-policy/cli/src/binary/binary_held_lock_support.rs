//! What:
//!  The harness of the controls that start a command,
//! wait until its standard error shows a line,
//! and act on the repository
//!  at that moment (remove a held `index.lock`,
//! move a branch),
//! shared by the merge and pull controls.
//! Why:
//!  A control about a held lock needs the command to be provably waiting before the lock goes,
//! and a broken wrapper must fail
//!  the control instead of holding it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ended = await runActingOnLine(command, 'waits for the index lock', () => rm(lock));
//! ```

use crate::support_observation::{
    TIMED_OUT_SIGNAL,
    without_hint_fields,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::io::{
    BufRead,
    Read,
};
use std::os::unix::process::ExitStatusExt;
use std::process::{
    Command,
    Stdio,
};

/// How long a control waits for something that must happen,
/// so a broken wrapper fails it and never holds it.
pub(super) const PATIENCE: std::time::Duration = std::time::Duration::from_secs(60);

/// What a merge printed and how it ended.
pub(super) struct Ended {
    /// Exit status.
    pub(super) code: Option<i32>,
    /// Standard error,
    /// without hint fields.
    pub(super) stderr: String,
}

/// Run `command` to its end,
/// and run `act` once,
/// when a line of standard error contains `needle`.
pub(super) fn run_acting_on_line(
    command: &mut Command,
    needle: &str,
    act: &mut dyn FnMut(),
) -> Ended {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = spawn_owned(command).expect("process starts");
    let mut standard_output = child.stdout.take().expect("piped stdout");
    // Read concurrently, so a full pipe never blocks the child while this thread waits on its standard error.
    let output_reader = std::thread::spawn(move || {
        let mut bytes: Vec<u8> = Vec::new();
        let _read = standard_output.read_to_end(&mut bytes);
        return bytes;
    });
    let mut errors = std::io::BufReader::new(child.stderr.take().expect("piped stderr"));
    let mut stderr: Vec<u8> = Vec::new();
    let mut acted: bool = false;
    loop {
        let line_start: usize = stderr.len();
        if errors
            .read_until(b'\n', &mut stderr)
            .expect("read standard error")
            == 0
        {
            break;
        }
        if !acted && String::from_utf8_lossy(&stderr[line_start..]).contains(needle) {
            acted = true;
            act();
        }
    }
    // What: `wait_within` waits for the command this control started under `PATIENCE`, this file's own bound.
    // Why:  a wrapper that never answers fails the control at the bound instead of holding it.
    let status = wait_within(child, PATIENCE).expect("process finishes");
    assert_ne!(
        status.signal(),
        Some(TIMED_OUT_SIGNAL),
        "the command hit its bound before it ended"
    );
    let _output = output_reader.join().expect("standard output reader");
    return Ended {
        code: status.code(),
        stderr: String::from_utf8_lossy(without_hint_fields(stderr.as_slice()).as_slice())
            .into_owned(),
    };
}
