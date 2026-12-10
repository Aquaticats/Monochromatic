//! What:
//!  What a person reads from a commit the commit service refuses:
//!  the lines Git wrote for the commit it built,
//!  then the refusal,
//!  and what the refusal says stands of the commit that was built.
//! Why:
//!  On 2026-11-12 a `git commit --message … -- <paths>` on `main` exited 1 with Git's summary and change lines first
//!  and "Nothing in the repository changed."
//!  last,
//!  while the commit the summary named was in the object store (issue 6290).
//!  The summary is printed by the step that runs real Git in the scratch repository with the terminal attached
//!  (`the_commit_command/preparing_a_commit_and_running_the_git_it_needs/service_native.rs`,
//!  `build_with_git`),
//!  which is before the request reaches the service,
//!  so the control reads both streams through one pipe and says which line the terminal held first.
//!  The service is a stand-in,
//!  because a service that greets and then refuses the request it read is the one state a real service cannot be put
//!  in on demand (`binary_commit_when_the_service_stops_tests.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const run = refusedCommit(fixture, repo, ['commit', '--cleanup=scissors', '-m', 'built by git', '--', 'a.txt']);
//! expect(run.code).toBe(1);
//! expect(run.lines.indexOf(summaryLine)).toBeLessThan(run.lines.indexOf(refusalLine));
//! expect(refusalLine).toContain(theNameGitPrinted);
//! expect(refusalLine).not.toContain('Nothing in the repository changed.');
//! ```

use super::client_service::edited_repository;
use super::commit::{
    remove_settled,
    wrapped_commit,
};
use super::commit_when_the_service_stops::{
    Duty,
    StandIn,
    stand_in,
};
use super::support_observation_bound::draining;
/// The one reading of a command's own line that gives the bound its wait keeps.
use super::support_observation_bound::line_bound_of;
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_observation::Observed;
use crate::support_observation_bound_what_the_wait_answers_with::PIPE_GRACE;
use crate::support_pipes_and_pseudo_terminals::close_on_exec_pipe;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    run_wrapped,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use git_policy_cli::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_messages_what_a_failure_gives_a_person::NOTHING_CHANGED;
use std::os::fd::FromRawFd as _;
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
use std::sync::atomic::Ordering;
use std::time::Duration;

/// The commit of this file's controls that real Git builds:
/// `--cleanup=scissors` is an option the service does not build a commit from,
/// so the commit is built in the scratch repository and Git prints its own summary.
const A_COMMIT_GIT_BUILDS: &[&str] = &[
    "commit",
    "--cleanup=scissors",
    "-m",
    "built by git",
    "--",
    "a.txt",
];

/// The commit of this file's control of a commit no object was built for:
/// an ordinary message and no option the wrapper cannot serve itself.
const A_COMMIT_THE_SERVICE_BUILDS: &[&str] = &[
    "commit",
    "--quiet",
    "-m",
    "built by the service",
    "--",
    "a.txt",
];

/// How long the control waits for the last line the command wrote to arrive through the pipe.
/// Why:
///  The command has ended when this wait begins,
///  so what it wrote is already in the pipe and only this process's own reader thread has to hand it over,
///  and a loaded host may wake that thread late (`AGENTS.md` rule `SUF`).
///  A pipe whose end this control does not wait for is what makes the wait necessary:
///  the commit service a wrapper starts inherits its standard streams and outlives the command,
///  so the pipe stays open while the service it is.
///  This is thirty times the grace the shared reading of a command's pipes keeps.
const THE_LAST_LINE_ARRIVED: Duration = PIPE_GRACE.saturating_mul(30);

/// How often the control looks for the last line while it waits for it.
const A_LOOK_EVERY: Duration = Duration::from_millis(10);

/// The words every refusal of this kind begins with.
const WHAT_A_REFUSAL_BEGINS_WITH: &str = "The commit service could not finish this commit";

/// What:
///  The words a refusal of a commit Git built ends with,
///  which is the last thing the command writes before it ends.
/// Why:
///  The line a reader of this run needs is whole,
///  and a reading that stopped at the words a refusal begins with handed it back as the reader thread had it at that
///  instant:
///  on this host one run of this control printed the first 4,096 bytes of that line and not the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REFUSAL_END = 'gives it a branch. Run the commit again;';
/// ```
const WHAT_A_REFUSAL_ENDS_WITH: &str = "gives it a branch. Run the commit again;";

/// What one run of a wrapped commit showed its person:
/// the two streams as one,
/// in the order the wrapper wrote them,
/// and the status it ended with.
struct Shown {
    /// The status the command ended with,
    /// absent when a signal ended it.
    code: Option<i32>,
    /// Every line the command wrote,
    /// in the order it wrote them,
    /// as one stream.
    lines: Vec<String>,
}

impl Shown {
    /// The index of the first line holding `wanted`.
    /// # Panics
    ///  When no line holds it,
    ///  naming every line the command wrote.
    fn at(
        &self,
        wanted: &str,
    ) -> usize {
        return self
            .lines
            .iter()
            .position(|line| {
                return line.contains(wanted);
            })
            .unwrap_or_else(|| {
                panic!(
                    "no line holds {wanted:?}; the command wrote: {:?}",
                    self.lines
                )
            });
    }

    /// What:
    ///  The name Git printed for the commit it built,
    ///  read from the summary line Git writes,
    ///  `[<branch> <name>] <subject>`.
    /// Why:
    ///  The name the refusal must carry is the one the line above it already showed,
    ///  so the control takes it from that line and from nowhere else.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const name = summary.replace(/^\[[^\]]+ /, '').replace(/\].*$/, '');
    /// ```
    fn the_name_git_printed(&self) -> String {
        let summary: &String = &self.lines[self.at("[main ")];
        let after_branch: &str = summary
            .split_once(' ')
            .expect("a summary line names the branch after its opening bracket")
            .1;
        let name: &str = after_branch
            .split_once(']')
            .expect("a summary line closes the branch and the name with a bracket")
            .0;
        return name.to_string();
    }
}

/// What:
///  The bytes the command wrote,
///  once the line that ends a refusal has arrived.
/// Why:
///  The refusal is the last line the command writes before it ends,
///  so the stream is complete when that line is here,
///  and waiting for the pipe's end would wait for a commit service that inherits the command's streams and outlives it.
///  The reading is bounded,
///  because the news of the line comes from a thread of the test process,
///  which a loaded host may wake late.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settled = (bytes) => { const until = Date.now() + WAIT; while (!bytes().includes(REFUSAL) && Date.now() < until) sleep(10); return bytes(); };
/// ```
fn the_stream_settled(kept: &std::sync::Arc<std::sync::Mutex<Vec<u8>>>) -> String {
    let until: std::time::Instant = std::time::Instant::now() + THE_LAST_LINE_ARRIVED;
    loop {
        let text: String = String::from_utf8_lossy(
            kept.lock()
                .expect("the bytes of the commit's one stream")
                .as_slice(),
        )
        .into_owned();
        if text.contains(WHAT_A_REFUSAL_ENDS_WITH) || std::time::Instant::now() >= until {
            return text;
        }
        std::thread::sleep(A_LOOK_EVERY);
    }
}

/// What:
///  Run one wrapped commit with its standard output and its standard error written into one pipe,
///  and read that one stream.
/// Why:
///  The question this file asks is which line a terminal held first,
///  and two pipes answer nothing about that:
///  the wrapper's own refusal goes to standard error while Git's summary goes to standard output,
///  and only one stream keeps the order of the two writes.
///  A pipe hands its bytes to its reader in the order they were written,
///  so the lines arrive in this control as the terminal showed them.
///  The command is bounded by its own line (`wrapped_commit` puts `timeout` in front of it),
///  and the read of the pipe is bounded in `the_stream_settled`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shown = (fixture, repo, args) => { const [read, write] = aPipe(); const child = spawn(commit, { stdout: write, stderr: write }); const lines = drain(read); child.wait(); return { code: child.code, lines: settled(lines) }; };
/// ```
fn shown(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
    runtime: &Path,
) -> Shown {
    let mut command: Command = wrapped_commit(fixture, repo, arguments);
    command.env("XDG_RUNTIME_DIR", runtime);
    let ends: [libc::c_int; 2] = close_on_exec_pipe();
    // What: `File::from_raw_fd` takes the ownership of one descriptor into a `File`, which closes it when it goes.
    // Why:  The two descriptors the pipe call made belong to this process, and nothing else would close them.
    // SAFETY: the pipe call answered two open descriptors of this process, and each is taken exactly once here.
    let read_end: std::fs::File = unsafe { std::fs::File::from_raw_fd(ends[0]) };
    // SAFETY: as above, for the writing end of the same pipe.
    let write_end: std::fs::File = unsafe { std::fs::File::from_raw_fd(ends[1]) };
    // What: `try_clone` makes a second descriptor of the same open file, which is the same pipe.
    // Why:  A command's standard output and standard error are two descriptors, and one pipe needs two of them.
    let second_end: std::fs::File = write_end
        .try_clone()
        .expect("a second handle of the same pipe");
    command
        .stdin(Stdio::null())
        .stdout(Stdio::from(write_end))
        .stderr(Stdio::from(second_end));
    // What: The reading of the pipe starts before the command does.
    // Why:  A command that fills the pipe must never be held by this control, and both handles of the writing end go to
    //       the child, so the bytes of the two streams arrive in one order.
    let (kept, _ended) = draining(read_end);
    let child: Child = spawn_owned(&mut command).expect("the wrapped commit starts");
    // What: the bound the wrapped commit's own line states, read from that line.
    // Why:  the commit runs under `timeout --signal=KILL 120`, and the wait below ends it at the figure its line
    //       already carries rather than one typed here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = lineBoundOf(command).kept;
    // ```
    let bound: Duration = line_bound_of(&command).kept;
    // What: `wait_within` waits for the wrapped commit under `bound` and ends it at that bound, answering its status.
    // Why:  `Child::wait` waits with no end, and a commit that never answers would hold this control and the whole suite.
    //       This control reads only the status here: the two streams arrive through the one pipe `draining` reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = waitWithin(child, bound);
    // ```
    let status: ExitStatus =
        monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(child, bound)
            .expect("the wrapped commit ends within the bound its own line states");
    let text: String = the_stream_settled(&kept);
    return Shown {
        code: status.code(),
        lines: text.lines().map(String::from).collect(),
    };
}

/// What:
///  A commit Git builds that the service refuses prints Git's summary first,
///  and then a refusal that says what stands of it:
///  the commit was built,
///  no reference names it,
///  it is in the store,
///  and the person can keep it.
/// Why:
///  This is the whole of issue 6290:
///  the terminal held `[main <name>] <subject>` before the refusal (the trace the issue left open),
///  the built commit's object was in the store,
///  and the last line the person read said nothing in the repository changed.
///  The name the refusal carries is the one Git printed,
///  which is what lets a person find the object,
///  and the wrapper's own `git cat-file` is the read the refusal's words rest on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = head(); const standIn = standIn(fixture, repo, 'refuse'); const run = refusedCommit(...);
/// expect(run.code).toBe(1); expect(summaryAt).toBeLessThan(refusalAt); expect(name).toBeIn(refusal);
/// expect(await git(['cat-file','-t',name])).toBe('commit'); expect(head()).toBe(before);
/// ```
#[test]
fn a_commit_git_builds_that_the_service_refuses_says_what_stands_of_it() {
    let fixture: Fixture = fixture("refused-commit-git-built");
    let repo: PathBuf = edited_repository(&fixture);
    let before: String = git_head(&fixture, repo.as_path());
    let stand_in: StandIn = stand_in(&fixture, repo.as_path(), Duty::ReadsAndRefuses);
    let run: Shown = shown(
        &fixture,
        repo.as_path(),
        A_COMMIT_GIT_BUILDS,
        stand_in.runtime.as_path(),
    );
    assert_eq!(
        run.code,
        Some(1),
        "a commit the service refuses fails: {:?}",
        run.lines
    );
    assert!(
        stand_in.read_all.load(Ordering::SeqCst),
        "the stand-in read the commit's request and refused it: {:?}",
        run.lines
    );
    // What the terminal held: Git's own summary of the commit it built, then the refusal.
    let summary_at: usize = run.at("[main ");
    let refusal_at: usize = run.at(WHAT_A_REFUSAL_BEGINS_WITH);
    assert!(
        summary_at < refusal_at,
        "the terminal held Git's summary (line {summary_at}) before the refusal (line {refusal_at}): {:?}",
        run.lines
    );
    // What: The whole of what the terminal held, so a reader of this run's log reads the lines this control is about.
    // Why:  The claim is about two of the lines and their order, and a log that dropped both would say nothing.
    println!("what a refused commit showed:\n{}", run.lines.join("\n"));
    let before_the_refusal: &[String] = &run.lines[..refusal_at];
    assert!(
        before_the_refusal
            .iter()
            .any(|line| return line.contains("file changed")),
        "the terminal held Git's change lines before the refusal: {before_the_refusal:?}"
    );
    let name: String = run.the_name_git_printed();
    let refusal: &String = &run.lines[refusal_at];
    assert!(
        !refusal.contains(NOTHING_CHANGED),
        "a refusal beside a commit object must not say nothing changed: {refusal}"
    );
    assert!(
        refusal.contains(name.as_str()),
        "the refusal names the commit Git printed, {name}: {refusal}"
    );
    assert!(
        refusal.contains("was built") && refusal.contains("no branch names it"),
        "the refusal says the commit was built and that no branch names it: {refusal}"
    );
    // The object the refusal names is in the repository, and the wrapper's own read of it answers.
    let read: Observed = run_wrapped(&fixture, repo.as_path(), &["cat-file", "-t", name.as_str()]);
    assert_eq!(
        read.code,
        Some(0),
        "the commit the refusal names is in the store: {}",
        String::from_utf8_lossy(read.stderr.as_slice())
    );
    assert_eq!(
        String::from_utf8_lossy(read.stdout.as_slice()).trim(),
        "commit",
        "the object Git's summary named is a commit"
    );
    assert_eq!(
        git_head(&fixture, repo.as_path()),
        before,
        "no branch names the commit: the branch did not move"
    );
    // What: The two commands the refusal names are the wrapper's own, and both answer.
    // Why:  A remedy a person cannot run through the `git` they type is no remedy,
    //       and the branch the second command writes is the one the object is then named by.
    // What: the read the refusal names ends its options before the name, as every printed command of this crate does.
    // Why:  the source guard holds every printed command to that, and the name a commit id may not begin with a dash is
    //       the same command either way (issue 6289; `checking_the_source_tree_against_the_rules/every_printed_command_ends_its_options_first_tests.rs`).
    assert!(
        refusal.contains(&format!("git show -- {name}")),
        "the refusal names the read of the commit: {refusal}"
    );
    assert!(
        refusal.contains(&format!("refs/heads/<the name you want> {name}")),
        "the refusal names the command that gives the commit a branch: {refusal}"
    );
    // What: The refusal whole, so this run's log holds the line the claims above are about.
    // Why:  An earlier run of this control printed the first 402 bytes of it and the log kept no line the reader could
    //       check the end of.
    println!("the refusal, whole: {refusal}");
    let read_it: Observed =
        run_wrapped(&fixture, repo.as_path(), &["show", "--stat", name.as_str()]);
    assert_eq!(
        read_it.code,
        Some(0),
        "the wrapper's own `git show` reads the commit the refusal names: {}",
        String::from_utf8_lossy(read_it.stderr.as_slice())
    );
    let named: String = String::from("kept-by-hand");
    let given: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "update-ref",
            format!("refs/heads/{named}").as_str(),
            name.as_str(),
        ],
    );
    assert_eq!(
        given.code,
        Some(0),
        "the wrapper's own `git update-ref` gives the commit a branch: {}",
        String::from_utf8_lossy(given.stderr.as_slice())
    );
    assert_eq!(
        git_head_of(
            &fixture,
            repo.as_path(),
            format!("refs/heads/{named}").as_str()
        ),
        String::from_utf8_lossy(
            git(&fixture, repo.as_path(), &["rev-parse", name.as_str()])
                .stdout
                .as_slice()
        )
        .trim(),
        "the branch the refusal's command writes names the commit Git printed"
    );
    remove_settled(&fixture);
}

/// What:
///  A commit the service builds itself and then refuses is refused in the words it always had:
///  no object was built for it,
///  so the ending says nothing in the repository changed and names no commit.
/// Why:
///  The sentence is one text for every refusal of that kind unless a commit object exists,
///  and this control keeps it that way:
///  the refusal of a commit whose object does not exist still ends with it,
///  and names no commit because there is none to name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = refusedCommit(fixture, repo, ['commit','--quiet','-m','built by the service','--','a.txt']);
/// expect(refusal).toBe(render({ kind: 'unavailable' }));
/// ```
#[test]
fn a_commit_the_service_builds_and_refuses_keeps_the_sentence_without_a_commit() {
    let fixture: Fixture = fixture("refused-commit-service-built");
    let repo: PathBuf = edited_repository(&fixture);
    let before: String = git_head(&fixture, repo.as_path());
    let stand_in: StandIn = stand_in(&fixture, repo.as_path(), Duty::ReadsAndRefuses);
    let run: Shown = shown(
        &fixture,
        repo.as_path(),
        A_COMMIT_THE_SERVICE_BUILDS,
        stand_in.runtime.as_path(),
    );
    assert_eq!(
        run.code,
        Some(1),
        "a commit the service refuses fails: {:?}",
        run.lines
    );
    let refusal_at: usize = run.at(WHAT_A_REFUSAL_BEGINS_WITH);
    assert_eq!(
        run.lines[refusal_at],
        render(&ClientFailure::Unavailable {
            built: None,
            cause: None
        }),
        "a refusal of a commit no object was built for keeps its own words: {:?}",
        run.lines
    );
    assert!(
        run.lines[refusal_at].ends_with(NOTHING_CHANGED),
        "it ends with the sentence that nothing changed: {:?}",
        run.lines[refusal_at]
    );
    assert_eq!(
        git_head(&fixture, repo.as_path()),
        before,
        "no commit was made"
    );
    remove_settled(&fixture);
}

/// The commit one reference of a repository is at.
fn git_head_of(
    fixture: &Fixture,
    repo: &Path,
    reference: &str,
) -> String {
    let output: std::process::Output = git(fixture, repo, &["rev-parse", "--verify", reference]);
    return String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_string();
}

/// The commit a worktree's branch is at.
fn git_head(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    let output: std::process::Output = git(fixture, repo, &["rev-parse", "HEAD"]);
    return String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_string();
}
