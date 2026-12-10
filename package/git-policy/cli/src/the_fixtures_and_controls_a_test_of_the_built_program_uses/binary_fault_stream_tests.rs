//! What:
//!  Standard streams that are closed,
//! whose reader is gone,
//! or whose device is full,
//! before and during a command.
//! Why:
//!  The README promises that a closed terminal or a broken pipe does not strand the repository or make the wrapper
//!  report something other than what Git would.
//!  Rust's runtime ignores `SIGPIPE`,
//! so a write to a broken pipe returns `EPIPE` to the wrapper instead of ending
//!  it,
//! and an ignored signal survives `exec`:
//! every control here checks that a Git process the wrapper becomes or
//!  starts still ends the way it does when started directly,
//! that a commit already in its transaction lands or is
//!  recovered whichever stream failed,
//! and that no write to a dead stream panics.
//!  The reader of a broken pipe is closed before the command starts,
//! so the first write fails and no timing decides it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { writeEnd } = brokenPipe(); const status = await run(wrappedGit, ['show', 'HEAD:big.txt'], { stdout: writeEnd });
//! expect(status).toBe(await run(directGit, ['show', 'HEAD:big.txt'], { stdout: brokenPipe().writeEnd }));
//! ```

use super::commit::{
    packs_a_directory_holds_complete,
    remove_settled,
    run_commit,
    wrapped_commit,
};
use super::fault::{
    staged_repository,
    verify_recovery_with_the_packs_before,
};
use super::support::{
    bounded,
    wrapper_first_path,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_native_git_command::direct_held;
use crate::support_pipes_and_pseudo_terminals::close_on_exec_pipe;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
/// The crate's one way to wait for a child within a ceiling of its own.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::os::fd::{
    FromRawFd,
    OwnedFd,
};
use std::os::unix::process::{
    CommandExt,
    ExitStatusExt,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    ExitStatus,
    Stdio,
};
/// A span of time,
/// which is what bounds every wait of this file.
use std::time::Duration;

/// What:
///  The bound one commit this file starts runs under,
///  read as a span from the text its own command line states.
/// Why:
///  `COMMIT_BOUND_SECONDS` is this target's own bound for one commit under host load (`binary_commit_tests.rs`),
///  and the command line `wrapped_commit` builds carries exactly that `timeout`,
///  so the control's wait names that same bound rather than a number of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aCommitCeiling(): Duration { return seconds(Number(COMMIT_BOUND_SECONDS)); }   // throws when it is no number
/// ```
fn a_commit_ceiling() -> Duration {
    // What: the bound as a count of seconds, parsed from the text the command line takes.
    // Why:  a text and a span are not one type, and this is the one place the conversion happens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = Number(COMMIT_BOUND_SECONDS);
    // ```
    let seconds: u64 = super::commit::COMMIT_BOUND_SECONDS
        .parse()
        .expect("the commit bound is a count of seconds");
    // What: the span those seconds name.
    // Why:  the waits below take a span.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return seconds * 1000;
    // ```
    return Duration::from_secs(seconds);
}

/// How long one command started without a `timeout` in front may run before the control ends it.
/// Why this value:
///  `PLUMBING_STEP_CEILING` is the crate's own ceiling for one quick Git command (`git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits`),
///  measured at twelve times the slowest read step of the service's 1,651 landings (9,663 ms),
///  and `git show HEAD:big.txt` is one such command.
///  The two controls that start Git directly take no `timeout`,
///  because they compare Git's own ending signal with the wrapper's,
///  so the bound on that wait is this control's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_COMMAND_CEILING = PLUMBING_STEP_CEILING;
/// ```
const A_COMMAND_CEILING: Duration = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::PLUMBING_STEP_CEILING;

/// What is wrong with a stream.
#[derive(Clone, Copy, Debug)]
enum StreamFault {
    /// The descriptor is closed before the program starts.
    Closed,
    /// The descriptor is the write end of a pipe whose read end is closed:
    /// every write fails with `EPIPE`.
    BrokenPipe,
    /// The descriptor is `/dev/full`:
    /// every write fails with `ENOSPC`.
    FullDevice,
}

/// Every stream fault the controls that compare exit statuses apply.
const OUTPUT_FAULTS: &[StreamFault] = &[
    StreamFault::Closed,
    StreamFault::BrokenPipe,
    StreamFault::FullDevice,
];

/// The write end of a pipe whose read end is already closed.
fn broken_pipe() -> OwnedFd {
    let ends: [libc::c_int; 2] = close_on_exec_pipe();
    // SAFETY: both descriptors were just created here and are owned by nothing else.
    let (read_end, write_end): (OwnedFd, OwnedFd) =
        unsafe { (OwnedFd::from_raw_fd(ends[0]), OwnedFd::from_raw_fd(ends[1])) };
    drop(read_end);
    return write_end;
}

/// A `Stdio` that carries the fault,
/// for an output stream.
fn faulty_output(fault: StreamFault) -> Stdio {
    match fault {
        StreamFault::Closed => return Stdio::null(),
        StreamFault::BrokenPipe => return Stdio::from(broken_pipe()),
        StreamFault::FullDevice => {
            return Stdio::from(
                std::fs::OpenOptions::new()
                    .write(true)
                    .open("/dev/full")
                    .expect("/dev/full"),
            );
        }
    }
}

/// Close descriptors 0,
/// 1 and 2 of the child just before it runs,
/// so the program starts with no standard streams.
fn close_standard_streams(command: &mut Command) {
    // SAFETY: between fork and exec only `close`, an async-signal-safe call, runs.
    unsafe {
        command.pre_exec(|| {
            libc::close(0);
            libc::close(1);
            libc::close(2);
            return Ok(());
        });
    }
}

/// Give a command the fault on its output streams and,
/// for a closed fault,
/// on its input too.
fn apply(
    command: &mut Command,
    fault: StreamFault,
) {
    match fault {
        StreamFault::Closed => {
            command
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            close_standard_streams(command);
        }
        StreamFault::BrokenPipe | StreamFault::FullDevice => {
            command
                .stdin(Stdio::null())
                .stdout(faulty_output(fault))
                .stderr(faulty_output(fault));
        }
    }
}

/// A commit that prints its summary (no `--quiet`),
/// so the wrapper and Git both write to the faulty streams.
const SUMMARY_COMMIT: &[&str] = &["commit", "--message=x", "--", "a.txt"];

/// A commit whose streams are faulty lands,
/// or is recovered by the next command,
/// and the wrapper never panics.
fn commit_with_faulty_streams(
    name: &str,
    fault: StreamFault,
) {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = staged_repository(&fixture, "repo");
    // The packs the pack directory holds complete before the faulted command starts.
    let packs_before: Vec<String> =
        packs_a_directory_holds_complete(repo.join(".git/objects/pack").as_path());
    let mut command: Command = wrapped_commit(&fixture, repo.as_path(), SUMMARY_COMMIT);
    apply(&mut command, fault);
    // What: the commit is started as a child of this control so its wait can carry a bound of its own.
    // Why:  `.status()` waits with no end, and `output_of_within_bound` would replace the faulty streams this control
    //  plants, so the child is started here and `wait_within` ends it at the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawnOwned(command);
    // ```
    let child: Child = spawn_owned(&mut command).expect("the commit starts");
    // What: `wait_within` reaps the child and answers its status, or fails once the ceiling is spent.
    // Why:  a commit that never answers must fail this control by name instead of holding the run,
    //  and the ceiling is the bound the command line itself already carries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const finished = waitWithin(child, a_commit_ceiling());   // throws at the ceiling
    // ```
    let finished: ExitStatus = wait_within(child, a_commit_ceiling())
        .expect("the commit ends within the bound its own command line carries");
    assert_ne!(
        finished.signal(),
        Some(9),
        "{fault:?}: the commit hit its time bound"
    );
    assert_ne!(
        finished.code(),
        Some(101),
        "{fault:?}: the wrapper panicked"
    );
    let verdict: Result<(), String> = verify_recovery_with_the_packs_before(
        &fixture,
        repo.as_path(),
        name,
        format!("{finished:?}").as_str(),
        run_commit,
        packs_before.as_slice(),
    );
    assert_eq!(verdict, Ok(()), "{fault:?}");
    remove_settled(&fixture);
}

/// A commit started with its standard streams closed behaves as one started with them open.
#[test]
fn a_commit_with_closed_standard_streams_lands() {
    commit_with_faulty_streams("stream-closed", StreamFault::Closed);
}

/// A commit whose output pipes have no reader lands:
/// the summary has nowhere to go,
/// and nothing waits for it.
#[test]
fn a_commit_with_broken_output_pipes_lands() {
    commit_with_faulty_streams("stream-pipe", StreamFault::BrokenPipe);
}

/// A commit whose output device is full lands.
#[test]
fn a_commit_with_full_output_devices_lands() {
    commit_with_faulty_streams("stream-full", StreamFault::FullDevice);
}

/// A commit whose streams are faulty ends as the same commit started directly with the same fault:
/// Git's own status
///  is the oracle,
/// because a summary that cannot be written ends Git by `SIGPIPE` or a write error whichever program
///  starts it,
/// and the wrapper must neither add a failure nor hide one.
#[test]
fn a_commit_with_faulty_streams_ends_as_git_does() {
    let fixture: Fixture = fixture("stream-exit");
    for &fault in OUTPUT_FAULTS {
        let wrapped_repo: PathBuf = staged_repository(&fixture, &format!("wrapped-{fault:?}"));
        let mut through_wrapper: Command =
            wrapped_commit(&fixture, wrapped_repo.as_path(), SUMMARY_COMMIT);
        apply(&mut through_wrapper, fault);
        // What: the wrapped commit as a child of this control, so its wait can carry a bound.
        // Why:  each start below plants a fault on the streams, which a helper that captures output would replace.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const wrappedChild = spawnOwned(throughWrapper);
        // ```
        let wrapped_child: Child =
            spawn_owned(&mut through_wrapper).expect("the wrapped commit starts");
        let wrapped: ExitStatus = wait_within(wrapped_child, a_commit_ceiling())
            .expect("the wrapped commit ends within the bound its own command line carries");
        let direct_repo: PathBuf = staged_repository(&fixture, &format!("direct-{fault:?}"));
        // No `timeout` in front: this control compares the ending signal of the Git it starts with the wrapper's.
        let mut straight: Command = direct_held(&fixture);
        straight
            .current_dir(direct_repo.as_path())
            .args(SUMMARY_COMMIT);
        apply(&mut straight, fault);
        // What: Git started directly, as a child whose wait this control bounds.
        // Why:  no `timeout` stands in front of it, because the control compares the ending signal,
        //  so the ceiling here is the control's own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const directChild = spawnOwned(straight);
        // ```
        let direct_child: Child = spawn_owned(&mut straight).expect("the direct commit starts");
        let oracle: ExitStatus = wait_within(direct_child, A_COMMAND_CEILING)
            .expect("the direct commit ends within the crate's ceiling for one command");
        assert_eq!(
            shell_status(wrapped),
            shell_status(oracle),
            "{fault:?}: the wrapped commit ended with {wrapped:?}, Git started directly with {oracle:?}"
        );
    }
    remove_settled(&fixture);
}

/// How a process ended as one number:
/// its exit code,
/// or 128 plus the signal that ended it,
/// as a shell reports it.
fn shell_status(status: ExitStatus) -> i32 {
    return status.code().unwrap_or_else(|| {
        return 128 + status.signal().unwrap_or(0);
    });
}

/// A repository with one tracked file of a megabyte,
/// so that `git show` writes more than a pipe holds.
fn repository_with_a_big_file(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = repository(fixture, std::ffi::OsStr::new("big"));
    std::fs::write(repo.join("big.txt"), "x".repeat(1 << 20)).expect("big file");
    git(fixture, repo.as_path(), &["add", "--", "big.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=big"],
    );
    return repo;
}

/// How a Git command that writes a lot ended when started directly and through the wrapper,
/// with the same fault.
fn show_both_ways(
    fixture: &Fixture,
    repo: &Path,
    fault: StreamFault,
) -> (ExitStatus, ExitStatus) {
    let mut through_wrapper: Command = bounded(
        fixture,
        fixture.root.join("bin/git").as_path(),
        wrapper_first_path(fixture).as_os_str(),
    );
    through_wrapper
        .current_dir(repo)
        .args(["show", "HEAD:big.txt"]);
    apply(&mut through_wrapper, fault);
    // No `timeout` in front: this control compares the ending signal of the Git it starts with the wrapper's.
    let mut straight: Command = direct_held(fixture);
    straight.current_dir(repo).args(["show", "HEAD:big.txt"]);
    apply(&mut straight, fault);
    return (
        // What: the wrapped command as a child whose wait carries this file's command ceiling.
        // Why:  the fault this control plants is on the streams, so no helper that captures output can wait for it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // waitWithin(spawnOwned(throughWrapper), A_COMMAND_CEILING)
        // ```
        wait_within(
            spawn_owned(&mut through_wrapper).expect("the wrapped command starts"),
            A_COMMAND_CEILING,
        )
        .expect("the wrapped command ends within the crate's ceiling for one command"),
        // What: Git started directly, waited for under the same ceiling.
        // Why:  the two endings are compared, so both waits must end the same way.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // waitWithin(spawnOwned(straight), A_COMMAND_CEILING)
        // ```
        wait_within(
            spawn_owned(&mut straight).expect("the direct command starts"),
            A_COMMAND_CEILING,
        )
        .expect("the direct command ends within the crate's ceiling for one command"),
    );
}

/// A forwarded command that writes into a broken pipe ends as Git does when started directly:
/// by `SIGPIPE`,
///  because the wrapper ignores that signal and `exec` must not hand the ignored disposition on to Git.
#[test]
fn a_forwarded_command_into_a_broken_pipe_ends_as_git_does() {
    let fixture: Fixture = fixture("stream-forward-pipe");
    let repo: PathBuf = repository_with_a_big_file(&fixture);
    let (wrapped, straight) = show_both_ways(&fixture, repo.as_path(), StreamFault::BrokenPipe);
    assert_eq!(
        straight.signal(),
        Some(libc::SIGPIPE),
        "the control: Git started directly ends by SIGPIPE"
    );
    assert_eq!(wrapped, straight);
    remove_settled(&fixture);
}

/// A forwarded command that writes into a full device ends as Git does when started directly.
#[test]
fn a_forwarded_command_into_a_full_device_ends_as_git_does() {
    let fixture: Fixture = fixture("stream-forward-full");
    let repo: PathBuf = repository_with_a_big_file(&fixture);
    let (wrapped, straight) = show_both_ways(&fixture, repo.as_path(), StreamFault::FullDevice);
    assert_ne!(
        straight.code(),
        Some(0),
        "the control: Git started directly reports a write error"
    );
    assert_eq!(wrapped, straight);
    remove_settled(&fixture);
}

/// A forwarded command with closed standard streams ends as Git does when started directly.
#[test]
fn a_forwarded_command_with_closed_streams_ends_as_git_does() {
    let fixture: Fixture = fixture("stream-forward-closed");
    let repo: PathBuf = repository_with_a_big_file(&fixture);
    let (wrapped, straight) = show_both_ways(&fixture, repo.as_path(), StreamFault::Closed);
    assert_eq!(wrapped, straight);
    remove_settled(&fixture);
}
