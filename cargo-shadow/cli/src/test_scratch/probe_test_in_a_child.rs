//! What:
//! Runs one test of this crate a second time in a child process and hands back what the child wrote.
//! Why:
//! Some of what this crate says it says on the process's own standard error,
//! which a test cannot read from inside the process that wrote it:
//! `eprintln!` writes to the descriptor the harness inherited,
//! and a line written there is never a value the writing process can read back.
//! So the test that checks a log line asks for it the way a person reads it:
//! the same test binary,
//! started again for exactly that test,
//! with both streams captured.
//! This is the shape `containment_record_tests::weaker_notice_fixture` uses for the same kind of question,
//! and `crate::test_scratch::fixture_root_taking_any_name` uses for a control that must run in another namespace,
//! so a reader who met one of them has met this.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // test-scratch/probe-test-in-a-child.ts
//! export function isTheChild(): boolean;
//! export function theSameTestInAChild(limit: number, environment: Record<string, string>): string;
//! ```

/// What:
/// `Bound` is how long one run may take and what to print when it does not finish,
/// and `output_within` runs a program under one and hands back what it wrote.
/// The sibling a reader might expect is `Command::output`,
/// which waits forever.
/// Why:
/// The child is a program of this suite,
/// and one that never ended would hold the whole run.
use crate::bounded_run::{
    Bound,
    output_within,
};
/// What:
/// `OsString` is a program argument as the system holds it,
/// where its sibling `String` must be valid UTF-8.
/// Why:
/// A caller hands on paths,
/// which need not be UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a `string`.
/// ```
use std::ffi::OsString;
/// What:
/// `Command` is a recipe for starting a program,
/// `Output` is what it wrote and how it ended,
/// and `Stdio` names one of its three streams.
/// Why:
/// The child is this test binary started again,
/// and its streams are the evidence.
use std::process::{
    Command,
    Output,
    Stdio,
};
/// What:
/// `Duration` is a span of time.
/// Why:
/// The deadline below is a span measured from the moment the child starts.
use std::time::Duration;

/// What:
/// The variable the outer half sets for the child it starts,
/// so the re-run test knows which half of itself it is.
/// Why:
/// One name serves every control,
/// because the child is started with `--exact` for exactly one test,
/// so no other test of the same binary ever reads it.
pub(crate) const CHILD_VARIABLE: &str = "CARGO_SHADOW_PROBE_TEST_CHILD";

/// What:
/// The line libtest prints for a run of one test that passed:
/// one passed,
/// none failed.
/// Why:
/// A name that matches no test ends successfully and runs nothing,
/// so only this line proves the child ran the test this module asked it for.
const ONE_TEST_PASSED: &str = "test result: ok. 1 passed; 0 failed";

/// What:
/// Whether this process is the child half of the probe,
/// which its caller answers by doing the probe's work and returning.
/// Why:
/// The child must not start a child of its own,
/// and the outer half must not do the work twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const isTheChild = (): boolean => process.env[CHILD_VARIABLE] !== undefined;
/// ```
pub(crate) fn is_the_child() -> bool {
    return std::env::var_os(CHILD_VARIABLE).is_some();
}

/// What:
/// The name this test runs under,
/// as the runner gave it:
/// `git_base::git_base_tests::some_test` and the like.
/// Why:
/// The child is started for exactly this test,
/// so the name comes from the running thread instead of a second copy of it in the source,
/// which could go stale when a test is renamed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRunningTest(): string { const name = currentThreadName(); if (name === undefined) throw new Error('the runner named no thread'); return name; }
/// ```
fn the_running_test() -> String {
    // What: `current()` is the thread this test runs in, kept in a binding so its name may be read from it.
    // Why: `name()` lends a view of that thread, and the thread has to outlive the view.
    let running: std::thread::Thread = std::thread::current();
    // What: `name()` is the name the runner gave this thread, or none when it gave none.
    // Why: libtest starts each test in a thread named after its path, which is what `--exact` matches.
    let given: Option<&str> = running.name();
    match given {
        // What: `name.to_string()` copies the borrowed name into an owned `String`.
        // Why: the name outlives the thread handle it was read from.
        Some(name) => return name.to_string(),
        None => panic!(
            "the runner named no thread for this control, so the test binary cannot be started for exactly this test"
        ),
    }
}

/// What:
/// `the_same_test_in_a_child` is `the_same_test_in_a_child_started_through` with no program before the test binary.
/// Why:
/// Most probes need nothing done to the child before it starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const theSameTestInAChild = (limit: number, environment: [string, string][]): string =>
///   theSameTestInAChildStartedThrough([], limit, environment);
/// ```
pub(crate) fn the_same_test_in_a_child(
    limit: Duration,
    environment: &[(&str, &str)],
) -> String {
    // What: `&[]` lends an empty list, and the call without a trailing `;` is what this function returns.
    // Why: no program goes before the test binary.
    return the_same_test_in_a_child_started_through(&[], limit, environment);
}

/// What:
/// Start this test binary again for this test,
/// with the child variable set and `environment` added,
/// and hand back what the child wrote to standard error.
/// Why:
/// A log line reaches a person on standard error,
/// so the answer to "does the run say this" is the text a child process wrote there;
/// a child that ran nothing,
/// failed or did not end fails this call,
/// which is the guard against a control that quietly passed without running.
/// `through` is empty,
/// or a program and its arguments that end by becoming the command given after them,
/// so a control can set up what only a starting process can,
/// such as which descriptors the child holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theSameTestInAChildStartedThrough(through: string[], limit: number, environment: [string, string][]): string;  // throws when the child did not pass that one test
/// ```
pub(crate) fn the_same_test_in_a_child_started_through(
    through: &[OsString],
    limit: Duration,
    environment: &[(&str, &str)],
) -> String {
    // What: this test binary's own path, as the runner started it.
    // Why: the child is the same program, so it can run the same test.
    let executable: std::path::PathBuf =
        std::env::current_exe().expect("this test binary's own path");
    // What: `the_running_test()` is the name the runner gave this test.
    // Why: `--exact` matches exactly that name, and nothing else runs in the child.
    let test: String = the_running_test();
    // What: `Command::new(executable.as_path())` is that program with no arguments yet.
    // Why: the arguments below are the runner's own, so the child is a libtest run and not a second program.
    let mut command: Command = Command::new(executable.as_path());
    // What: `through.split_first()` answers `Some` of the first item and the rest, or `None` for an empty list; `if let` takes
    // the first arm only for `Some`. `command.args(rest).arg(path)` adds the rest and then the test binary as arguments.
    // Why: with a program before it, that program is what is started, and the test binary is the last thing it is told.
    if let Some((first, rest)) = through.split_first() {
        command = Command::new(first);
        command.args(rest).arg(executable.as_path());
    }
    // What: `--exact` runs only the named test, `--nocapture` lets its own prints reach the pipes read below, and one thread keeps the child's body the only test it runs.
    // Why: a child that ran other tests would report their work as this control's.
    command.args(["--exact", test.as_str(), "--nocapture", "--test-threads=1"]);
    // What: `command.env(CHILD_VARIABLE, "1")` marks the child as the half that does the probe's work.
    // Why: without it the child would start a child of its own.
    command.env(CHILD_VARIABLE, "1");
    for (name, value) in environment {
        // What: `command.env(name, value)` adds one variable to the child's environment.
        // Why: the stand-in programs a control names reach the child through the search path.
        command.env(name, value);
    }
    command
        // What: `stdin(Stdio::null())` gives the child no input, and the two piped streams are read below.
        // Why: a test binary reads no input, and a piped stream is where its two halves are kept apart.
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // What: `Bound { limit, what, rerun }` is the deadline the child gets and the words for a child that outlives it.
    // Why: nothing in this suite may wait forever, and a person reading a failure needs the command to run again.
    let bound: Bound = Bound {
        limit,
        what: format!("the probe test {test} in a child process"),
        rerun: format!(
            "{} --exact {test} --nocapture --test-threads=1",
            executable.display()
        ),
    };
    // What: `output_within(&mut command, None, &bound)` starts the child under that deadline and hands back what it wrote.
    // Why: a start that fails is this control's own failure and not the tool's, so it is stated with the command that was tried.
    let done: Output = match output_within(&mut command, None, &bound) {
        Ok(output) => output,
        Err(error) => panic!("the control {test} could not be run in a child process: {error}"),
    };
    // What: the child's two streams as text, a byte that is not text replaced rather than refused.
    // Why: the lines below quote what the child said, and a harness line may hold any byte.
    let said: String = String::from_utf8_lossy(done.stdout.as_slice()).into_owned();
    let heard: String = String::from_utf8_lossy(done.stderr.as_slice()).into_owned();
    assert!(
        done.status.success(),
        "the control {test} ran in a child process and failed with {:?}:\n{said}\n{heard}",
        done.status.code()
    );
    assert!(
        said.contains(ONE_TEST_PASSED),
        "the control {test} was started in a child process, and the child ran no single passing test (a name that matches no test ends successfully and runs nothing):\n{said}\n{heard}"
    );
    return heard;
}
