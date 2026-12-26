//! What:
//!  A held commit that lands later keeps what the person did meanwhile,
//!  lands only where it was made for,
//!  and does not land twice or as an empty commit.
//! Why:
//!  The person's view is index,
//!  working tree,
//!  `git status` and the remote,
//!  and the settlement runs by itself in the service from the next release on,
//!  so each promise is checked through the built program against real Git.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! holdCommitBehindALock(); stageANewerVersion(); removeLock(); expect(await status()).toBe('M  f.txt\n');
//! ```

use super::commit::{
    git_text,
    remove_settled,
};
use super::support_fixture_directories::fixture;
use super::support_fixture_service::{
    Fixture,
    FixtureService,
};
use super::support_fixture_service_log::service_log;
use super::support_fixture_service_start::start_fixture_service;
use super::support_observation::observe;
use super::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// The file the commits change.
const FILE: &str = "f.txt";

/// The longest a control waits for anything.
const PATIENCE: Duration = Duration::from_secs(60);

/// The longest a held commit and its settlement may take here.
const SETTLE_BOUND_SECONDS: &str = "300";

/// The longest a control waits for a settlement on a shared host.
const SETTLE_PATIENCE: Duration = Duration::from_secs(600);

/// A repository with one tracked file and the service that runs its commits.
struct Scene {
    fixture: Fixture,
    repo: PathBuf,
    service: FixtureService,
}

/// A repository with one tracked file,
/// and a running service stalled at `point` for `milliseconds`.
fn scene_stalled(
    name: &str,
    point: Option<&str>,
    milliseconds: &str,
) -> Scene {
    let fixture: Fixture = fixture(name);
    if let Some(where_at) = point {
        super::support::give_service_environment(
            &fixture,
            git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::STALL_VARIABLE,
            where_at,
        );
        super::support::give_service_environment(
            &fixture,
            git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::STALL_MILLISECONDS_VARIABLE,
            milliseconds,
        );
    }
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join(FILE), "base\n").expect("the file");
    git(&fixture, &repo, &["add", "--", FILE]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=base"]);
    let service: FixtureService = start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    return Scene {
        fixture,
        repo,
        service,
    };
}

/// Wait for a condition,
/// at most `PATIENCE`.
fn wait_for(
    what: &str,
    condition: impl Fn() -> bool,
) {
    let began: Instant = Instant::now();
    while !condition() {
        assert!(began.elapsed() < PATIENCE, "never happened: {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A lock a killed Git left,
/// two minutes old.
fn plant_a_lock(path: &Path) {
    std::fs::create_dir_all(path.parent().expect("the lock's directory"))
        .expect("the lock's directory");
    let file: std::fs::File = std::fs::File::create(path).expect("the lock");
    let long_ago: std::time::SystemTime = std::time::SystemTime::now() - Duration::from_secs(120);
    file.set_modified(long_ago).expect("the lock's age");
}

/// The command a wrapped run of `arguments` in `repo` is started with.
fn wrapped_at_the_settle_bound(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
) -> std::process::Command {
    let program: PathBuf = fixture.root.join("bin/git");
    let mut command: std::process::Command = std::process::Command::new(program);
    command
        .current_dir(repo)
        .args(arguments)
        .env(
            "PATH",
            format!(
                "{}:/usr/bin:/bin",
                fixture.root.join("bin").display()
            ),
        )
        .env("HOME", fixture.root.join("home"))
        .env_remove("XDG_RUNTIME_DIR")
        .env("XDG_RUNTIME_DIR", &fixture.root)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG,
        )
        .env("CLI_GIT_SETTLE_BOUND_SECONDS", SETTLE_BOUND_SECONDS)
        .env_remove("DBUS_SESSION_BUS_ADDRESS");
    return command;
}

/// Run a wrapped command to its end.
fn command(
    scene: &Scene,
    arguments: &[&str],
) -> (Option<i32>, String) {
    let mut command: std::process::Command =
        wrapped_at_the_settle_bound(&scene.fixture, scene.repo.as_path(), arguments);
    let ended = observe(&mut command, b"");
    return (
        ended.code,
        String::from_utf8_lossy(ended.stderr.as_slice()).into_owned(),
    );
}

/// The record of the one held commit of a worktree.
fn held_record_of(
    repo: &Path
) -> git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::Held{
    let (records, damaged) =
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::list(repo.join(".git").as_path());
    assert_eq!(damaged, Vec::<PathBuf>::new(), "every held record reads");
    assert_eq!(records.len(), 1, "one commit is held");
    return records[0].clone();
}

/// What:
///  A held commit keeps what the person staged while the lock stood.
/// Why:
///  The person's `git add` after the commit was held must not be overwritten when the branch moves,
///  and one line names the paths left as the person staged them.
#[test]
fn a_held_commit_keeps_what_the_person_staged_while_the_lock_stood() {
    let scene: Scene = scene_stalled("held-keeps-person-staged", None, "");
    let lock: PathBuf = scene.repo.join(".git/refs/heads/main.lock");
    plant_a_lock(lock.as_path());
    std::fs::write(scene.repo.join(FILE), "the edit\n").expect("the edit");
    let (code, said) = command(
        &scene,
        &[
            "commit",
            "--quiet",
            "-m",
            "held behind the lock",
            "--",
            FILE,
        ],
    );
    assert_eq!(code, Some(0), "the commit is made and held: {said}");
    // The person stages a newer version while the branch lock stands.
    std::fs::write(scene.repo.join(FILE), "the newer edit\n").expect("the newer edit");
    git(&scene.fixture, &scene.repo, &["add", "--", FILE]);
    std::fs::remove_file(&lock).expect("the holder lets go");
    let (resumed, said_now) = command(&scene, &["status"]);
    assert_eq!(resumed, Some(0), "the settlement runs: {said_now}");
    wait_for("the held commit to land", || {
        return git_text(&scene.fixture, &scene.repo, &["log", "--format=%s", "-1"])
            == "held behind the lock\n";
    });
    assert_eq!(
        git_text(
            &scene.fixture,
            &scene.repo,
            &["show", format!("HEAD:{FILE}").as_str()]
        ),
        "the edit\n",
        "the commit kept its own bytes"
    );
    assert_eq!(
        std::fs::read_to_string(scene.repo.join(FILE)).expect("the worktree file"),
        "the newer edit\n",
        "the person's worktree version stays"
    );
    assert_eq!(
        git_text(&scene.fixture, &scene.repo, &["status", "--porcelain=v1"]),
        format!("M  {FILE}\n"),
        "the person's staged version stays in the index"
    );
    let logged: String = service_log(scene.fixture.root.as_path());
    assert!(
        logged.contains(FILE),
        "one line names the path left as the person staged it: {logged}"
    );
    drop(scene.service);
    remove_settled(&scene.fixture);
}

/// What:
///  A commit made on a detached HEAD never lands on the branch the person switched to.
/// Why:
///  The commit belongs to its detached HEAD:
///  after the person switches to main,
///  main stays where it was and one line says where the commit is and how to take it.
#[test]
fn a_held_commit_from_a_detached_head_does_not_land_on_main() {
    let scene: Scene = scene_stalled(
        "held-detached-does-not-move-main",
        Some("held-before-the-branch-write"),
        "4000",
    );
    let base: String = git_text(&scene.fixture, &scene.repo, &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    git(&scene.fixture, &scene.repo, &["switch", "--detach", "HEAD"]);
    let lock: PathBuf = scene.repo.join(".git/HEAD.lock");
    plant_a_lock(lock.as_path());
    std::fs::write(scene.repo.join(FILE), "the detached edit\n").expect("the edit");
    let (code, said) = command(
        &scene,
        &[
            "commit",
            "--quiet",
            "-m",
            "held on a detached head",
            "--",
            FILE,
        ],
    );
    assert_eq!(code, Some(0), "the commit is made and held: {said}");
    let held = held_record_of(scene.repo.as_path());
    std::fs::remove_file(&lock).expect("the holder lets go");
    wait_for("the stalled settlement", || {
        return service_log(scene.fixture.root.as_path())
            .contains("test stall at held-before-the-branch-write");
    });
    git(&scene.fixture, &scene.repo, &["switch", "main"]);
    let (resumed, said_now) = command(&scene, &["status"]);
    assert_eq!(resumed, Some(0), "the settlement runs: {said_now}");
    wait_for("the settlement to refuse the attached head", || {
        return service_log(scene.fixture.root.as_path()).contains("cherry-pick");
    });
    assert_eq!(
        git_text(&scene.fixture, &scene.repo, &["rev-parse", "refs/heads/main"])
            .trim()
            .to_string(),
        base,
        "main was not moved by the detached commit"
    );
    assert_eq!(
        git_text(&scene.fixture, &scene.repo, &["symbolic-ref", "HEAD"]).trim(),
        "refs/heads/main",
        "the person stays on main"
    );
    assert_eq!(
        git_text(&scene.fixture, &scene.repo, &["rev-parse", "HEAD"])
            .trim()
            .to_string(),
        base,
        "the worktree HEAD is still main's tip"
    );
    assert_eq!(
        held_record_of(scene.repo.as_path()).new,
        held.new,
        "the held record stays"
    );
    let side: String = git_policy_cli::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::held_commit_settle_move::kept_reference(held.seq);
    assert_eq!(
        git_text(&scene.fixture, &scene.repo, &["rev-parse", side.as_str()])
            .trim()
            .to_string(),
        held.new,
        "the commit stays kept under its side reference"
    );
    let logged: String = service_log(scene.fixture.root.as_path());
    assert!(
        logged.contains(format!("git cherry-pick {}", held.new).as_str()),
        "one line says how to take it: {logged}"
    );
    drop(scene.service);
    remove_settled(&scene.fixture);
}

/// What:
///  A held commit whose change already is the branch tip's tree makes no empty commit,
///  and the branch and remote stay exactly as they were.
/// Why:
///  When the change reaches the branch another way while the lock stands,
///  carrying it again would write a commit with no change;
///  it counts as there already and the record goes.
#[test]
fn a_held_commit_whose_change_is_already_on_the_branch_makes_no_empty_commit() {
    let scene: Scene = scene_stalled(
        "held-empty-change-is-already-there",
        Some("held-before-the-branch-write"),
        "4000",
    );
    let remote: PathBuf = scene.fixture.root.join("remote.git");
    git(
        &scene.fixture,
        &scene.fixture.root,
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            remote.to_str().expect("UTF-8"),
        ],
    );
    git(
        &scene.fixture,
        &scene.repo,
        &["remote", "add", "origin", remote.to_str().expect("UTF-8")],
    );
    git(
        &scene.fixture,
        &scene.repo,
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    let lock: PathBuf = scene.repo.join(".git/refs/heads/main.lock");
    plant_a_lock(lock.as_path());
    std::fs::write(scene.repo.join(FILE), "the edit\n").expect("the edit");
    let (code, said) = command(
        &scene,
        &[
            "commit",
            "--quiet",
            "-m",
            "held behind the lock",
            "--",
            FILE,
        ],
    );
    assert_eq!(code, Some(0), "the commit is made and held: {said}");
    let held = held_record_of(scene.repo.as_path());
    std::fs::remove_file(&lock).expect("the holder lets go");
    wait_for("the stalled settlement", || {
        return service_log(scene.fixture.root.as_path())
            .contains("test stall at held-before-the-branch-write");
    });
    // Another session makes the same change on the branch and pushes it while the settlement is held at the write.
    git(&scene.fixture, &scene.repo, &["add", "--", FILE]);
    git(
        &scene.fixture,
        &scene.repo,
        &[
            "commit",
            "--quiet",
            "--message=the same change",
            "--",
            FILE,
        ],
    );
    git(&scene.fixture, &scene.repo, &["push", "--quiet", "origin", "main"]);
    let other: String = git_text(&scene.fixture, &scene.repo, &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    let (resumed, said_now) = command(&scene, &["status"]);
    assert_eq!(resumed, Some(0), "the settlement runs: {said_now}");
    wait_for("the held record to go", || {
        return !git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::path_of(scene.repo.join(".git").as_path(), held.seq).exists();
    });
    assert_eq!(
        git_text(&scene.fixture, &scene.repo, &["log", "--format=%s"]),
        "the same change\nbase\n",
        "no empty commit with the held message lands"
    );
    assert_eq!(
        git_text(&scene.fixture, &scene.repo, &["rev-parse", "refs/heads/main"])
            .trim()
            .to_string(),
        other,
        "the branch stays at the other session's commit"
    );
    assert_eq!(
        git_text(
            &scene.fixture,
            &scene.repo,
            &["rev-parse", "refs/remotes/origin/main"]
        )
        .trim()
        .to_string(),
        other,
        "the remote stays where it was"
    );
    drop(scene.service);
    remove_settled(&scene.fixture);
}
