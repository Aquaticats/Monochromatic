//! What:
//!  A Git query a fault sweep makes after a killed or failed run,
//!  held by a pipe where a file it reads should be:
//!  it fails inside the bound such a query carries,
//!  and the failure names the bounded command line and the checkout.
//! Why:
//!  On 2026-11-23 a sweep's query waited out the fixture's whole sixty-second bound,
//!  and the one line it left said the fixture's bound had ended it
//!  (cause P of `doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`).
//!  A pipe where Git opens a file it reads blocks that `open` with no load at all,
//!  so the wait this control judges happens on demand and on every run,
//!  and not only in a gate that a busy host slowed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! plantFifo(join(repo, '.git/info/grafts'));
//! const began = Date.now();
//! const message = messageOfPanic(() => recoveryQueryText(fixture, repo, ['rev-list', '--count', '--merges', 'HEAD']));
//! expect(message).toContain(`--signal=KILL ${RECOVERY_QUERY_BOUND_SECONDS} /usr/bin/git rev-list`);
//! expect(Date.now() - began).toBeLessThan(WINDOWS_THE_CONTROL_ALLOWS * Number(RECOVERY_QUERY_BOUND_SECONDS) * 1000);
//! ```

use super::commit::remove_settled;
use super::fault::{
    panic_text,
    recovery_query_text,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_native_git_command_failure_words::TheEndingAFailureNames;
use crate::support_native_git_command_failure_words::the_ending_a_failure_names;
use crate::support_program_names_and_time_bound::{
    NATIVE_GIT_BOUND_SECONDS,
    RECOVERY_QUERY_BOUND_SECONDS,
};
use crate::support_running_a_command_and_reading_the_answer::repository;
/// The crate's command wait that keeps a ceiling.
use git_policy_cli::process::captured_child_run_to_its_end::output_of_within_bound;
use std::ffi::OsStr;
use std::panic::{
    AssertUnwindSafe,
    catch_unwind,
};
use std::path::PathBuf;
use std::process::Command;
use std::time::{
    Duration,
    Instant,
};

/// How many of the query's own bounds the control allows before it says the query did not fail in its own window.
/// Why four:
///  the query is ended by a `timeout` at its own bound,
///  so what is left is the kill,
///  the reap and this process's own wakes,
///  and a host that wakes a thread late spends this window rather than the query's promise
///  (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
///  "Every wait has a deadline").
const WINDOWS_THE_CONTROL_ALLOWS: u32 = 4;

/// What:
///  A recovery query held by a pipe fails inside the bound it carries,
///  and its words name the command and the bound.
/// Why:
///  This is the control cause P of the gate's record is held by:
///  it fails when a recovery's query is given the fixture's sixty-second window again,
///  because the wait then lasts longer than the fixture's own window
///  and a failure inside it is no longer sooner than the fixture's stall guard would end one.
#[test]
fn a_recovery_query_held_by_a_pipe_fails_inside_the_bound_it_carries() {
    let fixture: Fixture = fixture("a-recovery-query-held-by-a-pipe");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let pipe: PathBuf = repo.join(".git/info/grafts");
    std::fs::create_dir_all(repo.join(".git/info")).expect("the info folder Git reads");
    let mut mkfifo: Command = Command::new("/usr/bin/mkfifo");
    mkfifo.arg(pipe.as_path());
    // What: `output_of_within_bound` waits for `mkfifo` and ends it at the crate's ceiling for one quick command.
    // Why:  `.status()` waits with no end, and this control plants a pipe precisely because a wait on one can hang;
    //  `PLUMBING_STEP_CEILING` is the crate's own ceiling for one quick Git step
    //  (`git_policy_cli::service::wait_ceilings`, twelve times the slowest read step measured), and a plant is quicker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const planted = outputOfWithinBound(mkfifoCommand, PLUMBING_STEP_CEILING).status;
    // ```
    let planted: std::process::ExitStatus = output_of_within_bound(
        &mut mkfifo,
        git_policy_cli::service::wait_ceilings::PLUMBING_STEP_CEILING,
    )
    .expect("mkfifo answers within the crate's ceiling for one command")
    .status;
    assert!(
        planted.success(),
        "the control plants a pipe at {}, which a Git query opens and no writer ever fills, so the query cannot answer",
        pipe.display()
    );
    // What: the bound as a count of seconds, parsed from the text `timeout` takes.
    // Why:  the control's own wait is a multiple of the window the code owes, and it must be derived from that window
    //        and never from a number of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const boundSeconds = Number(RECOVERY_QUERY_BOUND_SECONDS);
    // ```
    let bound_seconds: u64 = RECOVERY_QUERY_BOUND_SECONDS
        .parse()
        .expect("the recovery query's bound is a count of seconds");
    let began: Instant = Instant::now();
    let caught: std::thread::Result<String> = catch_unwind(AssertUnwindSafe(|| {
        return recovery_query_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--count", "--merges", "HEAD"],
        );
    }));
    let taken: Duration = began.elapsed();
    let Err(payload) = caught else {
        panic!(
            "the query answered although a pipe stands at {} and no writer fills it, so this control tested no bound",
            pipe.display()
        );
    };
    let message: String = panic_text(payload.as_ref());
    eprintln!("a recovery query held by a pipe failed with: {message}");
    let named: String = format!(
        "/usr/bin/timeout --signal=KILL {RECOVERY_QUERY_BOUND_SECONDS} /usr/bin/git rev-list --count --merges HEAD"
    );
    // What: which end of the query answered, read from the failure's own words.
    // Why:  this control claims that a failure names the query and the bound, and the two ends of a bounded read answer
    //       with different words: a failure naming neither would pass the assertion below while proving nothing about
    //       the product's own line.
    let ending: TheEndingAFailureNames =
        the_ending_a_failure_names(message.as_str()).unwrap_or_else(|| {
            panic!(
                "the failure names the end that ended the read, either the query's own `timeout` line at its bound or the harness's own ceiling, and these words name neither: {message}"
            )
        });
    assert!(
        message.contains(named.as_str()),
        "the failure must name the query and the bound it carries, {named}, in the words of the {ending:?} that ended it: {message}"
    );
    // What: the window every fixture command carries, as a count of seconds.
    // Why:  the query's own window must be shorter than this one, and the control says so from this bound rather
    //        than from a number of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixtureWindowSeconds = Number(NATIVE_GIT_BOUND_SECONDS);
    // ```
    let fixture_window_seconds: u64 = NATIVE_GIT_BOUND_SECONDS
        .parse()
        .expect("the fixture's shared bound is a count of seconds");
    assert!(
        taken < Duration::from_secs(fixture_window_seconds),
        "the query must fail sooner than the fixture's own {fixture_window_seconds} s window takes, so that a wait it \
         spends is the query's and not the fixture's: it took {taken:?} with the window {RECOVERY_QUERY_BOUND_SECONDS} s"
    );
    assert!(
        taken < Duration::from_secs(bound_seconds * u64::from(WINDOWS_THE_CONTROL_ALLOWS)),
        "the query must fail inside {WINDOWS_THE_CONTROL_ALLOWS} of its own {bound_seconds} s bounds, so that the \
         fixture's longer window is not the one it takes: it took {taken:?}"
    );
    std::fs::remove_file(pipe.as_path()).expect("the pipe goes");
    remove_settled(&fixture);
}
