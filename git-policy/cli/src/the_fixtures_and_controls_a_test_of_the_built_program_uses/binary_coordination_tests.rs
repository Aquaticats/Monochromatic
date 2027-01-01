//! What:
//!  Index writers through the built executable:
//!  a `git add` beside a foreign `index.lock` ends as native Git ends it,
//! at once and with Git's own words,
//!  and a `git rebase --exec 'git add'` finishes because a nested wrapper waits for nothing.
//! Why:
//!  A forwarded index writer competes for the index only through Git's own `index.lock`,
//! as it does without the wrapper;
//!  the one holder it waits for is the commit service,
//! whose hold ends by itself.
//! A writer that waited for a foreign lock,
//!  or for a lock its own ancestor held,
//! would hang where native Git does not.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(await runWrapped(['rebase', '--exec', 'git add -- b.txt', base])).toMatchObject({ code: 0 });
//! ```

use super::support::wrapped;
use crate::support_fixture_directories::{
    fixture,
    remove,
};
/// The shared fixtures and bounded process helpers.
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_direct,
    stderr_of,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};
/// A span of time,
/// which is what bounds the wait below.
use std::time::Duration;

/// What:
///  The bound one wrapped command of this file carries,
///  read as a span from the text its command line states.
/// Why:
///  `support::bounded` gives every command it builds the crate's own `timeout`,
///  `TIME_BOUND_SECONDS` (`support::bounded`'s own argument),
///  which is the supervisor's shared backstop (`binary_supervisor_limits::SHARED_BACKSTOP_SECONDS`);
///  a wait on such a command must name that same bound,
///  and the `timeout` argument is text while a wait takes a span,
///  so this is the one place the two meet.
///  That supervisor also ends a command whose process tree shows no progress for five seconds,
///  so a hung wrapper is answered in seconds and this backstop is never reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theCommandBound(): number { return Number(TIME_BOUND_SECONDS) * 1000; }   // throws when it is no number
/// ```
fn the_command_bound() -> Duration {
    // What: the bound as a count of seconds, parsed from the text the command line takes.
    // Why:  a text and a span are not one type, and this is the one place the conversion happens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = Number(TIME_BOUND_SECONDS);
    // ```
    let seconds: u64 = super::support_program_names_and_time_bound::TIME_BOUND_SECONDS
        .parse()
        .expect("the shared bound is a count of seconds");
    // What: the span those seconds name.
    // Why:  the wait takes a span.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return seconds * 1000;
    // ```
    return Duration::from_secs(seconds);
}

/// Commit `name` with the given text,
///  so the repository has a history to rebase.
fn commit_file(
    fixture: &Fixture,
    repo: &Path,
    name: &str,
    text: &str,
) {
    std::fs::write(repo.join(name), text).expect("file");
    git(fixture, repo, &["add", "--", name]);
    git(fixture, repo, &["commit", "--quiet", "--message", name]);
}

/// What:
///  Run a spawned command to its end within the bound its own command line carries,
///  and return what it left:
///  its status and the bytes its two pipes held.
/// Why:
///  `Child::wait_with_output` waits with no end,
///  and this control starts a `git rebase` whose exec step starts the wrapper again,
///  so a nested wrapper that never answers would hold the whole suite instead of failing here.
///  The child is looked at under the file's bound and killed at it,
///  and its two pipes are read once it has ended,
///  which is when nothing of its own can still arrive.
///  The shape is the one `binary_runtime_build_under_limits_tests.rs`'s `probe_under` takes:
///  a `try_wait` loop under a named bound,
///  then the child's output from its ended pipes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finish(child: Child): Output;   // throws when the child outlives the bound
/// ```
fn finish(mut child: Child) -> Output {
    let bound: Duration = the_command_bound();
    // What: the instant this wait began, so the bound counts from the wait and not from the child's start.
    // Why:  a delay before this line is the host's, and the bound it measures must be the wait's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = Date.now();
    // ```
    let began: std::time::Instant = std::time::Instant::now();
    loop {
        // What: `try_wait` answers the child's status once it has ended, and nothing while it still runs.
        // Why:  the status is the control's answer, and asking for it is the one way to look without waiting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = child.tryWait(); if (status !== undefined) { ... }
        // ```
        if let Some(status) = child.try_wait().expect("the child's state") {
            // What: the two pipes' bytes, read without blocking because the child has ended.
            // Why:  the control asserts on what the wrapped rebase said, and the pipes are the only place it said it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { status, stdout: readAll(child.stdout), stderr: readAll(child.stderr) };
            // ```
            return Output {
                status,
                stdout: monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::what_the_pipe_holds(child.stdout.take()),
                stderr: monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::what_the_pipe_holds(child.stderr.take()),
            };
        }
        // What: the bound is spent, so the child is killed and named rather than waited for.
        // Why:  a command that never answers must fail this control by name instead of holding the run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (Date.now() - began >= WRAPPED_COMMAND_BOUND) { child.kill(); throw new Error(...); }
        // ```
        if began.elapsed() >= bound {
            let _killed: std::io::Result<()> = child.kill();
            let said: Vec<u8> = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::what_the_pipe_holds(child.stderr.take());
            panic!(
                "the command did not end within {bound:?} and was killed; it said: {}",
                String::from_utf8_lossy(said.as_slice())
            );
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// `git rebase --exec 'git add -- b.txt'` finishes:
///  the wrapper that the rebase's exec starts waits for nothing its ancestor holds.
#[test]
fn a_nested_git_add_inside_rebase_does_not_deadlock() {
    let fixture: Fixture = fixture("coordination-rebase");
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
    commit_file(&fixture, repo.as_path(), "a.txt", "one\n");
    commit_file(&fixture, repo.as_path(), "b.txt", "two\n");
    // `git rebase` puts its own libexec directory first on PATH for exec steps, so a bare `git` there
    // is real Git and never reaches the wrapper; the exec step names the wrapper's path instead.
    let wrapper_path: String = fixture.root.join("bin/git").display().to_string();
    let exec_step: String = format!("{wrapper_path} add -- b.txt");
    let mut command: Command = wrapped(&fixture);
    command
        .current_dir(&repo)
        .args(["rebase", "--exec", exec_step.as_str(), "HEAD~1"]);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let child: Child = spawn_owned(&mut command).expect("start the wrapped rebase");
    let output: Output = finish(child);
    assert_eq!(
        output.status.code(),
        Some(0),
        "the rebase must finish, not time out: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    remove(&fixture);
}

/// A foreign program's `index.lock` is Git's refusal:
/// the wrapped `git add` ends with the status and the words native `git add` gives for the same lock,
/// does not wait for it,
/// and leaves it where it is.
#[test]
fn a_foreign_index_lock_is_refused_as_native_git_refuses_it() {
    let fixture: Fixture = fixture("coordination-foreign-lock");
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
    commit_file(&fixture, repo.as_path(), "a.txt", "one\n");
    std::fs::write(repo.join("b.txt"), "two\n").expect("file to add");
    // A whole index in the lock keeps it: an empty or cut one that nothing holds is removed (`binary_dead_index_lock_tests.rs`).
    let whole: Vec<u8> = std::fs::read(repo.join(".git/index")).expect("the whole index");
    std::fs::write(repo.join(".git/index.lock"), whole)
        .expect("a lock nobody can be proven to hold");
    let wrapped_run: Observed = observe(
        wrapped(&fixture)
            .current_dir(&repo)
            .args(["add", "--", "b.txt"]),
        b"",
    );
    let native_run: Observed = run_direct(&fixture, repo.as_path(), &["add", "--", "b.txt"]);
    assert_eq!(native_run.code, Some(128), "{}", stderr_of(&native_run));
    assert_eq!(
        wrapped_run.code,
        native_run.code,
        "{}",
        stderr_of(&wrapped_run)
    );
    assert_eq!(
        stderr_of(&wrapped_run),
        stderr_of(&native_run),
        "Git's own words, and nothing of the wrapper's"
    );
    assert!(
        repo.join(".git/index.lock").exists(),
        "the foreign lock is left in place"
    );
    remove(&fixture);
}
