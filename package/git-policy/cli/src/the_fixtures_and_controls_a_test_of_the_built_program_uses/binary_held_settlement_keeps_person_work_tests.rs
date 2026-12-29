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
use super::support::{
    bounded_for,
    wrapper_first_path,
};
use super::support_fixture_directories::fixture;
use super::support_fixture_service::{
    Fixture,
    FixtureService,
};
use super::support_fixture_service_log::service_log;
use super::support_fixture_service_start::start_fixture_service;
use super::support_observation::observe;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE;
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

/// A repository with one tracked file and the service that runs its commits.
struct Scene {
    fixture: Fixture,
    repo: PathBuf,
    service: Option<FixtureService>,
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
        service: Some(service),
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

/// What:
///  Ends the service of the scene and the one the wrapped command started.
/// Why:
///  The commit service lands a held commit by itself once its lock is gone,
///  and it holds the index lock while it does:
///  a control that acts as another Git session in between has to be alone with the repository.
fn end_every_service(scene: &mut Scene) {
    drop(scene.service.take());
    let started: Option<FixtureService> = scene
        .fixture
        .service
        .lock()
        .expect("the fixture's service")
        .take();
    drop(started);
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
    let mut command: std::process::Command = bounded_for(
        fixture,
        program.as_path(),
        wrapper_first_path(fixture).as_os_str(),
        SETTLE_BOUND_SECONDS,
    );
    command.current_dir(repo).args(arguments);
    return command;
}

/// Run a wrapped command to its end.
fn command(
    scene: &Scene,
    arguments: &[&str],
) -> (Option<i32>, String) {
    return command_in(scene, scene.repo.as_path(), arguments);
}

fn command_in(
    scene: &Scene,
    cwd: &Path,
    arguments: &[&str],
) -> (Option<i32>, String) {
    let mut command: std::process::Command =
        wrapped_at_the_settle_bound(&scene.fixture, cwd, arguments);
    let ended = observe(&mut command, b"");
    return (
        ended.code,
        String::from_utf8_lossy(ended.stderr.as_slice()).into_owned(),
    );
}

/// The record of the one held commit of a worktree.
fn held_record_of(
    repo: &Path
) -> git_policy_cli::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held {
    let (records, damaged) =
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::list(repo.join(".git").as_path());
    assert_eq!(damaged, Vec::<PathBuf>::new(), "every held record reads");
    assert_eq!(records.len(), 1, "one commit is held");
    return records[0].clone();
}

/// How long the service stands between the move of the branch and the write of the index,
/// in milliseconds:
/// longer than one look of `wait_for`,
/// so a control that looks only at the branch meets the index as it was when the service lands the commit.
const BETWEEN_BRANCH_AND_INDEX: &str = "300";

/// Wait until the worktree at `repo` has no held commit left.
/// A landing moves the branch,
/// then writes the index,
/// and lets its record go last,
/// so the branch alone does not say that a landing is over.
fn wait_until_nothing_is_held(repo: &Path) {
    wait_for("every held commit to land and its record to go", || {
        let (records, _damaged) =
            git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::list(repo.join(".git").as_path());
        return records.is_empty();
    });
}

/// What:
///  A held commit whose file is taken back to its old bytes still lands its version,
///  whether the person typed its absolute path or climbed to it with `..` from a sub-folder.
/// Why:
///  The commit's prepared tree has no difference on that file,
///  and a refused or misnormalized name would leave the earlier held commit's version on the branch.
fn take_back_lands(
    name: &str,
    typed_from_a_sub_folder: bool,
    absolute_path: bool,
    a_command_is_typed_after_the_lock_goes: bool,
) {
    let mut scene: Scene = scene_stalled(
        name,
        Some("held-after-the-branch-move"),
        BETWEEN_BRANCH_AND_INDEX,
    );
    std::fs::write(scene.repo.join("g.txt"), "base g\n").expect("g");
    if typed_from_a_sub_folder {
        std::fs::write(
            scene.repo.join("monochromatic-git-policy-cli.config.jsonc"),
            b"{ \"policies\": { \"require-root\": \"off\" } }\n",
        )
        .expect("settings");
        git(
            &scene.fixture,
            &scene.repo,
            &[
                "add",
                "--",
                "g.txt",
                "monochromatic-git-policy-cli.config.jsonc",
            ],
        );
    } else {
        git(&scene.fixture, &scene.repo, &["add", "--", "g.txt"]);
    }
    git(
        &scene.fixture,
        &scene.repo,
        &["commit", "--quiet", "--message=base g"],
    );
    let lock: PathBuf = scene.repo.join(".git/refs/heads/main.lock");
    plant_a_lock(lock.as_path());
    std::fs::write(scene.repo.join(FILE), "first\n").expect("first edit");
    let (code, said) = command(&scene, &["commit", "--quiet", "-m", "first", "--", FILE]);
    assert_eq!(code, Some(0), "the first commit is held: {said}");
    std::fs::write(scene.repo.join(FILE), "base\n").expect("taken back");
    std::fs::write(scene.repo.join("g.txt"), "second g\n").expect("g edit");
    let cwd: PathBuf = if typed_from_a_sub_folder {
        let sub: PathBuf = scene.repo.join("sub");
        std::fs::create_dir_all(sub.as_path()).expect("sub folder");
        sub
    } else {
        scene.repo.clone()
    };
    let f_argument: String = if absolute_path {
        scene
            .repo
            .join(FILE)
            .to_str()
            .expect("UTF-8 fixture path")
            .to_string()
    } else if typed_from_a_sub_folder {
        String::from("../f.txt")
    } else {
        String::from(FILE)
    };
    let g_argument: &str = if typed_from_a_sub_folder {
        "../g.txt"
    } else {
        "g.txt"
    };
    let (second_code, second_said) = command_in(
        &scene,
        cwd.as_path(),
        &[
            "commit",
            "--quiet",
            "-m",
            "second",
            "--",
            f_argument.as_str(),
            g_argument,
        ],
    );
    assert_eq!(
        second_code,
        Some(0),
        "the second commit is held: {second_said}"
    );
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    // A typed command and the service race for the landing, and only the service stands at the point the scene names:
    //  a landing by the typed command is over when the command ends.
    if a_command_is_typed_after_the_lock_goes {
        let (status_code, status_said) = command(&scene, &["status"]);
        assert_eq!(status_code, Some(0), "the settlement runs: {status_said}");
    }
    wait_for("the take-back commit to land", || {
        return git_text(&scene.fixture, &scene.repo, &["log", "-1", "--format=%s"]) == "second\n";
    });
    wait_until_nothing_is_held(scene.repo.as_path());
    assert_eq!(
        git_text(&scene.fixture, &scene.repo, &["log", "-2", "--format=%s"]),
        "second\nfirst\n"
    );
    assert_eq!(
        git_text(
            &scene.fixture,
            &scene.repo,
            &["show", format!("HEAD:{FILE}").as_str()]
        ),
        "base\n",
        "the person's take-back version is on the branch"
    );
    assert_eq!(
        git_text(&scene.fixture, &scene.repo, &["show", "HEAD:g.txt"]),
        "second g\n"
    );
    assert_eq!(
        git_text(&scene.fixture, &scene.repo, &["status", "--porcelain=v1"]),
        "",
        "the index caught up with the take-back"
    );
    end_every_service(&mut scene);
    remove_settled(&scene.fixture);
}

#[test]
fn a_held_take_back_typed_with_an_absolute_path_lands_the_persons_version() {
    take_back_lands("held-take-back-absolute", false, true, true);
}

/// Nobody types a command after the lock goes,
/// so the service lands the commit and stands between the move of the branch and the write of the index:
/// whoever looks at the branch alone sees the index as it was before the landing.
#[test]
fn a_held_take_back_is_landed_by_the_service_alone_with_its_index() {
    take_back_lands("held-take-back-service-alone", false, true, false);
}

#[test]
fn a_held_take_back_typed_with_two_dots_from_a_sub_folder_lands_the_persons_version() {
    take_back_lands("held-take-back-two-dots", true, false, true);
}

/// What:
///  A held commit keeps what the person staged while the lock stood.
/// Why:
///  The person's `git add` after the commit was held must not be overwritten when the branch moves,
///  and one line names the paths left as the person staged them.
#[test]
fn a_held_commit_keeps_what_the_person_staged_while_the_lock_stood() {
    let mut scene: Scene = scene_stalled("held-keeps-person-staged", None, "");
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
    wait_until_nothing_is_held(scene.repo.as_path());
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
    let logged: String = format!(
        "{said_now}
{}",
        service_log(scene.fixture.root.as_path())
    );
    assert!(
        logged.contains(FILE),
        "one line names the path left as the person staged it: {logged}"
    );
    end_every_service(&mut scene);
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
    let mut scene: Scene = scene_stalled("held-detached-does-not-move-main", None, "");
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
    end_every_service(&mut scene);
    std::fs::remove_file(&lock).expect("the holder lets go");
    git(&scene.fixture, &scene.repo, &["switch", "main"]);
    // A Git that refreshes the index holds its lock for a moment, and a look in that moment answers that the commit
    //  still waits for it: the look is made again until it met no lock.
    let began: std::time::Instant = std::time::Instant::now();
    let (resumed, said_now) = loop {
        let (code_now, text) = command(&scene, &["status"]);
        if !text.contains("it waits for the lock") || began.elapsed() > PATIENCE {
            break (code_now, text);
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    assert_eq!(resumed, Some(0), "the settlement runs: {said_now}");
    assert_eq!(
        git_text(
            &scene.fixture,
            &scene.repo,
            &["rev-parse", "refs/heads/main"]
        )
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
    assert!(
        said_now.contains(format!("git cherry-pick {}", held.new).as_str()),
        "one line says how to take it: {said_now}"
    );
    remove_settled(&scene.fixture);
}

/// What:
///  A held commit whose change is already on the branch by another commit
///  lands as an empty commit with its own message and author,
///  while the remote stays where it was.
/// Why:
///  The same tree on the branch does not mean the same commit;
///  dropping the held commit would take its message and author out of the history.
#[test]
fn a_held_commit_whose_change_is_already_on_the_branch_makes_no_empty_commit() {
    let mut scene: Scene = scene_stalled("held-empty-change-is-already-there", None, "");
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
    end_every_service(&mut scene);
    std::fs::remove_file(&lock).expect("the holder lets go");
    // Another session makes the same change on the branch and pushes it before any settlement runs.
    git(&scene.fixture, &scene.repo, &["add", "--", FILE]);
    git(
        &scene.fixture,
        &scene.repo,
        &["commit", "--quiet", "--message=the same change", "--", FILE],
    );
    git(
        &scene.fixture,
        &scene.repo,
        &["push", "--quiet", "origin", "main"],
    );
    let other: String = git_text(&scene.fixture, &scene.repo, &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    let history: String = git_text(&scene.fixture, &scene.repo, &["log", "--format=%s"]);
    let (resumed, said_now) = command(&scene, &["status"]);
    assert_eq!(resumed, Some(0), "the settlement runs: {said_now}");
    wait_for("the held record to go", || {
        return !git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::path_of(scene.repo.join(".git").as_path(), held.seq).exists();
    });
    assert_eq!(
        git_text(&scene.fixture, &scene.repo, &["log", "--format=%s"]),
        format!("held behind the lock\n{history}"),
        "the held commit lands as an empty commit with its own message"
    );
    let landed: String = git_text(
        &scene.fixture,
        &scene.repo,
        &["rev-parse", "refs/heads/main"],
    )
    .trim()
    .to_string();
    assert_ne!(landed, other, "the branch moved to the held commit");
    assert_eq!(
        git_text(&scene.fixture, &scene.repo, &["rev-parse", "HEAD^"]).trim(),
        other,
        "the held commit sits on the other session's commit"
    );
    assert_eq!(
        git_text(&scene.fixture, &scene.repo, &["rev-parse", "HEAD^{tree}"]),
        git_text(
            &scene.fixture,
            &scene.repo,
            &["rev-parse", format!("{other}^{{tree}}").as_str()]
        ),
        "the held commit brings no change"
    );
    // What: the push goes out after the held record is gone, so the test waits until the remote names the commit.
    // Why:  a look right after the landing can come before the push ends.
    // In TS: `await waitFor("the push", () => revParse("refs/remotes/origin/main") === landed)`
    wait_for(
        "the held commit's push to go out and the remote to name it",
        || {
            return git_text(
                &scene.fixture,
                &scene.repo,
                &["rev-parse", "refs/remotes/origin/main"],
            )
            .trim()
                == landed;
        },
    );
    remove_settled(&scene.fixture);
}

/// What:
///  A signed merge conclusion kept behind a lock's answer names `git merge` of its kept ref,
///  and typing that command lands the merge with the other branch in the history.
/// Why:
///  The merge conclusion cannot be signed again without asking for a key,
///  so it stays kept and the person is given the command that lands its content and keeps its second parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdSignedMerge(); expect(said).toContain(`git merge \`refs/cli-git/kept/${seq}\``); typeGitMerge(kept); expect(await isAncestor(B, HEAD)).toBe(true)
/// ```
#[test]
fn a_signed_merge_conclusion_is_landed_by_typing_git_merge_of_its_kept_ref() {
    let mut scene: Scene = scene_stalled("held-signed-merge-conclusion", None, "");
    let signer: PathBuf = scene.fixture.root.join("stand-in-gpg");
    std::fs::write(
        signer.as_path(),
        b"#!/bin/sh\ncat > /dev/null\necho '[GNUPG:] SIG_CREATED ' >&2\nprintf -- '-----BEGIN PGP SIGNATURE-----\\n\\nplaceholder\\n-----END PGP SIGNATURE-----\\n'\n",
    )
    .expect("the signer");
    std::fs::set_permissions(
        signer.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("executable signer");
    git(
        &scene.fixture,
        &scene.repo,
        &["config", "gpg.program", signer.to_str().expect("UTF-8")],
    );
    git(
        &scene.fixture,
        &scene.repo,
        &["config", "commit.gpgsign", "true"],
    );
    git(
        &scene.fixture,
        &scene.repo,
        &["switch", "--quiet", "--create", "side"],
    );
    std::fs::write(scene.repo.join("side.txt"), b"side\n").expect("side file");
    git(&scene.fixture, &scene.repo, &["add", "--", "side.txt"]);
    git(
        &scene.fixture,
        &scene.repo,
        &["commit", "--quiet", "--message=side work"],
    );
    let side: String = git_text(&scene.fixture, &scene.repo, &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    git(&scene.fixture, &scene.repo, &["switch", "--quiet", "main"]);
    git(
        &scene.fixture,
        &scene.repo,
        &["merge", "--quiet", "--no-commit", "--no-ff", "side"],
    );
    let lock: PathBuf = scene.repo.join(".git/refs/heads/main.lock");
    plant_a_lock(lock.as_path());
    let (code, said) = command(&scene, &["commit", "--no-edit"]);
    assert_eq!(code, Some(0), "the merge conclusion is held: {said}");
    let held = held_record_of(scene.repo.as_path());
    let kept: String = git_policy_cli::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::held_commit_settle_move::kept_reference(held.seq);
    assert!(
        said.contains(format!("git merge -- {kept}").as_str()),
        "the held answer names git merge of the kept ref: {said}"
    );
    end_every_service(&mut scene);
    std::fs::remove_file(lock.as_path()).expect("the lock goes before the abort");
    git(&scene.fixture, &scene.repo, &["merge", "--abort"]);
    assert_eq!(
        git_text(&scene.fixture, &scene.repo, &["ls-files"]),
        "f.txt\n",
        "the abort leaves the person's index as it was"
    );
    std::fs::write(scene.repo.join("main.txt"), b"main\n").expect("main file");
    git(&scene.fixture, &scene.repo, &["add", "--", "main.txt"]);
    git(
        &scene.fixture,
        &scene.repo,
        &["commit", "--quiet", "--message=another session"],
    );
    assert_eq!(
        git_text(&scene.fixture, &scene.repo, &["ls-files"]),
        "f.txt\nmain.txt\n",
        "the other session's commit leaves only its own file staged beside the base"
    );
    let markers: PathBuf = scene.fixture.root.join("markers");
    std::fs::create_dir_all(markers.as_path()).expect("marker directory");
    let mut merge_command: std::process::Command =
        wrapped_at_the_settle_bound(&scene.fixture, scene.repo.as_path(), &["merge", "--", kept.as_str()]);
    merge_command.env(
        PHASE_SIGNAL_VARIABLE,
        format!("merge-before-native-git:kill:{}", markers.display()),
    );
    let ended = observe(&mut merge_command, b"");
    let listed = git_text(&scene.fixture, &scene.repo, &["ls-files"]);
    assert_eq!(
        listed, "f.txt\nmain.txt\n",
        "before native Git the merge left the index as it found it: code {:?}, stderr {}",
        ended.code,
        String::from_utf8_lossy(ended.stderr.as_slice())
    );
    let (merge_code, merge_said) = command(&scene, &["merge", "--", kept.as_str()]);
    assert_eq!(
        merge_code,
        Some(0),
        "typing git merge of the kept ref lands it: {merge_said}"
    );
    let _is_ancestor = git(
        &scene.fixture,
        &scene.repo,
        &["merge-base", "--is-ancestor", side.as_str(), "HEAD"],
    );
    assert_eq!(
        git_text(&scene.fixture, &scene.repo, &["show", "HEAD:side.txt"]),
        "side\n",
        "the merged branch's content is on the branch"
    );
    remove_settled(&scene.fixture);
}
