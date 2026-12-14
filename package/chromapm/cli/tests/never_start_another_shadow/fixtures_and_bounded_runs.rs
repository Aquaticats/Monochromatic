//! Launchers run in temporary folders under a time limit.

use std::path::Path;
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};
use std::thread::sleep;
use std::time::{
    Duration,
    Instant,
};

/// The executable a launcher copies beside its record.
pub const EXECUTABLE: &str = env!("CARGO_BIN_EXE_chromapm");

/// How long a run may take before it counts as a loop.
/// A run that ends takes a few milliseconds;
/// the loop it replaces never ends.
/// The bound is far above the first and below the patience of a test run,
/// and it only matters in the failing case.
pub const LOOP_BOUND: Duration = Duration::from_secs(5);

/// How often a run is polled while it has not ended.
pub const POLL_INTERVAL: Duration = Duration::from_millis(20);

/// What a bounded run did.
pub enum Outcome {
    /// It ended by itself.
    Finished(Output),
    /// It was still running at the bound and was killed.
    Looped,
}

/// Runs a prepared command with the deadline `LOOP_BOUND`.
pub fn run_bounded(mut command: Command) -> Outcome {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child: Child = command.spawn().expect("start the shadow");
    let started: Instant = Instant::now();
    loop {
        if child.try_wait().expect("poll the shadow").is_some() {
            return Outcome::Finished(child.wait_with_output().expect("collect the output"));
        }
        if started.elapsed() >= LOOP_BOUND {
            child.kill().expect("kill the looping shadow");
            child.wait().expect("reap the looping shadow");
            return Outcome::Looped;
        }
        sleep(POLL_INTERVAL);
    }
}

/// The output of a run that must have ended,
/// or a failure that says it looped.
pub fn finished(outcome: Outcome) -> Output {
    match outcome {
        Outcome::Finished(output) => return output,
        Outcome::Looped => panic!(
            "the run was still going after {LOOP_BOUND:?}: the shadows are starting each other"
        ),
    }
}

/// Copies a program and keeps it executable,
/// through a child `cp` process.
pub fn copy_program(
    source: &Path,
    target: &Path,
) {
    // What:     A test starts the copy as the shadow.
    // Why:      A copy this process made would be open for writing here, and a child of
    //           another test thread could inherit that descriptor, so its start would be
    //           refused with `ETXTBSY` (issue 6527).
    crate::through_a_child_process::copy_program(source, target);
}

/// A scratch folder beside the build output.
pub fn scratch() -> tempfile::TempDir {
    std::fs::create_dir_all(env!("CARGO_TARGET_TMPDIR")).expect("make the scratch root");
    return tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a scratch directory");
}
