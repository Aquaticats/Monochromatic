//! A folder of this account that lacks the write bit does not stop `git worktree remove`:
//! the built program removes
//! the worktree whole,
//! typed or by the commit service,
//! and what cannot be deleted is told once.

/// What:
///     the helpers that make a fixture folder and remove it,
///     shared by the built-program tests.
/// Why:
///     Each test works in its own fixture and deletes only inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture, remove } from './fixtureDirectories';
/// ```
use crate::support_fixture_directories::{
    fixture,
    remove,
};
/// The type of one fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Fixture } from './fixtureService';
/// ```
use crate::support_fixture_service::Fixture;
/// What a command answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { observe, observeWithoutWaitingForTheAfterCommitWork, type Observed } from './observation';
/// ```
use crate::support_observation::{
    Observed,
    observe,
    observe_without_waiting_for_the_after_commit_work,
};
/// The wait for the commit service's queued work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { settleServiceWork } from './waitingForTheAfterCommitWork';
/// ```
use crate::support_observation_waiting_for_the_after_commit_work::settle_service_work;
/// The commands of a test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { git, repository, runWrapped, stderrOf } from './runningACommand';
/// ```
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_wrapped,
    stderr_of,
};
/// The record a worktree made by this program has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { record } from './worktreeAddedByTheWrapper';
/// ```
use git_policy_cli::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::record;
/// The service's named test points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FAULT_VARIABLE, WORKTREE_REMOVAL_GIT_ENDED } from './serviceFault';
/// ```
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::{
    FAULT_VARIABLE,
    WORKTREE_REMOVAL_GIT_ENDED,
};
/// The mode bits of a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.chmod
/// ```
use std::os::unix::fs::PermissionsExt;
/// Paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The variable that names one entry the program's own deletion refuses,
/// in a build made for tests.
const REFUSED_ENTRY: &str = "CLI_GIT_TEST_ONLY_REMOVAL_REFUSES_ENTRY";

/// The name of that entry in these tests.
const STUCK: &str = "stuck.bin";

/// The branch a linked worktree of these tests has.
const BRANCH: &str = "topic";

/// Make every listed folder lack the write bit,
/// deepest first.
fn read_only(
    worktree: &Path,
    folders: &[&str],
) {
    for folder in folders {
        std::fs::set_permissions(
            worktree.join(folder),
            std::fs::Permissions::from_mode(0o555),
        )
        .expect("a folder without the write bit");
    }
}

/// A repository with one linked worktree made by plain Git,
/// which holds read-only folders with files:
/// a tracked one,
/// several nested ones,
/// and one inside ignored build output.
fn a_worktree_with_read_only_folders(label: &str) -> (Fixture, PathBuf, PathBuf) {
    let fixture: Fixture = fixture(label);
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
    std::fs::write(repo.join(".gitignore"), b"target/\n").expect("the ignore file");
    std::fs::create_dir(repo.join("kept")).expect("a tracked folder");
    std::fs::write(repo.join("kept/tracked.txt"), b"tracked\n").expect("a tracked file");
    git(
        &fixture,
        &repo,
        &["add", "--", ".gitignore", "kept/tracked.txt"],
    );
    git(&fixture, &repo, &["commit", "--quiet", "--message=files"]);
    git(
        &fixture,
        &repo,
        &["worktree", "add", "--quiet", "-b", BRANCH, "../linked"],
    );
    let linked: PathBuf = fixture.root.join("linked");
    record(repo.join(".git").as_path(), linked.as_path()).expect("the record of this program");
    std::fs::create_dir_all(linked.join("target/outer/middle/inner")).expect("build output");
    for file in [
        "target/outer/one",
        "target/outer/middle/two",
        "target/outer/middle/inner/three",
    ] {
        std::fs::write(linked.join(file), b"built\n").expect("a built file");
    }
    std::fs::create_dir(linked.join("target/metadata")).expect("more build output");
    std::fs::write(linked.join("target/metadata").join(STUCK), vec![7_u8; 4096]).expect("a file");
    std::fs::write(linked.join("target/metadata/other"), b"other\n").expect("a file");
    read_only(
        linked.as_path(),
        &[
            "target/outer/middle/inner",
            "target/outer/middle",
            "target/outer",
            "target/metadata",
            "kept",
        ],
    );
    return (fixture, repo, linked);
}

/// The worktree and its registration are gone.
fn assert_gone(
    repo: &Path,
    linked: &Path,
    said: &str,
) {
    assert!(!linked.exists(), "the worktree's folder is gone: {said}");
    assert!(
        !repo.join(".git/worktrees/linked").exists(),
        "and its registration: {said}"
    );
}

/// Run one typed removal and require a whole removal.
fn typed_removal(
    label: &str,
    arguments: &[&str],
) {
    let (fixture, repo, linked) = a_worktree_with_read_only_folders(label);
    let observed: Observed = run_wrapped(&fixture, &repo, arguments);
    let said: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{arguments:?}: {said}");
    assert_gone(&repo, &linked, &said);
    remove(&fixture);
}

#[test]
fn a_typed_removal_takes_read_only_folders() {
    typed_removal("read-only-typed", &["worktree", "remove", "../linked"]);
}

#[test]
fn a_forced_removal_without_a_copy_run_takes_read_only_folders() {
    typed_removal(
        "read-only-forced-bypassed",
        &[
            "--no-worktree-copy",
            "worktree",
            "remove",
            "--force",
            "../linked",
        ],
    );
}

#[test]
fn the_commit_services_removal_after_a_landing_takes_read_only_folders() {
    let (fixture, repo, linked) = a_worktree_with_read_only_folders("read-only-landed");
    land(&fixture, &repo, &linked);
    // Asked before any later command runs: the service's own removal takes the folder whole, with nothing kept as
    // failed for a later command to pick up.
    settle_service_work(repo.as_path());
    assert_gone(&repo, &linked, "after the service's work");
    let failed: PathBuf = repo.join(".git/monochromatic-git-policy-cli/work/failed");
    let kept_as_failed: usize = std::fs::read_dir(failed).map_or(0, |listing| return listing.count());
    assert_eq!(kept_as_failed, 0, "the service's removal did not fail");
    remove(&fixture);
}

#[test]
fn a_removal_the_service_was_killed_in_is_finished_by_the_next_command() {
    let (fixture, repo, linked) = a_worktree_with_read_only_folders("read-only-service-killed");
    crate::support::give_service_environment(&fixture, FAULT_VARIABLE, WORKTREE_REMOVAL_GIT_ENDED);
    land(&fixture, &repo, &linked);
    let ended = crate::support_fixture_service::wait_for_the_service_to_end(
        &fixture,
        repo.as_path(),
        std::time::Duration::from_secs(60),
    );
    assert!(
        matches!(ended, crate::support_fixture_service::ServiceEnd::Ended(_)),
        "the service ended after its Git run"
    );
    assert!(linked.join("target").exists(), "Git left the folder behind");
    // The claim the killed service held waits for its lease, so only the command is waited for.
    let next: Observed = observe_without_waiting_for_the_after_commit_work(
        crate::support::wrapped(&fixture)
            .current_dir(&repo)
            .args(["status", "--short"]),
        b"",
    );
    assert_gone(&repo, &linked, &stderr_of(&next));
    remove(&fixture);
}

/// Commit in the linked worktree and merge its branch through the built program.
fn land(
    fixture: &Fixture,
    repo: &Path,
    linked: &Path,
) {
    std::fs::write(linked.join("landed.txt"), b"work\n").expect("the work");
    git(fixture, linked, &["add", "--", "landed.txt"]);
    git(fixture, linked, &["commit", "--quiet", "--message=work"]);
    let merged: Observed = observe_without_waiting_for_the_after_commit_work(
        &mut super::commit::wrapped_commit(
            fixture,
            repo,
            &["merge", "--no-edit", "--no-ff", "--message=land", BRANCH],
        ),
        b"",
    );
    assert_eq!(merged.code, Some(0), "{}", stderr_of(&merged));
}

/// Wait for the service's work and answer what the next command says.
fn settle_and_ask(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    settle_service_work(repo);
    let later: Observed = run_wrapped(fixture, repo, &["status", "--short"]);
    let said: String = stderr_of(&later);
    assert_eq!(later.code, Some(0), "{said}");
    return said;
}

/// The command a person runs for one typed removal whose program refuses one entry.
fn removal_refusing_one_entry(
    fixture: &Fixture,
    repo: &Path,
) -> Observed {
    return observe(
        crate::support::wrapped(fixture)
            .current_dir(repo)
            .env(REFUSED_ENTRY, STUCK)
            .args(["worktree", "remove", "../linked"]),
        b"",
    );
}

#[test]
fn one_entry_that_cannot_be_deleted_is_told_once_and_everything_else_goes() {
    let (fixture, repo, linked) = a_worktree_with_read_only_folders("read-only-stuck");
    let observed: Observed = removal_refusing_one_entry(&fixture, &repo);
    let said: String = stderr_of(&observed);
    assert_ne!(
        observed.code,
        Some(0),
        "a removal that left something is no success: {said}"
    );
    assert!(!repo.join(".git/worktrees/linked").exists(), "{said}");
    assert!(
        linked.join("target/metadata").join(STUCK).exists(),
        "{said}"
    );
    for gone in ["kept", "target/outer", "target/metadata/other"] {
        assert!(!linked.join(gone).exists(), "{gone} is deleted: {said}");
    }
    let report: &str = said
        .lines()
        .find(|line| return line.contains("cannot be deleted"))
        .unwrap_or_else(|| panic!("the person is told: {said}"));
    assert!(report.contains(linked.to_str().expect("UTF-8")), "{report}");
    assert!(report.contains(" bytes of its folder"), "{report}");
    assert!(report.contains(STUCK), "{report}");
    assert!(
        report.contains("sudo rm --recursive --one-file-system -- "),
        "{report}"
    );
    let proofs: PathBuf = repo.join(".git/monochromatic-git-policy-cli/leftover-folders");
    assert_eq!(
        std::fs::read_dir(proofs).expect("the leftover folders' proofs").count(),
        1,
        "what stays is handed to the leftover folders"
    );
    let again: Observed = run_wrapped(&fixture, &repo, &["status", "--short"]);
    assert!(
        !stderr_of(&again).contains("cannot be deleted"),
        "told once: {}",
        stderr_of(&again)
    );
    remove(&fixture);
}

#[test]
fn a_removal_a_killed_command_left_is_finished_by_the_next_command() {
    let (fixture, repo, linked) = a_worktree_with_read_only_folders("read-only-command-killed");
    let folder =
        git_policy_cli::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root(linked.as_path())
            .expect("the folder opens");
    let identity: String = git_policy_cli::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(&folder)
        .expect("its identity")
        .encode();
    let records: PathBuf = repo.join(".git/monochromatic-git-policy-cli/removals-handed-to-git");
    std::fs::create_dir_all(&records).expect("the records' folder");
    // A process number no kernel gives out stands for the command that was killed.
    std::fs::write(
        records.join("linked"),
        format!(
            "owner=2147483646:0\nidentity={identity}\n{}",
            linked.display()
        ),
    )
    .expect("the record a killed command leaves");
    // Plain Git does what the killed command's Git did: it ends the registration and stops at a read-only folder.
    let native: Observed = crate::support_running_a_command_and_reading_the_answer::run_direct(
        &fixture,
        &repo,
        &["worktree", "remove", "../linked"],
    );
    assert_ne!(
        native.code,
        Some(0),
        "plain Git stops: {}",
        stderr_of(&native)
    );
    assert!(linked.join("target").exists(), "and leaves the folder");
    assert!(
        !repo.join(".git/worktrees/linked").exists(),
        "with no registration"
    );
    let next: Observed = run_wrapped(&fixture, &repo, &["status", "--short"]);
    assert_gone(&repo, &linked, &stderr_of(&next));
    assert!(!records.join("linked").exists(), "and its record");
    remove(&fixture);
}
