//! A folder of this account that lacks the write bit does not stop `git worktree remove`:
//! the built program removes the worktree whole,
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
/// import { observeWithoutWaitingForTheAfterCommitWork, type Observed } from './observation';
/// ```
use crate::support_observation::{
    Observed,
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
/// The mode bits of a folder and a fixture file aged past the racy rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.chmod
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::age;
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

/// The variable that names one entry at which the deletion ends the process,
/// in a build made for tests.
const DIES_AT_ENTRY: &str = "CLI_GIT_TEST_ONLY_REMOVAL_DIES_AT_ENTRY";

/// An untracked draft.
const DRAFT: &str = "draft.bin";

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

/// A repository with one clean plain linked worktree `../linked`,
/// whose files have unique names so a control can kill the removal at each one.
fn a_clean_plain_worktree_for_a_killed_removal(name: &str) -> (Fixture, PathBuf, PathBuf) {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
    std::fs::write(repo.join("root-file.txt"), b"root\n").expect("a root file");
    std::fs::create_dir(repo.join("kept")).expect("a tracked folder");
    std::fs::write(repo.join("kept/nested-file.txt"), b"nested\n").expect("a nested file");
    git(
        &fixture,
        &repo,
        &["add", "--", "root-file.txt", "kept/nested-file.txt"],
    );
    git(&fixture, &repo, &["commit", "--quiet", "--message=files"]);
    git(
        &fixture,
        &repo,
        &["worktree", "add", "--quiet", "-b", BRANCH, "../linked"],
    );
    let linked: PathBuf = fixture.root.join("linked");
    age(linked.join("root-file.txt").as_path());
    age(linked.join("kept/nested-file.txt").as_path());
    git(&fixture, linked.as_path(), &["update-index", "--refresh"]);
    return (fixture, repo, linked);
}

/// A kill at every file entry of a clean plain removal leaves a record the next unforced removal finishes,
/// and an edit between the tries keeps the worktree.
/// The fixture has no runtime directory and no home,
/// so the hand-over cannot wake the service,
/// puts the folder back and leaves the command to delete it entry by entry.
#[test]
fn a_plain_removal_killed_at_every_entry_is_finished_by_the_next_removal() {
    for killed_at in [".git", "root-file.txt", "nested-file.txt"] {
        let (fixture, repo, linked) =
            a_clean_plain_worktree_for_a_killed_removal("plain-killed-entry");
        let killed: Observed = observe_without_waiting_for_the_after_commit_work(
            crate::support::wrapped(&fixture)
                .current_dir(&repo)
                .env_remove("XDG_RUNTIME_DIR")
                .env_remove("HOME")
                .env(DIES_AT_ENTRY, killed_at)
                .args(["worktree", "remove", "../linked"]),
            b"",
        );
        assert_ne!(
            killed.code,
            Some(0),
            "the removal was killed at {killed_at}: {}",
            stderr_of(&killed)
        );
        assert!(
            linked.exists(),
            "the worktree stays after the kill at {killed_at}"
        );
        let next: Observed = run_wrapped(
            &fixture,
            repo.as_path(),
            &["worktree", "remove", "../linked"],
        );
        assert_eq!(
            next.code,
            Some(0),
            "the next unforced removal after the kill at {killed_at}: {}",
            stderr_of(&next)
        );
        assert!(
            !linked.exists(),
            "the worktree is gone after the next removal at {killed_at}"
        );
        assert!(
            !repo.join(".git/worktrees/linked").exists(),
            "its registration is gone after the next removal at {killed_at}"
        );
        remove(&fixture);
    }
    let (fixture, repo, linked) =
        a_clean_plain_worktree_for_a_killed_removal("plain-killed-then-edited");
    let killed: Observed = observe_without_waiting_for_the_after_commit_work(
        crate::support::wrapped(&fixture)
            .current_dir(&repo)
            .env_remove("XDG_RUNTIME_DIR")
            .env_remove("HOME")
            .env(DIES_AT_ENTRY, "nested-file.txt")
            .args(["worktree", "remove", "../linked"]),
        b"",
    );
    assert_ne!(
        killed.code,
        Some(0),
        "the removal was killed: {}",
        stderr_of(&killed)
    );
    assert!(linked.exists(), "the worktree stays after the kill");
    std::thread::sleep(std::time::Duration::from_millis(50));
    std::fs::write(linked.join("root-file.txt"), b"edited after the kill\n")
        .expect("an edit after the kill");
    let kept: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "remove", "../linked"],
    );
    let said: String = stderr_of(&kept);
    assert_ne!(kept.code, Some(0), "the edited worktree is kept: {said}");
    assert!(
        said.contains("a file was added or changed after the removal began")
            || said.contains("is newer than it"),
        "the refusal names the edit: {said}"
    );
    assert!(linked.exists(), "the worktree with the edit stays: {said}");
    remove(&fixture);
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
    // Make one tracked file's modification time later than any index Git writes, so the removal's stat proof refuses
    // it and the landed sweep hands the removal to Git, where the armed fault points and a stand-in Git are reached.
    // Written in the index's own second, a file is already refused as racy; written after the second began, it passes
    // the proof and the service removes the plain worktree itself without running Git.
    let ignore: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .open(linked.join(".gitignore"))
        .expect("the tracked ignore file");
    ignore
        .set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(3600))
        .expect("a modification time later than the index");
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
    let kept_as_failed: usize =
        std::fs::read_dir(failed).map_or(0, |listing| return listing.count());
    assert_eq!(kept_as_failed, 0, "the service's removal did not fail");
    remove(&fixture);
}

#[test]
fn a_removal_the_service_was_killed_in_is_finished_later() {
    let (fixture, repo, linked) = a_worktree_with_read_only_folders("read-only-service-killed");
    crate::support::give_service_environment(&fixture, FAULT_VARIABLE, WORKTREE_REMOVAL_GIT_ENDED);
    land(&fixture, &repo, &linked);
    wait_for_the_service_to_end_at_its_fault(&fixture, &repo);
    assert!(linked.join("target").exists(), "Git left the folder behind");
    start_the_service_again(&fixture, &repo, FAULT_VARIABLE);
    // No list was written before the kill, so the folder goes to the leftover folders, whose look a later command asks.
    ask_and_settle(&fixture, &repo);
    ask_and_settle(&fixture, &repo);
    assert_gone(&repo, &linked, "after the later commands");
    remove(&fixture);
}

/// What:
///  A service started when a removal record already waits at its worktree's queue claims the record and runs it,
///  without a wake.
/// Why:
///  A service learns the worktree it serves from the note provisioning writes beside its socket before it starts;
///  a fixture service started without that note knows no repository,
///  so a record waiting in `pending` stays there
///  while the service runs and never looks at the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startServiceAfterAWorktreeRemovalWasQueued(); expect(theServiceLog).toContain('test fault at worktree-removal-git-ended');
/// ```
#[test]
fn a_service_started_with_a_removal_waiting_picks_it_up_without_a_wake() {
    let fixture: Fixture = fixture("service-starts-with-a-waiting-removal");
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", BRANCH, "../linked"],
    );
    let linked: PathBuf = fixture.root.join("linked");
    let git_dir: PathBuf = repo.join(".git");
    let registration: PathBuf = std::fs::canonicalize(git_dir.join("worktrees/linked"))
        .expect("the registration of the linked worktree");
    record(git_dir.as_path(), linked.as_path()).expect("the record of this program");
    // What: the checkout the removal compares the linked worktree's ignored files with.
    // Why:  the service refuses to delete ignored files no recorded checkout proved are safe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFile(join(registration, COMPARED_WITH_RECORD_NAME), repo + '\n');
    // ```
    std::fs::write(
        registration.join(
            git_policy_cli::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::COMPARED_WITH_RECORD_NAME,
        ),
        format!("{}\n", repo.display()),
    )
    .expect("the checkout the removal compares ignored files with");
    let item = git_policy_cli::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::worktree_removal_item(
        git_dir.as_path(),
        linked.as_path(),
        registration.as_path(),
    );
    // What: the removal is in the queue before the service exists, so no wake or later command can find it.
    // Why:  only the service's own start can be what looks at it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // enqueue(workDirectory(gitDir), worktreeRemovalItem(gitDir, linked, registration));
    // ```
    git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue(
        git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(git_dir.as_path()).as_path(),
        &item,
    )
    .expect("the waiting removal record");
    crate::support::give_service_environment(&fixture, FAULT_VARIABLE, WORKTREE_REMOVAL_GIT_ENDED);
    let service = crate::support_fixture_service_start::start_fixture_service(&fixture);
    service.serve(&fixture, git_dir.as_path());
    // What: the service ends at the armed fault once it has reached Git's removal of the worktree.
    // Why:  its log's copy ends when its stream closes, which is the event that says the removal ran.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = service.settleTheServiceLog(LOOK_AGAIN_AFTER * 3);
    // ```
    let bound: std::time::Duration = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LOOK_AGAIN_AFTER * 3;
    let ended: bool = service.settle_the_service_log(bound);
    let log: String = crate::support_fixture_service_log::service_log(fixture.root.as_path());
    service.stop_all();
    assert!(
        ended,
        "the service reached the waiting removal and ended at the fault; its log was: {log}"
    );
    assert!(
        log.contains("test fault at worktree-removal-git-ended"),
        "the service ran the waiting removal; its log was: {log}"
    );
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

/// A clean ordinary worktree with a tracked file `named`,
/// so the removal hands the folder to the service and the service's deletion meets that entry.
fn a_clean_plain_worktree_with_a_tracked_named(
    label: &str,
    named: &str,
) -> (Fixture, PathBuf, PathBuf) {
    let fixture: Fixture = fixture(label);
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
    std::fs::write(repo.join("root-file.txt"), b"root\n").expect("a root file");
    std::fs::write(repo.join(named), b"named\n").expect("a named file");
    git(&fixture, &repo, &["add", "--", "root-file.txt", named]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=files"]);
    git(
        &fixture,
        &repo,
        &["worktree", "add", "--quiet", "-b", BRANCH, "../linked"],
    );
    let linked: PathBuf = fixture.root.join("linked");
    age(linked.join("root-file.txt").as_path());
    age(linked.join(named).as_path());
    git(&fixture, linked.as_path(), &["update-index", "--refresh"]);
    return (fixture, repo, linked);
}

/// An entry the service cannot delete leaves its hidden folder standing,
/// and the next command names that folder,
/// why it stands and the command that removes it,
/// once and not at every command.
#[test]
fn one_entry_that_cannot_be_deleted_is_told_once_and_everything_else_goes() {
    let (fixture, repo, linked) =
        a_clean_plain_worktree_with_a_tracked_named("service-stuck", STUCK);
    crate::support::give_service_environment(&fixture, REFUSED_ENTRY, STUCK);
    let removed: Observed = observe_without_waiting_for_the_after_commit_work(
        crate::support::wrapped(&fixture).current_dir(&repo).args([
            "worktree",
            "remove",
            "../linked",
        ]),
        b"",
    );
    let answered: String = stderr_of(&removed);
    assert_eq!(removed.code, Some(0), "the command answers: {answered}");
    assert!(!linked.exists(), "the person's path is gone: {answered}");
    assert!(
        !repo.join(".git/worktrees/linked").exists(),
        "the registration is gone: {answered}"
    );
    let work: PathBuf = repo.join(".git/monochromatic-git-policy-cli/work");
    let failed: PathBuf = work.join("failed");
    let began: std::time::Instant = std::time::Instant::now();
    while std::fs::read_dir(failed.as_path()).map_or(0, Iterator::count) == 0 {
        assert!(
            began.elapsed() < std::time::Duration::from_secs(30),
            "the service settles the refused deletion: {}",
            crate::support_observation_waiting_for_the_after_commit_work::work_listing(
                work.as_path()
            )
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let hidden: Vec<PathBuf> = std::fs::read_dir(fixture.root.as_path())
        .expect("the fixture root")
        .flatten()
        .map(|entry| return entry.path())
        .filter(|path| {
            return path
                .file_name()
                .and_then(|name| return name.to_str())
                .is_some_and(|name| {
                    return name.starts_with(
                        git_policy_cli::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaves_a_subvolume_for_the_service::DELETING_PREFIX,
                    );
                });
        })
        .collect();
    assert_eq!(hidden.len(), 1, "the folder stands hidden: {hidden:?}");
    let folder: &Path = hidden[0].as_path();
    assert!(
        folder.join(STUCK).is_file(),
        "the refused entry stands: {folder:?}"
    );
    assert!(
        !folder.join("root-file.txt").exists(),
        "everything else went"
    );
    let first: Observed = run_wrapped(&fixture, &repo, &["status", "--short"]);
    let told: String = stderr_of(&first);
    let named: &str = folder.to_str().expect("a UTF-8 fixture path");
    assert!(
        told.contains(named),
        "the next command names the folder: {told}"
    );
    assert!(told.contains(STUCK), "and the entry that kept it: {told}");
    assert!(
        told.contains("Operation not permitted"),
        "and why it stands: {told}"
    );
    assert!(
        told.contains(format!("rm --recursive -- {named}").as_str()),
        "and the command that removes it: {told}"
    );
    let second: Observed = run_wrapped(&fixture, &repo, &["status", "--short"]);
    assert!(
        !stderr_of(&second).contains(named),
        "the next command says nothing about it: {}",
        stderr_of(&second)
    );
    assert!(
        folder.join(STUCK).is_file(),
        "the folder still stands for its owner"
    );
    remove(&fixture);
}

#[test]
fn a_removal_killed_before_anything_was_listed_ends_through_the_leftover_folders() {
    let (fixture, repo, linked) =
        a_worktree_with_read_only_folders("read-only-command-killed-early");
    let folder =
        git_policy_cli::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root(linked.as_path())
            .expect("the folder opens");
    let identity: String = git_policy_cli::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(&folder)
        .expect("its identity")
        .encode();
    // A descriptor on the folder is this process standing in it, which the finish would rightly wait for.
    drop(folder);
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
    ask_and_settle(&fixture, &repo);
    ask_and_settle(&fixture, &repo);
    assert_gone(&repo, &linked, "after the later commands");
    assert!(!records.join("linked").exists(), "and its record");
    remove(&fixture);
}

/// A forced removal of a worktree with an untracked draft in a read-only folder,
/// ended by a kill while the program deletes what Git left:
/// the folder stays,
/// with the list of what stood in it.
fn a_forced_removal_killed_while_it_finishes(
    label: &str,
    the_service_dies_there_too: bool,
) -> (Fixture, PathBuf, PathBuf) {
    let (fixture, repo, linked) = a_worktree_with_read_only_folders(label);
    // The service takes its environment when it starts, which the first command below causes.
    if the_service_dies_there_too {
        crate::support::give_service_environment(&fixture, DIES_AT_ENTRY, DRAFT);
    }
    std::fs::create_dir(linked.join("draft")).expect("an untracked folder");
    std::fs::write(linked.join("draft").join(DRAFT), b"mine\n").expect("an untracked draft");
    read_only(linked.as_path(), &["draft"]);
    let killed: Observed = observe_without_waiting_for_the_after_commit_work(
        crate::support::wrapped(&fixture)
            .current_dir(&repo)
            .env(DIES_AT_ENTRY, DRAFT)
            .args(["worktree", "remove", "--force", "../linked"]),
        b"",
    );
    assert_ne!(
        killed.code,
        Some(0),
        "the command was killed: {}",
        stderr_of(&killed)
    );
    assert!(
        !repo.join(".git/worktrees/linked").exists(),
        "Git ended the registration"
    );
    assert!(
        linked.join("draft").join(DRAFT).exists(),
        "the kill came before the draft"
    );
    return (fixture, repo, linked);
}

#[test]
fn a_file_written_after_the_kill_stays() {
    let (fixture, repo, linked) =
        a_forced_removal_killed_while_it_finishes("read-only-written-after", false);
    std::fs::write(linked.join("later.txt"), b"written after the kill\n").expect("a later file");
    let first: String = ask_and_settle(&fixture, &repo);
    let second: String = ask_and_settle(&fixture, &repo);
    assert!(linked.join("later.txt").exists(), "{first}{second}");
    assert!(
        format!("{first}{second}").contains("is newer than it"),
        "{first}{second}"
    );
    remove(&fixture);
}

#[test]
fn a_program_in_the_folder_keeps_it_until_it_leaves() {
    let (fixture, repo, linked) =
        a_forced_removal_killed_while_it_finishes("read-only-program-inside", false);
    let mut inside: std::process::Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        std::process::Command::new("sleep")
            .arg("120")
            // The removal died at the draft, so this folder stands; the others may be gone, in the order they were listed.
            .current_dir(linked.join("draft")),
    )
        .expect("a program standing in the folder");
    let first: String = ask_and_settle(&fixture, &repo);
    let second: String = ask_and_settle(&fixture, &repo);
    let stood: bool = linked.join("draft").join(DRAFT).exists();
    inside.kill().expect("the program ends");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_ceiling_a_control_gives_a_child_or_a_command::wait_within(inside, std::time::Duration::from_secs(10)).expect("and is collected");
    assert!(stood, "nothing is deleted below a program: {first}{second}");
    assert_eq!(
        format!("{first}{second}")
            .matches("its folder stays for")
            .count(),
        1,
        "told once: {first}{second}"
    );
    ask_and_settle(&fixture, &repo);
    assert_gone(&repo, &linked, "once the program left");
    remove(&fixture);
}

#[test]
fn the_next_command_leaves_the_deletion_to_the_commit_service() {
    let (fixture, repo, linked) =
        a_forced_removal_killed_while_it_finishes("read-only-handed-on", false);
    // A command that deleted anything itself would end at the draft.
    let next: Observed = observe_without_waiting_for_the_after_commit_work(
        crate::support::wrapped(&fixture)
            .current_dir(&repo)
            .env(DIES_AT_ENTRY, DRAFT)
            .args(["status", "--short"]),
        b"",
    );
    assert_eq!(next.code, Some(0), "{}", stderr_of(&next));
    settle_service_work(repo.as_path());
    assert_gone(&repo, &linked, "after the service's work");
    remove(&fixture);
}

#[test]
fn a_second_kill_in_the_late_finish_ends_well() {
    let (fixture, repo, linked) =
        a_forced_removal_killed_while_it_finishes("read-only-killed-twice", true);
    // The deletion of a large folder outlasts the step of the file system's clock, so the folders it changes get change
    // times later than the list's. This small one does not, so one folder is given the same change after a moment.
    std::thread::sleep(std::time::Duration::from_millis(50));
    std::fs::set_permissions(linked.join("draft"), std::fs::Permissions::from_mode(0o755))
        .expect("the write bit the deletion gives");
    let _queued: Observed = observe_without_waiting_for_the_after_commit_work(
        crate::support::wrapped(&fixture)
            .current_dir(&repo)
            .args(["status", "--short"]),
        b"",
    );
    wait_for_the_service_to_end_at_its_fault(&fixture, &repo);
    assert!(
        linked.join("draft").join(DRAFT).exists(),
        "the second kill came before the draft"
    );
    start_the_service_again(&fixture, &repo, DIES_AT_ENTRY);
    let said: String = ask_and_settle(&fixture, &repo);
    // The draft is in no tree of main: only the finish that knows what stood there may delete it.
    assert_gone(&repo, &linked, &said);
    remove(&fixture);
}

/// Wait until the service of the repository ends at the point a test armed.
fn wait_for_the_service_to_end_at_its_fault(
    fixture: &Fixture,
    repo: &Path,
) {
    let ended = crate::support_fixture_service::wait_for_the_service_to_end(
        fixture,
        repo,
        std::time::Duration::from_secs(60),
    );
    assert!(
        matches!(ended, crate::support_fixture_service::ServiceEnd::Ended(_)),
        "the service ended at the armed point; the services said: {}",
        crate::support_fixture_service_log::service_log(fixture.root.as_path())
    );
}

/// Disarm the point,
/// start the ended service again and give back what it had claimed,
/// as the end of its lease does.
fn start_the_service_again(
    fixture: &Fixture,
    repo: &Path,
    armed: &str,
) {
    fixture
        .service_environment
        .lock()
        .expect("the service environment")
        .retain(|(name, _value)| return name.as_os_str() != armed);
    let work: PathBuf = repo.join(".git/monochromatic-git-policy-cli/work");
    for claimed in std::fs::read_dir(work.join("claimed"))
        .expect("the claims")
        .flatten()
    {
        let name: String = claimed.file_name().to_string_lossy().into_owned();
        let id: &str = name.split('~').next().expect("an id");
        std::fs::rename(claimed.path(), work.join("pending").join(id)).expect("given back");
    }
    crate::support_fixture_service_start::restart_ended_services(fixture);
}

/// One command of the repository,
/// the service's work it asked for,
/// and what one more command says of it.
fn ask_and_settle(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    let asked: Observed = run_wrapped(fixture, repo, &["status", "--short"]);
    settle_service_work(repo);
    return stderr_of(&asked);
}

/// A stand-in for Git,
/// first on the service's `PATH`:
/// at `worktree remove` it deletes one tracked file,
/// and the `.git` file too where `and_the_pointer` says so,
/// marks that it is there,
/// and stays as long as the test does.
fn a_git_that_stops_inside_its_deletion(
    fixture: &Fixture,
    and_the_pointer: bool,
) -> (PathBuf, PathBuf) {
    let directory: PathBuf = fixture.root.join("shim");
    std::fs::create_dir(&directory).expect("shim directory");
    let mark: PathBuf = fixture.root.join("inside-the-deletion");
    let pointer: &str = if and_the_pointer {
        "/usr/bin/rm -- \"$last/.git\""
    } else {
        ":"
    };
    let script: String = String::from(
        "#!/bin/sh
printf '%s\\n' \"$*\" >> 'MARK.calls'
case \" $* \" in
  *\" worktree remove \"*)
    for last; do :; done
    /usr/bin/rm -- \"$last/landed.txt\"
    POINTER
    printf deleting > 'MARK'
    while LIVES; do /usr/bin/sleep 0.05; done
    exit 1
    ;;
esac
exec /usr/bin/git \"$@\"
",
    )
    .replace("POINTER", pointer)
    .replace("MARK", &mark.display().to_string())
    .replace(
        "LIVES",
        &monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_alive::while_test_lives(fixture.root.as_path()),
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        directory.join("git").as_path(),
        script.as_bytes(),
    );
    return (directory, mark);
}

/// Kill the repository's service and everything it started,
/// as a crash or a reboot does.
fn kill_the_service(
    fixture: &Fixture,
    repo: &Path,
) {
    let key: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("the Git directory");
    let service = fixture.service.lock().expect("the fixture's service lock");
    let mut children = service
        .as_ref()
        .expect("the fixture serves")
        .children
        .lock()
        .expect("the fixture's services");
    let child = children.get_mut(&key).expect("the repository's service");
    // The service first and without notice, so it settles nothing; then what it had started.
    child.kill().expect("the service is killed");
    crate::support_fixture_service::kill_with_everything_it_started(child);
}

/// The service is killed while its Git is deleting a landed worktree;
/// a new service goes on with the removal.
fn a_removal_killed_inside_git_goes_on(
    label: &str,
    and_the_pointer: bool,
) -> (Fixture, PathBuf, PathBuf, String) {
    let (fixture, repo, linked) = a_worktree_with_read_only_folders(label);
    let (shim, mark) = a_git_that_stops_inside_its_deletion(&fixture, and_the_pointer);
    // No folder of a real Git: the program takes a Git of the usual places before any other, wherever `PATH` lists it.
    let path: String = format!("{}:{}", shim.display(), fixture.root.join("bin").display());
    crate::support::give_service_environment(&fixture, "PATH", path.as_str());
    land(&fixture, &repo, &linked);
    let began: std::time::Instant = std::time::Instant::now();
    while !mark.exists() {
        if began.elapsed() > std::time::Duration::from_secs(20) {
            let work: PathBuf = repo.join(".git/monochromatic-git-policy-cli/work");
            let mut listing: String = format!("linked exists: {}; ", linked.exists());
            for state in ["pending", "claimed", "done", "failed"] {
                let names: Vec<String> = std::fs::read_dir(work.join(state))
                    .map(|found| {
                        return found
                            .flatten()
                            .map(|entry| {
                                return format!(
                                    "{} {:?}",
                                    entry.file_name().to_string_lossy(),
                                    std::fs::read_to_string(entry.path())
                                );
                            })
                            .collect();
                    })
                    .unwrap_or_default();
                listing.push_str(format!("{state}: {names:?}; ").as_str());
            }
            let calls: String =
                std::fs::read_to_string(fixture.root.join("inside-the-deletion.calls"))
                    .unwrap_or_default();
            panic!("the service's Git began to delete: {listing} CALLS: {calls}");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    kill_the_service(&fixture, &repo);
    assert!(
        repo.join(".git/worktrees/linked").exists(),
        "Git ended no registration"
    );
    start_the_service_again(&fixture, &repo, "PATH");
    let first: String = ask_and_settle(&fixture, &repo);
    let second: String = ask_and_settle(&fixture, &repo);
    let said: String = format!("{first}{second}");
    return (fixture, repo, linked, said);
}

#[test]
fn a_removal_the_service_was_killed_in_while_git_deleted_goes_on() {
    let (fixture, repo, linked, said) =
        a_removal_killed_inside_git_goes_on("read-only-killed-inside-git", false);
    assert!(!said.contains("a head with no branch"), "{said}");
    assert_gone(&repo, &linked, &said);
    remove(&fixture);
}

#[test]
fn a_removal_killed_after_git_deleted_the_pointer_goes_on() {
    let (fixture, repo, linked, said) =
        a_removal_killed_inside_git_goes_on("read-only-killed-pointer-gone", true);
    assert!(!said.contains("a head with no branch"), "{said}");
    assert_gone(&repo, &linked, &said);
    remove(&fixture);
}

/// The variable that stops the writing of a `.git` file between the making of the file and its bytes,
/// in a build made
/// for tests.
const POINTER_WRITE_STOPS: &str = "CLI_GIT_TEST_ONLY_POINTER_WRITE_STOPS";

/// A removal whose Git deleted the `.git` file is taken up by a service whose writing of that file stops as `how`
/// says;
/// a later service,
/// on which nothing is armed,
/// must still finish it.
fn a_pointer_write_that_stopped_is_made_again(
    label: &str,
    how: &str,
) {
    let (fixture, repo, linked) = a_worktree_with_read_only_folders(label);
    let (shim, mark) = a_git_that_stops_inside_its_deletion(&fixture, true);
    let path: String = format!("{}:{}", shim.display(), fixture.root.join("bin").display());
    crate::support::give_service_environment(&fixture, "PATH", path.as_str());
    land(&fixture, &repo, &linked);
    let began: std::time::Instant = std::time::Instant::now();
    while !mark.exists() {
        assert!(
            began.elapsed() < std::time::Duration::from_secs(20),
            "the service's Git began to delete"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    kill_the_service(&fixture, &repo);
    fixture
        .service_environment
        .lock()
        .expect("the service environment")
        .push((POINTER_WRITE_STOPS.into(), how.into()));
    start_the_service_again(&fixture, &repo, "PATH");
    if how == "dies" {
        let _asked: Observed = observe_without_waiting_for_the_after_commit_work(
            crate::support::wrapped(&fixture)
                .current_dir(&repo)
                .args(["status", "--short"]),
            b"",
        );
        wait_for_the_service_to_end_at_its_fault(&fixture, &repo);
    } else {
        let _asked: Observed = observe_without_waiting_for_the_after_commit_work(
            crate::support::wrapped(&fixture)
                .current_dir(&repo)
                .args(["status", "--short"]),
            b"",
        );
        // The record stays claimed for another try, so the sign that this try is over is what the service logged.
        let waited: std::time::Instant = std::time::Instant::now();
        while !crate::support_fixture_service_log::service_log(fixture.root.as_path())
            .contains("so the removal cannot go on yet")
        {
            assert!(
                waited.elapsed() < std::time::Duration::from_secs(20),
                "{}",
                crate::support_fixture_service_log::service_log(fixture.root.as_path())
            );
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        kill_the_service(&fixture, &repo);
    }
    assert!(
        !linked.join(".git").exists(),
        "a write that stopped leaves nothing at the name"
    );
    let beside: PathBuf = linked.join(".git.monochromatic-git-policy-cli-being-written");
    assert_eq!(
        beside.exists(),
        how == "dies",
        "only a kill leaves the file beside the name"
    );
    start_the_service_again(&fixture, &repo, POINTER_WRITE_STOPS);
    let first: String = ask_and_settle(&fixture, &repo);
    let second: String = ask_and_settle(&fixture, &repo);
    assert_gone(&repo, &linked, format!("{first}{second}").as_str());
    remove(&fixture);
}

#[test]
fn a_service_killed_while_it_writes_the_pointer_again_leaves_none_and_a_later_one_goes_on() {
    a_pointer_write_that_stopped_is_made_again("read-only-pointer-write-dies", "dies");
}

#[test]
fn a_full_disk_while_the_pointer_is_written_again_leaves_none_and_a_later_try_goes_on() {
    a_pointer_write_that_stopped_is_made_again("read-only-pointer-write-full", "full-disk");
}
