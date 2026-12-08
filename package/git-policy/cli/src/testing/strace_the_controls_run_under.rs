//! What:
//!  Finding `strace`,
//! which the budget,
//! fault,
//! child-bound and stop-lock controls run a wrapped command under,
//! and the one rule that decides whether a control which needs it may run.
//! Why:
//!  A traced command runs with the fixture's restricted `PATH`,
//! which lacks the directory of `strace`,
//! so a bare name would
//!  fail to start there even where the tool is installed.
//! A run without the tracer cannot make the cut,
//! the fault or the count those controls are
//!  about,
//! so a control there fails with the reason instead of passing while it checks nothing.
//! It prints one line naming itself and
//!  passes only when the run states that the absence is known (`ABSENT_ACKNOWLEDGED_VARIABLE`),
//! the way the btrfs and ZFS
//!  controls state a missing fixture root
//! (`src/binary/binary_support_btrfs_controls.rs`,
//! `src/binary/binary_support_zfs_controls.rs`).
//! Nothing in this repository sets that
//!  acknowledgement:
//! the gate image installs `strace` (`native-test-base.Containerfile`) and
//!  this host installs it too,
//! so a run that loses the tracer is red rather than green with every traced control unchecked.
//!  One copy serves both crates that need it:
//! the unit tests reach it as `crate::testing::strace_the_controls_run_under`,
//! and the binary controls' own crate includes this file by path
//!  (`src/binary/binary_tests.rs`),
//! as it includes `real_git_lfs_the_run_requires.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const tracer = path.split(':').map((folder) => join(folder, 'strace')).find(isFile); // absent: the run's acknowledgement decides
//! ```

/// What:
///  `output_of_within_bound` runs a command to its end and ends it at the ceiling it is given,
///  and `START_CEILING` is the longest this crate waits for a program it starts to come up.
/// Why:
///  A `strace` that never answers would otherwise hold the whole run;
///  both paths are spelled through the crate's own alias `git_policy_cli`,
///  because the executable's
///  test target and the candidate's compile this file too and `crate::` names their own crate there.
///  The span is a release one for the same reason:
///  the controls' own bound is `#[cfg(test)]` code
///  this file cannot reach in either of those two crates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { outputOfWithinBound } from 'git-policy-cli/process/captured-child-run-to-its-end';
/// // import { START_CEILING } from 'git-policy-cli/service/wait-ceilings';
/// ```
use git_policy_cli::process::captured_child_run_to_its_end::output_of_within_bound;
use git_policy_cli::service::wait_ceilings::START_CEILING;
use std::path::PathBuf;
use std::process::Command;
/// `Duration` is a span of time,
/// which is the type of the bound below.
use std::time::Duration;

/// What:
///  How long the tracer this file is looking for may take to answer `--version` before it counts as no tracer.
/// Why:
///  A `--version` answers in milliseconds,
///  and a `strace` that never answers would hold the whole run;
///  the value is the longest this crate waits for a program it starts to come up
///  (`START_CEILING`,
///  `service/wait_ceilings.rs`:
///  58 times the slowest of 52 measured cold starts at 1,041 ms),
///  so a host that wakes a start slowly still sees its tracer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const THE_TRACER_ANSWERS_WITHIN = START_CEILING;
/// ```
const THE_TRACER_ANSWERS_WITHIN: Duration = START_CEILING;

/// The environment variable that acknowledges "this run has no `strace`".
/// An empty value states nothing,
/// as the btrfs and ZFS acknowledgements read their own.
/// Nothing here sets it:
/// the container gate image installs `strace`
/// (`native-test-base.Containerfile`),
/// and so does every host these tasks run on,
/// so an image or a machine that lost the tracer fails the controls that need it
/// instead of passing them unchecked.
pub(crate) const ABSENT_ACKNOWLEDGED_VARIABLE: &str = "CLI_GIT_STRACE_ABSENT_ACKNOWLEDGED";

/// The absolute path of `strace` on the test process's own `PATH`,
/// or nothing when it is not installed.
///  A traced command runs with the fixture's restricted `PATH`,
/// which lacks the directory of `strace`,
/// so a bare name
///  would fail to start there even where the tool is installed.
/// A control that runs a command under it first asks
///  [`strace_available_or_acknowledged`],
/// so this read is only reached in a run that has the tracer.
pub(crate) fn strace_program() -> Option<PathBuf> {
    let search = std::env::var_os("PATH")?;
    return std::env::split_paths(&search)
        .map(|directory| {
            return directory.join("strace");
        })
        .find(|candidate| {
            return candidate.is_file();
        });
}

/// What:
///  The tracer a control can start,
/// or nothing when no directory of `PATH` holds one or it cannot be started.
/// Why:
///   A file named `strace` that cannot be run is no tracer,
/// so the answer is the program that answers `--version`,
/// never the file's presence alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tracer = found?.startsWith(/* spawnSync(found, ['--version']).status === 0 */);
/// ```
fn runnable_strace() -> Option<PathBuf> {
    return strace_program().filter(|program| {
        // What: a `Command` names the program and the words it is started with, and a `mut` binding lets the bound below
        //       fill its streams in before it runs.
        // Why:  the tracer's own answer is what is asked for, so it is started through the crate's own wait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = new Command(program);
        // command.arg('--version');
        // ```
        let mut command: Command = Command::new(program);
        command.arg("--version");
        // What: `output_of_within_bound(&mut command, THE_TRACER_ANSWERS_WITHIN)` answers the tracer's ending and its
        //       streams, or the error of a tracer the bound ended before it answered.
        // Why:  an `.is_ok()` is the whole judgement here, so a tracer that does not answer within the bound is no tracer
        //       a control may run under: it ends as the absent case and never holds the run.
        //       Nothing reads the answer's streams, which the anonymous files of that helper take without a reader.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return outputOfWithinBound(command, THE_TRACER_ANSWERS_WITHIN).ok !== undefined;
        // ```
        return output_of_within_bound(&mut command, THE_TRACER_ANSWERS_WITHIN).is_ok();
    });
}

/// What:
///  Whether this run states that the tracer's absence is known.
/// Why:
///   The statement is the variable's non-empty value,
/// as the btrfs and ZFS acknowledgements read theirs,
/// so an empty value names nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const acknowledged = (process.env.CLI_GIT_STRACE_ABSENT_ACKNOWLEDGED ?? '') !== '';
/// ```
fn the_run_acknowledges_the_absence() -> bool {
    return std::env::var_os(ABSENT_ACKNOWLEDGED_VARIABLE).is_some_and(|value| {
        return !value.is_empty();
    });
}

/// What:
///  Whether the control named may run its command under `strace`,
/// or `false` after one line naming the control when this run states the absence is known.
/// Why:
///   A control whose cut,
///  fault or count cannot be made must not pass as coverage it does not have,
/// so a run that
///  never said it has no tracer fails the control with both ways forward.
/// A run that stated it gets the line that says
///  which controls did not run,
/// and
///  `--success-output=final` brings that line of a passing control into the log,
///  as it does the btrfs one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!straceAvailableOrAcknowledged('the control')) return;
/// ```
pub(crate) fn strace_available_or_acknowledged(control: &str) -> bool {
    return decided(
        control,
        runnable_strace(),
        the_run_acknowledges_the_absence(),
    )
    .is_some();
}

/// What:
///  The same decision,
/// with the tracer found and the run's statement given rather than read.
/// Why:
///   A control cannot change this process's environment beside the other controls of its binary,
/// so the arms that prove
///  this rule run it with the absence and the statement a host without the tracer has
/// (`testing/strace_the_controls_run_under_tests.rs`).
/// The environment itself is proved where a child process can set it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const decided = (control, found, acknowledged) => found ?? (acknowledged ? noteSkipped(control) : fail(control));
/// ```
pub(crate) fn decided(
    control: &str,
    found: Option<PathBuf>,
    acknowledged: bool,
) -> Option<PathBuf> {
    if let Some(tracer) = found {
        return Some(tracer);
    }
    assert!(
        acknowledged,
        "the control {control} needs strace, which is on no directory of PATH or cannot be started; install strace, or set \
         {ABSENT_ACKNOWLEDGED_VARIABLE}=1 to state that this run has none, and then the control names itself and passes. The \
         container gate image installs strace, so this is an image or a machine that lost it."
    );
    eprintln!(
        "STRACE CONTROL NOT RUN: {control} (no strace on PATH, and {ABSENT_ACKNOWLEDGED_VARIABLE} states that this run has \
         none; the container gate image installs strace)"
    );
    return None;
}
