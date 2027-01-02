//! What:
//!  A landed commit whose wrapper was killed between promoting its held push and waking the service.
//! Why:
//!  The promotion makes the record runnable and nothing has been told about it,
//! so two promises meet here:
//! a service that starts runs the work with no commit needed,
//! and every command names a push that is still waiting
//!  (`SPEC.md`,
//! "After landing",
//! and `service_server_work_loop.rs`).
//! Both are checked against real Git and a real bare remote:
//! the commit is not on the remote after the kill,
//! the next command says it is queued,
//! and a service that starts pushes it with no further commit.
//! The bare remote writes down every push it takes,
//! with the processes that carried it,
//! so a control can say which process pushed:
//!  a commit service the fixture started,
//! or the process tree of the command itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! killTheWrapperAfterPromote(); expect(await status()).toContain('is queued for its push'); restartTheService(); await untilOnRemote();
//! ```

use super::commit::remove_settled;
/// The harness's own reading of the bound one command's line states.
use super::support_observation_bound::line_bound_of;
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_fixture_service_start::{
    service_runtime_of,
    start_fixture_service,
    start_the_service,
    stop_the_service,
};
use crate::support_observation::Observed;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_wrapped,
};
use git_policy_cli::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_queued_push_notices::PUSH_QUEUED_AFTER;
use git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    PENDING,
    state_directory,
};
use git_policy_cli::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::{
    Activation,
    ClientConfig,
};
use git_policy_cli::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_wake::wake;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_for;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::AFTER_PROMOTE;
use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};
use std::time::{
    Duration,
    Instant,
};

/// The longest a control waits for anything,
/// far beyond what a healthy run needs.
const PATIENCE: Duration = Duration::from_secs(60);

/// A repository with one tracked file,
/// a bare remote that has the branch,
/// and a service the commits go through.
pub(super) struct Setup {
    pub(super) fixture: Fixture,
    pub(super) repo: PathBuf,
    pub(super) remote: PathBuf,
}

pub(super) fn setup(name: &str) -> Setup {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let remote: PathBuf = fixture.root.join("remote.git");
    git(
        &fixture,
        fixture.root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            remote.to_str().expect("UTF-8"),
        ],
    );
    std::fs::write(repo.join("a.txt"), "base\n").expect("a");
    git(&fixture, &repo, &["add", "a.txt"]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=base"]);
    git(
        &fixture,
        &repo,
        &["remote", "add", "origin", remote.to_str().expect("UTF-8")],
    );
    git(
        &fixture,
        &repo,
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    // What: The remote writes down every push it takes from here on, with the processes that carried it.
    // Why:  the control after the kill is about the command's own push and the one a service makes, and only the
    //       remote's own record tells them apart (`pushes_a_command_carried`). The push above is the fixture's own and
    //       stands before the record, so the record holds no push this fixture did not make after it.
    record_every_push_the_remote_takes(&fixture, remote.as_path());
    let service = start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    return Setup {
        fixture,
        repo,
        remote,
    };
}

pub(super) fn git_dir(setup: &Setup) -> PathBuf {
    return setup.repo.join(".git");
}

/// What:
///  Commits `content` to `a.txt` and ends the wrapper at the instant after its push was promoted,
/// so the record is runnable and nothing was woken for it.
/// Why:
///   The fault point is the only way to stand inside that window;
/// it is inert unless the variable names it,
/// so no command of a person reaches it.
fn commit_and_die_after_promote(
    setup: &Setup,
    content: &str,
) -> String {
    std::fs::write(setup.repo.join("a.txt"), content).expect("edit");
    let mut command: Command = super::commit::wrapped_commit(
        &setup.fixture,
        setup.repo.as_path(),
        &["commit", "--quiet", "-m", content.trim(), "--", "a.txt"],
    );
    command.env("XDG_RUNTIME_DIR", service_runtime_of(&setup.fixture));
    command.env(
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::FAULT_VARIABLE,
        AFTER_PROMOTE,
    );
    // The bound is the one the command's own line states (`COMMIT_BOUND_SECONDS`, through `wrapped_commit`), read by the
    //  harness's own reader of that line, so this wait ends the commit where its line's `timeout` does.
    let within: Duration = line_bound_of(&command).kept;
    let output: Output =
        output_of_within_bound(&mut command, within).expect("the wrapped commit runs");
    assert!(
        !output.status.success(),
        "the wrapper was killed at the fault point: {:?}",
        output.status
    );
    let named = git(&setup.fixture, &setup.repo, &["rev-parse", "HEAD"]);
    return String::from_utf8_lossy(&named.stdout).trim().to_string();
}

/// The push record the killed wrapper left runnable,
/// as the queue holds it.
fn pending_push_records(setup: &Setup) -> Vec<String> {
    let pending: PathBuf =
        state_directory(work_directory(git_dir(setup).as_path()).as_path(), PENDING);
    let mut names: Vec<String> = std::fs::read_dir(pending)
        .map(|listing| {
            return listing
                .flatten()
                .map(|entry| {
                    return entry.file_name().to_string_lossy().into_owned();
                })
                .collect();
        })
        .unwrap_or_default();
    names.retain(|name| {
        return name.starts_with("push-");
    });
    return names;
}

/// Whether the bare remote holds `commit`.
/// The question is asked of real Git and a "no" is an answer,
/// not a failure of the command.
pub(super) fn remote_has(
    setup: &Setup,
    commit: &str,
) -> bool {
    let mut asking: Command = crate::support_native_git_command::direct(&setup.fixture);
    asking.current_dir(setup.remote.as_path()).args([
        "cat-file",
        "-e",
        format!("{commit}^{{commit}}").as_str(),
    ]);
    // The bound is the one the command's own line states (`NATIVE_GIT_BOUND_SECONDS`, the supervisor's shared
    //  backstop), read by the harness's own reader of that line, so this wait ends the query where the line does.
    let within: Duration = line_bound_of(&asking).kept;
    let asked: Output = output_of_within_bound(&mut asking, within).expect("real Git answers");
    return asked.status.success();
}

pub(super) fn wait_until(
    what: &str,
    condition: &dyn Fn() -> bool,
) {
    let began: Instant = Instant::now();
    while !condition() {
        assert!(began.elapsed() < PATIENCE, "never happened: {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn stderr_of(observed: &Observed) -> String {
    return String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
}

/// What:
///  Runs a wrapped command and reads it without waiting for the after-commit work to settle.
/// Why:
///   `run_wrapped` waits for the service to settle the repository's records,
/// and this control is about a record
///  that nothing has settled:
/// the wait would time out and fail the control for the state it checks.
fn run_without_settling(
    setup: &Setup,
    arguments: &[&str],
) -> Observed {
    let mut command: Command =
        super::commit::wrapped_commit(&setup.fixture, setup.repo.as_path(), arguments);
    command.env("XDG_RUNTIME_DIR", service_runtime_of(&setup.fixture));
    // What: The command writes down its own process number before any step of it runs.
    // Why:  the remote's record names the processes that carried a push, and the command's own number is what tells a
    //  push of its process tree from a service's (`pushes_a_command_carried`). The file stays open here so the number is
    //  written while this call holds the descriptor, and `_numbers` is kept for that reason alone.
    let _numbers: std::fs::File = give_the_command_a_place_to_say_its_number(setup, &mut command);
    // The bound is the one the command's own line states (`COMMIT_BOUND_SECONDS`, through `wrapped_commit`), read by the
    //  harness's own reader of that line, so this wait ends the command where its line's `timeout` does.
    let within: Duration = line_bound_of(&command).kept;
    let output: Output =
        output_of_within_bound(&mut command, within).expect("the wrapped command runs");
    return Observed {
        code: output.status.code(),
        stdout: output.stdout,
        stderr: output.stderr,
    };
}

/// The file the bare remote's `pre-receive` hook appends to,
/// in the fixture's own folder.
/// Why a file beside the fixture and not the remote's own state:
///  the remote can say whether it holds the commit and never which process put it there,
///  and the question these controls ask is who pushed.
const WHAT_PUSHED: &str = "what-pushed";

/// The file each command these controls run writes its own process number into,
/// in the fixture's own folder.
const COMMAND_NUMBERS: &str = "command-numbers";

/// How many bytes one command's number takes,
/// which is the width of the type the kernel hands a process its own number in.
const ONE_NUMBER: usize = std::mem::size_of::<libc::pid_t>();

/// What:
///  How many processes above the remote's hook one push's record follows.
/// Why:
///  what a control matches is the command's place in the chain,
///  and a command stands a few processes above the hook:
///  the hook's own shell,
///  `git receive-pack`,
///  the pushing Git,
///  and the `timeout` of a wrapped command;
///  this window is twice that,
///  and the walk stops at the first process of the machine by itself when the chain is shorter.
///  The window is not a claim that a chain is shorter:
///  a guest runs everything under layers of its own (`sudo`,
///  `runuser`,
///  `timeout`,
///  a shell,
///  the test runner),
///  which stand *above* the command and filled this window in the log of a red run of 2026-12-08,
///  so the cut is what a corrupted `stat` cannot outlast and never what hides the command,
///  whose place is nearer the hook.
const PROCESSES_ABOVE_THE_HOOK: usize = 12;

/// What:
///  The bare remote's `pre-receive` hook,
///  as the shell reads it.
/// Why:
///  the remote is the one place a push is known by the process that made it,
///  and it is one block for each push:
/// `push` opens the block,
/// `by <number> <parent> <group> <name>` is one process of the push's own tree,
///  its nearest ancestor first,
/// and `ref <old> <new> <name>` is one ref the push asked the remote to take.
/// The words come from `/proc/<pid>/stat`,
///  whose name field is read between the first `(` and the last `)`,
///  because that field may hold both characters.
/// `__RECORD__` and `__ABOVE__` are the file and the depth the fixture gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // for each push: appendOnce(['push', ...processesAbove(process.ppid, 12), ...refs])
/// ```
const RECORDING_HOOK: &str = r#"#!/bin/sh
record='__RECORD__'
refs=
while read -r old new ref; do
refs="${refs}ref $old $new $ref
"
done
chain=
pid=$PPID
steps=0
while [ -n "$pid" ] && [ "$pid" != 0 ] && [ "$steps" -lt __ABOVE__ ]; do
stat_line=
read -r stat_line < "/proc/$pid/stat" || break
name=${stat_line#*(}
name=${name%%)*}
rest=${stat_line##*)}
set -- $rest
chain="by $pid $2 $3 $name
${chain}"
pid=$2
steps=$((steps + 1))
done
printf 'push\n%s%s' "$chain" "$refs" >> "$record"
exit 0
"#;

/// What:
///  Ask the bare remote to write down every push it takes:
///  the refs it was asked to take and the processes that carried them.
/// Why:
///  a read of the remote after a command cannot say who pushed,
///  and two kinds of process of this fixture can:
///  a commit service the command woke or the fixture started,
///  and the command's own process tree.
///  `pre-receive` runs inside the push's own tree,
///  so one line there names the pusher and every process above it,
///  and the record answers the question without a clock.
/// The hook starts no program,
///  writes nothing to any stream,
///  and exits zero,
///  so a push it writes down is a push the remote took.
fn record_every_push_the_remote_takes(
    fixture: &Fixture,
    remote: &Path,
) {
    let hooks: PathBuf = remote.join("hooks");
    std::fs::create_dir_all(hooks.as_path()).expect("the remote's hooks folder");
    let record: PathBuf = fixture.root.join(WHAT_PUSHED);
    // A fixture's root holds no quote, which is what lets this path stand inside a quoted shell word.
    let source: String = RECORDING_HOOK
        .replace("__RECORD__", record.display().to_string().as_str())
        .replace("__ABOVE__", PROCESSES_ABOVE_THE_HOOK.to_string().as_str());
    let hook: PathBuf = hooks.join("pre-receive");
    std::fs::write(hook.as_path(), source.as_str()).expect("the hook's source");
    std::fs::set_permissions(hook.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("the hook's mode");
}

/// What:
///  Gives `command` the place where it writes its own process number,
///  and answers the file the numbers of this fixture's commands arrive in.
/// Why:
///  the remote's record names the processes that carried a push and no more,
///  and the one number that tells a command's own tree from a service's is the command's own:
///  the harness reads a command's output and never its child,
///  and a service of this fixture may push before the command runs or long after it answered.
///  The number is written in the child between the fork and the exec,
///  so no step of the wrapper runs before it,
///  and one write appended under `O_APPEND` is one the kernel keeps whole,
///  so two commands started at once cannot mix theirs.
fn give_the_command_a_place_to_say_its_number(
    setup: &Setup,
    command: &mut Command,
) -> std::fs::File {
    let numbers: std::fs::File = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(setup.fixture.root.join(COMMAND_NUMBERS))
        .expect("the file a command's own number goes to");
    let written_to: std::os::fd::RawFd = std::os::fd::AsRawFd::as_raw_fd(&numbers);
    // SAFETY: the closure runs in the child between the fork and the exec, reads no memory this process shares, and calls
    //  only `getpid` and `write`, which are async-signal-safe, on a descriptor the child inherited.
    unsafe {
        let _registered: &mut Command = command.pre_exec(move || {
            let own: libc::pid_t = libc::getpid();
            let bytes: [u8; std::mem::size_of::<libc::pid_t>()] = own.to_ne_bytes();
            let _written: libc::ssize_t =
                libc::write(written_to, bytes.as_ptr().cast(), bytes.len());
            return Ok(());
        });
    }
    return numbers;
}

/// One push the bare remote took,
/// as its own hook wrote it down.
struct RecordedPush {
    /// The processes that carried it,
    /// the hook's nearest ancestor first.
    carried_by: Vec<CarryingProcess>,
    /// The refs it asked the remote to take,
    /// each as `<new> <name>`.
    taken: Vec<String>,
}

/// One process in the record of a push.
struct CarryingProcess {
    /// Its number.
    number: libc::pid_t,
    /// The number of the process that started it.
    parent: libc::pid_t,
    /// The name the kernel gives it,
    /// as `/proc/<pid>/stat` spells it.
    name: String,
}

impl RecordedPush {
    /// Whether this push asked the remote to take `commit`.
    fn it_took(
        &self,
        commit: &str,
    ) -> bool {
        return self.taken.iter().any(|taken| {
            return taken.split_whitespace().next() == Some(commit);
        });
    }

    /// What to print about this push:
    /// the refs it took and the processes that carried it.
    fn describe(&self) -> String {
        let mut lines: Vec<String> = vec![format!("a push that took {}", self.taken.join(", "))];
        for process in &self.carried_by {
            lines.push(format!(
                "carried by {} ({}, started by {})",
                process.number, process.name, process.parent
            ));
        }
        return lines.join("; ");
    }
}

/// What:
///  The pushes the bare remote's hook has written down.
/// Why:
///  the record is the remote's own account of what reached it,
///  so a control reads who pushed instead of asking the clock.
fn pushes(setup: &Setup) -> Vec<RecordedPush> {
    let record: PathBuf = setup.fixture.root.join(WHAT_PUSHED);
    let Ok(written) = std::fs::read(record.as_path()) else {
        return Vec::new();
    };
    let mut pushes: Vec<RecordedPush> = Vec::new();
    for line in String::from_utf8_lossy(written.as_slice()).lines() {
        if line == "push" {
            pushes.push(RecordedPush {
                carried_by: Vec::new(),
                taken: Vec::new(),
            });
            continue;
        }
        let Some(push) = pushes.last_mut() else {
            continue;
        };
        if let Some(rest) = line.strip_prefix("by ") {
            // `by <number> <parent> <group> <name>`; the name is the rest of the line, because it may hold spaces.
            let mut fields = rest.splitn(4, ' ');
            let number: libc::pid_t = fields
                .next()
                .expect("the hook writes a process's number")
                .parse()
                .expect("the kernel writes a process's number as digits");
            let parent: libc::pid_t = fields
                .next()
                .expect("the hook writes a process's parent")
                .parse()
                .expect("the kernel writes a process's parent as digits");
            let _group: &str = fields.next().expect("the hook writes a process's group");
            let name: &str = fields.next().unwrap_or_default();
            push.carried_by.push(CarryingProcess {
                number,
                parent,
                name: name.to_string(),
            });
        } else if let Some(rest) = line.strip_prefix("ref ") {
            let mut fields = rest.split(' ');
            let _old: Option<&str> = fields.next();
            let new: &str = fields
                .next()
                .expect("the hook writes a ref's old object, its new one and its name");
            let name: &str = fields
                .next()
                .expect("the hook writes a ref's old object, its new one and its name");
            push.taken.push(format!("{new} {name}"));
        }
    }
    return pushes;
}

/// What:
///  The process numbers of the commands these controls started,
///  each written by the command itself before it became the wrapper.
/// Why:
///  a chain that holds one of these numbers is a chain of a command's own process tree,
///  which is what a push from the command itself is,
///  and no other process of this fixture carries it:
///  a service the fixture started has its own number,
///  and one the command started is detached from it.
/// A number is compared only inside one control's run,
///  and the kernel would have to hand out its whole pid space again within it
///  for a stale number to name another process.
fn command_numbers(setup: &Setup) -> Vec<libc::pid_t> {
    let Ok(written) = std::fs::read(setup.fixture.root.join(COMMAND_NUMBERS)) else {
        return Vec::new();
    };
    let (numbers, _rest): (&[[u8; ONE_NUMBER]], &[u8]) = written.as_chunks::<{ ONE_NUMBER }>();
    return numbers
        .iter()
        .map(|bytes| return libc::pid_t::from_ne_bytes(*bytes))
        .collect();
}

/// What:
///  The pushes that carried `commit` and that a process of one of these commands carried:
///  the ones a command's own process tree made.
/// Why:
///  the two acts the queued line separates are the command's own push and the one a service makes later,
///  and the remote's record names the process that made each push and every process above it,
///  so this answer is the same whatever a service does and however soon it does it.
fn pushes_a_command_carried(
    setup: &Setup,
    commit: &str,
) -> Vec<String> {
    let numbers: Vec<libc::pid_t> = command_numbers(setup);
    return pushes(setup)
        .iter()
        .filter(|push| return push.it_took(commit))
        .filter(|push| {
            return push
                .carried_by
                .iter()
                .any(|process| return numbers.contains(&process.number));
        })
        .map(RecordedPush::describe)
        .collect();
}

/// What:
///  The command after the kill says the commit's push is queued,
///  and the command's own process tree pushed nothing.
/// Why:
///   `SPEC.md` accepts a record left for the next wake only when the line the person reads says the push is queued,
/// and here the command that would have said it was killed.
/// The line comes from the record itself,
/// so it is said while the record waits and no longer.
/// The service is ended before the record is aged,
/// because a running service now finds the record by itself within `LOOK_AGAIN_AFTER` and pushes it,
/// and this control is about the words of a record that still waits.
/// The command's own construction starts a service again,
/// which may push the aged record before the command runs or after it has answered,
///  so what the service does is not asserted and what the command itself did is,
/// by the remote's own record of the processes that carried each push it took.
#[test]
fn the_command_after_the_kill_says_the_push_is_queued() {
    let setup: Setup = setup("push-queued-after-promote");
    let commit: String = commit_and_die_after_promote(&setup, "one\n");
    assert_eq!(
        pending_push_records(&setup).len(),
        1,
        "the promotion left one runnable record"
    );
    assert!(
        !remote_has(&setup, commit.as_str()),
        "nothing pushed the commit: the wake never happened"
    );
    // A record that has just been queued is a push in flight, not a push that waits: the line is said once the bound is past.
    let early: Observed = run_without_settling(&setup, &["status", "--short"]);
    assert!(
        !stderr_of(&early).contains(commit.as_str()),
        "a record younger than the bound is not named: {}",
        stderr_of(&early)
    );
    // The service that would take the record ends here, so the record keeps waiting while it is aged, as one a service that
    //  went away left. A record older than the naming bound is then the state the line speaks of.
    stop_the_service(&setup.fixture);
    let pending: PathBuf =
        state_directory(work_directory(git_dir(&setup).as_path()).as_path(), PENDING)
            .join(pending_push_records(&setup)[0].as_str());
    // The wait is made by the clock rather than by sleeping the bound: the record is aged, and everything else is real.
    let aged: std::time::SystemTime =
        std::time::SystemTime::now() - PUSH_QUEUED_AFTER - Duration::from_secs(1);
    std::fs::File::options()
        .write(true)
        .open(pending.as_path())
        .expect("the record opens")
        .set_modified(aged)
        .expect("the record is aged");
    let said: Observed = run_without_settling(&setup, &["status", "--short"]);
    let text: String = stderr_of(&said);
    assert_eq!(said.code, Some(0), "{text}");
    assert!(
        text.contains(commit.as_str()),
        "the line names the commit: {text}"
    );
    assert!(
        text.contains("is queued for its push from refs/heads/main"),
        "the line says the push is queued: {text}"
    );
    assert!(
        text.contains("has not been made yet"),
        "and that it has not been made: {text}"
    );
    assert!(
        text.contains("needs no further commit"),
        "and that the service needs no further commit: {text}"
    );
    // What: no push of the commit came from the command's own process tree.
    // Why:  the act the line separates from the push a service makes is the command's own push, and a service the
    //  command's construction started may have pushed the aged record already or may do it a moment from now: a read of
    //  the remote here measures this host's scheduling and never what the command did. The remote's own record names the
    //  processes that carried every push it took, so this answer is the same whenever the service acts.
    let by_the_command: Vec<String> = pushes_a_command_carried(&setup, commit.as_str());
    assert!(
        by_the_command.is_empty(),
        "the command's own process tree pushed nothing, and these pushes a command's own number carried: {}",
        by_the_command.join(" | ")
    );
    remove_settled(&setup.fixture);
}

/// What:
///  The line a waiting push is named with says what was looked at about who makes it,
/// and how long it has waited.
/// Why:
///   The words are the only place a person learns whether anything is looking at the record;
/// a line that concluded something from the wait alone,
/// or hid it,
/// would say more or less than was looked at.
/// The wait is read from the record's own age,
/// so it cannot drift from what it names.
#[test]
fn the_queued_line_says_what_was_looked_at_and_how_long_the_record_has_waited() {
    let setup: Setup = setup("push-queued-line-words");
    let commit: String = commit_and_die_after_promote(&setup, "one\n");
    stop_the_service(&setup.fixture);
    let pending: PathBuf =
        state_directory(work_directory(git_dir(&setup).as_path()).as_path(), PENDING)
            .join(pending_push_records(&setup)[0].as_str());
    // Waiting longer than the bound the service looks in, and longer than the bound a record must pass to be named at all.
    let waited: Duration = PUSH_QUEUED_AFTER + Duration::from_secs(2 * 60);
    let aged: std::time::SystemTime = std::time::SystemTime::now() - waited;
    std::fs::File::options()
        .write(true)
        .open(pending.as_path())
        .expect("the record opens")
        .set_modified(aged)
        .expect("the record is aged");
    // What: the remote does not hold the commit, read while the service is stopped.
    // Why:  the sentence is about a record no service pushed, and only the state before the command that wakes a
    //  service from its stop is that: the record is eligible the moment one looks at the queue, so a read after the
    //  command measures how fast this host scheduled that service rather than what the command said. The command's own
    //  answer is held to naming the record queued by the assertions below.
    assert!(
        !remote_has(&setup, commit.as_str()),
        "nothing pushed it while no service ran"
    );
    let said: Observed = run_without_settling(&setup, &["status", "--short"]);
    let text: String = stderr_of(&said);
    assert!(
        text.contains(commit.as_str()),
        "the line names the commit: {text}"
    );
    // What: the command woke a service that its own construction started, and the line says that and nothing more.
    // Why:  a long wait proves nothing about a service, so no sentence concludes one from it.
    assert!(
        text.contains("has just read this command's wake"),
        "the line says what was looked at: {text}"
    );
    assert!(
        !text.contains("no service has looked"),
        "and concludes nothing from the wait: {text}"
    );
    assert!(
        text.contains("has waited"),
        "the line says how long the record has waited: {text}"
    );
    assert!(
        text.contains(
            git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::the_references_kept_for_unlanded_commits::kept_reference_words::age_words(waited.as_millis())
                .as_str()
        ),
        "and gives the wait as it is: {text}"
    );
    // What: no push of the commit came from the command's own process tree.
    // Why:  the read above says the push had not been made when the command began, and this says the command did not make
    //  it: the service the command's construction started may push the aged record at any moment now, so a read of the
    //  remote here would measure this host's scheduling. The remote's own record names the processes that carried every
    //  push it took, so this answer is the same whenever the service acts.
    let by_the_command: Vec<String> = pushes_a_command_carried(&setup, commit.as_str());
    assert!(
        by_the_command.is_empty(),
        "the command's own process tree pushed nothing, and these pushes a command's own number carried: {}",
        by_the_command.join(" | ")
    );
    remove_settled(&setup.fixture);
}

/// What:
///  One script runs several Git commands,
/// and the queued line is said to it once;
/// the next script is told again.
/// Why:
///   Each command of a script is its own process,
/// and each said the same line.
/// The runtime directory is a plain file,
/// so no service can start and the record keeps waiting through every command.
#[test]
fn one_script_is_told_once_about_a_queued_push() {
    let setup: Setup = setup("push-queued-said-once");
    let commit: String = commit_and_die_after_promote(&setup, "one\n");
    stop_the_service(&setup.fixture);
    let pending: PathBuf =
        state_directory(work_directory(git_dir(&setup).as_path()).as_path(), PENDING)
            .join(pending_push_records(&setup)[0].as_str());
    let aged: std::time::SystemTime =
        std::time::SystemTime::now() - PUSH_QUEUED_AFTER - Duration::from_secs(1);
    std::fs::File::options()
        .write(true)
        .open(pending.as_path())
        .expect("the record opens")
        .set_modified(aged)
        .expect("the record is aged");
    let no_runtime: PathBuf = setup.fixture.root.join("not-a-directory");
    std::fs::write(no_runtime.as_path(), "").expect("a file where a directory would be");
    for script in ["the first script", "the next script"] {
        let mut command: Command = super::support::bounded_for(
            &setup.fixture,
            Path::new("/bin/sh"),
            super::support::wrapper_first_path(&setup.fixture).as_os_str(),
            super::commit::COMMIT_BOUND_SECONDS,
        );
        command
            .current_dir(setup.repo.as_path())
            .args([
                "-c",
                "git status --short; git status --short; git status --short",
            ])
            .env("XDG_RUNTIME_DIR", no_runtime.as_path());
        let within: Duration = line_bound_of(&command).kept;
        let output: Output = output_of_within_bound(&mut command, within).expect("the script runs");
        let text: String = String::from_utf8_lossy(&output.stderr).into_owned();
        assert_eq!(
            text.matches("is queued for its push").count(),
            1,
            "{script} is told once: {text}"
        );
        assert!(text.contains(commit.as_str()), "{script}: {text}");
        assert!(
            text.contains("no commit service took it") || text.contains("cannot be told"),
            "{script}: a service that cannot start is not said to take the push: {text}"
        );
        // The line is about a commit that was made, so the words of a commit that failed to reach the service do not stand in it.
        assert!(
            !text.contains("this commit was not made"),
            "{script}: {text}"
        );
    }
    assert_eq!(
        pending_push_records(&setup).len(),
        1,
        "the record waited through every command"
    );
    remove_settled(&setup.fixture);
}

/// What:
///  A push that waits while a running service is inside an earlier push of the branch is said to wait behind it.
/// Why:
///   This is the state the line used to call one that no service had looked at.
/// The remote's own hook holds the earlier push open until the control has read the line,
/// and gives up by itself after a minute.
#[test]
fn a_push_queued_while_the_service_pushes_is_said_to_wait_behind_that_push() {
    let setup: Setup = setup("push-queued-behind-a-running-one");
    let gate: PathBuf = setup.fixture.root.join("hold-the-push");
    let reached: PathBuf = setup.fixture.root.join("the-push-is-held");
    std::fs::write(gate.as_path(), "").expect("the gate");
    let hook: PathBuf = setup.remote.join("hooks/pre-receive");
    std::fs::write(
        hook.as_path(),
        format!(
            "#!/bin/sh\n: > '{}'\nn=0\nwhile [ -e '{}' ] && [ $n -lt 600 ]; do sleep 0.1; n=$((n+1)); done\n",
            reached.display(),
            gate.display()
        ),
    )
    .expect("the hook");
    std::fs::set_permissions(hook.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("the hook runs");
    let commit = |content: &str| -> String {
        std::fs::write(setup.repo.join("a.txt"), content).expect("edit");
        let said: Observed = run_without_settling(
            &setup,
            &["commit", "--quiet", "-m", content.trim(), "--", "a.txt"],
        );
        assert_eq!(said.code, Some(0), "{}", stderr_of(&said));
        let named = git(&setup.fixture, &setup.repo, &["rev-parse", "HEAD"]);
        return String::from_utf8_lossy(&named.stdout).trim().to_string();
    };
    let earlier: String = commit("one\n");
    wait_until("the service's push reached the remote", &|| {
        return reached.exists();
    });
    let later: String = commit("two\n");
    let records: Vec<String> = pending_push_records(&setup);
    assert_eq!(records.len(), 1, "the later push waits: {records:?}");
    let pending: PathBuf =
        state_directory(work_directory(git_dir(&setup).as_path()).as_path(), PENDING)
            .join(records[0].as_str());
    std::fs::File::options()
        .write(true)
        .open(pending.as_path())
        .expect("the record opens")
        .set_modified(std::time::SystemTime::now() - PUSH_QUEUED_AFTER - Duration::from_secs(1))
        .expect("the record is aged");
    let said: Observed = run_without_settling(&setup, &["status", "--short"]);
    let text: String = stderr_of(&said);
    let doctor: Observed = run_without_settling(
        &setup,
        &["monochromatic-git-policy-cli", "doctor", "--every-line"],
    );
    let doctor_text: String = stderr_of(&doctor);
    std::fs::remove_file(gate.as_path()).expect("the push goes on");
    assert!(
        text.contains(format!("the commit {later} is queued for its push").as_str())
            && text.contains(format!("waits behind the push of {earlier}").as_str())
            && text.contains("refs/heads/main")
            && text.contains("its last sign of life: "),
        "{text}"
    );
    assert!(
        doctor_text.contains(format!("waits behind the push of {earlier}").as_str())
            && doctor_text.contains("refs/heads/main")
            && doctor_text.contains("its last sign of life: "),
        "{doctor_text}"
    );
    wait_until("the service made the later push too", &|| {
        return remote_has(&setup, later.as_str());
    });
    remove_settled(&setup.fixture);
}

/// What:
///  A service that starts after the kill pushes the record with no further commit,
/// which is the promise `service_server_work_loop.rs` makes.
/// Why:
///   The landing wrote the repository down before it answered,
/// so the next service looks at it without any wake;
/// the wrapper's wake is the only other thing that would have written it,
/// and that is what the kill took.
#[test]
fn a_service_that_starts_pushes_the_queued_record_with_no_further_commit() {
    let setup: Setup = setup("push-queued-service-starts");
    let commit: String = commit_and_die_after_promote(&setup, "one\n");
    let head: String =
        String::from_utf8_lossy(&git(&setup.fixture, &setup.repo, &["rev-parse", "HEAD"]).stdout)
            .trim()
            .to_string();
    assert_eq!(head, commit, "the commit landed");
    assert!(
        !remote_has(&setup, commit.as_str()),
        "nothing pushed it before the restart"
    );
    // The manager starting the service again after it ended: the fixture has no manager, so it does what one does.
    stop_the_service(&setup.fixture);
    start_the_service(&setup.fixture, git_dir(&setup).as_path());
    wait_until("the restarted service pushed the queued record", &|| {
        return remote_has(&setup, commit.as_str());
    });
    // No commit was made for it: the branch is still the one the killed wrapper left.
    assert_eq!(
        String::from_utf8_lossy(&git(&setup.fixture, &setup.repo, &["rev-parse", "HEAD"]).stdout)
            .trim(),
        commit,
        "no further commit was needed"
    );
    assert!(
        pending_push_records(&setup).is_empty(),
        "the record is no longer waiting"
    );
    remove_settled(&setup.fixture);
}

/// What:
/// A push record waiting for a service is settled,
/// and not named,
/// once the person's own push has made the commit,
/// and the command that finds it asks the service to look.
/// Why:
///   The line reads the record,
/// and the record outlives a hand push exactly as it outlives a service's own:
/// on 2026-11-13
///  `integrate/git-policy-cli-pass-25-for-alpha-23` said "the push has not been made yet" on every command after
///  `git push origin HEAD` had put `HEAD` on its upstream.
/// A line that says a push has not been made while `git status` shows it on the remote is untrue,
/// and Git's own record of the branch's upstream is the proof that settles it
/// (`held_push_commit_on_the_remote.rs`).
#[test]
fn a_queued_record_whose_commit_a_person_pushed_is_settled_and_not_named() {
    let setup: Setup = setup("push-queued-settled-by-a-hand-push");
    let commit: String = commit_and_die_after_promote(&setup, "one\n");
    // No service runs, so nothing takes the record while the person pushes by hand.
    stop_the_service(&setup.fixture);
    git(
        &setup.fixture,
        &setup.repo,
        &["push", "--quiet", "origin", "main"],
    );
    assert!(
        remote_has(&setup, commit.as_str()),
        "the hand push made the commit"
    );
    assert_eq!(
        pending_push_records(&setup).len(),
        1,
        "the record still waits"
    );
    // The record is older than the bound a record must pass to be named, so a command that did not settle it would name it.
    let pending: PathBuf =
        state_directory(work_directory(git_dir(&setup).as_path()).as_path(), PENDING)
            .join(pending_push_records(&setup)[0].as_str());
    let aged: std::time::SystemTime =
        std::time::SystemTime::now() - PUSH_QUEUED_AFTER - Duration::from_secs(1);
    std::fs::File::options()
        .write(true)
        .open(pending.as_path())
        .expect("the record opens")
        .set_modified(aged)
        .expect("the record is aged");
    let said: Observed = run_without_settling(&setup, &["status", "--short"]);
    let text: String = stderr_of(&said);
    assert_eq!(said.code, Some(0), "{text}");
    assert!(
        !text.contains("is queued for its push"),
        "a commit the remote holds is not named as queued: {text}"
    );
    assert!(
        pending_push_records(&setup).is_empty(),
        "the record was settled: {:?}",
        pending_push_records(&setup)
    );
    let done: PathBuf = state_directory(
        work_directory(git_dir(&setup).as_path()).as_path(),
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::DONE,
    );
    assert!(
        std::fs::read_dir(done.as_path()).is_ok_and(|listing| {
            return listing.flatten().any(|entry| {
                return entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(format!("push-{commit}").as_str());
            });
        }),
        "the record is where a push that was made is kept"
    );
    remove_settled(&setup.fixture);
}

/// What:
///  A commit the post-commit gate blocks leaves no runnable record and no queued line.
/// Why:
///   The negative control of the line:
///  the state it is read from is the promotion,
/// and a blocked gate never promotes.
/// A blocked commit is a separate question that is open with the owner,
/// so this control only proves the line does not invent one.
#[test]
fn a_commit_that_never_landed_a_runnable_push_is_not_named_as_queued() {
    let setup: Setup = setup("push-queued-negative");
    let commit: String = commit_through(&setup, "one\n");
    wait_until("the push settled", &|| {
        return pending_push_records(&setup).is_empty();
    });
    wait_until("the remote has the commit", &|| {
        return remote_has(&setup, commit.as_str());
    });
    let said: Observed = run_wrapped(&setup.fixture, setup.repo.as_path(), &["status", "--short"]);
    assert!(
        !stderr_of(&said).contains(commit.as_str()),
        "a delivered commit is not named as queued: {}",
        stderr_of(&said)
    );
    remove_settled(&setup.fixture);
}

/// Commits `content` to `a.txt` through the service and returns the new commit's name.
fn commit_through(
    setup: &Setup,
    content: &str,
) -> String {
    std::fs::write(setup.repo.join("a.txt"), content).expect("edit");
    let mut command: Command = super::commit::wrapped_commit(
        &setup.fixture,
        setup.repo.as_path(),
        &["commit", "--quiet", "-m", content.trim(), "--", "a.txt"],
    );
    command.env("XDG_RUNTIME_DIR", service_runtime_of(&setup.fixture));
    // The bound is the one the command's own line states (`COMMIT_BOUND_SECONDS`, through `wrapped_commit`), read by the
    //  harness's own reader of that line, so this wait ends the commit where its line's `timeout` does.
    let within: Duration = line_bound_of(&command).kept;
    let output: Output =
        output_of_within_bound(&mut command, within).expect("the wrapped commit runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let named = git(&setup.fixture, &setup.repo, &["rev-parse", "HEAD"]);
    return String::from_utf8_lossy(&named.stdout).trim().to_string();
}

/// What:
///  The push records a worktree holds,
///  as the queue keeps them.
/// Why:
///  The state the command is about lives in the records,
///  so a case reads them rather than what a command printed.
fn held_push_records(setup: &Setup) -> Vec<String> {
    let held: PathBuf = state_directory(
        work_directory(git_dir(setup).as_path()).as_path(),
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::HELD,
    );
    let mut names: Vec<String> = std::fs::read_dir(held)
        .map(|listing| {
            return listing
                .flatten()
                .map(|entry| {
                    return entry.file_name().to_string_lossy().into_owned();
                })
                .collect();
        })
        .unwrap_or_default();
    names.retain(|name| {
        return name.starts_with("push-");
    });
    return names;
}

/// What:
///  Commits `content` to `a.txt` and ends the wrapper at the instant after it wrote its pass into the push record,
///  before it made the record runnable.
/// Why:
///  That is the state a killed command leaves:
///  the record says the checks passed,
///  its command is gone,
///  and nothing has been woken for it.
fn commit_and_die_after_the_verdict(
    setup: &Setup,
    content: &str,
) -> String {
    std::fs::write(setup.repo.join("a.txt"), content).expect("edit");
    let mut command: Command = super::commit::wrapped_commit(
        &setup.fixture,
        setup.repo.as_path(),
        &["commit", "--quiet", "-m", content.trim(), "--", "a.txt"],
    );
    command.env("XDG_RUNTIME_DIR", service_runtime_of(&setup.fixture));
    command.env(
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::FAULT_VARIABLE,
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::AFTER_THE_VERDICT,
    );
    // The bound is the one the command's own line states (`COMMIT_BOUND_SECONDS`, through `wrapped_commit`), read by the
    //  harness's own reader of that line, so this wait ends the commit where its line's `timeout` does.
    let within: Duration = line_bound_of(&command).kept;
    let output: Output =
        output_of_within_bound(&mut command, within).expect("the wrapped commit runs");
    assert!(
        !output.status.success(),
        "the wrapper was killed at the fault point: {:?}",
        output.status
    );
    let named = git(&setup.fixture, &setup.repo, &["rev-parse", "HEAD"]);
    return String::from_utf8_lossy(&named.stdout).trim().to_string();
}

/// What:
///  A command whose output a program reads releases the push an approved record holds,
///  so an approved push never waits for a person to type a command only a program will read.
/// Why:
///  The record is the only place the state exists,
///  and the command that would have promoted it is gone;
///  a workflow of scripts runs no other kind of command,
///  so leaving the settlement to the next command a person types leaves the push waiting forever.
///  The command still shows nothing and takes no failure notice:
///  its output is read by a program.
///  No service runs for this repository while the command runs:
///  the fixture's service is stopped before the command,
///  and the command's runtime directory,
///  a plain file,
///  lets no service start,
///  so the release this control reads is the command's own
///  (`held_push_notices_naming_released`),
///  and not the service's own look
///  (`held_commit_service_settling.rs`),
///  which a running service could as well have made.
#[test]
fn a_machine_read_command_releases_a_held_push_whose_command_left_a_pass() {
    let setup: Setup = setup("push-held-released-by-a-program");
    let commit: String = commit_and_die_after_the_verdict(&setup, "one\n");
    stop_the_service(&setup.fixture);
    assert_eq!(
        held_push_records(&setup).len(),
        1,
        "the killed command left one held record, and no service runs to release it"
    );
    assert!(
        pending_push_records(&setup).is_empty(),
        "and nothing runnable"
    );
    assert!(
        !remote_has(&setup, commit.as_str()),
        "nothing pushed the commit yet"
    );
    // A plain file where a runtime directory is named: no service can start from it,
    //  so whatever releases the record in the command that follows is the command itself.
    let no_runtime: PathBuf = setup.fixture.root.join("not-a-directory");
    std::fs::write(no_runtime.as_path(), "").expect("a file where a directory would be");
    // `rev-parse` is a command whose output a program reads.
    let mut command: Command = super::support::bounded_for(
        &setup.fixture,
        setup.fixture.root.join("bin/git").as_path(),
        super::support::wrapper_first_path(&setup.fixture).as_os_str(),
        super::commit::COMMIT_BOUND_SECONDS,
    );
    command
        .current_dir(setup.repo.as_path())
        .args(["rev-parse", "HEAD"])
        .env("XDG_RUNTIME_DIR", no_runtime.as_path());
    // The bound is the one the command's own line states (`COMMIT_BOUND_SECONDS`, through `bounded_for`), read by the
    //  harness's own reader of that line, so this wait ends the command where its line's `timeout` does.
    let within: Duration = line_bound_of(&command).kept;
    let output: Output =
        output_of_within_bound(&mut command, within).expect("the wrapped command runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        commit,
        "the command's own answer is unchanged"
    );
    assert_eq!(
        held_push_records(&setup).len(),
        0,
        "the record is released, and no service ran to release it"
    );
    assert_eq!(
        pending_push_records(&setup).len(),
        1,
        "and the release made it runnable"
    );
    // A service that starts now makes the push the command released,
    //  as `a_service_that_starts_pushes_the_queued_record_with_no_further_commit` shows for a record already runnable.
    start_the_service(&setup.fixture, git_dir(&setup).as_path());
    wait_until(
        "the service pushed the record the program's command released",
        &|| {
            return remote_has(&setup, commit.as_str());
        },
    );
    remove_settled(&setup.fixture);
}

/// What:
///  The service's own look releases a passed held push record a killed command left behind,
///  and pushes it with no wrapped command of the worktree after the kill.
/// Why:
///  The look promotes a passed held record whose commit is on its branch
///  (`release_pushes_settled_on_branch_for_look`),
///  so a push approved by a command that then died does not wait for the next command a person types.
///  Beside `a_machine_read_command_releases_a_held_push_whose_command_left_a_pass`,
///  which holds the service stopped,
///  this control leaves the running service in place and wakes its loop after the kill:
///  no wrapped command of the worktree runs between the kill and the push,
///  so the release is the serving loop's own look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// killTheWrapperAfterItsVerdict(); wakeTheRunningService(); await untilOnRemote(); expect(heldRecords()).toHaveLength(0);
/// ```
#[test]
fn the_services_own_look_releases_a_held_push_whose_command_left_a_pass() {
    let setup: Setup = setup("push-held-released-by-the-service-look");
    let commit: String = commit_and_die_after_the_verdict(&setup, "one\n");
    let config: ClientConfig = ClientConfig {
        address: Bind::Path(socket_for(
            service_runtime_of(&setup.fixture).as_path(),
            git_dir(&setup).as_path(),
        )),
        activation: Activation::Managed,
        start_wait: PATIENCE,
        heartbeat_silence: PATIENCE,
        start_watch: None,
        keep_fresh: None,
        answer_ceiling: PATIENCE,
        withdraw_ceiling: PATIENCE,
        waiting_notice_after: PATIENCE,
        extra_wait: PATIENCE,
        start_ceiling: PATIENCE,
    };
    wake(
        &config,
        git_dir(&setup).as_path(),
        None,
        &[],
        &mut std::io::sink(),
    )
    .expect("the service takes the wake");
    wait_until(
        "the running service's look released and pushed the held record",
        &|| {
            return remote_has(&setup, commit.as_str());
        },
    );
    assert_eq!(
        held_push_records(&setup).len(),
        0,
        "the look released the record with no wrapped command in between"
    );
    remove_settled(&setup.fixture);
}
