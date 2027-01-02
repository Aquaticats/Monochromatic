//! A push whose commit service was killed is taken up by the next service at its start:
//! at once when the killed service's `git push` ended with it,
//! and not beside it while that Git still runs.
//! Ordinary runs never show the wait these controls bound,
//! because a claim's lease is two minutes and a commit's push is made at once.

use super::push_queued_after_a_killed_wrapper::{
    Setup,
    git_dir,
    remote_has,
    setup,
    wait_until,
};
use super::support_observation_bound::line_bound_of;
use crate::support_fixture_service_start::{
    service_runtime_of,
    start_the_service,
};
use git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;
use std::time::{
    Duration,
    Instant,
};

/// The longest the next service may take to push,
/// far under the lease it used to wait out.
const SOON: Duration = Duration::from_secs(30);

/// How long a push that still runs is watched for a second one beside it:
/// two of the pauses the service takes before it looks again.
const WATCHED: Duration = Duration::from_secs(12);

/// A landed commit whose push the remote holds in its `pre-receive` hook,
/// claimed by the running service.
struct HeldPush {
    setup: Setup,
    commit: String,
}

/// Writes a hook that says it began and then waits while the file `hold` is there.
/// The wait is bounded,
/// so a failed control leaves no hook behind for long.
fn hold_every_push(setup: &Setup) {
    let began: PathBuf = setup.fixture.root.join("pushes-began");
    let hold: PathBuf = setup.fixture.root.join("hold");
    let hook: PathBuf = setup.remote.join("hooks/pre-receive");
    let source: String = format!(
        "#!/bin/sh\necho began >> '{}'\nn=0\nwhile [ -e '{}' ] && [ $n -lt 1200 ]; do sleep 0.1; n=$((n+1)); done\n",
        began.display(),
        hold.display()
    );
    std::fs::write(hook.as_path(), source).expect("the hook");
    std::fs::set_permissions(hook.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("the hook's mode");
    std::fs::write(hold, "").expect("hold");
}

fn pushes_that_began(setup: &Setup) -> usize {
    return std::fs::read_to_string(setup.fixture.root.join("pushes-began"))
        .map(|text| return text.lines().count())
        .unwrap_or(0);
}

fn a_held_push(name: &str) -> HeldPush {
    let setup: Setup = setup(name);
    hold_every_push(&setup);
    std::fs::write(setup.repo.join("a.txt"), "next\n").expect("edit");
    let mut command: Command = super::commit::wrapped_commit(
        &setup.fixture,
        setup.repo.as_path(),
        &["commit", "--quiet", "-m", "next", "--", "a.txt"],
    );
    command.env("XDG_RUNTIME_DIR", service_runtime_of(&setup.fixture));
    // Not observed: the observation waits for the after-commit work, and this control holds that work open.
    let within: Duration = line_bound_of(&command).kept;
    let committed = output_of_within_bound(&mut command, within).expect("the wrapped commit runs");
    assert!(committed.status.success(), "the commit lands");
    wait_until("the push reaches the remote", &|| {
        return pushes_that_began(&setup) == 1;
    });
    let head = crate::support_running_a_command_and_reading_the_answer::git(
        &setup.fixture,
        &setup.repo,
        &["rev-parse", "HEAD"],
    );
    let commit: String = String::from_utf8_lossy(&head.stdout).trim().to_string();
    return HeldPush {
        setup,
        commit,
    };
}

/// Kills the service with `SIGKILL`,
/// with everything it started when `with_its_push`,
/// and starts the next one.
fn kill_the_service_and_start_the_next(
    held: &HeldPush,
    with_its_push: bool,
) -> Instant {
    {
        let mut service = held
            .setup
            .fixture
            .service
            .lock()
            .expect("the fixture's service lock");
        let mut children = service
            .as_mut()
            .expect("the fixture's service")
            .children
            .lock()
            .expect("the services");
        for (_git_dir, child) in children.drain() {
            let number: libc::pid_t = child.id().try_into().expect("a process ID fits");
            // SAFETY: `kill` reads no memory; the number is of a service this control started and has not reaped.
            let _sent: libc::c_int =
                unsafe { libc::kill(if with_its_push { -number } else { number }, libc::SIGKILL) };
            let _status = wait_within(child, SOON).expect("the killed service is reaped");
        }
    }
    if with_its_push {
        std::fs::remove_file(held.setup.fixture.root.join("hold")).expect("release");
    }
    let killed: Instant = Instant::now();
    start_the_service(&held.setup.fixture, git_dir(&held.setup).as_path());
    return killed;
}

/// Whether the push record of the commit was settled as done.
fn settled(held: &HeldPush) -> bool {
    let done: PathBuf = work_directory(git_dir(&held.setup).as_path()).join("done");
    let wanted: String = format!("push-{}", held.commit);
    return std::fs::read_dir(done).is_ok_and(|listing| {
        return listing.flatten().any(|entry| {
            return entry
                .file_name()
                .to_string_lossy()
                .starts_with(wanted.as_str());
        });
    });
}

fn wait_and_time(
    what: &str,
    since: Instant,
    condition: &dyn Fn() -> bool,
) {
    wait_until(what, condition);
    let took: Duration = since.elapsed();
    println!("{what}: {took:?} after, against a lease of {CLAIM_LEASE:?}");
    assert!(took < SOON, "{what} took {took:?}");
}

#[test]
fn the_next_service_takes_up_the_push_of_a_killed_one_at_its_start() {
    let held: HeldPush = a_held_push("push-claimant-killed-with-its-push");
    assert!(
        !remote_has(&held.setup, held.commit.as_str()),
        "the push is held"
    );
    let killed: Instant = kill_the_service_and_start_the_next(&held, true);
    wait_and_time("the next service pushes", killed, &|| {
        return remote_has(&held.setup, held.commit.as_str()) && settled(&held);
    });
    assert_eq!(pushes_that_began(&held.setup), 2);
}

#[test]
fn the_next_service_pushes_nothing_beside_a_push_that_still_runs() {
    let held: HeldPush = a_held_push("push-claimant-killed-alone");
    let _killed: Instant = kill_the_service_and_start_the_next(&held, false);
    let watching: Instant = Instant::now();
    while watching.elapsed() < WATCHED {
        assert_eq!(
            pushes_that_began(&held.setup),
            1,
            "a second push beside the first"
        );
        assert!(!settled(&held), "the record was settled while its push ran");
        std::thread::sleep(Duration::from_millis(100));
    }
    std::fs::remove_file(held.setup.fixture.root.join("hold")).expect("release");
    let released: Instant = Instant::now();
    wait_and_time(
        "the record is taken up once the push ended",
        released,
        &|| {
            return remote_has(&held.setup, held.commit.as_str()) && settled(&held);
        },
    );
}
