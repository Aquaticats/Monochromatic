//! Controls for the service's own retry of a push that was stopped or failed:
//! a local bare remote whose `pre-receive` hook stalls the first push and accepts the next,
//! real Git pushing,
//! and the service's work loop driven by hand.
//! Why:
//!  At 05:40 on 2026-11-03 a stopped auto-push of `main` was never tried again until a person pushed by hand 15 minutes
//!  later,
//! which also blocked a release (the owner's rule,
//! `SPEC.md` "Merges and commits never fail":
//! auto-push must land).
//! The retry needs no new commit:
//! the work loop looks at the repository again when the pause is over.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const wait = await round(gitDir, retries); await sleep(wait); await round(gitDir, retries); expect(remoteHas(commit)).toBe(true);
//! ```
#![cfg(unix)]

use super::*;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::a_controls_answer::{
    AStatesAnswer,
    state_the_answer,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::spawn_on_runtime;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::TheHostOfABatch;
use crate::pushing_after_a_commit_and_pushing_by_hand::keeping_the_git_directories_the_service_was_woken_for::service_claim_watch::{
    ClaimWatch,
    WATCH_DIRECTORY,
};
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_retry::RETRY_SLACK;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drained_and_replanning::Drained;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_git_handlers::GitHandlers;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_handlers_and_verdicts::WorkHandlers;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::Wake;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_run_round::run_planned_round;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::push_failures;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::notice_directory;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retrying_a_stopped_push::PushRetries;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_failure::PROTECTED_BRANCH_TRIES;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_pauses::pause_before;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_waiting_branches::{
    Due,
    RetryChange,
};
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_work_loop::work_loop;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_work_loop_awaiting::work_loop_awaiting;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::{
    WaitingFor,
    wait_until,
    wait_until_for,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    REAL_GIT,
    git_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work::drain;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drained_and_replanning::Replanning;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drains_awaiting_the_due_push_retries::run_due_push_retries_awaiting;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_a_push_spent_its_time::push_step_clock_tests::{
    PushLine,
    read_adding_up,
};
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_a_push_spent_its_time::push_step_clock::{
    PushStep,
    PushStepClock,
};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
use std::time::Instant;
use tokio::sync::mpsc::{
    UnboundedSender,
    unbounded_channel,
};

/// One round over a single directory,
/// the way the service's loop runs it:
/// what is due comes out of `retries`,
/// the worker's changes go back into it,
/// and the wait is when to look at the directory again.
fn round_of<H: WorkHandlers + Sync + Send + 'static>(
    git_dir: &Path,
    handlers: &Arc<H>,
    retries: &mut PushRetries,
) -> Option<Duration> {
    let asked: Vec<(PathBuf, Duration)> = run_planned_round(
        TheHostOfABatch::TheMachinesOwn,
        &[git_dir.to_path_buf()],
        handlers,
        retries,
        &ClaimTime::read(),
    );
    return asked
        .into_iter()
        .find(|(directory, _)| {
            return directory == git_dir;
        })
        .map(|(_, wait)| {
            return wait;
        });
}

/// The stall window of the controls as a number.
const STALL_SECONDS_NUMBER: u64 = 2;

/// The stall window of the controls,
/// short enough to wait for and longer than a healthy local push.
const STALL_SECONDS: &str = "2";

/// The first pause before a push is tried again,
/// in the controls.
const PAUSE: Duration = Duration::from_millis(800);

/// A repository tracking a bare remote whose hook stalls the first push it sees after the setup.
struct Stage {
    /// The fixture directory,
    /// removed at the end.
    root: PathBuf,
    /// The working repository.
    repo: PathBuf,
    /// The bare remote.
    remote: PathBuf,
    /// The commit to deliver.
    landed: String,
    /// The work item of that commit's push,
    /// as the service enqueued it.
    item: WorkItem,
}

/// Build the stage with a `pre-receive` hook that stalls the first push,
/// the way a remote that checks the pack before writing anything behaves.
fn stage(name: &str) -> Stage {
    return stage_with(name, "pre-receive");
}

/// Build the stage:
/// an initial commit pushed with no hook,
/// the hook called `hook_name` installed,
/// a new commit landed,
/// its work item written.
fn stage_with(
    name: &str,
    hook_name: &str,
) -> Stage {
    return stage_installing(name, Some(hook_name));
}

/// The same stage with no hook on the remote at all,
/// for a control that installs the one it needs after the setup's own push.
fn stage_without_a_hook(name: &str) -> Stage {
    return stage_installing(name, None);
}

/// Build the stage,
/// installing the stalling hook `hook_name` when one is named.
fn stage_installing(
    name: &str,
    hook_name: Option<&str>,
) -> Stage {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "repo");
    let remote: PathBuf = root.join("remote.git");
    git(
        root.as_path(),
        &["init", "--bare", "--quiet", remote.to_str().expect("utf-8")],
    );
    git(
        repo.as_path(),
        &["remote", "add", "origin", remote.to_str().expect("utf-8")],
    );
    std::fs::write(repo.join("a.txt"), b"one\n").expect("file");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=one"]);
    let first: String = git_text(repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    git(
        repo.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    if let Some(stalling) = hook_name {
        let marker: PathBuf = root.join("stalled-once");
        let hook: PathBuf = remote.join("hooks").join(stalling);
        std::fs::write(
            hook.as_path(),
            format!(
                "#!/bin/sh\nif [ ! -e '{}' ]; then : > '{}'; exec sleep 600; fi\nexit 0\n",
                marker.display(),
                marker.display()
            ),
        )
        .expect("hook");
        std::fs::set_permissions(hook.as_path(), std::fs::Permissions::from_mode(0o755))
            .expect("hook is executable");
    }
    std::fs::write(repo.join("a.txt"), b"two\n").expect("file");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=two"],
    );
    let landed: String = git_text(repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let work_item: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: repo.to_path_buf(),
        git_dir: repo.join(".git").to_path_buf(),
        branch_ref: String::from("refs/heads/main"),
        oid: landed.clone(),
        parent: String::new(),
        created: String::from("2026-11-03T05:40:00.000Z"),
        tries: 0,
        transport: false,
    };
    enqueue(
        work_directory(repo.join(".git").as_path()).as_path(),
        &work_item,
    )
    .expect("enqueue");
    let staged: Stage = Stage {
        root,
        repo,
        remote,
        landed,
        item: work_item,
    };
    // The reading of the remote's ref file is the one every control waits on, so it is shown to see a push this stage made.
    assert_eq!(
        remote_tip(&staged),
        first,
        "the control's reading of the remote's ref shows the push the stage made"
    );
    return staged;
}

/// What:
///  The branch tip the remote holds,
///  read from the bare remote's own ref file.
/// Why:
///   A control waits for the push by asking this every `WAIT_LOOK_EVERY`,
/// and starting Git for it costs the contended disk a process a second,
/// which is work that keeps a wait for the push alive and delays the very push it watches.
/// The stage's own first push,
/// made by real Git before any control runs,
/// is the positive control that this reading sees a push.
fn remote_tip(stage: &Stage) -> String {
    return std::fs::read_to_string(stage.remote.join("refs").join("heads").join("main"))
        .map(|text| {
            return text.trim().to_owned();
        })
        .unwrap_or_default();
}

/// How many records of failed pushes the repository holds for the person.
fn notices(stage: &Stage) -> usize {
    return std::fs::read_dir(notice_directory(stage.repo.join(".git").as_path())).map_or(
        0,
        |entries| {
            return entries.flatten().count();
        },
    );
}

/// A push the service stopped is tried again by the service alone,
/// after a pause,
/// with no new commit:
/// the first drain stops the stalled push and says when it will try again,
/// the second (the work loop's wake after the pause) delivers,
/// and the person's failure record is gone.
#[test]
fn a_stopped_push_is_tried_again_without_a_new_commit_and_lands() {
    let stage: Stage = stage("push-retry-stall-once");
    let git_dir: PathBuf = stage.repo.join(".git");
    let handlers: Arc<GitHandlers> = Arc::new(
        GitHandlers::new_for_a_test(git_context())
            .with_push_environment(&[("CLI_GIT_PUSH_DEADLINE_SECONDS", STALL_SECONDS)]),
    );
    let mut retries: PushRetries = PushRetries::with_first_pause(PAUSE);
    let first: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut retries);
    assert_ne!(
        remote_tip(&stage),
        stage.landed,
        "the first push stalled and was stopped"
    );
    assert_eq!(notices(&stage), 1, "the person is told the push failed");
    let wait: Duration = first.expect("the service says when to look at the repository again");
    assert!(
        wait <= PAUSE + Duration::from_secs(5),
        "the wake is for the retry: {wait:?}"
    );
    std::thread::sleep(wait);
    let second: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut retries);
    assert_eq!(
        remote_tip(&stage),
        stage.landed,
        "the retry delivered the commit"
    );
    assert_eq!(
        notices(&stage),
        0,
        "the record of the failure is gone once the push landed"
    );
    assert_eq!(second, None, "nothing is left to try again");
    remove(stage.root.as_path());
}

/// What:
///  A push whose own words are OpenSSH's refusal of a host key this machine does not know is retried,
///  and the verdict the handler hands the settle step carries the way to add the key and the promise the plan keeps.
/// Why:
///   The line in `service_work.rs` that turns such a failure into a retried one is where the promise reaches the person,
///  and no control named it:
///  a control that puts the program's own words there instead passes every test that only counts a push or waits for it to
///  land.
///  A push's own words for this refusal name no host,
///  so the record writes `ssh <host>`,
///  and the retry stays scheduled because no retry adds a key.
///  The words are Git's own measured failure transcript,
///  printed by a stand-in `real_git`,
///  so the control needs no `sshd` and no terminal.
#[test]
#[cfg(unix)]
fn a_push_refused_for_an_unknown_host_key_is_retried_with_the_way_to_add_the_key_in_its_record() {
    let stage: Stage = stage_without_a_hook("push-unknown-host-key-verdict");
    let before: String = remote_tip(&stage);
    let marker: PathBuf = stage.root.join("stand-in-answered-the-push");
    let script: String = format!(
        "#!/bin/sh\ncase \" $* \" in\n  *' push '*)\n    : > '{marker}'\n    printf '%s\\n' 'Host key verification failed.' 'fatal: Could not read from remote repository.' '' 'Please make sure you have the correct access rights' 'and the repository exists.' >&2\n    exit 128\n    ;;\nesac\nexec '{real}' \"$@\"\n",
        marker = marker.display(),
        real = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT,
    );
    let stand_in: PathBuf = stage.root.join("git-stand-in");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        stand_in.as_path(),
        script.as_bytes(),
    );
    let mut context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    context.real_git = stand_in;
    let handlers: GitHandlers = GitHandlers::new_for_a_test(context);
    let verdict: Verdict = handlers.push(std::slice::from_ref(&stage.item));
    assert!(
        marker.exists(),
        "the stand-in answered the push, so these are one push's own words"
    );
    let Verdict::Retry(record) = verdict else {
        panic!(
            "this refusal can pass once the key is known, so the service keeps trying it: {verdict:?}"
        );
    };
    for said in [
        "does not know the SSH host key",
        "plain `ssh <host>`",
        "`known_hosts`",
        "keeps its usual retry schedule",
        "pushes this branch by itself once this machine knows the key",
    ] {
        assert!(record.contains(said), "{said} in {record}");
    }
    assert_eq!(
        remote_tip(&stage),
        before,
        "the refused push published nothing"
    );
    remove(stage.root.as_path());
}

/// What:
///  The server's own words for a push it accepted reach the person.
/// Why:
///   `SPEC.md` "Reconcile and bounds" says a successful push shows its `remote:` lines,
/// and the commit command returned long before the service's push ended,
/// so the record the next command shows is the only way those words can arrive.
/// A `post-receive` hook that prints and accepts is the server saying something.
#[test]
fn an_accepted_push_leaves_the_servers_own_remote_lines_for_the_person() {
    const SERVER_LINE: &str = "REMOTE-SERVER-MESSAGE-THAT-MUST-REACH-THE-PERSON";
    let stage: Stage = stage_without_a_hook("push-remote-output");
    let hook: PathBuf = stage.remote.join("hooks").join("post-receive");
    std::fs::write(
        hook.as_path(),
        format!("#!/bin/sh\necho '{SERVER_LINE}' >&2\nexit 0\n").as_str(),
    )
    .expect("hook");
    std::fs::set_permissions(hook.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("hook is executable");
    let git_dir: PathBuf = stage.repo.join(".git");
    let handlers: Arc<GitHandlers> = Arc::new(GitHandlers::new_for_a_test(git_context()));
    let mut retries: PushRetries = PushRetries::with_first_pause(PAUSE);
    let _ran: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut retries);
    assert_eq!(
        remote_tip(&stage),
        stage.landed,
        "the control's push delivered the commit, so the hook really spoke"
    );
    let shown: String =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices(push_failures(git_dir.as_path())).join("\n");
    assert!(
        shown.contains(SERVER_LINE),
        "the accepted push's server line was discarded; the person was shown {shown:?}"
    );
    remove(stage.root.as_path());
}

/// What:
///  A push that delivered but could not update its remote-tracking reference tells the person.
/// Why:
///   Git exits `0` because the commits arrived,
/// and the refusal it printed is the only sign that the local view stayed behind:
/// without it `git status` reports the branch ahead of a remote that already has the commits,
/// and nothing says why
/// (`SPEC.md` "Reconcile and bounds").
/// The lock is held by this control and by nothing else,
/// so it is still there at the end,
/// which is what keeps the reference behind.
#[test]
fn a_delivered_push_whose_tracking_reference_was_locked_tells_the_person() {
    let stage: Stage = stage_without_a_hook("push-tracking-lock");
    let git_dir: PathBuf = stage.repo.join(".git");
    let lock: PathBuf = git_dir
        .join("refs")
        .join("remotes")
        .join("origin")
        .join("main.lock");
    std::fs::create_dir_all(lock.parent().expect("the lock has a directory"))
        .expect("tracking reference directories");
    std::fs::write(lock.as_path(), b"a foreign process holds this reference\n").expect("lock");
    let tracking_before: String = git_text(
        stage.repo.as_path(),
        &["rev-parse", "refs/remotes/origin/main"],
    )
    .trim()
    .to_owned();
    let handlers: Arc<GitHandlers> = Arc::new(GitHandlers::new_for_a_test(git_context()));
    let mut retries: PushRetries = PushRetries::with_first_pause(PAUSE);
    let _ran: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut retries);
    assert_eq!(
        remote_tip(&stage),
        stage.landed,
        "the push delivered the commit while the lock was held"
    );
    assert!(lock.exists(), "the foreign lock was left where it was");
    let tracking_after: String = git_text(
        stage.repo.as_path(),
        &["rev-parse", "refs/remotes/origin/main"],
    )
    .trim()
    .to_owned();
    assert_eq!(
        tracking_after, tracking_before,
        "the tracking reference stayed behind, so Git's refusal is still true"
    );
    let shown: String =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices(push_failures(git_dir.as_path())).join("\n");
    assert!(
        shown.contains("cannot lock ref"),
        "Git's tracking-reference refusal was discarded; the person was shown {shown:?}"
    );
    remove(stage.root.as_path());
}

/// Handlers whose pushes answer from a script,
/// one verdict per push.
struct Scripted {
    /// The verdicts still to give,
    /// the next last.
    /// A test double:
    /// the round's workers share the handlers,
    /// and a script is read in order.
    verdicts: Mutex<Vec<Verdict>>,
    /// How many pushes ran.
    pushes: AtomicUsize,
}

impl WorkHandlers for Scripted {
    fn push(
        &self,
        _items: &[WorkItem],
    ) -> Verdict {
        self.pushes.fetch_add(1, Ordering::SeqCst);
        return self
            .verdicts
            .lock()
            .expect("the script")
            .pop()
            .unwrap_or(Verdict::Done);
    }

    fn maintenance(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn review(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }
}

/// The first pause of the scripted controls.
const SCRIPTED_PAUSE: Duration = Duration::from_millis(300);

/// A directory standing for a repository,
/// with a push item written for it.
fn scripted_world(
    name: &str,
    verdicts: Vec<Verdict>,
) -> (PathBuf, PathBuf, Arc<Scripted>, PushRetries) {
    return scripted_world_paced(name, verdicts, SCRIPTED_PAUSE);
}

/// The same world,
/// with a first pause the control chooses.
/// Why:
///   A control that counts tries reads the plan's pauses as waits,
/// so a pause of a fraction of a second keeps it quick,
///  while a control that measures the pauses asks for the world's own.
fn scripted_world_paced(
    name: &str,
    verdicts: Vec<Verdict>,
    first: Duration,
) -> (PathBuf, PathBuf, Arc<Scripted>, PushRetries) {
    let root: PathBuf = fixture(name);
    let git_dir: PathBuf = root.join("common");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir_all(&git_dir).expect("common directory");
    std::fs::create_dir_all(&worktree).expect("worktree directory");
    let item: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: worktree.to_path_buf(),
        git_dir: git_dir.to_path_buf(),
        branch_ref: String::from("refs/heads/main"),
        oid: String::from("0123456789abcdef0123456789abcdef01234567"),
        parent: String::new(),
        created: String::from("2026-11-03T05:40:00.000Z"),
        tries: 0,
        transport: false,
    };
    enqueue(work_directory(git_dir.as_path()).as_path(), &item).expect("enqueue");
    let handlers: Arc<Scripted> = Arc::new(Scripted {
        verdicts: Mutex::new(verdicts),
        pushes: AtomicUsize::new(0),
    });
    return (
        root,
        git_dir,
        handlers,
        PushRetries::with_first_pause(first),
    );
}

/// The first pause of the controls that count tries:
/// short enough that the plan's doubling stays inside the control's patience,
/// and in whole seconds,
/// so the span the record names is a whole number of seconds.
const COUNTED_PAUSE: Duration = Duration::from_secs(1);

/// How many rounds a control lets a plan run before it fails the plan as one that never ends:
/// one more than the tries the service gives a refusal,
/// so a plan that outlives its bound stops the control instead of running on.
/// The try count itself is asserted apart from this,
/// so this figure never states the bound under test.
const SAFETY_ROUNDS: u32 = PROTECTED_BRANCH_TRIES + 1;

/// What:
///  A protected-branch refusal that keeps coming back ends,
///  and the person is told what the server said,
///  how many tries the service gave it,
///  and what to do.
/// Why:
///   The refusal can clear by itself,
///  so it is not final,
/// and a rule that refuses every push of the branch refuses every try as well:
/// an unsigned commit on a branch that requires signed commits is one,
/// and the service must
///  stop trying it and ask the person rather than wait for ever (the owner's rules "nothing should ever wait forever or
///  indefinitely" and "Commits should never fail.").
///  The refusal below is GitHub's own shape,
/// with its code,
/// its words and the reason a server's protected-branch rule writes.
#[test]
fn a_protected_branch_refusal_that_keeps_coming_back_ends_and_tells_the_person() {
    let refusal: String = format!(
        "remote: {GITHUB_PROTECTED_BRANCH_LINE}\nremote: \nTo /srv/remote.git\n ! [remote rejected] main -> main (protected branch hook declined)\nerror: failed to push some refs to '/srv/remote.git'\n"
    );
    let script: Vec<Verdict> = (0..SAFETY_ROUNDS)
        .map(|_round| {
            return Verdict::Retry(refusal.clone());
        })
        .collect();
    let (root, git_dir, handlers, mut retries): (PathBuf, PathBuf, Arc<Scripted>, PushRetries) =
        scripted_world_paced("push-retry-gh006-keeps-coming-back", script, COUNTED_PAUSE);
    let mut rounds: u32 = 0;
    let mut plan: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut retries);
    loop {
        let Some(wait) = plan else { break };
        rounds += 1;
        assert!(
            rounds < SAFETY_ROUNDS,
            "the service was still planning tries for a refusal that comes back every time: {rounds} rounds"
        );
        std::thread::sleep(wait);
        plan = round_of(git_dir.as_path(), &handlers, &mut retries);
    }
    assert!(
        retries.directories().is_empty(),
        "no plan is left for a refusal that has used up its tries"
    );
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        usize::try_from(PROTECTED_BRANCH_TRIES).expect("a count of tries"),
        "the refusal was given every try the service gives it, and no more"
    );
    let record: String = std::fs::read_dir(notice_directory(git_dir.as_path()))
        .expect("the notices")
        .flatten()
        .map(|entry| {
            return std::fs::read_to_string(entry.path()).expect("notice");
        })
        .collect();
    assert!(
        record.contains("GH006"),
        "the stored record keeps what GitHub said: {record}"
    );
    // What the person reads at the next command, which is the record through the words the notice gives it.
    let shown: Vec<String> = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::push_failures(git_dir.as_path()),
    );
    assert_eq!(shown.len(), 1, "one record for the refusal: {shown:?}");
    let shown_record: &str = shown[0].as_str();
    assert!(
        shown_record.contains("GH006"),
        "the person is shown what GitHub said: {shown_record}"
    );
    assert!(
        shown_record.contains("stopped trying this branch"),
        "the person is told the service has stopped: {shown_record}"
    );
    assert!(
        shown_record.contains(&format!("after {PROTECTED_BRANCH_TRIES} tries over")),
        "the person is told how many tries the service gave it: {shown_record}"
    );
    let span: u64 = (1..PROTECTED_BRANCH_TRIES)
        .map(|try_number| {
            return pause_before(try_number, COUNTED_PAUSE).as_secs();
        })
        .sum();
    assert!(
        shown_record.contains(&format!("{span} seconds")),
        "the person is told how long the tries covered: {shown_record}"
    );
    assert!(
        !shown_record.contains("tries this push again"),
        "the record promises no try that is not coming: {shown_record}"
    );
    remove(root.as_path());
}

/// What:
///  A push whose earlier tries failed for a cause that can pass,
///  and whose last try the server refused as an update to a protected branch,
///  ends at the same count,
///  and the record says what is true of that sequence.
/// Why:
///   The plan names a try and no cause,
/// so wait hours spent on a stall count against the push;
/// a record that claimed the refusal was tried that many times would be false,
/// and one that let an unbounded cause reset the count could wait for ever.
#[test]
fn a_stall_before_a_protected_branch_refusal_spends_the_same_tries() {
    let refusal: String = format!(
        "remote: {GITHUB_PROTECTED_BRANCH_LINE}\nremote: \nTo /srv/remote.git\n ! [remote rejected] main -> main (protected branch hook declined)\nerror: failed to push some refs to '/srv/remote.git'\n"
    );
    // The script is read from the end: every try before the last one met a stall, and the last one the refusal.
    let mut script: Vec<Verdict> = (1..PROTECTED_BRANCH_TRIES)
        .map(|_try_number| {
            return Verdict::Retry(String::from("Could not resolve host"));
        })
        .collect();
    script.insert(0, Verdict::Retry(refusal));
    let (root, git_dir, handlers, mut retries): (PathBuf, PathBuf, Arc<Scripted>, PushRetries) =
        scripted_world_paced("push-retry-refusal-after-stalls", script, COUNTED_PAUSE);
    let mut rounds: u32 = 0;
    let mut plan: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut retries);
    loop {
        let Some(wait) = plan else { break };
        rounds += 1;
        assert!(
            rounds < SAFETY_ROUNDS,
            "the service was still planning tries for a push it should have left to the person: {rounds} rounds"
        );
        std::thread::sleep(wait);
        plan = round_of(git_dir.as_path(), &handlers, &mut retries);
    }
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        usize::try_from(PROTECTED_BRANCH_TRIES).expect("a count of tries"),
        "the push was given its tries and no more, though the earlier ones met a stall"
    );
    assert!(retries.directories().is_empty(), "no plan is left");
    let shown: Vec<String> = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::push_failures(git_dir.as_path()),
    );
    assert_eq!(shown.len(), 1, "one record for the push: {shown:?}");
    let record: &str = shown[0].as_str();
    assert!(
        record.contains(
            "the server refused the last try of this push as an update to a protected branch"
        ),
        "the record says which try the server refused: {record}"
    );
    assert!(
        !record.contains("tried it"),
        "the record never says the refusal was tried as often as the push: {record}"
    );
    remove(root.as_path());
}

/// Every failure that can pass is tried again,
/// each time after a longer pause,
/// until the push lands;
/// the record of the failure says the service keeps trying,
/// and goes when the push lands.
#[test]
fn a_push_that_keeps_failing_is_tried_again_with_longer_pauses_until_it_lands() {
    // The script is read from the end: two failures, then success.
    let (root, git_dir, handlers, mut retries): (PathBuf, PathBuf, Arc<Scripted>, PushRetries) =
        scripted_world(
            "push-retry-grows",
            vec![
                Verdict::Done,
                Verdict::Retry(String::from("Could not resolve host")),
                Verdict::Retry(String::from("Could not resolve host")),
            ],
        );
    let first: Duration =
        round_of(git_dir.as_path(), &handlers, &mut retries).expect("a retry is planned");
    // That each pause is twice the one before is controlled in `push_retry_tests.rs`. Here only the pause's own figure is asked
    //  for, as a lower bound: what a round returns also holds the time the round took, which a loaded host stretches (measured
    //  2026-11-09: a round that outlasted its own pause returned nothing to wait, and the growth the control asked for read
    //  "the pause grew: 298.945694ms then 0ns").
    assert!(
        first <= SCRIPTED_PAUSE + RETRY_SLACK,
        "the plan asks for no more than its pause and the slack: {first:?}"
    );
    let record: String = std::fs::read_dir(notice_directory(git_dir.as_path()))
        .expect("the notices")
        .flatten()
        .map(|entry| {
            return std::fs::read_to_string(entry.path()).expect("notice");
        })
        .collect();
    assert!(
        record.contains("tries this push again by itself")
            && record.contains("Could not resolve host"),
        "{record}"
    );
    let planned: std::cell::RefCell<PushRetries> = std::cell::RefCell::new(retries);
    assert!(
        wait_until(&|| {
            // Each look runs a round, which runs the retry once its pause is over; the plan is gone once the push landed.
            let mut held = planned.borrow_mut();
            let _ran = round_of(git_dir.as_path(), &handlers, &mut held);
            return held.directories().is_empty();
        }),
        "nothing is left to try once every pause the plan asked for has passed"
    );
    assert_eq!(handlers.pushes.load(Ordering::SeqCst), 3);
    assert_eq!(
        std::fs::read_dir(notice_directory(git_dir.as_path())).map_or(0, |entries| {
            return entries.flatten().count();
        }),
        0,
        "the record went when the push landed"
    );
    remove(root.as_path());
}

/// A conflict is final:
/// the push is not tried again,
/// and the person's record stays.
#[test]
fn a_conflict_is_not_tried_again() {
    let (root, git_dir, handlers, mut retries): (PathBuf, PathBuf, Arc<Scripted>, PushRetries) =
        scripted_world(
            "push-retry-conflict",
            vec![
                Verdict::Failed(String::from(
                    "merging origin/main into main conflicts in: a.txt",
                )),
                Verdict::Retry(String::from("stalled")),
            ],
        );
    let first: Duration =
        round_of(git_dir.as_path(), &handlers, &mut retries).expect("a retry is planned");
    std::thread::sleep(first);
    assert_eq!(
        round_of(git_dir.as_path(), &handlers, &mut retries),
        None,
        "a conflict plans no retry"
    );
    assert_eq!(handlers.pushes.load(Ordering::SeqCst), 2);
    let record: String = std::fs::read_dir(notice_directory(git_dir.as_path()))
        .expect("the notices")
        .flatten()
        .map(|entry| {
            return std::fs::read_to_string(entry.path()).expect("notice");
        })
        .collect();
    assert!(
        record.contains("conflicts in: a.txt") && !record.contains("tries this push again"),
        "{record}"
    );
    remove(root.as_path());
}

/// A new commit's push replaces the plan of its branch:
/// a push that lands needs no retry.
#[test]
fn a_push_that_lands_cancels_the_plan_of_its_branch() {
    let (root, git_dir, handlers, mut retries): (PathBuf, PathBuf, Arc<Scripted>, PushRetries) =
        scripted_world(
            "push-retry-cancelled",
            vec![Verdict::Retry(String::from("stalled"))],
        );
    assert!(round_of(git_dir.as_path(), &handlers, &mut retries).is_some());
    retries.forget(git_dir.as_path(), "refs/heads/main");
    assert_eq!(round_of(git_dir.as_path(), &handlers, &mut retries), None);
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        1,
        "a forgotten plan is not pushed"
    );
    remove(root.as_path());
}

/// The longest a push the service made took while the whole suite ran at once,
/// measured on 2026-11-09:
/// `git push` took 23.1 s while `git-receive-pack` sat in uninterruptible disk I/O,
/// and the push's own wait loop looked at its child every 10 ms with no gap over 44 ms,
/// so nothing in the wait was starved and the child itself was slow.
/// The journal of one of these controls kept `push_ms=23058` in a run of 85 of them,
/// against 1.2 to 3 s for the same push alone.
/// Main answered that figure with a patience above it,
/// and that patience is kept here as the figure a control's wait has to cover;
/// the wait itself is this branch's (`test_support::STILL_WORKING_WINDOW`),
/// so the guarantee main chose survives the mechanism that replaced it.
const LONGEST_CONTENDED_PUSH: Duration = Duration::from_millis(23_100);

/// Half of the longest contended push,
/// so that the patience allows that figure and half again.
const HALF_A_CONTENDED_PUSH: Duration = Duration::from_millis(11_550);

/// How long a control's wait allowed for a service to deliver while this was a wall clock:
/// the longest contended push and half of it again,
/// its first pause,
/// and the slack the schedule adds.
///  Kept as a figure,
/// not as a bound:
/// a wait that ended on it failed while the push went on to land.
const RESTART_PATIENCE: Duration = LONGEST_CONTENDED_PUSH
    .saturating_add(HALF_A_CONTENDED_PUSH)
    .saturating_add(PAUSE)
    .saturating_add(RETRY_SLACK);

/// What:
///  The window a control's wait allows is above the longest push measured while the whole suite ran,
///  and above the patience main chose for it,
///  so a delivery that was waited for under that patience is waited for here,
///  and a lost plan is still found out inside the window.
/// Why:
///   A push held by the host is waited for while the run works,
/// so the window has to be the longest such push or longer;
///  a plan that was lost shows nothing and ends the wait at the window.
/// Main measured no gap over 44 ms in a push's own wait loop while `git-receive-pack` sat in uninterruptible I/O,
/// so a window of the run's silence covers the delivery that patience covered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(STILL_WORKING_WINDOW).toBeGreaterThan(RESTART_PATIENCE);
/// ```
#[test]
fn the_controls_window_covers_the_longest_push_measured_under_the_suite() {
    assert!(
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::STILL_WORKING_WINDOW
            > LONGEST_CONTENDED_PUSH,
        "{:?} is not above the {LONGEST_CONTENDED_PUSH:?} a contended push measured",
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::STILL_WORKING_WINDOW
    );
    assert!(
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::STILL_WORKING_WINDOW
            > RESTART_PATIENCE,
        "{:?} is not above the {RESTART_PATIENCE:?} main allowed a delivery",
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::STILL_WORKING_WINDOW
    );
}

/// Run `work_loop` on a thread,
/// as the service does,
/// and give the way to wake it;
/// dropping the sender stops it.
fn start_service<'scope>(
    scope: &'scope std::thread::Scope<'scope, '_>,
    handlers: &'scope GitHandlers,
    plans: &'scope Path,
    busy: &'scope Arc<AtomicUsize>,
) -> (
    UnboundedSender<Wake>,
    std::thread::ScopedJoinHandle<'scope, ()>,
) {
    let (sender, mut receiver) = unbounded_channel::<Wake>();
    let running = scope.spawn(move || {
        work_loop(
            &mut receiver,
            handlers,
            busy,
            PushRetries::restored(PAUSE, plans),
            ClaimWatch::in_memory(),
        );
    });
    return (sender, running);
}

/// A service whose start read the journal too slowly to read it:
/// its plan is in `plans` and unread,
/// which is what a journal that stopped answering leaves.
fn start_service_that_could_not_read_its_plan<'scope>(
    scope: &'scope std::thread::Scope<'scope, '_>,
    handlers: &'scope GitHandlers,
    plans: &'scope Path,
    busy: &'scope Arc<AtomicUsize>,
) -> (
    UnboundedSender<Wake>,
    std::thread::ScopedJoinHandle<'scope, ()>,
) {
    let (sender, mut receiver) = unbounded_channel::<Wake>();
    let running = scope.spawn(move || {
        work_loop(
            &mut receiver,
            handlers,
            busy,
            PushRetries::unread(PAUSE, plans),
            ClaimWatch::in_memory(),
        );
    });
    return (sender, running);
}

/// What:
///  Run the after-commit work as a task of the process's runtime,
/// as the service does,
/// and give the way to wake it;
/// dropping the sender stops it.
/// Why:
///   A loop that is a task holds no thread of its own,
/// and the face it asks is the awaited one,
/// because the synchronous face enters the runtime,
///  which a task may not do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [wake, running] = startTheLoopInATask(handlers, plans, busy);
/// ```
fn start_the_loop_in_a_task(
    handlers: GitHandlers,
    plans: PathBuf,
    busy: Arc<AtomicUsize>,
) -> (UnboundedSender<Wake>, tokio::task::JoinHandle<()>) {
    let (sender, mut receiver) = unbounded_channel::<Wake>();
    let running = spawn_on_runtime(async move {
        work_loop_awaiting(
            &mut receiver,
            &handlers,
            &busy,
            PushRetries::restored(PAUSE, plans.as_path()),
            ClaimWatch::in_memory(),
        )
        .await;
    })
    .expect("the runtime starts the after-commit work as a task");
    return (sender, running);
}

/// What:
///  The wake the service's acceptor sends is drained by the after-commit work's task:
/// the commit the wake's repository held is pushed,
///  and the loop ends when its queue is closed.
/// Why:
///   The loop that runs a round from a task is refused there,
/// where a round of the service's work waits on storage,
/// on a child and on its lanes,
///  so a loop that is a task must ask the awaited faces.
/// The delivery is what proves the round ran:
/// the wake names the repository and nothing else starts the push.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [wake, running] = startTheLoopInATask(...); wake.send([gitDir, null]); await delivered; drop(wake);
/// ```
#[test]
fn the_after_commit_work_drains_a_wake_as_a_task_of_the_runtime() {
    let stage: Stage = stage_with("loop-as-a-task", "never-run");
    let git_dir: PathBuf = stage.repo.join(".git");
    let plans: PathBuf = stage.root.join("journal").join(PLAN_DIRECTORY);
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let (wake, running) = start_the_loop_in_a_task(
        GitHandlers::new_for_a_test(git_context()),
        plans,
        Arc::clone(&busy),
    );
    wake.send((git_dir, None))
        .expect("the after-commit work takes the wake");
    assert!(
        wait_until(&|| {
            return remote_tip(&stage) == stage.landed;
        }),
        "the after-commit work's task pushed the commit the wake named"
    );
    drop(wake);
    assert!(
        wait_until(&|| {
            return running.is_finished();
        }),
        "the after-commit work ends when its queue is closed"
    );
    assert_eq!(
        notices(&stage),
        0,
        "a push that went through leaves the person no record of a failure"
    );
    remove(stage.root.as_path());
}

/// A service that is stopped while a push waits for a new try does not take the plan with it:
/// the service started in its place delivers the commit by itself,
/// with no new commit and no wake from a wrapper command.
/// The plan is not the person's failure record,
/// which the next wrapper command shows and removes.
/// The wait is for the delivery,
/// never for a number of seconds:
/// measured on 2026-11-09 while the host ran at a load average of 70 to 100,
/// the restarted service delivered the commit 2.2 s,
/// 10.7 s and 12.3 s after it started,
/// and every round of its work is real Git whose starts took 0.9 to 2.8 s there.
/// A control that allowed a stated number of seconds failed at whichever delivery was slower than it,
/// though the service retried every time.
#[test]
fn a_stopped_push_is_still_tried_again_after_the_service_restarts() {
    assert_eq!(
        STALL_SECONDS,
        STALL_SECONDS_NUMBER.to_string(),
        "the two spellings of the stall window agree"
    );
    let stage: Stage = stage("push-retry-restart");
    let git_dir: PathBuf = stage.repo.join(".git");
    let plans: PathBuf = stage.root.join("journal").join(PLAN_DIRECTORY);
    let handlers: Arc<GitHandlers> = Arc::new(
        GitHandlers::new_for_a_test(git_context())
            .with_push_environment(&[("CLI_GIT_PUSH_DEADLINE_SECONDS", STALL_SECONDS)]),
    );
    let commits_before: String = git_text(stage.repo.as_path(), &["rev-list", "--count", "--all"]);
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    std::thread::scope(|scope| {
        let (wake, first) = start_service(scope, &handlers, plans.as_path(), &busy);
        wake.send((git_dir.clone(), None))
            .expect("the first service takes the wake");
        assert!(
            wait_until(&|| {
                return notices(&stage) == 1;
            }),
            "the first service stopped the stalled push and told the person"
        );
        // The service is stopped while its plan is pending.
        drop(wake);
        first.join().expect("the first service ends");
        assert_ne!(
            remote_tip(&stage),
            stage.landed,
            "nothing was delivered before the restart"
        );
        // The person's next command shows and removes the failure record, as it does in a day of work.
        let _shown = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices(
            crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::push_failures(git_dir.as_path()),
        );
        let (nobody, second) = start_service(scope, &handlers, plans.as_path(), &busy);
        assert!(
            wait_until(&|| {
                return remote_tip(&stage) == stage.landed;
            }),
            "the restarted service delivered the commit by itself"
        );
        drop(nobody);
        second.join().expect("the second service ends");
    });
    assert_eq!(
        notices(&stage),
        0,
        "the record of the failure is gone once the push landed"
    );
    assert_eq!(
        git_text(stage.repo.as_path(), &["rev-list", "--count", "--all"]),
        commits_before,
        "no commit was made"
    );
    remove(stage.root.as_path());
}

/// How long the control waits for the delivery of a plan the service reads again:
/// four first pauses and three stall windows,
/// which is many times the one pause the read is owed before it is made.
const DELIVERY_AFTER_A_REREAD: Duration =
    Duration::from_secs(PAUSE.as_secs() * 4 + STALL_SECONDS_NUMBER * 3);

/// What:
///  A service that started before its plan could be read reads it again and delivers the commit.
/// Why:
///   The read of the plan at a start is bounded,
/// so a journal that stopped answering leaves the service with the journal's directory and no plans.
/// The plan the earlier service kept is a promise the person's failure record already made,
/// and a service that waited for the next restart to read it again would break that promise for the whole of its life
/// (kimi finding 1 of round 133,
/// tokio-next-step-on-the-runtime).
/// No wake is sent:
/// the read is what makes the push due.
#[test]
fn a_plan_the_start_could_not_read_is_read_again_and_delivered() {
    let stage: Stage = stage("push-retry-restore-read-again");
    let git_dir: PathBuf = stage.repo.join(".git");
    let plans: PathBuf = stage.root.join("journal").join(PLAN_DIRECTORY);
    let handlers: Arc<GitHandlers> = Arc::new(
        GitHandlers::new_for_a_test(git_context())
            .with_push_environment(&[("CLI_GIT_PUSH_DEADLINE_SECONDS", STALL_SECONDS)]),
    );
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    std::thread::scope(|scope| {
        let (wake, first) = start_service(scope, &handlers, plans.as_path(), &busy);
        wake.send((git_dir.clone(), None))
            .expect("the first service takes the wake");
        assert!(
            wait_until(&|| {
                return notices(&stage) == 1;
            }),
            "the first service stopped the stalled push and told the person"
        );
        drop(wake);
        first.join().expect("the first service ends");
        assert_ne!(
            remote_tip(&stage),
            stage.landed,
            "nothing was delivered before the restart"
        );
        assert_eq!(
            crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_loaded::load(plans.as_path()).len(),
            1,
            "the plan of the push is on disk for the restart"
        );
        // The person's next command shows and removes the failure record, as it does in a day of work.
        let _shown = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices(
            crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::push_failures(git_dir.as_path()),
        );
        let (nobody, second) =
            start_service_that_could_not_read_its_plan(scope, &handlers, plans.as_path(), &busy);
        // Bounded by a window of its own, so a service that never reads its plan again fails here instead of holding the suite.
        assert!(
            wait_until_for(WaitingFor {
                window: DELIVERY_AFTER_A_REREAD,
                done: &|| {
                    return remote_tip(&stage) == stage.landed;
                },
            }),
            "the service read its plan again and delivered the commit by itself"
        );
        drop(nobody);
        second.join().expect("the second service ends");
    });
    assert_eq!(
        notices(&stage),
        0,
        "the record of the failure is gone once the push landed"
    );
    remove(stage.root.as_path());
}

/// How long the control of the wait holds its work:
/// five stall windows and two seconds more,
/// which is longer than the wait used to allow,
/// and no Git at all,
/// so only the wait's own figure is measured.
const HELD_PUSH: Duration = Duration::from_secs(STALL_SECONDS_NUMBER * 5 + 2);

/// What:
///  The wait for work the service does holds while that work is unfinished for longer than five stall windows.
/// Why:
///   The controls of this module failed in whole-suite runs on 2026-11-09 with a push that took 23.1 s,
/// while the wait allowed only five stall windows:
/// the stall window says when a push is silent for too long,
/// never how long a push may take,
/// because a push that works is never stopped (owner,
/// 2026-11-03:
/// "Stop only on no progress").
/// The work here is a hold and nothing else,
/// so the figure measured is the wait's own.
#[test]
fn the_wait_for_a_service_push_holds_past_five_stall_windows() {
    let began: Instant = Instant::now();
    let finished: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(HELD_PUSH);
            finished.store(true, Ordering::SeqCst);
        });
        assert!(
            wait_until(&|| return finished.load(Ordering::SeqCst)),
            "the wait held for work that took {HELD_PUSH:?}"
        );
    });
    assert!(
        began.elapsed() >= HELD_PUSH,
        "the work really took that long: {:?}",
        began.elapsed()
    );
}

/// What:
///  A push of a branch the person deleted settles with one notice and is not planned again,
/// and the notice names the commit and the ref that still holds it.
/// Why:
///   Nothing was sent and every later attempt would fail the same way before anything is,
/// so the item has a terminal state rather than an endless retry;
/// the commit is not on that branch any more because the person removed the branch,
///  and the words say where it still lives.
#[test]
fn a_push_of_a_branch_the_person_deleted_settles_with_one_notice() {
    let (root, git_dir, work, item, gone): (PathBuf, PathBuf, PathBuf, WorkItem, String) =
        deleted_branch_world("push-deleted-branch", false);
    let handlers: Arc<GitHandlers> = Arc::new(GitHandlers::new_for_a_test(git_context()));
    let mut retries: PushRetries = PushRetries::with_first_pause(PAUSE);
    assert_eq!(
        round_of(git_dir.as_path(), &handlers, &mut retries),
        None,
        "nothing is planned for a branch that is gone"
    );
    assert_eq!(
        settled_names(work.as_path()),
        vec![item.id()],
        "the push settles as done, not as a failure to retry"
    );
    let record: String = std::fs::read_dir(notice_directory(git_dir.as_path()))
        .expect("the notices")
        .flatten()
        .map(|entry| {
            return std::fs::read_to_string(entry.path()).expect("notice");
        })
        .collect();
    assert!(
        record.contains("no longer exists"),
        "the person is told the branch is gone: {record}"
    );
    assert!(
        record.contains(gone.as_str()),
        "with the commit named: {record}"
    );
    assert!(
        record.contains("refs/remotes/origin/feature"),
        "and the ref that still holds it: {record}"
    );
    // Nothing is tried again: a second round plans nothing and writes no second record.
    assert_eq!(
        round_of(git_dir.as_path(), &handlers, &mut retries),
        None,
        "a second round plans nothing either"
    );
    assert_eq!(
        std::fs::read_dir(notice_directory(git_dir.as_path()))
            .expect("the notices")
            .count(),
        1,
        "one notice, not one per attempt"
    );
    remove(root.as_path());
}

/// What:
///  A commit no ref of the repository holds any more is said to be in the object store alone,
/// and is named.
/// Why:
///   The person deleted the branch and the commit went with it,
/// so the only remaining word about that commit must say
///  that,
/// or they would look for it on a branch that does not exist.
#[test]
fn a_push_of_a_commit_no_ref_holds_says_so() {
    let (root, git_dir, work, item, gone): (PathBuf, PathBuf, PathBuf, WorkItem, String) =
        deleted_branch_world("push-deleted-branch-everywhere", true);
    let handlers: Arc<GitHandlers> = Arc::new(GitHandlers::new_for_a_test(git_context()));
    let mut retries: PushRetries = PushRetries::with_first_pause(PAUSE);
    assert_eq!(
        round_of(git_dir.as_path(), &handlers, &mut retries),
        None,
        "nothing is planned for a branch that is gone"
    );
    assert_eq!(
        settled_names(work.as_path()),
        vec![item.id()],
        "the push settles as done"
    );
    let record: String = std::fs::read_dir(notice_directory(git_dir.as_path()))
        .expect("the notices")
        .flatten()
        .map(|entry| {
            return std::fs::read_to_string(entry.path()).expect("notice");
        })
        .collect();
    assert!(
        record.contains("no ref of this repository"),
        "the person is told no ref holds the commit: {record}"
    );
    assert!(record.contains(gone.as_str()), "and it is named: {record}");
    remove(root.as_path());
}

/// What:
///  A failed push of a branch that still exists is retried,
/// even when the program the push ran printed a line about a missing branch.
/// Why:
///   The words of a push's output can be any program's,
/// and only the repository says whether this branch is there;
/// settling a live branch as deleted would stop its retry for good and tell the person it was deleted.
#[test]
fn a_failed_push_of_a_branch_that_exists_is_not_settled_as_a_gone_branch() {
    let root: PathBuf = fixture("push-live-branch-gone-words");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let remote: PathBuf = root.join("remote.git");
    git(
        root.as_path(),
        &["init", "--bare", "--quiet", remote.to_str().expect("utf-8")],
    );
    git(
        repo.as_path(),
        &["remote", "add", "origin", remote.to_str().expect("utf-8")],
    );
    std::fs::write(repo.join("a.txt"), b"one\n").expect("file");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=one"]);
    git(
        repo.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    // The program the push runs prints what a nested push of a missing branch prints, and refuses the push.
    let refusing: PathBuf = root.join("receive-pack-that-names-another-branch");
    std::fs::write(
        refusing.as_path(),
        "#!/bin/sh\necho 'error: src refspec refs/heads/helper does not match any' >&2\nexit 1\n",
    )
    .expect("the refusing program");
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(refusing.as_path(), std::fs::Permissions::from_mode(0o755))
            .expect("executable");
    }
    git(
        repo.as_path(),
        &[
            "config",
            "remote.origin.receivepack",
            refusing.to_str().expect("utf-8"),
        ],
    );
    std::fs::write(repo.join("a.txt"), b"two\n").expect("file");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=two"],
    );
    let landed: String = git_text(repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let git_dir: PathBuf = repo.join(".git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let item: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: repo.clone(),
        git_dir: git_dir.clone(),
        branch_ref: String::from("refs/heads/main"),
        oid: landed.clone(),
        parent: String::new(),
        created: String::from("2026-11-09T10:00:00.000Z"),
        tries: 0,
        transport: false,
    };
    enqueue(work.as_path(), &item).expect("enqueue");
    let handlers: Arc<GitHandlers> = Arc::new(GitHandlers::new_for_a_test(git_context()));
    let mut retries: PushRetries = PushRetries::with_first_pause(PAUSE);
    assert!(
        round_of(git_dir.as_path(), &handlers, &mut retries).is_some(),
        "the push is planned again, because main is still there"
    );
    assert!(
        names_in(
            work.as_path(),
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::DONE
        )
        .is_empty(),
        "and it is not settled as done"
    );
    let record: String = std::fs::read_dir(notice_directory(git_dir.as_path()))
        .map(|entries| {
            return entries
                .flatten()
                .map(|entry| {
                    return std::fs::read_to_string(entry.path()).unwrap_or_default();
                })
                .collect::<String>();
        })
        .unwrap_or_default();
    assert!(
        !record.contains("no longer exists"),
        "the person is not told the branch was deleted: {record}"
    );
    remove(root.as_path());
}

/// What:
///  A notice about a deleted branch whose refs could not be read says that it could not tell,
/// never that no ref holds the commit.
/// Why:
///   A failed query is not an empty answer,
/// and the person would stop looking for a commit the repository still holds.
#[test]
fn a_notice_of_a_gone_branch_says_when_the_refs_could_not_be_read() {
    let root: PathBuf = fixture("push-gone-branch-unreadable-refs");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let remote: PathBuf = root.join("remote.git");
    git(
        root.as_path(),
        &["init", "--bare", "--quiet", remote.to_str().expect("utf-8")],
    );
    git(
        repo.as_path(),
        &["remote", "add", "origin", remote.to_str().expect("utf-8")],
    );
    std::fs::write(repo.join("a.txt"), b"one\n").expect("file");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=one"]);
    git(
        repo.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    let git_dir: PathBuf = repo.join(".git");
    let work: PathBuf = work_directory(git_dir.as_path());
    // The branch is gone, and the commit the item names is no object of this repository, so the containment query fails.
    let absent: String = String::from("1234567890abcdef1234567890abcdef12345678");
    let item: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: repo.clone(),
        git_dir: git_dir.clone(),
        branch_ref: String::from("refs/heads/feature"),
        oid: absent.clone(),
        parent: String::new(),
        created: String::from("2026-11-09T10:00:00.000Z"),
        tries: 0,
        transport: false,
    };
    enqueue(work.as_path(), &item).expect("enqueue");
    let handlers: Arc<GitHandlers> = Arc::new(GitHandlers::new_for_a_test(git_context()));
    let mut retries: PushRetries = PushRetries::with_first_pause(PAUSE);
    assert_eq!(
        round_of(git_dir.as_path(), &handlers, &mut retries),
        None,
        "the branch is gone, so nothing is planned"
    );
    let record: String = std::fs::read_dir(notice_directory(git_dir.as_path()))
        .map(|entries| {
            return entries
                .flatten()
                .map(|entry| {
                    return std::fs::read_to_string(entry.path()).unwrap_or_default();
                })
                .collect::<String>();
        })
        .unwrap_or_default();
    assert!(
        record.contains("no longer exists"),
        "the branch is said to be gone: {record}"
    );
    assert!(
        record.contains("could not be told"),
        "and the notice says the refs could not be read: {record}"
    );
    assert!(
        !record.contains("no ref of this repository"),
        "it never says no ref holds it: {record}"
    );
    assert!(
        record.contains(absent.as_str()),
        "the commit is still named: {record}"
    );
    remove(root.as_path());
}

/// What:
///  A push whose branch question could not be asked says so,
///  names the scratch folder that stopped it,
///  keeps the reason,
///  and stays planned.
/// Why:
///   The push used to say the branch named no commit and hide the folder's refusal,
///  so a branch that did name a commit was described as naming none,
///  and neither the person's words nor the service's log line named the folder or why Git could not be asked.
///  An ordinary file stands where the state folder should be,
///  so the control fails the same way for root as for any account.
#[test]
fn a_push_whose_branch_question_could_not_be_asked_names_git_and_the_folder() {
    let home: PathBuf = fixture("push-question-unwritable-state-home");
    std::fs::create_dir_all(home.join(".local").as_path())
        .expect("the throwaway home's .local folder");
    std::fs::write(
        home.join(".local/state"),
        b"an ordinary file where the state folder should stand\n",
    )
    .expect("the state folder's place taken by an ordinary file");
    let named: [(&str, &std::ffi::OsStr); 2] = [
        ("HOME", home.as_os_str()),
        (
            crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::SWITCH_VARIABLE,
            std::ffi::OsStr::new("off"),
        ),
    ];
    let cleared: [&str; 1] = ["XDG_STATE_HOME"];
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_with_an_environment_of_its_own(
        module_path!(),
        "a_push_whose_branch_question_could_not_be_asked_names_git_and_the_folder",
        named.as_slice(),
        cleared.as_slice(),
        || {
            let stage: Stage = stage("push-question-unwritable-state");
            let git_dir: PathBuf = stage.repo.join(".git");
            let scratch: PathBuf =
                PathBuf::from(std::env::var_os("HOME").expect("the fixture's home"))
                    .join(".local/state/monochromatic-git-policy-cli/scratch");
            let handlers: Arc<GitHandlers> = Arc::new(GitHandlers::new_for_a_test(git_context()));
            let mut retries: PushRetries = PushRetries::with_first_pause(PAUSE);
            assert!(
                round_of(git_dir.as_path(), &handlers, &mut retries).is_some(),
                "the push stays planned, because the folder may become writable later"
            );
            let record: String = std::fs::read_dir(notice_directory(git_dir.as_path()))
                .expect("the notices")
                .flatten()
                .map(|entry| {
                    return std::fs::read_to_string(entry.path()).expect("notice");
                })
                .collect();
            assert!(
                record.contains("Git could not be asked which commit refs/heads/main names"),
                "the words say Git was not asked: {record}"
            );
            assert!(
                record.contains(scratch.to_string_lossy().as_ref()),
                "the words name the scratch folder that stopped the question: {record}"
            );
            assert!(
                record.contains("Not a directory") || record.contains("os error 20"),
                "the words keep the reason the folder could not be made: {record}"
            );
            assert!(
                !record.contains("named no commit"),
                "a question that was never asked is not answered as a branch with no commit: {record}"
            );
            let git: crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit =
                handlers.push_git(&stage.item);
            let exists_debug = format!(
                "{:?}",
                crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(
                    crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_branch_questions::branch_exists_awaiting(
                        &git,
                        stage.item.branch_ref.as_str(),
                    ),
                ),
            );
            assert!(
                exists_debug.starts_with("Err(")
                    && exists_debug.contains(scratch.to_string_lossy().as_ref()),
                "the existence question keeps its failure and names the folder: {exists_debug}"
            );
            remove(stage.root.as_path());
        },
    );
    remove(home.as_path());
}

/// The names a state directory of a work directory holds,
/// sorted.
fn names_in(
    work: &Path,
    state: &str,
) -> Vec<String> {
    let directory: PathBuf =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(work, state);
    let mut names: Vec<String> = std::fs::read_dir(directory.as_path())
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| {
            return entry.file_name().to_string_lossy().into_owned();
        })
        .collect();
    names.sort();
    return names;
}

/// What:
///  A repository with a commit on `feature`,
/// pushed once,
/// whose branch is then deleted.
/// Why:
///   The push's own failure is what the service must read,
/// so the fixture is a real repository and a real remote;
/// `everywhere` also deletes the branch on the remote and its tracking ref,
/// so no ref of the repository holds the commit any more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { repo, remote } = await repositoryWithBranch('feature');
/// ```
fn deleted_branch_world(
    name: &str,
    everywhere: bool,
) -> (PathBuf, PathBuf, PathBuf, WorkItem, String) {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "repo");
    let remote: PathBuf = root.join("remote.git");
    git(
        root.as_path(),
        &["init", "--bare", "--quiet", remote.to_str().expect("utf-8")],
    );
    git(
        repo.as_path(),
        &["remote", "add", "origin", remote.to_str().expect("utf-8")],
    );
    std::fs::write(repo.join("a.txt"), b"one\n").expect("file");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=one"]);
    git(
        repo.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    git(
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("b.txt"), b"gone\n").expect("file");
    git(repo.as_path(), &["add", "--", "b.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=two"]);
    git(
        repo.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "feature"],
    );
    let gone: String = git_text(repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    git(
        repo.as_path(),
        &["branch", "--delete", "--force", "feature"],
    );
    if everywhere {
        git(
            repo.as_path(),
            &["push", "--quiet", "origin", "--delete", "feature"],
        );
        git(
            repo.as_path(),
            &["update-ref", "-d", "refs/remotes/origin/feature"],
        );
    }
    let git_dir: PathBuf = repo.join(".git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let item: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: repo.clone(),
        git_dir: git_dir.clone(),
        branch_ref: String::from("refs/heads/feature"),
        oid: gone.clone(),
        parent: String::new(),
        created: String::from("2026-11-09T08:00:00.000Z"),
        tries: 0,
        transport: false,
    };
    enqueue(work.as_path(), &item).expect("enqueue");
    return (root, git_dir, work, item, gone);
}

/// The names a work directory holds as done,
/// sorted.
fn settled_names(work: &Path) -> Vec<String> {
    let done: PathBuf =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(
            work,
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::DONE,
        );
    let mut names: Vec<String> = std::fs::read_dir(done.as_path())
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| {
            return entry.file_name().to_string_lossy().into_owned();
        })
        .collect();
    names.sort();
    return names;
}

/// What a hook that declines every push says;
/// the person is shown it.
const DECLINE_MESSAGE: &str = "protected: pushes to main need a review";

/// The variables of the controls that go with a remote the service has no login for:
/// no prompt,
/// and no program that asks a person (the desktop's askpass helper,
/// which the host's own settings may name and which waits on a window),
/// may be waited for.
const NO_PROMPT: &[(&str, &str)] = &[("GIT_TERMINAL_PROMPT", "0"), ("GIT_ASKPASS", "/bin/true")];

/// The text of every record of a failed push the person has not been shown yet.
fn notice_text(stage: &Stage) -> String {
    return std::fs::read_dir(notice_directory(stage.repo.join(".git").as_path()))
        .map(|entries| {
            return entries
                .flatten()
                .map(|entry| {
                    return std::fs::read_to_string(entry.path()).expect("notice");
                })
                .collect::<String>();
        })
        .unwrap_or_default();
}

/// Point the stage's remote at another address.
fn point_remote_at(
    stage: &Stage,
    url: &str,
) {
    git(stage.repo.as_path(), &["remote", "set-url", "origin", url]);
}

/// One round of the service over the stage's repository with real Git,
/// the way the work loop runs it.
fn round_with_real_git(
    stage: &Stage,
    retries: &mut PushRetries,
) -> Option<Duration> {
    let handlers: Arc<GitHandlers> =
        Arc::new(GitHandlers::new_for_a_test(git_context()).with_push_environment(NO_PROMPT));
    return round_of(stage.repo.join(".git").as_path(), &handlers, retries);
}

/// A server that answers every request with a 401 and the request for a login,
/// until it is dropped.
struct LoginServer {
    /// The address it listens on.
    address: std::net::SocketAddr,
    /// Set when the server is to stop.
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// The thread that answers.
    thread: Option<std::thread::JoinHandle<()>>,
}

impl LoginServer {
    /// Start on a free loopback port.
    fn start() -> LoginServer {
        let listener: std::net::TcpListener =
            std::net::TcpListener::bind("127.0.0.1:0").expect("a free port");
        let address: std::net::SocketAddr = listener.local_addr().expect("its address");
        let stop: std::sync::Arc<std::sync::atomic::AtomicBool> =
            std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stopping: std::sync::Arc<std::sync::atomic::AtomicBool> = std::sync::Arc::clone(&stop);
        let thread = std::thread::spawn(move || {
            for connection in listener.incoming().flatten() {
                if stopping.load(Ordering::SeqCst) {
                    return;
                }
                let mut stream: std::net::TcpStream = connection;
                let mut request: [u8; 4096] = [0; 4096];
                let _read = std::io::Read::read(&mut stream, &mut request);
                let reply: &str = "HTTP/1.1 401 Unauthorized\r\nWWW-Authenticate: Basic realm=\"fixture\"\r\nContent-Length: 13\r\nConnection: close\r\n\r\nlogin needed\n";
                let _written = std::io::Write::write_all(&mut stream, reply.as_bytes());
            }
        });
        return LoginServer {
            address,
            stop,
            thread: Some(thread),
        };
    }
}

impl Drop for LoginServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _woken = std::net::TcpStream::connect(self.address);
        if let Some(thread) = self.thread.take() {
            let _joined = thread.join();
        }
    }
}

/// A push the server's hook declines is not tried again:
/// the person is told what the server said and that the service stops until their next commit,
/// and the plan stays empty.
#[test]
fn a_push_a_server_hook_declines_is_not_tried_again() {
    let stage: Stage = stage("push-retry-declined");
    let hook: PathBuf = stage.remote.join("hooks").join("pre-receive");
    std::fs::write(
        hook.as_path(),
        format!("#!/bin/sh\necho '{DECLINE_MESSAGE}' >&2\nexit 1\n"),
    )
    .expect("hook");
    let mut retries: PushRetries = PushRetries::with_first_pause(PAUSE);
    assert_eq!(
        round_with_real_git(&stage, &mut retries),
        None,
        "no wake is asked for a decline"
    );
    assert!(
        retries.directories().is_empty(),
        "no plan is made for a decline"
    );
    let record: String = notice_text(&stage);
    assert!(
        record.contains(DECLINE_MESSAGE) && record.contains("hook declined"),
        "the person is told what the server said: {record}"
    );
    assert!(
        record.contains("until your next commit") && !record.contains("tries this push again"),
        "{record}"
    );
    remove(stage.root.as_path());
}

/// The line GitHub's own server prints in a refused push when its protected-branch rule declines the update:
/// the code it answers with,
/// its words for it,
/// and the reference it refused.
const GITHUB_PROTECTED_BRANCH_LINE: &str =
    "error: GH006: Protected branch update failed for refs/heads/main.";

/// What:
///  GitHub's answer to a push it could not check the integrity of the Git LFS objects of,
///  word for word,
///  and the rejection line Git prints below it.
/// Why:
///   A hook's standard error reaches the client as `remote:` lines,
/// so a bare repository's own hook that prints these two lines gives this refusal's bytes back:
/// run once in a fixture of the round's own,
///  Git 2.56.1 printed
///  `remote: error: GH009: Git LFS object integrity could not be checked. Please contact GitHub support.`,
///  `remote: pre-receive hook declined`,
///  and `! [remote rejected] main -> main (pre-receive hook declined)`.
/// Citation:
///  `doc/troubleshooting/github-lfs-integrity-rejection.md`,
///  the section "A refused push of `main` on 2026-11-27T17:43:56-05:00,
///  cleared by a push by hand".
const GITHUB_LFS_INTEGRITY_LINE: &str =
    "error: GH009: Git LFS object integrity could not be checked. Please contact GitHub support.";

/// What:
///  A push GitHub refused with `GH009` is not the end of a plan the service already keeps:
///  the next try is planned,
///  the person is told the server refused the push,
///  which line the server said,
///  which try this is,
///  and that the service is still trying,
///  and nothing promises a stop that never comes.
/// Why:
///   The owner's answer of 2026-11-29 is that this one refusal stops being read as a decline and takes the schedule every
///  unclassified refusal gets:
/// pauses of 10,
/// 20,
/// 40 and 80 seconds and on up to ten minutes,
/// until the push lands or something moves the branch,
/// with no count and no last try
/// (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`).
///   A record of such a try said the push `did not finish, so the remote may or may not have taken that commit`,
///  which is untrue of a refusal:
/// the server refused the push and said so.
///   The plan is the one the service itself began,
/// because its first try met a server nothing answers at,
///  which is a failure no reading calls a decline,
///  so this control states the try that arrives second and every later one,
///  which is where a readable refusal used to end a plan at once.
#[test]
fn a_lfs_refusal_the_server_keeps_answering_is_not_the_end_of_the_plan() {
    let stage: Stage = stage("push-retry-gh009-keeps-coming-back");
    let hook: PathBuf = stage.remote.join("hooks").join("pre-receive");
    std::fs::write(
        hook.as_path(),
        format!("#!/bin/sh\necho '{GITHUB_LFS_INTEGRITY_LINE}' >&2\necho 'pre-receive hook declined' >&2\nexit 1\n"),
    )
    .expect("hook");
    std::fs::set_permissions(hook.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("hook is executable");
    let git_dir: PathBuf = stage.repo.join(".git");
    let plans: PathBuf = stage.root.join("journal").join(PLAN_DIRECTORY);
    // The first try meets a server nothing answers at, so the plan this control runs its second try of is one the service
    //  began by itself.
    let reachable: String = git_text(stage.repo.as_path(), &["remote", "get-url", "origin"])
        .trim()
        .to_owned();
    point_remote_at(&stage, "http://127.0.0.1:1/r.git");
    let mut retries: PushRetries = PushRetries::restored(PAUSE, plans.as_path());
    let first: Option<Duration> = round_with_real_git(&stage, &mut retries);
    assert!(
        first.is_some(),
        "a failure no reading calls a decline is planned again"
    );
    assert_eq!(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_loaded::load(plans.as_path()).len(),
        1,
        "the plan the service began is in its journal"
    );
    assert!(
        !notice_text(&stage).contains("was refused by the server"),
        "the service cannot say the server refused a push it never reached"
    );
    // The server answers the next try with GitHub's Git LFS refusal.
    point_remote_at(&stage, reachable.as_str());
    std::thread::sleep(first.expect("the pause the plan asks for"));
    let _second: Option<Duration> = round_with_real_git(&stage, &mut retries);
    assert_ne!(
        remote_tip(&stage),
        stage.landed,
        "the server refused the try"
    );
    let kept: Vec<crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan> =
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_loaded::load(plans.as_path());
    assert_eq!(
        kept.len(),
        1,
        "the refusal planned the next try instead of ending the branch: {kept:?}"
    );
    assert_eq!(
        kept[0].attempt, 2,
        "the next try is the one the plan names: {kept:?}"
    );
    let stored: String = notice_text(&stage);
    // What the person reads at the next command, which is the record through the words the notice gives it.
    let shown: Vec<String> =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices(push_failures(git_dir.as_path()));
    assert_eq!(shown.len(), 1, "one record for the refusal: {shown:?}");
    let record: &str = shown[0].as_str();
    for said in [
        "was refused by the server",
        "GH009",
        "keeps trying with longer pauses",
        "(try 3)",
        "It is saved in this repository and nothing was lost",
        "run `git push`",
    ] {
        assert!(record.contains(said), "{said} in {record}");
    }
    for absent in [
        "may or may not have taken that commit",
        "did not finish",
        "until your next commit",
        "stopped trying this branch",
        "of 5",
    ] {
        assert!(
            !record.contains(absent),
            "{absent} is untrue of a refusal that is tried again: {record}"
        );
    }
    assert!(
        stored.contains(GITHUB_LFS_INTEGRITY_LINE),
        "the server's own line is the record's evidence: {stored}"
    );
    remove(stage.root.as_path());
}

/// What:
///  A push GitHub refuses with `GH009` is landed by the commit service itself once the server takes it,
///  with no new commit and with no push by hand.
/// Why:
///   Every recorded refusal of this cause cleared with no change to the commit:
/// the one of `2026-11-27T17:43:56-05:00` was landed by a plain `git push` of the same commit 204 seconds later
/// (`doc/troubleshooting/github-lfs-integrity-rejection.md`).
/// The owner's answer of 2026-11-29 is that the service keeps trying it,
/// which is a plan that ends when the push lands.
/// The hook below answers as GitHub did on the first push and as it did on the second.
#[test]
fn a_push_a_server_refuses_with_gh009_is_tried_again_and_lands_without_a_new_commit() {
    let stage: Stage = stage("push-retry-gh009-clears");
    let refused_once: PathBuf = stage.root.join("refused-once");
    let hook: PathBuf = stage.remote.join("hooks").join("pre-receive");
    std::fs::write(
        hook.as_path(),
        format!(
            "#!/bin/sh\nif [ ! -e '{marker}' ]; then\n  echo '{GITHUB_LFS_INTEGRITY_LINE}' >&2\n  echo 'pre-receive hook declined' >&2\n  : > '{marker}'\n  exit 1\nfi\nexit 0\n",
            marker = refused_once.display()
        ),
    )
    .expect("hook");
    std::fs::set_permissions(hook.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("hook is executable");
    // The plan a round keeps before it promises the next try: without one the service says nothing about trying again,
    //  and a service that keeps none reports the push as failed (`Replanning::first`).
    let plans: PathBuf = stage.root.join("journal").join(PLAN_DIRECTORY);
    let mut retries: PushRetries = PushRetries::restored(PAUSE, plans.as_path());
    let first: Option<Duration> = round_with_real_git(&stage, &mut retries);
    assert_ne!(
        remote_tip(&stage),
        stage.landed,
        "the server refused the first push the service made"
    );
    let kept: Vec<crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan> =
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_loaded::load(plans.as_path());
    assert_eq!(
        kept.len(),
        1,
        "the refusal planned the next try, so nothing stops the branch: {kept:?}"
    );
    let record: String = notice_text(&stage);
    assert!(
        record.contains("tries this push again by itself") && record.contains("GH009"),
        "the person is told GitHub's words and that the service tries again: {record}"
    );
    assert!(
        !record.contains("until your next commit"),
        "the service does not stop for a refusal it keeps trying: {record}"
    );
    let wait: Duration = first.expect("the service says when to look at the repository again");
    assert!(
        wait <= PAUSE + Duration::from_secs(5),
        "the wake is for the retry: {wait:?}"
    );
    std::thread::sleep(wait);
    let second: Option<Duration> = round_with_real_git(&stage, &mut retries);
    assert_eq!(
        remote_tip(&stage),
        stage.landed,
        "the service landed the commit on its own"
    );
    assert_eq!(
        notices(&stage),
        0,
        "the record of the refusal is gone once the push landed"
    );
    assert_eq!(second, None, "nothing is left to try again");
    remove(stage.root.as_path());
}

/// What:
///  A push a server refuses with GitHub's protected-branch code is landed by the commit service itself once the
///  server takes it,
/// with no new commit and with no push by hand.
/// Why:
///   At `2026-11-11T06:42-05:00` the auto-push of `main` was refused with `GH006` one minute after another session
///  had pushed `main`,
/// the wrapper stopped pushing the branch until the next commit,
/// and a plain `git push origin main` of the same commit two minutes later landed it
///  (`doc/troubleshooting/github-protected-branch-refusal-that-cleared.md`).
/// The hook below answers as GitHub did on the first push and as it did on the second:
/// the refusal is the server's answer at that moment,
/// and the retry is the service's own.
#[test]
fn a_push_a_server_refuses_with_gh006_is_tried_again_and_lands_without_a_new_commit() {
    let stage: Stage = stage("push-retry-gh006-clears");
    let refused_once: PathBuf = stage.root.join("refused-once");
    let hook: PathBuf = stage.remote.join("hooks").join("pre-receive");
    // A hook's standard error reaches the client as `remote:` lines, so the code arrives in the push's output as GitHub's does.
    std::fs::write(
        hook.as_path(),
        format!("#!/bin/sh\nif [ ! -e '{marker}' ]; then\n  echo '{GITHUB_PROTECTED_BRANCH_LINE}' >&2\n  : > '{marker}'\n  exit 1\nfi\nexit 0\n", marker = refused_once.display()),
    )
    .expect("hook");
    std::fs::set_permissions(hook.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("hook is executable");
    let mut retries: PushRetries = PushRetries::with_first_pause(PAUSE);
    let first: Option<Duration> = round_with_real_git(&stage, &mut retries);
    assert_ne!(
        remote_tip(&stage),
        stage.landed,
        "the server refused the first push the service made"
    );
    assert_eq!(
        notices(&stage),
        1,
        "the person is told the push was refused"
    );
    let record: String = notice_text(&stage);
    assert!(
        record.contains("tries this push again by itself") && record.contains("GH006"),
        "the person is told GitHub's words and that the service tries again: {record}"
    );
    assert!(
        record.contains(&format!("(try 2 of {PROTECTED_BRANCH_TRIES})")),
        "the record names the try and the last one: {record}"
    );
    assert!(
        !record.contains("keeps trying with longer pauses"),
        "the record promises no tries until the push lands, because this cause stops after its last: {record}"
    );
    let wait: Duration = first.expect("the service says when to look at the repository again");
    assert!(
        wait <= PAUSE + Duration::from_secs(5),
        "the wake is for the retry: {wait:?}"
    );
    std::thread::sleep(wait);
    let second: Option<Duration> = round_with_real_git(&stage, &mut retries);
    assert_eq!(
        remote_tip(&stage),
        stage.landed,
        "the service landed the commit on its own"
    );
    assert_eq!(
        notices(&stage),
        0,
        "the record of the refusal is gone once the push landed"
    );
    assert_eq!(second, None, "nothing is left to try again");
    let head: String = git_text(stage.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    assert_eq!(
        head, stage.landed,
        "the push landed the commit that was already there, with no new one"
    );
    remove(stage.root.as_path());
}

/// A push that needs a login the service does not have is not tried again,
/// and the person is told to log in.
#[test]
fn a_push_that_needs_a_login_is_not_tried_again() {
    let stage: Stage = stage("push-retry-login");
    let server: LoginServer = LoginServer::start();
    point_remote_at(&stage, format!("http://{}/r.git", server.address).as_str());
    let mut retries: PushRetries = PushRetries::with_first_pause(PAUSE);
    assert_eq!(
        round_with_real_git(&stage, &mut retries),
        None,
        "no wake is asked for a login failure"
    );
    assert!(
        retries.directories().is_empty(),
        "no plan is made for a login failure"
    );
    let record: String = notice_text(&stage);
    assert!(
        record.contains("Log in")
            && record.contains("until your next commit")
            && !record.contains("tries this push again"),
        "{record}"
    );
    remove(stage.root.as_path());
}

/// The program that stands in for the desktop's password dialog (`SSH_ASKPASS`):
/// it writes the prompt it was given to `log` and answers a user name,
/// so no window ever opens,
/// and the log shows whether anything asked.
fn recorder(
    root: &Path,
    log: &Path,
) -> PathBuf {
    let program: PathBuf = root.join("recorded-askpass");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        program.as_path(),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$1\" >> '{}'\nprintf 'probe-user\\n'\n",
            log.display()
        )
        .as_bytes(),
    );
    return program;
}

/// What the recorder was asked,
/// one prompt per line;
/// nothing when it was never started.
fn prompts_recorded(log: &Path) -> String {
    return std::fs::read_to_string(log).unwrap_or_default();
}

/// What:
///  Send real Git at the login this server demands,
///  with the recorder named as the program to ask,
///  and require the recorder's log to hold the question.
/// Why:
///   The control beside this arm asserts that the log stays empty,
///  and an empty log is proof only while the program that writes it can start under the confinement the run is under:
///  a program the confinement refuses leaves the log exactly as empty as the rule does
///  (`doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`,
///  "The tests that would pass with their program refused").
///  Git here is the binary the service's own push runs,
///  at the path a profile attaches to,
///  in the stage's repository and against the stage's remote,
///  and the recorder is the file the control names,
///  so the program that would write the log in the push starts here or nowhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// execFileSync('/usr/bin/git', ['push', url, 'main'], { cwd: repo, env: { GIT_ASKPASS: recorder } });
/// expect(promptsRecorded(log)).not.toBe('');
/// ```
fn git_logs_the_recorders_question(
    stage: &Stage,
    url: &str,
    names: &[(&str, &str)],
    log: &Path,
) {
    let mut command: std::process::Command = std::process::Command::new(REAL_GIT);
    command
        .current_dir(stage.repo.as_path())
        .env_clear()
        .env("PATH", "/usr/bin:/bin");
    for (name, value) in
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::isolated_overlay()
    {
        command.env(name, value);
    }
    for (name, value) in names {
        command.env(name, value);
    }
    command.args(["push", url, "main"]);
    // What: `output_of_within_bound` runs the arm's Git on this thread, and the crate's bound for one query of a control
    //       ends it and says how long it waited.
    // Why: `Command::output` waits with no end, and the server this push asks stands on this host, so an answer is a
    //      local one or there is none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ran = outputOfWithinBound(command.args(['push', url, 'main']), FIXTURE_GIT_BOUND);
    // ```
    let ran: std::process::Output =
        output_of_within_bound(&mut command, FIXTURE_GIT_BOUND).expect("the arm's Git starts");
    let asked: String = prompts_recorded(log);
    assert!(
        !asked.is_empty(),
        "the recorder answered the login this server demands, so its empty log in the control means the rule held \
         rather than that the program never started; Git ended {:?} and wrote: {}",
        ran.status.code(),
        String::from_utf8_lossy(ran.stderr.as_slice())
    );
}

/// What:
///  The push environment that makes the recorder the program Git and git-lfs would run when neither was
///  told not to ask:
///  both names they try before `GIT_TERMINAL_PROMPT`,
///  `GIT_ASKPASS` and `SSH_ASKPASS`.
/// Why:
///   The service's push environment inherits the whole process environment (`push_environment_of`),
///  so a control that named only `SSH_ASKPASS` would depend on the host:
///  on a host whose `GIT_ASKPASS` is set,
///  that program is the one Git runs,
///  the recorder's log stays empty,
///  and the log would prove nothing even if the service stopped setting `GIT_ASKPASS` at all.
/// Naming the recorder under both makes its empty log the proof on every host:
/// the empty `GIT_ASKPASS` the service sets (`service_child_overlay`) kept every prompt program away,
///  whichever of the two names the host itself carries.
fn askpass_names(program: &Path) -> [(&str, &str); 2] {
    let recorded: &str = program.to_str().expect("the recorder's path is text");
    return [("GIT_ASKPASS", recorded), ("SSH_ASKPASS", recorded)];
}

/// A push to a server that answers 401 never starts the program the host names as its askpass helper:
/// Git tries `GIT_ASKPASS`,
///  then `core.askPass`,
/// then `SSH_ASKPASS` before it reads `GIT_TERMINAL_PROMPT` (Git 2.56.0 `prompt.c`),
/// so the service sets `GIT_ASKPASS` to the empty string.
/// The failure is the login failure the person is told about,
/// reached without a wait.
/// The arm before it shows the same recorder answering this server,
/// so the empty log below means the rule held.
#[test]
fn a_background_push_that_needs_a_login_never_starts_the_hosts_askpass_program() {
    let stage: Stage = stage("push-never-prompts");
    let server: LoginServer = LoginServer::start();
    let url: String = format!("http://{}/r.git", server.address);
    point_remote_at(&stage, url.as_str());
    let log: PathBuf = stage.root.join("askpass.log");
    let program: PathBuf = recorder(stage.root.as_path(), log.as_path());
    let names: [(&str, &str); 2] = askpass_names(program.as_path());
    git_logs_the_recorders_question(&stage, url.as_str(), &names, log.as_path());
    std::fs::remove_file(log.as_path()).expect("the arm's log goes before the control reads it");
    let handlers: Arc<GitHandlers> =
        Arc::new(GitHandlers::new_for_a_test(git_context()).with_push_environment(&names));
    let mut retries: PushRetries = PushRetries::with_first_pause(PAUSE);
    let wake: Option<Duration> =
        round_of(stage.repo.join(".git").as_path(), &handlers, &mut retries);
    assert_eq!(
        prompts_recorded(log.as_path()),
        "",
        "nothing asked a person for a name or a password"
    );
    assert_eq!(
        wake, None,
        "a login failure is final and the push did not wait for an answer, so no wake is asked for"
    );
    assert!(
        retries.directories().is_empty(),
        "no plan is made for a login failure"
    );
    let record: String = notice_text(&stage);
    assert!(
        record.contains("Log in")
            && record.contains("until your next commit")
            && !record.contains("tries this push again"),
        "{record}"
    );
    remove(stage.root.as_path());
}

/// The Git LFS upload of a background push gets the same environment:
/// `git-lfs` reads `GIT_ASKPASS`,
/// then `core.askpass`,
/// then `SSH_ASKPASS` itself (`creds/creds.go`,
/// v3.8.1),
/// so the stand-in below follows that order and asks the recorder when it may,
///  and it keeps the `GIT_TERMINAL_PROMPT` it was given.
/// The real `git-lfs` is not in the gate's image;
/// the troubleshooting note holds the run of the real one.
/// The arm before the control runs the same stand-in through the same plan with the recorder named,
/// so the empty log below means the service's environment kept the question away.
#[test]
fn a_background_lfs_upload_never_starts_the_hosts_askpass_program() {
    let stage: Stage = stage("lfs-never-prompts");
    let log: PathBuf = stage.root.join("askpass.log");
    let program: PathBuf = recorder(stage.root.as_path(), log.as_path());
    let seen: PathBuf = stage.root.join("lfs-terminal-prompt");
    let bin: PathBuf = stage.root.join("bin");
    std::fs::create_dir_all(bin.as_path()).expect("bin directory");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        bin.join("git-lfs").as_path(),
        format!("#!/bin/sh\nprintf '%s' \"$GIT_TERMINAL_PROMPT\" > '{}'\nasker=\"${{GIT_ASKPASS-$SSH_ASKPASS}}\"\nif [ -n \"$asker\" ]; then \"$asker\" 'Username for \"http://127.0.0.1\"' > /dev/null; fi\nexit 2\n", seen.display()).as_bytes(),
    );
    let path: String = format!("{}:/usr/bin:/bin", bin.display());
    let names: [(&str, &str); 2] = askpass_names(program.as_path());
    let handlers: Arc<GitHandlers> =
        Arc::new(GitHandlers::new_for_a_test(git_context()).with_push_environment(&names));
    let item: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: stage.repo.to_path_buf(),
        git_dir: stage.repo.join(".git").to_path_buf(),
        branch_ref: String::from("refs/heads/main"),
        oid: stage.landed.clone(),
        parent: String::new(),
        created: String::from("2026-11-07T07:00:00.000Z"),
        tries: 0,
        transport: false,
    };
    let plan: crate::uploading_large_files::reading_what_a_push_would_upload::lfs_upload_plan_itself::UploadPlan =
        crate::uploading_large_files::reading_what_a_push_would_upload::lfs_upload_plan_itself::UploadPlan {
            remotes: vec![std::ffi::OsString::from("origin")],
            refs: vec![std::ffi::OsString::from("main")],
            everything: false,
            submodules: false,
            full_scan: false,
            confirmed_tracking_refs: Vec::new(),
            objects: None,
            lfs_server: None,
        };
    // The lookup of `git-lfs` takes the first `PATH` of the environment, so the stand-in's directory replaces the inherited one.
    let mut git: crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit = handlers.push_git(&item);
    git.environment.retain(|(name, _)| {
        return name != "PATH";
    });
    git.environment.push((
        std::ffi::OsString::from("PATH"),
        std::ffi::OsString::from(path.as_str()),
    ));
    // The arm: the same runner, the same environment and the same plan, with the empty `GIT_ASKPASS` the rule sets replaced
    //  by the recorder, so an empty log below can only mean the rule kept the question away and not that the stand-in never
    //  asked.
    let mut named: crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit = git.clone();
    named.environment.retain(|(name, _value)| {
        return name != "GIT_ASKPASS";
    });
    named.environment.push((
        std::ffi::OsString::from("GIT_ASKPASS"),
        program.clone().into_os_string(),
    ));
    let asked = crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_upload::run_upload_bounded(&named, &plan)
        .expect("the arm's upload ran")
        .expect("the stand-in failed the arm's upload");
    assert_eq!(asked.exit_code, 2, "{}", asked.output);
    assert!(
        !prompts_recorded(log.as_path()).is_empty(),
        "the stand-in asked the recorder and the recorder answered, so its empty log in the control means the rule held \
         rather than that the program never started: {}",
        asked.output
    );
    std::fs::remove_file(log.as_path()).expect("the arm's log goes before the control reads it");
    let outcome = crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_upload::run_upload_bounded(&git, &plan);
    let failed = outcome
        .expect("the upload ran")
        .expect("the stand-in failed the upload");
    assert_eq!(failed.exit_code, 2, "{}", failed.output);
    assert_eq!(
        prompts_recorded(log.as_path()),
        "",
        "git-lfs asked a person for a name"
    );
    assert_eq!(
        std::fs::read_to_string(seen.as_path()).expect("the stand-in ran"),
        "0",
        "git-lfs was told not to prompt on a terminal"
    );
    remove(stage.root.as_path());
}

/// The user and password of a URL a server's hook prints in the push controls that look for leaked credentials.
const SENTINEL_URL_USERINFO: &str = "sentinel-user:sentinel-password-4f9c";

/// Every file below `root` that holds `needle`,
/// skipping the directories named in `skip`.
fn files_holding(
    root: &Path,
    needle: &str,
    skip: &[PathBuf],
) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    for entry in std::fs::read_dir(root)
        .expect("a readable directory")
        .flatten()
    {
        let path: PathBuf = entry.path();
        if skip.contains(&path) {
            continue;
        }
        let kind: std::fs::FileType = entry.file_type().expect("a file type");
        if kind.is_dir() {
            found.extend(files_holding(path.as_path(), needle, skip));
        } else if kind.is_file()
            && std::fs::read(path.as_path()).is_ok_and(|bytes| {
                return String::from_utf8_lossy(bytes.as_slice()).contains(needle);
            })
        {
            found.push(path);
        }
    }
    return found;
}

/// A server's words can carry a URL with a user and a password (a hook that prints where to log in is one way;
/// an older Git printed the remote's own URL that way),
/// and the push output is stored for the person in the failure record,
/// the work records and the journal.
/// None of them keeps the password or the user part:
/// the scan covers every file of the fixture except the hook that prints it,
/// with a planted file first to show the scan finds a leak,
/// and the Git run of the push to show the words do carry it.
#[test]
fn a_failed_push_whose_output_names_a_url_with_a_password_leaves_it_in_no_file_the_wrapper_writes()
{
    let stage: Stage = stage("push-output-keeps-no-password");
    let hooks: PathBuf = stage.remote.join("hooks");
    std::fs::write(hooks.join("pre-receive"), format!("#!/bin/sh\necho 'log in at https://{SENTINEL_URL_USERINFO}@example.test/login first' >&2\nexit 1\n")).expect("hook");
    let mut leaks: Vec<PathBuf> = Vec::new();
    let planted: PathBuf = stage.root.join("planted.txt");
    std::fs::write(
        planted.as_path(),
        format!("https://{SENTINEL_URL_USERINFO}@example.test/"),
    )
    .expect("planted file");
    assert_eq!(
        files_holding(
            stage.root.as_path(),
            SENTINEL_URL_USERINFO,
            std::slice::from_ref(&hooks)
        ),
        vec![planted.clone()],
        "the scan finds a file that holds the credentials"
    );
    std::fs::remove_file(planted.as_path()).expect("the planted file goes");
    let direct =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git_output(
            stage.repo.as_path(),
            &["push", "origin", "main"],
        );
    assert!(
        String::from_utf8_lossy(direct.stderr.as_slice()).contains(SENTINEL_URL_USERINFO),
        "Git's own words carry the credentials, so the scan below is not vacuous"
    );
    let handlers: Arc<GitHandlers> =
        Arc::new(GitHandlers::new_for_a_test(git_context()).with_push_environment(NO_PROMPT));
    let mut retries: PushRetries = PushRetries::with_first_pause(PAUSE);
    let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        let _wake = round_of(stage.repo.join(".git").as_path(), &handlers, &mut retries);
    });
    let record: String = notice_text(&stage);
    assert!(
        record.contains("log in at https://") && record.contains("<credentials>"),
        "the person is shown the words with the credentials masked: {record}"
    );
    leaks.extend(files_holding(
        stage.root.as_path(),
        SENTINEL_URL_USERINFO,
        std::slice::from_ref(&hooks),
    ));
    for part in SENTINEL_URL_USERINFO.split(':') {
        leaks.extend(files_holding(
            stage.root.as_path(),
            part,
            std::slice::from_ref(&hooks),
        ));
        assert!(
            entries.iter().all(|entry| {
                return !entry.message.contains(part);
            }),
            "the journal keeps the credentials of a URL: {part}"
        );
    }
    assert!(
        leaks.is_empty(),
        "files that hold the credentials: {leaks:?}"
    );
    remove(stage.root.as_path());
}

/// A push that cannot reach the remote at all is still tried again by the service.
#[test]
fn an_offline_push_is_still_tried_again() {
    let stage: Stage = stage("push-retry-offline");
    let closed: std::net::TcpListener =
        std::net::TcpListener::bind("127.0.0.1:0").expect("a free port");
    let address: std::net::SocketAddr = closed.local_addr().expect("its address");
    drop(closed);
    point_remote_at(&stage, format!("http://{address}/r.git").as_str());
    let mut retries: PushRetries = PushRetries::with_first_pause(PAUSE);
    let wait: Duration =
        round_with_real_git(&stage, &mut retries).expect("a wake is asked for the retry");
    assert!(wait <= PAUSE + RETRY_SLACK, "{wait:?}");
    assert_eq!(retries.directories().len(), 1, "the push is planned again");
    assert!(notice_text(&stage).contains("tries this push again by itself"));
    remove(stage.root.as_path());
}

/// A rejection by the server for a reason this release does not know is tried again,
/// and the journal names the line it did not recognise.
/// Git 2.56.0 refuses a reference that `receive.hideRefs` hides with `deny updating a hidden ref`
///  (`builtin/receive-pack.c`),
/// which is no hook and no login,
/// so it stands for a reason nobody has listed.
/// The line Git prints names the refspec's source,
/// and the automatic push sends the commit the branch named before it read the worktree rather than the
///  branch's reference (`pushing_after_a_commit_and_pushing_by_hand/pushing_what_the_commit_service_saved/pushing_a_landed_commit.rs`,
/// `source_of`),
/// so the line names that commit and the branch it goes to.
#[test]
fn a_rejection_the_release_does_not_know_is_tried_again_and_named_in_the_journal() {
    use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_words_of_one_entry::Priority;
    let stage: Stage = stage("push-retry-unknown-rejection");
    // The stage's hook stalls the first push; this control is about the answer of the server, so the hook goes.
    std::fs::remove_file(stage.remote.join("hooks").join("pre-receive"))
        .expect("the stalling hook");
    git(
        stage.remote.as_path(),
        &["config", "receive.hideRefs", "refs/heads/main"],
    );
    let item: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: stage.repo.to_path_buf(),
        git_dir: stage.repo.join(".git").to_path_buf(),
        branch_ref: String::from("refs/heads/main"),
        oid: stage.landed.clone(),
        parent: String::new(),
        created: String::from("2026-11-03T05:40:00.000Z"),
        tries: 0,
        transport: false,
    };
    let handlers: Arc<GitHandlers> =
        Arc::new(GitHandlers::new_for_a_test(git_context()).with_push_environment(NO_PROMPT));
    let mut verdict: Option<Verdict> = None;
    let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        verdict = Some(handlers.push(std::slice::from_ref(&item)));
    });
    assert!(matches!(verdict, Some(Verdict::Retry(_))), "{verdict:?}");
    let named = entries
        .iter()
        .find(|entry| {
            return entry
                .message
                .contains("a reason this release does not know");
        })
        .expect("the journal names the rejection");
    assert_eq!(named.priority, Priority::Warning);
    assert!(
        named.message.contains(item.oid.as_str()),
        "the line names the commit the push sent: {}",
        named.message
    );
    assert!(
        named
            .message
            .contains("-> main (deny updating a hidden ref)"),
        "the line names the branch the commit goes to and the server's reason: {}",
        named.message
    );
    remove(stage.root.as_path());
}

/// The directories a service of this instance was woken for,
/// as the journal of a service that ended holds them.
fn watched_by_an_earlier_service(stage: &Stage) -> PathBuf {
    let store: PathBuf = stage.root.join("journal").join(WATCH_DIRECTORY);
    ClaimWatch::restored(store.as_path(), None).remember(stage.repo.join(".git").as_path());
    return store;
}

/// Lets the stage's hook accept pushes,
/// as it does after its first stall.
fn let_pushes_through(stage: &Stage) {
    std::fs::write(stage.root.join("stalled-once"), b"")
        .expect("the marker that makes the hook accept");
}

/// The file name of the push record of `commit` on the stage's branch,
/// which is `main`:
/// the record's own id,
/// which carries the branch as well as the commit.
fn push_record_id(commit: &str) -> String {
    return WorkItem {
        kind: WorkKind::Push,
        repository: PathBuf::new(),
        git_dir: PathBuf::new(),
        branch_ref: String::from("refs/heads/main"),
        oid: String::from(commit),
        parent: String::new(),
        created: String::new(),
        tries: 0,
        transport: false,
    }
    .id();
}

/// Moves the item of `commit` to `claimed` as a service would have claimed it `age` ago,
/// and gives the claim's path.
fn claim_as_a_dead_service_did(
    stage: &Stage,
    commit: &str,
    age: Duration,
) -> PathBuf {
    let work: PathBuf = work_directory(stage.repo.join(".git").as_path());
    let id: String = push_record_id(commit);
    let last_renewal: ClaimTime = ClaimTime::read().rewound(age);
    let claimed: PathBuf = work.join("claimed").join(
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::claim_file_name(
            id.as_str(),
            "0123456789abcdef0123456789abcdef",
            &last_renewal,
        ),
    );
    std::fs::create_dir_all(work.join("claimed")).expect("the claimed directory");
    std::fs::rename(work.join("pending").join(id), claimed.as_path())
        .expect("claimed by the service that died");
    return claimed;
}

/// Run `work_loop` on a thread as a service that has just started:
/// the plan and the watch are read from the journal,
/// and no wake is sent.
fn start_service_watching<'scope>(
    scope: &'scope std::thread::Scope<'scope, '_>,
    handlers: &'scope GitHandlers,
    plans: &'scope Path,
    watched: &'scope Path,
    busy: &'scope Arc<AtomicUsize>,
) -> (
    UnboundedSender<Wake>,
    std::thread::ScopedJoinHandle<'scope, ()>,
) {
    return start_service_watching_with(scope, handlers, PAUSE, plans, watched, busy);
}

/// The same with the first pause of a push that is tried again given.
fn start_service_watching_with<'scope>(
    scope: &'scope std::thread::Scope<'scope, '_>,
    handlers: &'scope GitHandlers,
    first: Duration,
    plans: &'scope Path,
    watched: &'scope Path,
    busy: &'scope Arc<AtomicUsize>,
) -> (
    UnboundedSender<Wake>,
    std::thread::ScopedJoinHandle<'scope, ()>,
) {
    let (sender, mut receiver) = unbounded_channel::<Wake>();
    let running = scope.spawn(move || {
        work_loop(
            &mut receiver,
            handlers,
            busy,
            PushRetries::restored(first, plans),
            ClaimWatch::restored(watched, None),
        );
    });
    return (sender, running);
}

/// A service killed while it holds a claim is followed by one that runs the claim without any wake:
/// nobody commits after the kill,
///  no wrapper command runs,
/// and the service started in its place looks at the repository an earlier service was woken for,
/// finds the claim held by a holder that does not renew it,
/// and pushes once the lease is over.
#[test]
fn a_claim_left_by_a_killed_service_is_run_by_its_successor_with_no_wake() {
    let stage: Stage = stage("push-claim-no-wake");
    let_pushes_through(&stage);
    let store: PathBuf = watched_by_an_earlier_service(&stage);
    let claimed: PathBuf = claim_as_a_dead_service_did(
        &stage,
        stage.landed.as_str(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE - Duration::from_secs(2),
    );
    let handlers: Arc<GitHandlers> = Arc::new(GitHandlers::new_for_a_test(git_context()));
    let plans: PathBuf = stage.root.join("journal").join(PLAN_DIRECTORY);
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    std::thread::scope(|scope| {
        let (sender, running) =
            start_service_watching(scope, &handlers, plans.as_path(), store.as_path(), &busy);
        assert!(
            wait_until(&|| {
                return remote_tip(&stage) == stage.landed;
            }),
            "the successor pushed the claimed commit although nothing woke it"
        );
        assert!(
            wait_until(&|| {
                return !claimed.exists();
            }),
            "the claim was settled"
        );
        drop(sender);
        running.join().expect("the service ends");
    });
    assert!(
        work_directory(stage.repo.join(".git").as_path())
            .join("done")
            .join(push_record_id(stage.landed.as_str()))
            .exists(),
        "settled as done"
    );
    remove(stage.root.as_path());
}

/// The wake of a repository is written down by the worker before it drains,
/// so that a service killed in the middle of the first claim is followed by one that knows where to look;
/// a service that restarts finds the file.
#[test]
fn a_wake_writes_the_repository_down_for_the_next_service() {
    let stage: Stage = stage("push-claim-wake-written");
    let_pushes_through(&stage);
    let git_dir: PathBuf = stage.repo.join(".git");
    let store: PathBuf = stage.root.join("journal").join(WATCH_DIRECTORY);
    let plans: PathBuf = stage.root.join("journal").join(PLAN_DIRECTORY);
    let handlers: Arc<GitHandlers> = Arc::new(GitHandlers::new_for_a_test(git_context()));
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    assert!(
        ClaimWatch::restored(store.as_path(), None)
            .directories()
            .is_empty(),
        "a new journal watches nothing"
    );
    std::thread::scope(|scope| {
        let (sender, running) =
            start_service_watching(scope, &handlers, plans.as_path(), store.as_path(), &busy);
        sender
            .send((git_dir.clone(), None))
            .expect("the service takes the wake");
        assert!(
            wait_until(&|| {
                return remote_tip(&stage) == stage.landed;
            }),
            "the wake was run"
        );
        drop(sender);
        running.join().expect("the service ends");
    });
    assert_eq!(
        ClaimWatch::restored(store.as_path(), None).directories(),
        vec![git_dir],
        "the next service looks at the repository by itself"
    );
    remove(stage.root.as_path());
}

/// The service that starts in place of another runs what is pending at once but leaves a claim whose holder renewed it a moment
///  ago alone:
/// the lease decides that a holder is dead,
/// never the start of a successor,
/// so the work is not run twice.
#[test]
fn a_claim_whose_holder_renewed_it_is_left_alone_while_pending_work_is_run() {
    let stage: Stage = stage("push-claim-live-holder");
    let_pushes_through(&stage);
    let git_dir: PathBuf = stage.repo.join(".git");
    let store: PathBuf = watched_by_an_earlier_service(&stage);
    // The landed commit is claimed by a holder that renewed a moment ago; a newer commit is pending.
    std::fs::write(stage.repo.join("a.txt"), b"three\n").expect("file");
    git(
        stage.repo.as_path(),
        &["commit", "--quiet", "--all", "--message=three"],
    );
    let newer: String = git_text(stage.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let item: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: stage.repo.to_path_buf(),
        git_dir: git_dir.to_path_buf(),
        branch_ref: String::from("refs/heads/main"),
        oid: newer.clone(),
        parent: stage.landed.clone(),
        created: String::from("2026-11-04T05:40:00.000Z"),
        tries: 0,
        transport: false,
    };
    enqueue(work_directory(git_dir.as_path()).as_path(), &item).expect("enqueue");
    let claimed: PathBuf =
        claim_as_a_dead_service_did(&stage, stage.landed.as_str(), Duration::ZERO);
    let handlers: Arc<GitHandlers> = Arc::new(GitHandlers::new_for_a_test(git_context()));
    let plans: PathBuf = stage.root.join("journal").join(PLAN_DIRECTORY);
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    std::thread::scope(|scope| {
        let (sender, running) =
            start_service_watching(scope, &handlers, plans.as_path(), store.as_path(), &busy);
        assert!(
            wait_until(&|| {
                return remote_tip(&stage) == newer;
            }),
            "the pending push was run at the start"
        );
        assert!(
            wait_until(&|| {
                return work_directory(git_dir.as_path())
                    .join("done")
                    .join(push_record_id(newer.as_str()))
                    .exists();
            }),
            "the pending push was settled"
        );
        assert!(
            claimed.exists(),
            "the claim of a holder that renewed a moment ago was not taken"
        );
        drop(sender);
        running.join().expect("the service ends");
    });
    remove(stage.root.as_path());
}

/// How far off the first try of a push plan is in the control that has one:
/// far past what the control waits for.
const FAR_PLAN_PAUSE: Duration = Duration::from_secs(600);

/// A repository that has a push plan due much later is still looked at at once when the service starts:
/// the plan is the push's own schedule and must not hide the claim of a dead holder,
/// which runs out its lease long before.
/// The claim has two seconds of its lease left,
/// and the control waits for the delivery on the run's work:
/// measured on 2026-11-09,
/// the claim landed 3.2 to 3.9 s after the service started,
/// while the control's own fixture took 3.0 to 7.2 s of real Git on the same host,
/// so a fixed patience shorter than the delivery would fail a service that behaved.
#[test]
fn a_push_plan_due_later_does_not_hide_the_startup_look() {
    let stage: Stage = stage("push-claim-plan-later");
    let_pushes_through(&stage);
    let git_dir: PathBuf = stage.repo.join(".git");
    let store: PathBuf = watched_by_an_earlier_service(&stage);
    let claimed: PathBuf = claim_as_a_dead_service_did(
        &stage,
        stage.landed.as_str(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE - Duration::from_secs(2),
    );
    let plans: PathBuf = stage.root.join("journal").join(PLAN_DIRECTORY);
    let planned: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: stage.repo.to_path_buf(),
        git_dir: git_dir.to_path_buf(),
        branch_ref: String::from("refs/heads/main"),
        oid: stage.landed.clone(),
        parent: String::new(),
        created: String::from("2026-11-04T05:40:00.000Z"),
        tries: 0,
        transport: false,
    };
    crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::save(
        plans.as_path(),
        &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan {
            git_dir: git_dir.clone(),
            item: planned,
            attempt: 1,
        },
    )
    .expect("the plan is kept");
    let handlers: Arc<GitHandlers> = Arc::new(GitHandlers::new_for_a_test(git_context()));
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    std::thread::scope(|scope| {
        let (sender, running) = start_service_watching_with(
            scope,
            &handlers,
            FAR_PLAN_PAUSE,
            plans.as_path(),
            store.as_path(),
            &busy,
        );
        assert!(
            wait_until(&|| {
                return remote_tip(&stage) == stage.landed;
            }),
            "the claim was run although the push plan is due only after {FAR_PLAN_PAUSE:?}"
        );
        assert!(
            wait_until(&|| {
                return !claimed.exists();
            }),
            "the claim was settled"
        );
        drop(sender);
        running.join().expect("the service ends");
    });
    remove(stage.root.as_path());
}

/// Puts a file where the notes' directory should be,
/// so that nothing can be written or listed under it,
/// and gives the store's path.
fn block_the_notes(stage: &Stage) -> (PathBuf, PathBuf) {
    let blocker: PathBuf = stage.root.join("note-blocker");
    std::fs::write(&blocker, b"not a directory\n").expect("the blocker");
    return (blocker.clone(), blocker.join(WATCH_DIRECTORY));
}

/// A note that cannot be written when the service first drains a repository does not stop the work,
/// and is written once the fault is mended,
/// without another wake:
/// a service killed after that finds the repository,
/// so a full disk at the first commit does not leave the last commit's push to wait for a commit that may never come.
/// The fault is mended as soon as the record leaves `pending`,
/// which is after the service wrote the note down and before it claimed anything:
/// a fault left standing until the push lands stands through every pause of a push the machine's load makes retry,
/// and every one of those pauses is another failed write of the note,
/// whose own pause doubles with them until it outlasts the window this control's wait judges
/// (`STILL_WORKING_WINDOW`),
/// as it did on `main` at `cc26e2f1d9`
/// (`doc/main-as-it-stood-after-the-mend-of-the-three-guards-checked-once.md`).
#[test]
fn a_note_that_could_not_be_written_is_written_after_the_fault_is_mended() {
    let stage: Stage = stage("push-claim-note-unwritable");
    let_pushes_through(&stage);
    let git_dir: PathBuf = stage.repo.join(".git");
    let (blocker, store): (PathBuf, PathBuf) = block_the_notes(&stage);
    let plans: PathBuf = stage.root.join("journal").join(PLAN_DIRECTORY);
    let handlers: Arc<GitHandlers> = Arc::new(GitHandlers::new_for_a_test(git_context()));
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let pending: PathBuf = work_directory(git_dir.as_path())
        .join("pending")
        .join(stage.item.id());
    std::thread::scope(|scope| {
        let (sender, running) =
            start_service_watching(scope, &handlers, plans.as_path(), store.as_path(), &busy);
        sender
            .send((git_dir.clone(), None))
            .expect("the service takes the wake");
        assert!(
            wait_until(&|| {
                return !pending.exists();
            }),
            "the repository was drained although the note could not be written"
        );
        std::fs::remove_file(&blocker).expect("the fault is mended");
        assert!(
            wait_until(&|| {
                return remote_tip(&stage) == stage.landed;
            }),
            "the push was made although the note could not be written"
        );
        assert!(
            wait_until(&|| {
                return !ClaimWatch::restored(store.as_path(), None)
                    .directories()
                    .is_empty();
            }),
            "the note was written by the retry"
        );
        assert!(
            !running.is_finished(),
            "the service stays up for the note it has to write"
        );
        drop(sender);
        running.join().expect("the service ends");
    });
    remove(stage.root.as_path());
}

/// A store of notes that cannot be listed when the service starts does not end the look:
/// the service stays up,
/// lists it again
/// after a pause,
/// and runs the claim of the repository the note names.
#[test]
fn a_store_that_could_not_be_listed_at_the_start_is_listed_again_and_its_claim_is_run() {
    let stage: Stage = stage("push-claim-store-unlistable");
    let_pushes_through(&stage);
    let (blocker, store): (PathBuf, PathBuf) = block_the_notes(&stage);
    let claimed: PathBuf = claim_as_a_dead_service_did(
        &stage,
        stage.landed.as_str(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE - Duration::from_secs(2),
    );
    let plans: PathBuf = stage.root.join("journal").join(PLAN_DIRECTORY);
    let handlers: Arc<GitHandlers> = Arc::new(GitHandlers::new_for_a_test(git_context()));
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    std::thread::scope(|scope| {
        let (sender, running) =
            start_service_watching(scope, &handlers, plans.as_path(), store.as_path(), &busy);
        assert!(
            wait_until(&|| {
                return busy.load(Ordering::SeqCst) == 1;
            }),
            "the service stays up for the store it has to list again"
        );
        // The fault is mended and the note an earlier service wrote is there.
        std::fs::remove_file(&blocker).expect("the fault is mended");
        ClaimWatch::restored(store.as_path(), None).remember(stage.repo.join(".git").as_path());
        assert!(
            wait_until(&|| {
                return remote_tip(&stage) == stage.landed;
            }),
            "the claim was run once the store could be listed"
        );
        assert!(
            wait_until(&|| {
                return !claimed.exists();
            }),
            "the claim was settled"
        );
        drop(sender);
        running.join().expect("the service ends");
    });
    remove(stage.root.as_path());
}

/// Moves a Git directory's parent aside,
/// the way an unmounted drive takes a repository away,
/// and back.
fn away(
    from: &Path,
    to: &Path,
) {
    std::fs::rename(from, to).expect("the directory goes away or comes back");
}

/// A push plan whose directory is away keeps its plan and doubles its pause at every look,
/// runs nothing while the directory is away,
/// and delivers once it is back:
/// the push is not forgotten and never runs anywhere else.
#[test]
fn a_push_plan_whose_directory_is_away_keeps_its_doubling_pause_and_runs_nothing_until_it_is_back()
{
    let (root, git_dir, handlers, mut retries): (PathBuf, PathBuf, Arc<Scripted>, PushRetries) =
        scripted_world(
            "push-retry-away",
            vec![
                Verdict::Done,
                Verdict::Retry(String::from("Could not resolve host")),
            ],
        );
    let first: Duration =
        round_of(git_dir.as_path(), &handlers, &mut retries).expect("a retry is planned");
    let aside: PathBuf = root.join("common-away");
    away(git_dir.as_path(), aside.as_path());
    std::thread::sleep(first);
    let second: Duration = round_of(git_dir.as_path(), &handlers, &mut retries)
        .expect("the plan is kept while the directory is away");
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        1,
        "nothing ran while the directory was away"
    );
    assert!(
        second > first,
        "the pause doubled: {first:?} then {second:?}"
    );
    std::thread::sleep(second);
    let third: Duration =
        round_of(git_dir.as_path(), &handlers, &mut retries).expect("the plan is still kept");
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        1,
        "still nothing ran"
    );
    assert!(
        third > second,
        "the pause doubled again: {second:?} then {third:?}"
    );
    away(aside.as_path(), git_dir.as_path());
    std::thread::sleep(third);
    assert_eq!(
        round_of(git_dir.as_path(), &handlers, &mut retries),
        None,
        "the push landed and nothing is left to try"
    );
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        2,
        "it ran once the directory was back"
    );
    remove(root.as_path());
}

/// A wake for a directory that is away runs nothing and touches nothing:
/// its work stays where it is for the next command,
/// and runs once the directory is back.
#[test]
fn a_wake_for_a_directory_that_is_away_leaves_its_work_for_the_next_command() {
    let (root, git_dir, handlers, _retries): (PathBuf, PathBuf, Arc<Scripted>, PushRetries) =
        scripted_world("push-retry-away-wake", vec![Verdict::Done]);
    let aside: PathBuf = root.join("common-away");
    away(git_dir.as_path(), aside.as_path());
    let drained: Drained = drain_planned(
        git_dir.as_path(),
        handlers.as_ref(),
        &ClaimTime::read(),
        &Retrying::none(),
    );
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        0,
        "nothing ran while the directory was away"
    );
    assert_eq!(drained.wait, None);
    assert!(drained.changes.is_empty());
    assert!(
        aside.exists(),
        "the directory was not recreated at its old path: {}",
        git_dir.exists()
    );
    assert!(!git_dir.exists(), "no directory was made at the old path");
    away(aside.as_path(), git_dir.as_path());
    let _wait: Drained = drain_planned(
        git_dir.as_path(),
        handlers.as_ref(),
        &ClaimTime::read(),
        &Retrying::none(),
    );
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        1,
        "the work ran once the directory was back"
    );
    remove(root.as_path());
}

/// What:
///  A push the service stopped after the remote had already written the reference is settled by its own retry,
///  and the notice it left claims nothing about the remote.
/// Why:
///   The wrapper cannot know which object Git really sent,
/// which of a remote's push URLs went first or which configuration shaped the attempt,
/// so a stopped push says only what is known:
/// that it was stopped,
/// that the remote may
///  or may not hold the commit,
/// and whether a retry is planned.
/// The retry settles the question,
/// because a push of something the remote already has succeeds and clears the record.
#[test]
fn a_stopped_push_whose_reference_landed_is_settled_by_its_retry_and_claims_nothing() {
    let stage: Stage = stage_with("push-retry-post-receive-once", "post-receive");
    let git_dir: PathBuf = stage.repo.join(".git");
    let handlers: Arc<GitHandlers> = Arc::new(
        GitHandlers::new_for_a_test(git_context())
            .with_push_environment(&[("CLI_GIT_PUSH_DEADLINE_SECONDS", STALL_SECONDS)]),
    );
    let mut retries: PushRetries = PushRetries::with_first_pause(PAUSE);
    let first: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut retries);
    assert_eq!(
        remote_tip(&stage),
        stage.landed,
        "the remote wrote the reference before its hook stalled"
    );
    assert_eq!(
        notices(&stage),
        1,
        "the person is told the push was stopped"
    );
    let mut stored: String = String::new();
    for entry in std::fs::read_dir(notice_directory(git_dir.as_path()))
        .expect("the notice directory")
        .flatten()
    {
        stored.push_str(
            std::fs::read_to_string(entry.path())
                .expect("the record")
                .as_str(),
        );
    }
    assert!(
        stored.contains("may or may not have taken"),
        "the notice says what is known about the remote: {stored}"
    );
    for absent in [
        "delivered every reference",
        "nothing is left to deliver",
        "does not restart that work",
    ] {
        assert!(!stored.contains(absent), "{absent} in {stored}");
    }
    let wait: Duration = first.expect("the service says when to look at the repository again");
    assert!(
        wait <= PAUSE + Duration::from_secs(5),
        "the wake is for the retry: {wait:?}"
    );
    std::thread::sleep(wait);
    let second: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut retries);
    assert_eq!(
        remote_tip(&stage),
        stage.landed,
        "the retry finds the reference already there and succeeds"
    );
    assert_eq!(
        notices(&stage),
        0,
        "the retry cleared the record of the stopped push"
    );
    assert_eq!(second, None, "nothing is left to try again");
    remove(stage.root.as_path());
}

/// What:
///  A push that was due again and did not finish where nothing keeps a retry plan is worded as one nothing will try
///  again,
/// and the branch's plan is dropped as it is.
/// Why:
///   `run_due_push_retries` forgets the branch's plan when the round keeps no plan (`replanning.first` is nothing),
/// so a notice promising that the service keeps trying would send the person to wait for a try that never comes:
/// the wording has to follow whether a plan still exists.
#[test]
fn a_due_push_with_no_retry_plan_left_is_worded_as_one_nothing_tries_again() {
    let root: PathBuf = fixture("push-retry-no-plan");
    let git_dir: PathBuf = root.join("common");
    std::fs::create_dir_all(git_dir.as_path()).expect("common directory");
    std::fs::create_dir_all(root.join("worktree").as_path()).expect("worktree directory");
    let handlers: Arc<Scripted> = Arc::new(Scripted {
        verdicts: Mutex::new(vec![Verdict::Retry(String::from("Could not resolve host"))]),
        pushes: AtomicUsize::new(0),
    });
    let item: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: root.join("worktree"),
        git_dir: git_dir.clone(),
        branch_ref: String::from("refs/heads/main"),
        oid: String::from("0123456789abcdef0123456789abcdef01234567"),
        parent: String::new(),
        created: String::from("2026-11-03T05:40:00.000Z"),
        tries: 0,
        transport: false,
    };
    let due: Due = Due {
        git_dir: git_dir.clone(),
        item,
        attempt: 1,
    };
    // A round that keeps no plan: no first pause, and this push due again.
    let round: Retrying = Retrying {
        first: None,
        due: vec![due],
        plans: None,
    };
    let drained: Drained = drain_planned_with(
        git_dir.as_path(),
        handlers.as_ref(),
        &ClaimTime::read(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE,
        Renewal::Timed,
        &round,
    );
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        1,
        "the due push ran"
    );
    assert!(
        drained.changes.iter().any(|change| {
            return matches!(change, RetryChange::Forget { .. });
        }),
        "the branch's plan was dropped"
    );
    // The wording is applied when the notice is shown, so that is what the person reads.
    let shown: Vec<String> = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::push_failures(git_dir.as_path()),
    );
    assert_eq!(shown.len(), 1, "one record for the push: {shown:?}");
    let notice: &str = shown[0].as_str();
    assert!(
        notice.contains("Could not resolve host"),
        "the person is told what happened: {notice}"
    );
    assert!(
        !notice.contains("keeps the push in its retry plan"),
        "the notice promises no retry the service does not plan: {notice}"
    );
    assert!(
        notice.contains("not trying this push again"),
        "the notice says the push is not tried again: {notice}"
    );
    remove(root.as_path());
}

/// What:
///  A push the round planned again is worded as one the service keeps trying.
/// Why:
///   This is the other side of the plan:
/// the person is told an automatic retry is coming only when one is planned,
/// so a wording that never promises one would be as wrong as one that always does.
#[test]
fn a_due_push_with_a_kept_plan_is_worded_as_one_the_service_keeps_trying() {
    let root: PathBuf = fixture("push-retry-plan-kept");
    let git_dir: PathBuf = root.join("common");
    std::fs::create_dir_all(git_dir.as_path()).expect("common directory");
    std::fs::create_dir_all(root.join("worktree").as_path()).expect("worktree directory");
    let handlers: Arc<Scripted> = Arc::new(Scripted {
        verdicts: Mutex::new(vec![Verdict::Retry(String::from("Could not resolve host"))]),
        pushes: AtomicUsize::new(0),
    });
    let item: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: root.join("worktree"),
        git_dir: git_dir.clone(),
        branch_ref: String::from("refs/heads/main"),
        oid: String::from("0123456789abcdef0123456789abcdef01234567"),
        parent: String::new(),
        created: String::from("2026-11-03T05:40:00.000Z"),
        tries: 0,
        transport: false,
    };
    let due: Due = Due {
        git_dir: git_dir.clone(),
        item,
        attempt: 1,
    };
    // A round that keeps a plan: this push due again, and the first pause to plan the next try with.
    let round: Retrying = Retrying {
        first: Some(PAUSE),
        due: vec![due],
        plans: None,
    };
    let drained: Drained = drain_planned_with(
        git_dir.as_path(),
        handlers.as_ref(),
        &ClaimTime::read(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE,
        Renewal::Timed,
        &round,
    );
    assert!(
        drained.changes.iter().any(|change| {
            return matches!(change, RetryChange::Plan { .. });
        }),
        "a new try was planned"
    );
    let shown: Vec<String> = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::push_failures(git_dir.as_path()),
    );
    assert_eq!(shown.len(), 1, "one record for the push: {shown:?}");
    let notice: &str = shown[0].as_str();
    assert!(
        notice.contains("keeps the push in its retry plan"),
        "the notice promises the planned retry: {notice}"
    );
    assert!(
        !notice.contains("not trying this push again"),
        "the notice does not deny the plan it kept: {notice}"
    );
    remove(root.as_path());
}

/// A repository of the handler controls:
/// a bare remote,
/// a clone that pushed its first commit,
/// and a second commit the push handler delivers.
fn repository_with_a_landed_commit(
    root: &Path,
    name: &str,
) -> (PathBuf, PathBuf, String) {
    let repo: PathBuf = repository(root, name);
    let remote: PathBuf = root.join(format!("{name}.git"));
    git(
        root,
        &["init", "--bare", "--quiet", remote.to_str().expect("utf-8")],
    );
    git(
        repo.as_path(),
        &["remote", "add", "origin", remote.to_str().expect("utf-8")],
    );
    std::fs::write(repo.join("a.txt"), b"one\n").expect("file");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=one"]);
    git(
        repo.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    std::fs::write(repo.join("a.txt"), b"two\n").expect("file");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=two"],
    );
    let landed: String = git_text(repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    return (repo, remote, landed);
}

/// The branch tip a bare remote holds,
/// read from its own ref file.
fn tip_of(remote: &Path) -> String {
    return std::fs::read_to_string(remote.join("refs").join("heads").join("main"))
        .map(|text| {
            return text.trim().to_owned();
        })
        .unwrap_or_default();
}

/// The work item of a landed commit of `repo`.
fn push_item(
    repo: &Path,
    landed: &str,
) -> WorkItem {
    return WorkItem {
        kind: WorkKind::Push,
        repository: repo.to_path_buf(),
        git_dir: repo.join(".git"),
        branch_ref: String::from("refs/heads/main"),
        oid: landed.to_owned(),
        parent: String::new(),
        created: String::from("2026-11-09T00:00:00.000Z"),
        tries: 0,
        transport: false,
    };
}

/// The handlers' push answers the same verdict whether a task or a plain thread asks it,
/// both deliver the commit,
/// and each names the commit it sent for the record of what the push said.
#[test]
fn the_awaited_push_of_the_handlers_answers_what_the_synchronous_one_answers() {
    let root: PathBuf = fixture("handlers-awaiting-push");
    std::fs::create_dir_all(root.as_path()).expect("the fixture's folder");
    let (thread_repo, thread_remote, thread_landed) =
        repository_with_a_landed_commit(root.as_path(), "thread");
    let (task_repo, task_remote, task_landed) =
        repository_with_a_landed_commit(root.as_path(), "task");
    let handlers: Arc<GitHandlers> =
        Arc::new(GitHandlers::new_for_a_test(git_context()).with_push_environment(NO_PROMPT));
    let from_a_thread: Verdict = handlers.push(std::slice::from_ref(&push_item(
        thread_repo.as_path(),
        thread_landed.as_str(),
    )));
    let from_a_task: Verdict =
        crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(handlers.push_awaiting(
            std::slice::from_ref(&push_item(task_repo.as_path(), task_landed.as_str())),
        ));
    // Each answer names the commit of its own fixture, so the two are compared by what they say a push came to and by the
    //  commit each names.
    let Verdict::Delivered {
        commit,
        said,
    } = from_a_task
    else {
        panic!("the push landed, so its answer says so: {from_a_task:?}")
    };
    let Verdict::Delivered {
        commit: thread_commit,
        said: thread_said,
    } = from_a_thread
    else {
        panic!("the push landed, so its answer says so: {from_a_thread:?}");
    };
    assert_eq!(
        commit, task_landed,
        "the task's answer names the commit its push sent"
    );
    assert_eq!(
        thread_commit, thread_landed,
        "the thread's answer names the commit its push sent"
    );
    assert_eq!(
        (said.as_str(), thread_said.as_str()),
        ("", ""),
        "a clean push with no hook had nothing to say"
    );
    assert_eq!(
        tip_of(thread_remote.as_path()),
        thread_landed,
        "the commit reached the remote"
    );
    assert_eq!(
        tip_of(task_remote.as_path()),
        task_landed,
        "the task's push reached its remote"
    );
    remove(root.as_path());
}

/// The handlers' upkeep answers the same verdict whether a task or a plain thread asks it.
#[test]
fn the_awaited_maintenance_of_the_handlers_answers_what_the_synchronous_one_answers() {
    let root: PathBuf = fixture("handlers-awaiting-maintenance");
    std::fs::create_dir_all(root.as_path()).expect("the fixture's folder");
    let (thread_repo, _thread_remote, thread_landed) =
        repository_with_a_landed_commit(root.as_path(), "thread");
    let (task_repo, _task_remote, task_landed) =
        repository_with_a_landed_commit(root.as_path(), "task");
    let handlers: Arc<GitHandlers> =
        Arc::new(GitHandlers::new_for_a_test(git_context()).with_push_environment(NO_PROMPT));
    let from_a_thread: Verdict =
        handlers.maintenance(&push_item(thread_repo.as_path(), thread_landed.as_str()));
    let from_a_task: Verdict = crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(
        handlers.maintenance_awaiting(&push_item(task_repo.as_path(), task_landed.as_str())),
    );
    assert_eq!(
        from_a_task, from_a_thread,
        "the two faces answer one upkeep the same way"
    );
    assert_eq!(from_a_task, Verdict::Done, "the upkeep ran");
    remove(root.as_path());
}

/// What:
///  A service that starts without having listed its journal lists it again by itself,
/// and the push the plan it finds names is made with no wake and no commit.
/// Why:
///  Finding 1 of the review of `bc3d54f9cd`:
/// the read of the plan was given a ceiling,
/// and a listing that gave no answer inside it left the service with an empty list and nothing that read the journal again,
/// so a push an earlier service had promised to try waited for a start nothing requires to arrive.
/// A directory the service may not list is the fault the control states:
/// a file stands where the plan's directory must be,
/// which a listing reports as no such directory,
/// and it is mended before the service starts.
/// The plan and the watch are read again after a pause (`PushRetries::needs_restore`,
/// `restore_the_plan` in `service_server_work_loop_awaiting.rs`),
/// and the repository the plan names is drained.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// putAFileWhereThePlanDirectoryIs(); const retries = PushRetries.restored(PAUSE, plans); mendTheFault(); startService(retries); expect(remoteTip()).toBe(landed);
/// ```
#[test]
fn a_plan_the_start_could_not_list_is_listed_again_and_its_push_is_made() {
    let stage: Stage = stage_with("push-retry-plan-unlisted", "never-run");
    let git_dir: PathBuf = stage.repo.join(".git");
    let plans: PathBuf = stage.root.join("journal").join(PLAN_DIRECTORY);
    // The fault: a file stands where the plan's directory must be, so the start's listing of it gives no answer.
    std::fs::create_dir_all(plans.parent().expect("the journal")).expect("the journal directory");
    std::fs::write(plans.as_path(), b"not a directory\n").expect("the blocker");
    let retries_at_the_start: PushRetries = PushRetries::restored(PAUSE, plans.as_path());
    assert!(
        retries_at_the_start.directories().is_empty(),
        "a listing that gave no answer names no push yet"
    );
    assert!(
        retries_at_the_start.needs_restore(),
        "the journal that gave no answer is listed again, so the pushes it holds are tried"
    );
    // The fault is mended, and the plan an earlier service's worker published is in the journal.
    std::fs::remove_file(plans.as_path()).expect("the blocker goes");
    crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::save(
        plans.as_path(),
        &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan {
            git_dir: git_dir.clone(),
            item: WorkItem {
                kind: WorkKind::Push,
                repository: stage.repo.clone(),
                git_dir: git_dir.clone(),
                branch_ref: String::from("refs/heads/main"),
                oid: stage.landed.clone(),
                parent: String::new(),
                created: String::from("2026-11-03T05:40:00.000Z"),
                tries: 0,
                transport: false,
            },
            attempt: 1,
        },
    )
    .expect("the plan an earlier service promised");
    let handlers: Arc<GitHandlers> = Arc::new(GitHandlers::new_for_a_test(git_context()));
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    std::thread::scope(|scope| {
        let (sender, running) = start_the_loop_with(scope, &handlers, retries_at_the_start, &busy);
        assert!(
            wait_until(&|| {
                return remote_tip(&stage) == stage.landed;
            }),
            "the push the plan names was made once the journal was listed again, with no wake and no commit"
        );
        drop(sender);
        running.join().expect("the service ends");
    });
    remove(stage.root.as_path());
}

/// Run the work loop on a thread from the plan list a start was given,
/// so a control states what that start had read:
/// nothing wakes this service.
fn start_the_loop_with<'scope>(
    scope: &'scope std::thread::Scope<'scope, '_>,
    handlers: &'scope GitHandlers,
    retries: PushRetries,
    busy: &'scope Arc<AtomicUsize>,
) -> (
    UnboundedSender<Wake>,
    std::thread::ScopedJoinHandle<'scope, ()>,
) {
    let (sender, mut receiver) = unbounded_channel::<Wake>();
    let running = scope.spawn(move || {
        work_loop(
            &mut receiver,
            handlers,
            busy,
            retries,
            ClaimWatch::in_memory(),
        );
    });
    return (sender, running);
}

/// What:
///  A hook that says a different thing each time it is run,
///  so a push that sends a later commit can be told from the one before it.
/// Why:
///   A `post-receive` hook is the server speaking,
/// and a control that told two pushes apart by a line they share could not say which account was kept.
fn a_hook_that_numbered_its_words(
    stage: &Stage,
    first: &str,
    second: &str,
) -> PathBuf {
    let hook: PathBuf = stage.remote.join("hooks").join("post-receive");
    let counted: PathBuf = stage.root.join("hook-count");
    std::fs::write(
        hook.as_path(),
        format!(
            "#!/bin/sh\ncounted=0\nif [ -e '{counted}' ]; then counted=$(cat '{counted}'); fi\ncounted=$((counted + 1))\nprintf '%s' \"$counted\" > '{counted}'\nif [ \"$counted\" = 1 ]; then echo '{first}' >&2; else echo '{second}' >&2; fi\nexit 0\n",
            counted = counted.display()
        ),
    )
    .expect("hook");
    std::fs::set_permissions(hook.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("hook is executable");
    return counted;
}

/// What:
///  A push that sends a commit which landed after the drain's own record keeps the account of both commits,
///  and names each for the commit it is about.
/// Why:
///  The drain claims records and reads the branch at its own moments,
/// and a commit that lands between them is what the push sends:
/// a record named for the claimed commit would overwrite an unread account of that commit with words about another one,
/// and the person would read that other push's words as the first commit's,
/// while the commit whose account was destroyed never says it again (a push of what the remote holds is up to date).
#[test]
fn a_push_of_a_commit_that_landed_after_its_record_keeps_the_earlier_commits_account() {
    const EARLIER: &str = "THE ACCOUNT OF THE COMMIT PUSHED BEFORE, WHICH NOBODY HAS READ";
    const LATER: &str = "THE ACCOUNT OF THE COMMIT THIS PUSH SENT";
    let stage: Stage = stage_without_a_hook("push-report-sent-commit");
    a_hook_that_numbered_its_words(&stage, EARLIER, LATER);
    let git_dir: PathBuf = stage.repo.join(".git");
    // The accepted push of the claimed commit, made by a service that was killed before it settled its record: its account is
    //  written and nobody has read it.
    git(stage.repo.as_path(), &["push", "--quiet", "origin", "main"]);
    crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_reports::record_push_report(
        git_dir.as_path(),
        "refs/heads/main",
        stage.landed.as_str(),
        EARLIER,
    )
    .expect("the account of the earlier push");
    // A commit that lands after the drain claimed its record, which is what this push sends.
    std::fs::write(stage.repo.join("a.txt"), b"three\n").expect("file");
    git(
        stage.repo.as_path(),
        &["commit", "--quiet", "--all", "--message=three"],
    );
    let later: String = git_text(stage.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    assert_ne!(
        later, stage.landed,
        "the branch moved past the commit the record names"
    );
    let mut retries: PushRetries = PushRetries::with_first_pause(PAUSE);
    let _ran: Option<Duration> = round_with_real_git(&stage, &mut retries);
    assert_eq!(
        remote_tip(&stage),
        later,
        "the push sent the commit the branch named, not the one its record named"
    );
    let shown: Vec<String> =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices(push_failures(git_dir.as_path()));
    let of_earlier: Option<&String> = shown.iter().find(|text| {
        return text.contains(stage.landed.as_str());
    });
    let of_later: Option<&String> = shown.iter().find(|text| {
        return text.contains(later.as_str());
    });
    let earlier: &String = of_earlier
        .unwrap_or_else(|| panic!("no record is named for the commit pushed before: {shown:?}"));
    let sent: &String = of_later
        .unwrap_or_else(|| panic!("no record is named for the commit this push sent: {shown:?}"));
    assert!(
        earlier.contains(EARLIER),
        "the account nobody had read was destroyed, or is labelled with another push's words: {earlier}"
    );
    assert!(
        sent.contains(LATER),
        "this push's account is missing or is labelled for another commit: {sent}"
    );
    remove(stage.root.as_path());
}

/// What:
///  The words of an accepted push whose record the storage refused are said in the journal,
///  and the push is not settled as done.
/// Why:
///  The account of an accepted push is the only copy of what the server said,
/// and nothing makes the push say it again.
/// A settlement that claims the push is done when no record exists tells the person nothing and leaves nothing that could
///  be told later,
/// so the words go where a person can read them and the record is not called settled.
#[test]
fn the_words_of_an_accepted_push_whose_record_was_refused_are_said_and_it_is_not_settled_as_done() {
    const SERVER_LINE: &str = "THE LINE NOTHING CAN MAKE THE SERVER SAY AGAIN";
    let stage: Stage = stage_without_a_hook("push-report-unwritable");
    let hook: PathBuf = stage.remote.join("hooks").join("post-receive");
    std::fs::write(
        hook.as_path(),
        format!("#!/bin/sh\necho '{SERVER_LINE}' >&2\nexit 0\n"),
    )
    .expect("hook");
    std::fs::set_permissions(hook.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("hook is executable");
    let git_dir: PathBuf = stage.repo.join(".git");
    let work: PathBuf = work_directory(git_dir.as_path());
    // A file stands where the notice directory must be, so no record can be created there and the fault is the storage's.
    let directory: PathBuf =
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::notice_directory(git_dir.as_path());
    std::fs::create_dir_all(
        directory
            .parent()
            .expect("the notice directory has a parent"),
    )
    .expect("the data folder");
    std::fs::write(directory.as_path(), b"not a directory\n").expect("the blocker");
    let mut retries: PushRetries = PushRetries::with_first_pause(PAUSE);
    let _ran: Option<Duration> = round_with_real_git(&stage, &mut retries);
    assert_eq!(
        remote_tip(&stage),
        stage.landed,
        "the push was accepted, so its words exist"
    );
    assert!(
        names_in(
            work.as_path(),
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::DONE
        )
        .is_empty(),
        "an item is done although no record of it exists"
    );
    // The words the record refused are in the service journal, which this process writes on the round's worker thread and cannot
    //  read back; the run's stderr holds them. What the work item says is asserted here: it is not done.
    let failed: Vec<String> = names_in(
        work.as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::FAILED,
    );
    assert_eq!(
        failed.len(),
        1,
        "the item that could not tell the person is not marked as one that did not: {failed:?}"
    );
    remove(stage.root.as_path());
}

/// What:
///  A push Git refused whose record the storage refused is not settled,
/// so its refusal is not the last thing said to nobody.
/// Why:
///  Nothing scans the `failed` records,
/// so an item there is the end of it:
/// a refusal that could not be written would leave the person no reason for a backup that does not exist,
/// and no later try would say it.
/// The claim is the durable record that this push still needs saying,
/// and its lease running out is what makes the service ask the server again.
#[test]
fn a_refused_push_whose_record_was_refused_is_not_settled_and_its_words_are_said() {
    const SERVER_LINE: &str = "THE REFUSAL THE PERSON MUST STILL BE TOLD";
    let stage: Stage = stage_without_a_hook("push-refusal-unwritable");
    let hook: PathBuf = stage.remote.join("hooks").join("pre-receive");
    std::fs::write(
        hook.as_path(),
        format!("#!/bin/sh\necho '{SERVER_LINE}' >&2\nexit 1\n"),
    )
    .expect("hook");
    std::fs::set_permissions(hook.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("hook is executable");
    let git_dir: PathBuf = stage.repo.join(".git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let directory: PathBuf =
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::notice_directory(git_dir.as_path());
    std::fs::create_dir_all(
        directory
            .parent()
            .expect("the notice directory has a parent"),
    )
    .expect("the data folder");
    std::fs::write(directory.as_path(), b"not a directory\n").expect("the blocker");
    let mut retries: PushRetries = PushRetries::with_first_pause(PAUSE);
    let _ran: Option<Duration> = round_with_real_git(&stage, &mut retries);
    assert_ne!(
        remote_tip(&stage),
        stage.landed,
        "the server refused the push, so its words exist"
    );
    assert!(
        names_in(
            work.as_path(),
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::DONE
        )
        .is_empty(),
        "a refused push is settled as done"
    );
    assert!(
        names_in(
            work.as_path(),
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::FAILED
        )
        .is_empty(),
        "a refusal nothing recorded is settled as failed, and nothing tries it again"
    );
    let claimed: Vec<String> = names_in(
        work.as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::CLAIMED,
    );
    assert!(
        claimed.iter().any(|name| {
            return name.contains(&stage.landed);
        }),
        "no claim is left, so nothing tries the push again: {claimed:?}"
    );
    // The fault is mended and the work is tried again, as the look after that lease does: the refusal the service could not
    //  write the first time is written now, and the person reads it on the next command.
    for name in &claimed {
        std::fs::remove_file(work.join("claimed").join(name))
            .expect("the claim goes, as an expired one does when it is taken back");
    }
    std::fs::remove_file(directory.as_path()).expect("the fault is mended");
    enqueue(
        work.as_path(),
        &WorkItem {
            kind: WorkKind::Push,
            repository: stage.repo.clone(),
            git_dir: git_dir.clone(),
            branch_ref: String::from("refs/heads/main"),
            oid: stage.landed.clone(),
            parent: String::new(),
            created: String::from("2026-11-11T23:00:00.000Z"),
            tries: 1,
            transport: false,
        },
    )
    .expect("the work is recorded again");
    let _again: Option<Duration> = round_with_real_git(&stage, &mut retries);
    let shown: String =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices(push_failures(git_dir.as_path())).join("\n");
    assert!(
        shown.contains(SERVER_LINE),
        "the refusal the service could not write reached nobody on the next try: {shown:?}"
    );
    remove(stage.root.as_path());
}

/// What:
///  A terminal refusal whose notice could not be written keeps the plan that waits for the person,
///  and says the refusal in the journal.
/// Why:
///  The plan is the only durable record that the branch is waiting for a person,
/// so a plan removed before its refusal is written leaves neither the plan nor the notice:
/// nothing tries the branch again,
/// and the server's refusal is said to nobody.
/// A look that finds the record refused keeps the plan and comes back after a pause.
#[test]
fn a_terminal_refusal_whose_record_was_refused_keeps_the_plan_and_says_its_words() {
    const SERVER_LINE: &str = "error: GH006: Protected branch update failed for refs/heads/main.";
    let root: PathBuf = fixture("push-terminal-unwritable");
    let (repo, remote, landed) = repository_with_a_landed_commit(root.as_path(), "repo");
    let hook: PathBuf = remote.join("hooks").join("pre-receive");
    std::fs::create_dir_all(hook.parent().expect("the hooks directory")).expect("hooks");
    std::fs::write(
        hook.as_path(),
        format!("#!/bin/sh\necho '{SERVER_LINE}' >&2\nexit 1\n"),
    )
    .expect("hook");
    std::fs::set_permissions(hook.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("hook is executable");
    let git_dir: PathBuf = repo.join(".git");
    let directory: PathBuf =
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::notice_directory(git_dir.as_path());
    std::fs::create_dir_all(
        directory
            .parent()
            .expect("the notice directory has a parent"),
    )
    .expect("the data folder");
    std::fs::write(directory.as_path(), b"not a directory\n").expect("the blocker");
    let plans: PathBuf = root.join("journal").join(PLAN_DIRECTORY);
    // The plan of a protected-branch refusal whose last try has just been refused.
    let item: WorkItem = push_item(repo.as_path(), landed.as_str());
    crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::save(
        plans.as_path(),
        &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan {
            git_dir: git_dir.clone(),
            item: item.clone(),
            attempt: PROTECTED_BRANCH_TRIES - 1,
        },
    )
    .expect("the plan of the last try");
    // The plan is due at once, which is the state of one whose pause has passed.
    let mut retries: PushRetries = PushRetries::restored(Duration::ZERO, plans.as_path());
    let handlers: Arc<GitHandlers> =
        Arc::new(GitHandlers::new_for_a_test(git_context()).with_push_environment(NO_PROMPT));
    let _ran: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut retries);
    assert_ne!(
        tip_of(remote.as_path()),
        landed,
        "the server refused the push, so its words exist"
    );
    let kept: Vec<crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan> =
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_loaded::load(plans.as_path());
    assert_eq!(
        kept.len(),
        1,
        "the plan that waits for the person is gone although no notice was written: {kept:?}"
    );
    assert_eq!(
        kept[0].item.branch_ref, item.branch_ref,
        "the plan still names the branch that waits: {kept:?}"
    );
    // The fault is mended, and the plan's next look records the refusal it could not write: the person reads it then.
    std::fs::remove_file(directory.as_path()).expect("the fault is mended");
    let mut after: PushRetries = PushRetries::restored(Duration::ZERO, plans.as_path());
    let _again: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut after);
    let shown: String =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices(push_failures(git_dir.as_path())).join("\n");
    assert!(
        shown.contains("GH006"),
        "the refusal the plan kept reached nobody on its next look: {shown:?}"
    );
    assert!(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_loaded::load(plans.as_path()).is_empty(),
        "the plan is gone once its refusal is written"
    );
    remove(root.as_path());
}

/// What:
///  A disposable repository with one retry plan due at once,
///  and handlers that answer its push from a script.
/// Why:
///  A due retry's failed and skipped arms end a plan only after the person's record is written,
///  and no commit or network is needed to hold either arm to that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { root, gitDir, plans, handlers } = dueRetryWorld('name', [Verdict.Failed(REFUSAL)]);
/// ```
fn due_retry_world(
    name: &str,
    verdicts: Vec<Verdict>,
) -> (PathBuf, PathBuf, PathBuf, Arc<Scripted>) {
    const DUE_OID: &str = "0123456789abcdef0123456789abcdef01234567";
    let root: PathBuf = fixture(name);
    let repo: PathBuf = root.join("worktree");
    let git_dir: PathBuf = repo.join(".git");
    std::fs::create_dir_all(git_dir.as_path()).expect("Git directory");
    let plans: PathBuf = root.join("journal").join(PLAN_DIRECTORY);
    let item: WorkItem = push_item(repo.as_path(), DUE_OID);
    crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::save(
        plans.as_path(),
        &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan {
            git_dir: git_dir.clone(),
            item,
            attempt: 1,
        },
    )
    .expect("the plan of a try that failed");
    let handlers: Arc<Scripted> = Arc::new(Scripted {
        verdicts: Mutex::new(verdicts),
        pushes: AtomicUsize::new(0),
    });
    return (root, git_dir, plans, handlers);
}

/// What:
///  A file where the notices folder must be,
///  so the storage refuses every notice of this Git directory.
/// Why:
///  A full or read-only disk refuses the write the same way,
///  and this fault can be mended between two rounds.
fn refuse_the_notices(git_dir: &Path) -> PathBuf {
    let directory: PathBuf = notice_directory(git_dir);
    std::fs::create_dir_all(directory.parent().expect("the notices folder has a parent"))
        .expect("the folder the notices go in");
    std::fs::write(directory.as_path(), b"not a directory\n").expect("the blocker");
    return directory;
}

/// What:
///  How many plans the journal holds.
fn plan_count(plans: &Path) -> usize {
    return crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_loaded::load(plans).len();
}

/// What:
///  The try numbers of every plan the journal holds.
fn plan_attempts(plans: &Path) -> Vec<u32> {
    return crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_loaded::load(plans)
        .into_iter()
        .map(|plan| {
            return plan.attempt;
        })
        .collect();
}

/// What:
///  The words of every notice the person can be shown for this Git directory.
fn notices_text(git_dir: &Path) -> String {
    return crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices(push_failures(git_dir)).join("\n");
}

/// What:
///  A failed due retry whose record the storage refused keeps its plan and its words,
///  and a later look writes the record once the storage can and then ends the plan.
/// Why:
///  The plan is the only durable record that the branch waits for a person,
///  so a plan removed before its refusal is written leaves neither the plan nor the notice.
#[test]
fn a_failed_due_retry_whose_record_was_refused_keeps_the_plan_and_writes_it_once_mended() {
    const REFUSAL: &str = "error: the server refused this push: a hook on the server declined it";
    let (root, git_dir, plans, handlers): (PathBuf, PathBuf, PathBuf, Arc<Scripted>) =
        due_retry_world(
            "due-retry-failed-record-refused",
            vec![
                Verdict::Failed(String::from(REFUSAL)),
                Verdict::Failed(String::from(REFUSAL)),
            ],
        );
    let notices: PathBuf = refuse_the_notices(git_dir.as_path());
    let mut retries: PushRetries = PushRetries::restored(Duration::ZERO, plans.as_path());
    let _ran: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut retries);
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        1,
        "the plan's try ran"
    );
    assert_eq!(
        plan_attempts(plans.as_path()),
        vec![2],
        "the plan that owes the refusal is gone although no notice was written"
    );
    assert!(
        notices_text(git_dir.as_path()).is_empty(),
        "a notice exists although the storage refused one"
    );
    std::fs::remove_file(notices.as_path()).expect("the fault is mended");
    let mut after: PushRetries = PushRetries::restored(Duration::ZERO, plans.as_path());
    let _again: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut after);
    let shown: String = notices_text(git_dir.as_path());
    assert!(
        shown.contains(REFUSAL),
        "the refusal the plan kept reached nobody on its next look: {shown:?}"
    );
    assert_eq!(
        plan_count(plans.as_path()),
        0,
        "the plan is still there although its refusal was written"
    );
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        2,
        "the recovery look did not run the try again whose refusal it wrote"
    );
    let _quiet: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut after);
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        2,
        "the branch was pushed again after its refusal was durably saved"
    );
    remove(root.as_path());
}

/// What:
///  A skip whose record the storage refused keeps its plan and its words,
///  and a later look writes the skip once the storage can and then ends the plan.
/// Why:
///  A skip is the service's own reason for a backup that does not exist,
///  so nothing else would ever say it.
#[test]
fn a_skipped_due_retry_whose_record_was_refused_keeps_the_plan_and_writes_it_once_mended() {
    const SKIP: &str = "monochromatic-git-policy-cli: the branch main no longer exists in this repository, so this push was not made";
    let (root, git_dir, plans, handlers): (PathBuf, PathBuf, PathBuf, Arc<Scripted>) =
        due_retry_world(
            "due-retry-skipped-record-refused",
            vec![
                Verdict::Skipped(String::from(SKIP)),
                Verdict::Skipped(String::from(SKIP)),
            ],
        );
    let notices: PathBuf = refuse_the_notices(git_dir.as_path());
    let mut retries: PushRetries = PushRetries::restored(Duration::ZERO, plans.as_path());
    let _ran: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut retries);
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        1,
        "the plan's try ran"
    );
    assert_eq!(
        plan_attempts(plans.as_path()),
        vec![2],
        "the plan that owes the skip is gone although no notice was written"
    );
    assert!(
        notices_text(git_dir.as_path()).is_empty(),
        "a notice exists although the storage refused one"
    );
    std::fs::remove_file(notices.as_path()).expect("the fault is mended");
    let mut after: PushRetries = PushRetries::restored(Duration::ZERO, plans.as_path());
    let _again: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut after);
    let shown: String = notices_text(git_dir.as_path());
    assert!(
        shown.contains(SKIP),
        "the skip the plan kept reached nobody on its next look: {shown:?}"
    );
    assert_eq!(
        plan_count(plans.as_path()),
        0,
        "the plan is still there although its skip was written"
    );
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        2,
        "the recovery look did not run the try again whose skip it wrote"
    );
    let _quiet: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut after);
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        2,
        "the branch was pushed again after its skip was durably saved"
    );
    remove(root.as_path());
}

/// What:
///  A failed due retry whose record the storage took ends its plan in the same round,
///  and no later look pushes the branch again.
/// Why:
///  The record is durable,
///  so the plan that was only its placeholder must go;
///  keeping it would ask the server for a refusal already recorded.
#[test]
fn a_failed_due_retry_whose_record_was_written_ends_the_plan_without_another_push() {
    const REFUSAL: &str = "error: the remote wants a login the service does not have";
    let (root, git_dir, plans, handlers): (PathBuf, PathBuf, PathBuf, Arc<Scripted>) =
        due_retry_world(
            "due-retry-failed-record-written",
            vec![Verdict::Failed(String::from(REFUSAL))],
        );
    let mut retries: PushRetries = PushRetries::restored(Duration::ZERO, plans.as_path());
    let _ran: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut retries);
    let shown: String = notices_text(git_dir.as_path());
    assert!(
        shown.contains(REFUSAL),
        "the refusal reached nobody although the storage took it: {shown:?}"
    );
    assert_eq!(
        plan_count(plans.as_path()),
        0,
        "the plan outlived the record it owed"
    );
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        1,
        "the round pushed the commit more than once"
    );
    let _again: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut retries);
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        1,
        "a later look pushed the branch again after its refusal was durably saved"
    );
    remove(root.as_path());
}

/// What:
///  A skipped due retry whose record the storage took ends its plan in the same round,
///  and no later look runs its try again.
/// Why:
///  The record is durable,
///  so keeping the plan would repeat a try whose outcome is already written.
#[test]
fn a_skipped_due_retry_whose_record_was_written_ends_the_plan_without_another_push() {
    const SKIP: &str = "monochromatic-git-policy-cli: the branch main no longer exists in this repository, so this push was not made";
    let (root, git_dir, plans, handlers): (PathBuf, PathBuf, PathBuf, Arc<Scripted>) =
        due_retry_world(
            "due-retry-skipped-record-written",
            vec![Verdict::Skipped(String::from(SKIP))],
        );
    let mut retries: PushRetries = PushRetries::restored(Duration::ZERO, plans.as_path());
    let _ran: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut retries);
    let shown: String = notices_text(git_dir.as_path());
    assert!(
        shown.contains(SKIP),
        "the skip reached nobody although the storage took it: {shown:?}"
    );
    assert_eq!(
        plan_count(plans.as_path()),
        0,
        "the plan outlived the record it owed"
    );
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        1,
        "the round pushed the commit more than once"
    );
    let _again: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut retries);
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        1,
        "a later look pushed the branch again after its skip was durably saved"
    );
    remove(root.as_path());
}

/// What:
///  A refused record of one due plan leaves every other due plan of the same repository standing and worked.
/// Why:
///  A storage refusal of one branch's notice must not stop the drain from running or keeping the other branch's plan.
#[test]
fn a_refused_notice_keeps_the_other_due_plan_and_its_try() {
    const FIRST: &str = "error: the first branch's server hook declined the push";
    const SECOND: &str = "error: the second branch's server hook declined the push";
    let (root, git_dir, plans, handlers): (PathBuf, PathBuf, PathBuf, Arc<Scripted>) =
        due_retry_world(
            "due-retry-two-branches-record-refused",
            vec![
                Verdict::Failed(String::from(FIRST)),
                Verdict::Failed(String::from(SECOND)),
                Verdict::Failed(String::from(FIRST)),
                Verdict::Failed(String::from(SECOND)),
            ],
        );
    const OTHER_OID: &str = "89abcdef0123456789abcdef0123456789abcdef";
    let repo: PathBuf = root.join("worktree");
    let mut other: WorkItem = push_item(repo.as_path(), OTHER_OID);
    other.branch_ref = String::from("refs/heads/topic");
    crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::save(
        plans.as_path(),
        &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan {
            git_dir: git_dir.clone(),
            item: other,
            attempt: 1,
        },
    )
    .expect("the other branch's plan");
    let notices: PathBuf = refuse_the_notices(git_dir.as_path());
    let mut retries: PushRetries = PushRetries::restored(Duration::ZERO, plans.as_path());
    let _ran: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut retries);
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        2,
        "both due plans ran although the first branch's notice was refused"
    );
    let mut attempts: Vec<u32> = plan_attempts(plans.as_path());
    attempts.sort_unstable();
    assert_eq!(
        attempts,
        vec![2, 2],
        "a refused notice dropped one of the two due plans"
    );
    std::fs::remove_file(notices.as_path()).expect("the fault is mended");
    let mut after: PushRetries = PushRetries::restored(Duration::ZERO, plans.as_path());
    let _again: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut after);
    let shown: String = notices_text(git_dir.as_path());
    assert!(
        shown.contains(FIRST),
        "the first plan's notice was not written: {shown:?}"
    );
    assert!(
        shown.contains(SECOND),
        "the second plan's notice was not written: {shown:?}"
    );
    assert_eq!(
        plan_count(plans.as_path()),
        0,
        "a plan outlived the record it owed"
    );
    remove(root.as_path());
}

/// What:
///  A push the retry plan makes,
/// which lands and has something to say,
/// leaves the same record a round's push does.
/// Why:
///  A server's line about a push the service made after a failure reaches the person only through that record:
///  the command that would have printed it returned long before,
/// and nothing makes the accepted push say it again.
#[test]
fn a_push_the_retry_plan_lands_keeps_what_the_server_said() {
    const SERVER_LINE: &str = "THE SERVER SPOKE ON A PUSH THE PLAN TRIED AGAIN";
    let root: PathBuf = fixture("push-plan-landed-said");
    let (repo, remote, landed) = repository_with_a_landed_commit(root.as_path(), "repo");
    let hook: PathBuf = remote.join("hooks").join("post-receive");
    std::fs::create_dir_all(hook.parent().expect("the hooks directory")).expect("hooks");
    std::fs::write(
        hook.as_path(),
        format!("#!/bin/sh\necho '{SERVER_LINE}' >&2\nexit 0\n"),
    )
    .expect("hook");
    std::fs::set_permissions(hook.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("hook is executable");
    let git_dir: PathBuf = repo.join(".git");
    let plans: PathBuf = root.join("journal").join(PLAN_DIRECTORY);
    let item: WorkItem = push_item(repo.as_path(), landed.as_str());
    crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::save(
        plans.as_path(),
        &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan {
            git_dir: git_dir.clone(),
            item,
            attempt: 1,
        },
    )
    .expect("the plan");
    let handlers: Arc<GitHandlers> =
        Arc::new(GitHandlers::new_for_a_test(git_context()).with_push_environment(NO_PROMPT));
    let mut retries: PushRetries = PushRetries::restored(Duration::ZERO, plans.as_path());
    let _ran: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut retries);
    assert_eq!(
        tip_of(remote.as_path()),
        landed,
        "the plan's push landed the commit"
    );
    let shown: String =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices(push_failures(git_dir.as_path())).join("\n");
    assert!(
        shown.contains(SERVER_LINE),
        "what the server said about the landed push reached nobody; the person was shown {shown:?}"
    );
    remove(root.as_path());
}

/// What:
///  A due retry gives up the values and transport settings it carries on every way that try ends,
///  because the record can no longer run,
///  and a plan that keeps the push keeps them.
/// Why:
///   A due retry runs the plan's own item rather than a claimed record,
/// so it never passes the settling a claimed push goes through.
/// One of the values can hold a password,
/// so a push that landed,
/// failed for good or was skipped keeps nothing
///  (`push_record_waiting_for_its_programs`).
/// The plan's next try looks the values up by the same record id,
/// so a kept plan is the one ending that keeps them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = await dueEndingWith(verdict, attempt); expect(held).toBe(false);
/// ```
fn a_due_push_ending_with(
    verdict: Verdict,
    attempt: u32,
    name: &str,
) -> (bool, bool) {
    let root: PathBuf = fixture(name);
    let git_dir: PathBuf = root.join("common");
    std::fs::create_dir_all(git_dir.as_path()).expect("common directory");
    std::fs::create_dir_all(root.join("worktree").as_path()).expect("worktree directory");
    let handlers: Arc<Scripted> = Arc::new(Scripted {
        verdicts: Mutex::new(vec![verdict]),
        pushes: AtomicUsize::new(0),
    });
    let item: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: root.join("worktree"),
        git_dir: git_dir.clone(),
        branch_ref: String::from("refs/heads/main"),
        oid: String::from("0123456789abcdef0123456789abcdef01234567"),
        parent: String::new(),
        created: String::from("2026-11-03T05:40:00.000Z"),
        tries: 0,
        transport: true,
    };
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::remember(
        git_dir.as_path(),
        item.id().as_str(),
        crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::of(&[(
            std::ffi::OsString::from("GIT_SSH_COMMAND"),
            std::ffi::OsString::from("ssh -i /nowhere/control-fake"),
        )]),
    );
    let held_before: bool = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::held(
        git_dir.as_path(),
        item.id().as_str(),
    )
    .is_some();
    let due: Due = Due {
        git_dir: git_dir.clone(),
        item: item.clone(),
        attempt,
    };
    let round: Retrying = Retrying {
        first: Some(PAUSE),
        due: vec![due],
        plans: None,
    };
    let _drained: Drained = drain_planned_with(
        git_dir.as_path(),
        handlers.as_ref(),
        &ClaimTime::read(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE,
        Renewal::Timed,
        &round,
    );
    let still_held: bool = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::held(
        git_dir.as_path(),
        item.id().as_str(),
    )
    .is_some();
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::forget_every(git_dir.as_path());
    remove(root.as_path());
    return (held_before, still_held);
}

#[test]
fn a_due_push_that_lands_gives_up_the_values_its_retry_carried() {
    let (held_before, still_held): (bool, bool) =
        a_due_push_ending_with(Verdict::Done, 1, "due-retry-done-values");
    assert!(
        held_before,
        "the positive control: the values are held before the try ends"
    );
    assert!(
        !still_held,
        "the push landed on its retry, so its record can no longer run and keeps no value"
    );
}

#[test]
fn a_due_push_that_fails_for_good_gives_up_the_values_its_retry_carried() {
    let (held_before, still_held): (bool, bool) = a_due_push_ending_with(
        Verdict::Failed(String::from("the server refused")),
        1,
        "due-retry-failed-values",
    );
    assert!(
        held_before,
        "the positive control: the values are held before the try ends"
    );
    assert!(
        !still_held,
        "the push failed for good on its retry, so its record can no longer run and keeps no value"
    );
}

#[test]
fn a_due_push_the_service_skips_gives_up_the_values_its_retry_carried() {
    let (held_before, still_held): (bool, bool) = a_due_push_ending_with(
        Verdict::Skipped(String::from("nothing to push")),
        1,
        "due-retry-skipped-values",
    );
    assert!(
        held_before,
        "the positive control: the values are held before the try ends"
    );
    assert!(
        !still_held,
        "the push was skipped on its retry, so its record can no longer run and keeps no value"
    );
}

/// What:
///  A protected-branch refusal that comes back on the last try the service gives it ends the plan,
///  so the values that try carried are given up with it.
/// Why:
///   The out-of-tries ending is the one way a retryable answer stops the plan,
/// and the record then waits for the person rather than for another try (`push_retry_failure.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const out = await dueEndingWith(Retry(PROTECTED_BRANCH_LINE), PROTECTED_BRANCH_TRIES); expect(out.held).toBe(false);
/// ```
#[test]
fn a_due_push_out_of_tries_gives_up_the_values_its_retry_carried() {
    let refusal: String = format!(
        "remote: {GITHUB_PROTECTED_BRANCH_LINE}\n ! [remote rejected] main -> main (protected branch hook declined)\n"
    );
    let (held_before, still_held): (bool, bool) = a_due_push_ending_with(
        Verdict::Retry(refusal),
        PROTECTED_BRANCH_TRIES,
        "due-retry-out-of-tries-values",
    );
    assert!(
        held_before,
        "the positive control: the values are held before the try ends"
    );
    assert!(
        !still_held,
        "the plan ended with the last try, so the record can no longer run and keeps no value"
    );
}

/// What:
///  A due push whose repository is no longer acceptable is given up by the drain,
///  and the values it carried are given up with it.
/// Why:
///   The record can never run again,
/// so a value that can hold a password must not outlive it,
/// and the plan of the branch goes here rather than at a later look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const due = { item: { repository: gone } }; await drain(due); expect(held(due.item.id())).toBeUndefined();
/// ```
#[test]
fn a_due_push_whose_repository_is_gone_gives_up_the_values_it_carried() {
    let root: PathBuf = fixture("due-retry-unacceptable-values");
    let git_dir: PathBuf = root.join("common");
    std::fs::create_dir_all(git_dir.as_path()).expect("common directory");
    let handlers: Arc<Scripted> = Arc::new(Scripted {
        verdicts: Mutex::new(vec![Verdict::Done]),
        pushes: AtomicUsize::new(0),
    });
    let item: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: root.join("worktree-that-was-removed"),
        git_dir: git_dir.clone(),
        branch_ref: String::from("refs/heads/main"),
        oid: String::from("0123456789abcdef0123456789abcdef01234567"),
        parent: String::new(),
        created: String::from("2026-11-03T05:40:00.000Z"),
        tries: 0,
        transport: false,
    };
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::remember(
        git_dir.as_path(),
        item.id().as_str(),
        crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::of(&[(
            std::ffi::OsString::from("PATH"),
            std::ffi::OsString::from("/gone/bin:/usr/bin"),
        )]),
    );
    let due: Due = Due {
        git_dir: git_dir.clone(),
        item: item.clone(),
        attempt: 1,
    };
    let round: Retrying = Retrying {
        first: Some(PAUSE),
        due: vec![due],
        plans: None,
    };
    let _drained: Drained = drain_planned_with(
        git_dir.as_path(),
        handlers.as_ref(),
        &ClaimTime::read(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE,
        Renewal::Timed,
        &round,
    );
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        0,
        "a push of a repository that is gone is not started"
    );
    assert_eq!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::held(
            git_dir.as_path(),
            item.id().as_str()
        ),
        None,
        "the record can never run again, so it keeps no value of the command that asked for it"
    );
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::forget_every(git_dir.as_path());
    remove(root.as_path());
}

//region A push whose address can never be a remote

/// What:
///  A plan that already stands for a branch is ended by the round that owes it a try,
///  rather than retried again,
///  and the person is told once.
/// Why:
///  A plan written before this release,
/// or one written while the address still answered,
/// would otherwise be tried again and again on an address no try can reach;
/// the round that owes it the try is where the answer arrives,
/// so it is where the plan ends.
/// The try's answer is handed in,
/// because the arm this control is about reads the answer and not a push.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const retries = world([retry, noRemoteAtTheAddress]); round(); sleep(wait); const second = round(); expect(second).toBeUndefined();
/// ```
#[test]
fn a_plan_that_stands_for_an_address_that_cannot_be_a_remote_ends_on_its_next_try() {
    let (root, git_dir, handlers, mut retries): (PathBuf, PathBuf, Arc<Scripted>, PushRetries) =
        scripted_world(
            "due-retry-address-that-cannot-be-a-remote",
            // The script is read from its last verdict: the pending push is answered first, and the due retry second.
            vec![
                Verdict::NoRemoteAtTheAddress {
                    address: String::from("DISABLED"),
                    said: String::from("fatal: 'DISABLED' does not appear to be a git repository"),
                },
                Verdict::Retry(String::from("stalled")),
            ],
        );
    let wait: Duration =
        round_of(git_dir.as_path(), &handlers, &mut retries).expect("the first failure is planned");
    std::thread::sleep(wait);
    assert_eq!(
        round_of(git_dir.as_path(), &handlers, &mut retries),
        None,
        "the plan of the branch ended on the try that named the address"
    );
    assert_eq!(
        handlers.pushes.load(Ordering::SeqCst),
        2,
        "the standing plan was tried once and not again"
    );
    let record: String = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::push_failures(git_dir.as_path()),
    )
    .join("\n");
    for said in [
        "`DISABLED`",
        "auto-push is off for this clone",
        "`git push <remote> -- main`",
    ] {
        assert!(record.contains(said), "{said} in {record}");
    }
    assert!(
        !record.contains("keeps trying"),
        "the notice promised a retry that no try can make: {record}"
    );
    remove(root.as_path());
}

/// What:
///  The address rule `APQ` of `AGENTS.md` plants in a throwaway clone,
///  as the clone's own configuration holds it.
/// Why:
///   It is a name below the worktree and no repository,
/// which is the one shape a push can never reach,
/// and the issue this control is about named it (issue 6320).
const AN_ADDRESS_THAT_CAN_NEVER_BE_A_REMOTE: &str = "DISABLED";

/// What:
///  A push to an address that can never be a remote ends its plan at once,
///  and the person is told once,
///  in words that name the address and the way on.
/// Why:
///   A plan kept for such an address spends one try after another for as long as the clone lives:
/// the service's own journal of the reported clone climbed to try 5 and 600 s with no end,
///  and a later,
/// unrelated command of that clone printed the retry notice again for a commit already on the remote.
/// The owner's decision of 2026-11-13 is that the plan ends on the first refusal with one line,
/// while an address that might come back keeps its retries.
///  The address is planted in the clone's own configuration,
/// so real Git answers the push and no stand-in is asked,
/// and the remote the stage pushed to before is left where it was:
/// the commit is not delivered and nothing about the plan says it will be.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pointThePushAt(clone, 'DISABLED'); const wait = round(clone); expect(wait).toBeUndefined(); expect(notices).toHaveLength(1);
/// ```
#[test]
fn a_push_to_an_address_that_can_never_be_a_remote_ends_its_plan_and_tells_the_person_once() {
    let stage: Stage = stage_without_a_hook("push-address-that-can-never-be-a-remote");
    let before: String = remote_tip(&stage);
    git(
        stage.repo.as_path(),
        &[
            "remote",
            "set-url",
            "--push",
            "origin",
            AN_ADDRESS_THAT_CAN_NEVER_BE_A_REMOTE,
        ],
    );
    // The plan is kept in the journal this service reads, so a plan that was written is a file on disk and not only a
    //  list in one process.
    let journal: PathBuf = stage.root.join("journal").join(PLAN_DIRECTORY);
    let mut retries: PushRetries = PushRetries::restored(PAUSE, journal.as_path());
    let wait: Option<Duration> = round_with_real_git(&stage, &mut retries);
    assert!(
        plan_files(journal.as_path()).is_empty(),
        "no plan file is written for that branch: {:?}",
        plan_files(journal.as_path())
    );
    assert_eq!(
        wait, None,
        "no try of a name that holds no repository can land, so no wake is asked for"
    );
    assert!(
        retries.directories().is_empty(),
        "the plan of the branch ended: {:?}",
        retries.directories()
    );
    assert_eq!(notices(&stage), 1, "the person is told once");
    let shown: String = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices(push_failures(
        stage.repo.join(".git").as_path(),
    ))
    .join("\n");
    for said in [
        "branch main",
        AN_ADDRESS_THAT_CAN_NEVER_BE_A_REMOTE,
        "auto-push is off for this clone",
        "`git remote set-url --push <remote> <address>`",
        "`git push <remote> -- main`",
        "does not appear to be a git repository",
    ] {
        assert!(shown.contains(said), "{said} in {shown}");
    }
    assert!(
        !shown.contains("keeps trying"),
        "the notice promised a retry that will not come: {shown}"
    );
    assert_eq!(
        remote_tip(&stage),
        before,
        "a push to a name that holds no repository delivered nothing"
    );
    assert_eq!(
        notices(&stage),
        0,
        "the record is settled by the line that showed it once"
    );
    remove(stage.root.as_path());
}

/// What:
///  A push to a path that is not there keeps its plan,
///  and the plan delivers the commit once the repository appears.
/// Why:
///   That is the arm the owner's decision keeps:
/// a path from the root of the filesystem may be a drive that is not mounted,
/// and Git words that failure exactly as it words the one above,
/// so only the shape of the address tells them apart.
/// The control creates the remote the address names after the first try,
///  which is what mounting the drive does,
/// and asserts the retry the service kept delivers without a new commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pointThePushAt(clone, `${root}/absent.git`); const wait = round(clone); mkdir(abs); const second = round(clone); expect(remoteTip).toBe(landed);
/// ```
#[test]
fn a_push_to_a_path_that_is_not_there_keeps_its_plan_and_delivers_when_it_is_back() {
    let stage: Stage = stage_without_a_hook("push-address-path-that-may-return");
    let absent: PathBuf = stage.root.join("drive").join("backup.git");
    git(
        stage.repo.as_path(),
        &[
            "remote",
            "set-url",
            "--push",
            "origin",
            absent.to_str().expect("utf-8"),
        ],
    );
    let mut retries: PushRetries = PushRetries::with_first_pause(PAUSE);
    let first: Option<Duration> = round_with_real_git(&stage, &mut retries);
    let wait: Duration = first.expect("a retry is planned for a path that may be mounted later");
    assert!(
        wait <= PAUSE + RETRY_SLACK,
        "the wake is for the retry: {wait:?}"
    );
    assert_eq!(
        retries.directories().len(),
        1,
        "a path from the root of the filesystem keeps its retry"
    );
    assert!(
        notice_text(&stage).contains("tries this push again by itself"),
        "the notice promises the retry the plan keeps: {}",
        notice_text(&stage)
    );
    // The drive is mounted: the directory the address names holds a remote now.
    std::fs::create_dir_all(
        absent
            .parent()
            .expect("the directory the remote is made in"),
    )
    .expect("the drive's directory");
    git(
        stage.root.as_path(),
        &["init", "--bare", "--quiet", absent.to_str().expect("utf-8")],
    );
    // The plan's own pause is the promise this control waits on, so it waits exactly that long and no guess longer.
    std::thread::sleep(wait);
    let _second: Option<Duration> = round_with_real_git(&stage, &mut retries);
    assert_eq!(
        remote_tip_at(absent.as_path()).as_str(),
        stage.landed,
        "the retry delivered the commit once the path held a remote"
    );
    remove(stage.root.as_path());
}

/// What:
///  The files a journal's retry directory holds,
///  and nothing when it holds none or is not there at all.
/// Why:
///   The claim this control makes is that no plan is written for the branch,
/// and the file is the only thing that outlives the round that would have written it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// planFiles(dir) // dir holds '*.plan' files, or nothing
/// ```
fn plan_files(directory: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut names: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        names.push(entry.path());
    }
    names.sort();
    return names;
}

/// The branch tip a bare remote holds,
/// read from its own ref file.
fn remote_tip_at(remote: &Path) -> String {
    return std::fs::read_to_string(remote.join("refs").join("heads").join("main"))
        .map(|text| {
            return text.trim().to_owned();
        })
        .unwrap_or_default();
}

/// What:
///  A push whose address holds no repository but whose failure is one that can pass keeps its plan.
/// Why:
///   The reading asks the failure's own words as well as the address,
/// because a stall,
/// a login,
/// a held lock and a server's answer say nothing about the address;
/// a reading that ended every plan for that address would end one of them too,
///  and the owner's decision keeps every cause that can pass.
///  The words are a real capture of Git 2.56.1 refusing a push to a port nothing listens on
/// (`arm-d-https-to-a-port-nothing-listens-on.log` of this run's kept report),
/// printed by a stand-in Git because a push to a name that holds no repository cannot fail that way:
/// the stand-in says so here,
/// and no claim about the real push of that address rests on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pointThePushAt(clone, 'DISABLED'); standInGitPrints(NETWORK_REFUSAL); const wait = round(clone); expect(wait).toBeDefined();
/// ```
#[test]
fn a_network_failure_at_an_address_that_can_never_be_a_remote_keeps_its_plan() {
    let stage: Stage = stage_without_a_hook("push-address-network-failure-keeps-its-plan");
    let marker: PathBuf = stage.root.join("stand-in-answered-the-push");
    let words: PathBuf = stage.root.join("stand-in-words");
    std::fs::write(
        words.as_path(),
        "fatal: unable to access 'http://127.0.0.1:1/x.git/': Failed to connect to 127.0.0.1:1 after 0 ms: Could not connect to server\n",
    )
    .expect("the words the stand-in prints");
    let script: String = format!(
        "#!/bin/sh\ncase \" $* \" in\n  *' push '*)\n    : > '{marker}'\n    cat '{words}' >&2\n    exit 128\n    ;;\nesac\nexec '{real}' \"$@\"\n",
        marker = marker.display(),
        words = words.display(),
        real = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT,
    );
    let stand_in: PathBuf = stage.root.join("git-stand-in");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        stand_in.as_path(),
        script.as_bytes(),
    );
    git(
        stage.repo.as_path(),
        &[
            "remote",
            "set-url",
            "--push",
            "origin",
            AN_ADDRESS_THAT_CAN_NEVER_BE_A_REMOTE,
        ],
    );
    let mut context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    context.real_git = stand_in;
    let handlers: Arc<GitHandlers> =
        Arc::new(GitHandlers::new_for_a_test(context).with_push_environment(NO_PROMPT));
    let mut retries: PushRetries = PushRetries::with_first_pause(PAUSE);
    let first: Option<Duration> =
        round_of(stage.repo.join(".git").as_path(), &handlers, &mut retries);
    assert!(
        marker.exists(),
        "the stand-in answered the push, so these are one push's own words"
    );
    let wait: Duration = first.expect("the network can come back, so the try is planned again");
    assert!(
        wait <= PAUSE + RETRY_SLACK,
        "the wake is for the retry: {wait:?}"
    );
    assert_eq!(
        retries.directories().len(),
        1,
        "the plan of the branch is kept"
    );
    assert!(
        notice_text(&stage).contains("tries this push again by itself"),
        "the notice promises the retry the plan keeps: {}",
        notice_text(&stage)
    );
    remove(stage.root.as_path());
}

//endregion

/// The captured lines of a journal that start with `start`.
fn lines_starting(
    entries: &[crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::Captured],
    start: &str,
) -> Vec<String> {
    return entries
        .iter()
        .filter(|entry| {
            return entry.message.starts_with(start);
        })
        .map(|entry| {
            return entry.message.clone();
        })
        .collect();
}

/// The wait a control's remote hook or stand-in makes,
/// long enough that the step holding it stands out.
const HELD: Duration = Duration::from_millis(600);

/// Drain the stage's one queued push with real Git and give back the line it left.
fn line_of_one_push(
    stage: &Stage,
    environment: &[(&str, &str)],
) -> String {
    let handlers: GitHandlers =
        GitHandlers::new_for_a_test(git_context()).with_push_environment(environment);
    let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        drain(
            stage.repo.join(".git").as_path(),
            &handlers,
            &ClaimTime::read(),
        );
    });
    let mut lines: Vec<String> = lines_starting(entries.as_slice(), "pushed ");
    assert_eq!(lines.len(), 1, "{entries:?}");
    return lines.remove(0);
}

/// Put an executable hook of the remote that runs `script`.
fn remote_hook(
    stage: &Stage,
    script: &str,
) {
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        stage.remote.join("hooks").join("pre-receive").as_path(),
        format!("#!/bin/sh\n{script}\n").as_bytes(),
    );
}

/// A push that landed:
/// the server's wait is `git push`'s time,
/// planning,
/// the transfer's questions and the tracking reference after the push have their own,
/// and a repository without Git LFS has no LFS step.
#[test]
fn the_line_of_a_delivered_push_says_where_the_time_went() {
    let stage: Stage = stage_without_a_hook("push-line-delivered");
    remote_hook(&stage, format!("sleep {}", HELD.as_secs_f64()).as_str());
    let line: String = line_of_one_push(&stage, NO_PROMPT);
    let read: PushLine = read_adding_up(line.as_str());
    assert!(line.contains("outcome=done"), "{line}");
    assert!(read.step("git_push_ms") >= HELD.as_millis(), "{line}");
    // Each has its own field, and `read_adding_up` holds them to the whole:
    // either may take less than one whole millisecond, so a zero is an answer too.
    for field in ["plan_ms=", "after_push_ms="] {
        assert!(line.contains(field), "{field}: {line}");
    }
    // A main checkout asks nothing about another directory, so the transfer's questions take no whole millisecond here.
    for field in ["lfs_query_ms", "pointer_scan_ms", "lfs_upload_ms"] {
        assert_eq!(read.step(field), 0, "{field}: {line}");
    }
    assert_eq!(read.git_lfs, "not_started", "{line}");
    remove(stage.root.as_path());
}

/// A push the server's hook refused and a push the service ended because it showed nothing:
/// each line still holds the wait under `git push`.
#[test]
fn the_line_of_a_refused_or_stopped_push_keeps_the_wait_under_git_push() {
    let refused: Stage = stage_without_a_hook("push-line-refused");
    remote_hook(
        &refused,
        format!("sleep {}; exit 1", HELD.as_secs_f64()).as_str(),
    );
    let line: String = line_of_one_push(&refused, NO_PROMPT);
    let read: PushLine = read_adding_up(line.as_str());
    assert!(!line.contains("outcome=done"), "{line}");
    assert!(read.step("git_push_ms") >= HELD.as_millis(), "{line}");
    remove(refused.root.as_path());

    let stopped: Stage = stage("push-line-stopped");
    let stall: Duration = Duration::from_secs(STALL_SECONDS_NUMBER);
    let stopped_line: String = line_of_one_push(
        &stopped,
        &[("CLI_GIT_PUSH_DEADLINE_SECONDS", STALL_SECONDS)],
    );
    let stopped_read: PushLine = read_adding_up(stopped_line.as_str());
    assert!(stopped_line.contains("outcome=retrying"), "{stopped_line}");
    assert!(
        stopped_read.step("git_push_ms") >= stall.as_millis(),
        "{stopped_line}"
    );
    remove(stopped.root.as_path());
}

/// A push of a commit that adds `text` as a file,
/// in a repository with a Git LFS setting and a stand-in `git-lfs` that waits `HELD`.
/// The stand-in is no `git-lfs`:
/// it sends nothing and exits 0.
fn large_file_stage(
    name: &str,
    text: &str,
    stored: Option<&str>,
) -> Stage {
    let stage: Stage = stage_without_a_hook(name);
    git(
        stage.repo.as_path(),
        &["config", "lfs.locksverify", "false"],
    );
    std::fs::write(stage.repo.join("large.bin"), text).expect("file");
    git(stage.repo.as_path(), &["add", "--", "large.bin"]);
    git(
        stage.repo.as_path(),
        &["commit", "--quiet", "--message=three"],
    );
    if let Some(object) = stored {
        let folder: PathBuf = stage
            .repo
            .join(".git/lfs/objects")
            .join(&object[..2])
            .join(&object[2..4]);
        std::fs::create_dir_all(folder.as_path()).expect("storage");
        std::fs::write(folder.join(object), b"0123456789").expect("object");
    }
    let bin: PathBuf = stage.root.join("bin");
    std::fs::create_dir_all(bin.as_path()).expect("bin directory");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        bin.join("git-lfs").as_path(),
        format!("#!/bin/sh\nsleep {}\nexit 0\n", HELD.as_secs_f64()).as_bytes(),
    );
    // The push searches the program list of the command that asked for it, so the stand-in's folder is handed over that way.
    //  The work item is the one the drain claims: the stage's own record, whose identifier the list is kept under.
    let path: String = format!("{}:/usr/bin:/bin", bin.display());
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::remember(
        stage.item.git_dir.as_path(),
        stage.item.id().as_str(),
        crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::of(&[(
            std::ffi::OsString::from("PATH"),
            std::ffi::OsString::from(path.as_str()),
        )]),
    );
    return stage;
}

/// The line of the push of `large_file_stage`.
fn line_of_a_large_file_push(
    name: &str,
    text: &str,
    stored: Option<&str>,
) -> String {
    let stage: Stage = large_file_stage(name, text, stored);
    let line: String = line_of_one_push(&stage, NO_PROMPT);
    remove(stage.root.as_path());
    return line;
}

/// The line says whether `git-lfs` was started and,
/// when the wrapper's own scan declined,
/// why.
#[test]
fn the_line_of_a_push_says_when_git_lfs_was_started_and_why() {
    let object: String = "ab".repeat(32);
    let pointer: String =
        format!("version https://git-lfs.github.com/spec/v1\noid sha256:{object}\nsize 10\n");
    let cases: [(&str, &str, Option<&str>, &str); 3] = [
        (
            "push-line-lfs-missing",
            pointer.as_str(),
            None,
            "object_not_stored",
        ),
        (
            "push-line-lfs-found",
            pointer.as_str(),
            Some(object.as_str()),
            "found_objects",
        ),
        ("push-line-lfs-none", "plain text\n", None, "not_started"),
    ];
    for (name, text, stored, word) in cases {
        let line: String = line_of_a_large_file_push(name, text, stored);
        let read: PushLine = read_adding_up(line.as_str());
        assert!(line.contains("outcome=done"), "{line}");
        assert_eq!(read.git_lfs, word, "{line}");
        assert!(read.step("lfs_query_ms") > 0, "{line}");
        if word == "not_started" {
            assert_eq!(read.step("lfs_upload_ms"), 0, "{line}");
        } else {
            assert!(read.step("lfs_upload_ms") >= HELD.as_millis(), "{line}");
        }
    }
}

/// The line of a try that the plan made and that landed holds the same steps.
#[test]
fn the_line_of_a_push_that_landed_on_a_later_try_says_each_step() {
    let stage: Stage = stage("push-line-later-try");
    let handlers: Arc<GitHandlers> = Arc::new(
        GitHandlers::new_for_a_test(git_context())
            .with_push_environment(&[("CLI_GIT_PUSH_DEADLINE_SECONDS", STALL_SECONDS)]),
    );
    let git_dir: PathBuf = stage.repo.join(".git");
    let mut retries: PushRetries = PushRetries::with_first_pause(PAUSE);
    let _wake: Option<Duration> = round_of(git_dir.as_path(), &handlers, &mut retries);
    let due: Vec<Due> = vec![Due {
        git_dir: git_dir.clone(),
        item: stage.item.clone(),
        attempt: 1,
    }];
    let mut replanning: Replanning = Replanning {
        first: None,
        changes: Vec::new(),
        plans: None,
    };
    let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(
            run_due_push_retries_awaiting(git_dir.as_path(), handlers.as_ref(), due.as_slice(), &mut replanning),
        );
    });
    let lines: Vec<String> = lines_starting(entries.as_slice(), "the push of ");
    let landed: &String = lines
        .iter()
        .find(|line| {
            return line.contains(" landed on try 2 ");
        })
        .unwrap_or_else(|| panic!("no line of a landed try in {entries:?}"));
    let read: PushLine = read_adding_up(landed.as_str());
    assert!(read.step("git_push_ms") > 0, "{landed}");
    remove(stage.root.as_path());
}

/// A push from a linked worktree asks whether it can run from a directory that stays,
/// and that time is its own.
#[test]
fn the_line_of_a_push_from_a_linked_worktree_says_the_time_of_the_transfers_questions() {
    let stage: Stage = stage_without_a_hook("push-line-linked");
    let linked: PathBuf = stage.root.join("linked");
    git(
        stage.repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "side",
            linked.to_str().expect("utf-8"),
        ],
    );
    git(
        linked.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "side"],
    );
    std::fs::write(linked.join("a.txt"), b"side\n").expect("file");
    git(
        linked.as_path(),
        &["commit", "--quiet", "--all", "--message=side"],
    );
    let item: WorkItem = WorkItem {
        repository: linked.clone(),
        git_dir: stage.repo.join(".git").join("worktrees").join("linked"),
        branch_ref: String::from("refs/heads/side"),
        oid: git_text(linked.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_owned(),
        ..stage.item.clone()
    };
    let handlers: GitHandlers =
        GitHandlers::new_for_a_test(git_context()).with_push_environment(NO_PROMPT);
    let clock = PushStepClock::starting();
    let verdict: Verdict = crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(
        clock.timing(handlers.push_awaiting(std::slice::from_ref(&item))),
    );
    let line: PushLine = read_adding_up(format!(" {}", clock.close().fields()).as_str());
    assert!(
        matches!(verdict, Verdict::Done | Verdict::Delivered { .. }),
        "{verdict:?}"
    );
    assert!(line.step("verified_ms") > 0, "{line:?}");
    remove(stage.root.as_path());
}

/// A push with a large file goes through every step,
/// the pointer scan too,
/// which is shorter than a millisecond in a repository this small.
#[test]
fn a_push_with_a_large_file_tells_the_clock_every_step_it_goes_through() {
    let object: String = "cd".repeat(32);
    let pointer: String =
        format!("version https://git-lfs.github.com/spec/v1\noid sha256:{object}\nsize 10\n");
    let stage: Stage = large_file_stage(
        "push-line-every-step",
        pointer.as_str(),
        Some(object.as_str()),
    );
    let handlers: GitHandlers =
        GitHandlers::new_for_a_test(git_context()).with_push_environment(NO_PROMPT);
    let clock = PushStepClock::starting();
    let item: WorkItem = WorkItem {
        oid: git_text(stage.repo.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_owned(),
        ..stage.item.clone()
    };
    let _verdict: Verdict = crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(
        clock.timing(handlers.push_awaiting(std::slice::from_ref(&item))),
    );
    for (name, step) in [
        ("transfer questions", PushStep::TransferQuestions),
        ("large-file questions", PushStep::LargeFileQuestions),
        ("pointer scan", PushStep::PointerScan),
        ("upload", PushStep::LargeFileUpload),
        ("git push", PushStep::GitPush),
        ("after", PushStep::AfterPush),
    ] {
        assert!(
            clock.entered(step),
            "the push told the clock nothing of its {name}"
        );
    }
    remove(stage.root.as_path());
}

/// What:
///  A push whose read of the gate records gave no answer or no place in the blocking pool
///  is tried again and sends nothing,
///  and the words name what could not be read and the ceiling it reached.
/// Why:
///   The two reads of a branch's gate records list the worktree's `blocked` and `held` folders,
///  so on a mount that stopped answering they wait in the kernel;
///  they run as jobs of the blocking pool awaited within `AFTER_COMMIT_STATE_CEILING`,
///  and a record nobody read may be the one that keeps this commit local,
///  so the push must send nothing and ask to be tried again.
#[test]
fn a_push_whose_gate_records_did_not_answer_is_tried_again_and_sends_nothing() {
    for (answer, name, phrase) in [
        (
            AStatesAnswer::NoAnswer,
            "gate-records-no-answer",
            "gate records of this worktree gave no answer within",
        ),
        (
            AStatesAnswer::NotRun,
            "gate-records-not-run",
            "gate records of this worktree could not be read",
        ),
    ] {
        let stage: Stage = stage_without_a_hook(name);
        let before: String = tip_of(stage.remote.as_path());
        assert_ne!(
            before, stage.landed,
            "the positive control: the remote does not hold the landed commit before the push"
        );
        let handlers: GitHandlers =
            GitHandlers::new_for_a_test(git_context()).with_push_environment(NO_PROMPT);
        let stated = state_the_answer(answer);
        let verdict: Verdict =
            crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(
                handlers.push_awaiting(std::slice::from_ref(&stage.item)),
            );
        drop(stated);
        let Verdict::Retry(said) = verdict else {
            panic!(
                "a gate record that did not answer is tried again, so the verdict says Retry: {verdict:?}"
            );
        };
        assert!(
            said.contains(phrase),
            "the words name what could not be read: {said}"
        );
        assert!(
            said.contains("Nothing of this branch was sent"),
            "the words say nothing was sent: {said}"
        );
        assert!(
            said.contains("push is tried again"),
            "the words say the push is tried again: {said}"
        );
        assert_eq!(
            tip_of(stage.remote.as_path()),
            before,
            "nothing of the branch reached the remote while its gate records were unread"
        );
        remove(stage.root.as_path());
    }
}

/// What:
///  A gate that refuses between the push's two reads of the worktree's gate records is seen by one of them,
///  so the automatic push stops before the commit and publishes nothing.
/// Why:
///   The push reads the undecided records first and the refused ones second,
///  in one job,
///   and the gate writes its verdict into the held record and its durable verdict record before it gives the held record up
///   (`work_item_holding.rs`,
///  `service_handoff.rs`).
///  A refusal that lands between the two reads is therefore still seen:
///  a record that was undecided is in the first list,
///  and one already refused is in the second through its verdict record or the refusal its held record states.
#[test]
fn a_gate_refusing_between_the_two_reads_keeps_the_commit_local() {
    let stage: Stage = stage_without_a_hook("gate-refuses-between-reads");
    let before: String = tip_of(stage.remote.as_path());
    assert_ne!(
        before, stage.landed,
        "the positive control: the remote does not hold the landed commit before the push"
    );
    let work: PathBuf = work_directory(stage.repo.join(".git").as_path());
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::hold(
        work.as_path(),
        &stage.item,
        crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::this_command().as_str(),
    )
    .expect("the push is held while its gate runs");
    let (reached, let_go) = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::hold_the_point(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::between_gate_reads_point(work.as_path()).as_str(),
    );
    let item: WorkItem = stage.item.clone();
    let work_of_push: PathBuf = work.clone();
    let verdict: Verdict = std::thread::scope(|scope| {
        let pushing = scope.spawn(move || {
            let handlers: GitHandlers =
                GitHandlers::new_for_a_test(git_context()).with_push_environment(NO_PROMPT);
            return handlers.push(std::slice::from_ref(&item));
        });
        let reached_in_time: Option<bool> =
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within_at(
                FIXTURE_GIT_BOUND,
                move || {
                    return reached.blocking_recv().is_ok();
                },
            );
        let refused: bool = if reached_in_time == Some(true) {
            crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::block(
                work_of_push.as_path(),
                &stage.item,
                "final-newline: the file does not end with a newline",
            )
        } else {
            false
        };
        let _released = let_go.send(());
        let answer: Verdict = pushing.join().expect("the push thread ends");
        assert_eq!(
            reached_in_time,
            Some(true),
            "the push reaches the point between its two reads of the gate records"
        );
        assert!(refused, "the gate's verdict is durable between the reads");
        return answer;
    });
    assert!(
        matches!(verdict, Verdict::Retry(_)),
        "the push stops before the refused commit and is tried again: {verdict:?}"
    );
    assert_eq!(
        tip_of(stage.remote.as_path()),
        before,
        "the gate's refusal between the two reads kept the commit local"
    );
    remove(stage.root.as_path());
}
