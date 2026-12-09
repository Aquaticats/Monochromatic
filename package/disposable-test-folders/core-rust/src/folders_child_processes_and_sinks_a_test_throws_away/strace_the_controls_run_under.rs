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
//! the unit tests reach it as `super::strace_the_controls_run_under`,
//! and the binary controls' own crate includes this file by path
//!  (`src/binary/binary_tests.rs`),
//! as it includes `real_git_lfs_the_run_requires.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const tracer = path.split(':').map((folder) => join(folder, 'strace')).find(isFile); // absent: the run's acknowledgement decides
//! ```

/// What:
///  `finished_within_at` runs work of a control on a thread of its own under a deadline the control states,
///  and `FIXTURE_GIT_BOUND` is the span this library gives one command a control builds.
/// Why:
///  A `strace` that never answers would otherwise hold the whole run,
///  and both names stand in this library,
///  so a file the placement data gives to it names no part of the program whose tests use it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { finishedWithinAt } from './the_bounds_a_controls_wait_gives_up_under';
/// // import { FIXTURE_GIT_BOUND } from './the_ceiling_a_control_gives_a_child_or_a_command';
/// ```
use super::the_bounds_a_controls_wait_gives_up_under::finished_within_at;
use super::the_ceiling_a_control_gives_a_child_or_a_command::FIXTURE_GIT_BOUND;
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
///  the value is the span this library gives one command a control builds (`FIXTURE_GIT_BOUND`),
///  which its own file sizes on the longest disk stall a trivial command showed on this host,
///  4.74 s,
///  so a host that wakes a start slowly still sees its tracer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const THE_TRACER_ANSWERS_WITHIN = FIXTURE_GIT_BOUND;
/// ```
const THE_TRACER_ANSWERS_WITHIN: Duration = FIXTURE_GIT_BOUND;

/// The environment variable that acknowledges "this run has no `strace`".
/// The absolute path of `strace` on the test process's own `PATH`,
/// or nothing when it is not installed.
///  A traced command runs with the fixture's restricted `PATH`,
/// which lacks the directory of `strace`,
/// so a bare name
///  would fail to start there even where the tool is installed.
/// A control that runs a command under it first asks
///  [`strace_available_or_acknowledged`],
/// so this read is only reached in a run that has the tracer.
pub fn strace_program() -> Option<PathBuf> {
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
        // What: `finished_within_at(THE_TRACER_ANSWERS_WITHIN, move || return command.output())` runs the tracer on its
        //       own thread under this library's span for one command a control builds, and answers what it said, or
        //       nothing when the span ran out before it answered.
        // Why:  a tracer that answers `--version` is the one a control may run under, and both a tracer that does not
        //       answer within the span and one whose start failed are no tracer: the first ends as the absent case and
        //       never holds the run, and the second keeps the answer the plain `.output().is_ok()` gave before this
        //       library's bound was put around it, where a start that failed was no tracer either.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ran = finishedWithinAt(THE_TRACER_ANSWERS_WITHIN, () => command.output());
        // return ran !== undefined && ran.ok !== undefined;
        // ```
        return matches!(
            finished_within_at(THE_TRACER_ANSWERS_WITHIN, move || return command.output()),
            Some(Ok(_))
        );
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
    return super::the_statements_of_the_run::no_strace_acknowledged();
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
pub fn strace_available_or_acknowledged(control: &str) -> bool {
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
/// (`strace_the_controls_run_under_tests.rs` in this folder).
/// The environment itself is proved where a child process can set it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const decided = (control, found, acknowledged) => found ?? (acknowledged ? noteSkipped(control) : fail(control));
/// ```
pub fn decided(
    control: &str,
    found: Option<PathBuf>,
    acknowledged: bool,
) -> Option<PathBuf> {
    if let Some(tracer) = found {
        return Some(tracer);
    }
    assert!(
        acknowledged,
        "the control {control} needs strace, which is on no directory of PATH or cannot be started; install strace, or \
         have this run state that it has none, and then the control names itself and passes. The \
         container gate image installs strace, so this is an image or a machine that lost it."
    );
    eprintln!(
        "STRACE CONTROL NOT RUN: {control} (no strace on PATH, and this run states that it has \
         none; the container gate image installs strace)"
    );
    return None;
}
