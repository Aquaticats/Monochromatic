//! What:
//!  What the built wrapper and its commit service do with a ZFS clone's kept trash:
//!  a later command writes no record for it,
//!  wakes no service for it,
//!  and leaves its copied Git administration and set-aside entries standing until the worktree goes.
//! Why:
//!  A ZFS clone's copied Git administration shares blocks with its source snapshot,
//!  so the service walking that trash frees nothing and holds open directories that stop a removal right after
//!  the add;
//!  this control plants the trash an add leaves and runs the real executable and its service over it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! plantKeptTrash(worktree); const seen = runWrapped(worktree, ['status']); settleServiceWork(repo);
//! expect(seen.stderr).toBe(''); expect(copiedAdmin).toBe(dir); expect(noTrashRecord).toBe(true);
//! ```

use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
use crate::support_fixture_service_start::start_fixture_service;
use crate::support_observation_waiting_for_the_after_commit_work::settle_service_work;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_wrapped,
    stderr_without_wait_notices,
};
use git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use git_policy_cli::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_own_manifest;
use git_policy_cli::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::{
    ObjectId,
    identity_of,
};
use git_policy_cli::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::MANIFEST_FILE_NAME;
use git_policy_cli::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT;
use git_policy_cli::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::{
    TrashManifest,
    entry_name,
};
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The identity of one directory the fixture planted.
/// Why:
///  The trash manifest records the identity of its own directory and of each entry,
///  so the planted manifest has to be the real objects' identities to be read as the wrapper's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identityOfDirectory = (path: string) => statIdentity(path);
/// ```
fn directory_identity(path: &Path) -> ObjectId {
    // What: an open descriptor on the directory whose identity is asked for.
    // Why: the identity is read through the handle, as every removal compares it.
    let held: std::fs::File =
        std::fs::File::open(path).expect("the planted directory opens for its identity");
    // What: the device, inode and birth time the descriptor holds.
    // Why: the manifest compares exactly this identity before it removes an entry.
    return identity_of(&held).expect("the planted directory can be identified");
}

/// What:
///  Whether any trash work item stands in one state directory of the repository.
/// Why:
///  A record of a kept trash is what would make the service walk it,
///  and its id begins with the work kind's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hasTrashRecord = (folder: string) => exists(folder) && readdir(folder).some((n) => n.startsWith('trash-'));
/// ```
fn has_trash_record(folder: &Path) -> bool {
    return std::fs::read_dir(folder)
        .map(|listing| {
            return listing.flatten().any(|entry| {
                return entry.file_name().to_string_lossy().starts_with("trash-");
            });
        })
        .unwrap_or(false);
}

/// What:
///  A kept trash whose manifest marks its trailing entry as a writer's file,
///  with one earlier leave-out entry that is not a writer's.
/// Why:
///  The manifest's writer count is what tells the writer's entry from the add's old leave-out,
///  and the planted trash must keep the real shapes both readers check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { trash, writer } = plantKeptTrashWithAWrittenEntry(worktree); // writer = trash/d1
/// ```
fn plant_a_kept_trash_with_a_written_entry(worktree: &Path) -> (PathBuf, PathBuf) {
    let name: String = "cd".repeat(20);
    let trash: PathBuf = worktree.join(TRASH_PARENT).join(name.as_str());
    let leave_out: PathBuf = trash.join(entry_name(0));
    std::fs::create_dir_all(leave_out.join("payload").as_path()).expect("the leave-out entry");
    std::fs::write(leave_out.join("payload/taken"), b"set aside\n").expect("the leave-out file");
    let writer: PathBuf = trash.join(entry_name(1));
    std::fs::write(writer.as_path(), b"a writer's line\n").expect("the writer's file");
    let manifest_text: String = format!(
        "k{};{};{};w1",
        directory_identity(trash.as_path()).encode(),
        directory_identity(leave_out.as_path()).encode(),
        directory_identity(writer.as_path()).encode(),
    );
    std::fs::write(
        trash.join(MANIFEST_FILE_NAME).as_path(),
        manifest_text.as_bytes(),
    )
    .expect("the trash's manifest");
    return (trash, writer);
}

/// What:
///  A typed unforced `git worktree remove` refuses a kept trash holding a writer's file,
///  naming the entry and real Git's forced command,
///  and the forced removal deletes the worktree with the trash.
/// Why:
///  The trash folder is ignored,
///  so real Git would delete the only copy of the writer's file without a word;
///  the refusal must match the untracked-file refusal and the force must still go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refused = runWrapped(fixture, repo, ['worktree', 'remove', '../topic']);
/// expect(refused.code).toBe(1); expect(refused.stderr).toContain(entryName);
/// ```
#[test]
fn a_typed_worktree_remove_refuses_a_kept_trash_writer_file_until_forced() {
    let fixture: Fixture = fixture("worktree-kept-trash-typed-remove");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join(".gitignore").as_path(), b".claude/\n").expect("the ignore rules");
    git(&fixture, repo.as_path(), &["add", "--", ".gitignore"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=ignored trash"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "--detach", "../topic"],
    );
    let worktree: PathBuf = fixture.root.join("topic");
    let (trash, writer): (PathBuf, PathBuf) =
        plant_a_kept_trash_with_a_written_entry(worktree.as_path());
    let observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "remove", "../topic"],
    );
    let said: String = stderr_without_wait_notices(&observed);
    assert_eq!(
        observed.code,
        Some(1),
        "the unforced removal refuses: {said}"
    );
    let shown: String = format!(
        "{TRASH_PARENT}/{}/{}",
        trash.file_name().expect("the trash name").to_string_lossy(),
        entry_name(1)
    );
    assert!(
        said.contains(shown.as_str()),
        "the refusal names the writer's entry {shown}: {said}"
    );
    assert!(
        said.contains("--force"),
        "the refusal names real Git's forced command: {said}"
    );
    assert!(
        writer.is_file(),
        "the writer's file is still there after the refusal"
    );
    assert!(
        worktree.exists(),
        "the worktree is still there after the refusal"
    );
    let forced = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "remove", "--force", "../topic"],
    );
    assert_eq!(
        forced.code,
        Some(0),
        "the forced removal goes: {}",
        stderr_without_wait_notices(&forced)
    );
    assert!(
        !worktree.exists(),
        "the forced removal deletes the worktree with the trash"
    );
    remove(&fixture);
}

/// What:
///  Once the person took the writer's file out of the kept trash,
///  a typed unforced `git worktree remove` removes the worktree as before,
///  though its leave-out entry stays in the trash.
/// Why:
///  The leave-out is the add's own old trash,
///  and keeping the worktree for it would make every landed worktree stay forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rmSync(writer); const gone = runWrapped(fixture, repo, ['worktree', 'remove', '../topic']);
/// expect(gone.code).toBe(0); expect(existsSync(worktree)).toBe(false);
/// ```
#[test]
fn a_typed_worktree_remove_goes_after_the_person_took_the_writer_file_away() {
    let fixture: Fixture = fixture("worktree-kept-trash-taken-away");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join(".gitignore").as_path(), b".claude/\n").expect("the ignore rules");
    git(&fixture, repo.as_path(), &["add", "--", ".gitignore"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=ignored trash"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "--detach", "../topic"],
    );
    let worktree: PathBuf = fixture.root.join("topic");
    let (_trash, writer): (PathBuf, PathBuf) =
        plant_a_kept_trash_with_a_written_entry(worktree.as_path());
    std::fs::remove_file(writer.as_path()).expect("the person took the writer's file away");
    let observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "remove", "../topic"],
    );
    assert_eq!(
        observed.code,
        Some(0),
        "the unforced removal goes: {}",
        stderr_without_wait_notices(&observed)
    );
    assert!(
        !worktree.exists(),
        "the worktree goes once the writer's file is taken away"
    );
    remove(&fixture);
}

/// What:
///  A ZFS clone's kept trash is left by a command and by the commit service it wakes:
///  no record names it,
///  no notice names it,
///  and its copied Git administration stays with its manifest and set-aside entry.
/// Why:
///  The defect was the service walking that trash and deleting its copied Git administration,
///  which frees nothing because those blocks belong to the source snapshot;
///  this control fails before the fix by finding a trash record and a deleted copy.
#[test]
fn the_service_leaves_a_zfs_clones_kept_trash_alone() {
    // What: the disposable fixture root and its repository.
    // Why: the built wrapper and service must run only over the test's own files.
    let fixture: Fixture = fixture("worktree-kept-trash");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    // What: a linked worktree of the repository, whose `.git` file names its own administrative directory.
    // Why: the command scans the worktree it runs in for trash its records do not account for.
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "--detach", "../topic"],
    );
    let worktree: PathBuf = fixture.root.join("topic");
    // What: the trash directory's forty hexadecimal digit name.
    // Why: only a name of that shape is read as a trash the wrapper made.
    let name: String = "ab".repeat(20);
    let trash: PathBuf = worktree.join(TRASH_PARENT).join(name.as_str());
    // What: one set-aside directory the clone's leave-out moved into the trash.
    // Why: a kept trash keeps this entry until the worktree is removed.
    let set_aside: PathBuf = trash.join(entry_name(0));
    std::fs::create_dir_all(set_aside.join("payload")).expect("the set-aside directory");
    std::fs::write(set_aside.join("payload/token"), b"set aside\n").expect("the set-aside file");
    // What: the copied Git administration the clone's exchange moved into the trash.
    // Why: its blocks are shared with the source snapshot, so the service must not walk it.
    let copied: PathBuf = trash.join(entry_name(1));
    std::fs::create_dir_all(copied.join("worktrees")).expect("the copied administration");
    std::fs::write(copied.join("HEAD"), b"ref: refs/heads/main\n").expect("the copied HEAD");
    // What: the manifest text of a kept trash with that set-aside entry and copied administration.
    // Why: the command proves a trash by the identity its own manifest records before acting on it.
    let manifest_text: String = format!(
        "k{};{};g{}",
        directory_identity(trash.as_path()).encode(),
        directory_identity(set_aside.as_path()).encode(),
        directory_identity(copied.as_path()).encode(),
    );
    let manifest: TrashManifest = TrashManifest::decode(name.as_str(), manifest_text.as_str())
        .expect("the planted manifest is a kept trash's");
    worktree_trash_own_manifest::write(worktree.as_path(), &manifest)
        .expect("the trash carries its own manifest");
    // What: the fixture's resident commit service, serving the repository's common Git directory.
    // Why: a wake the command sends for a record reaches a real service that would walk the trash before the fix.
    let service = start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    *fixture.service.lock().expect("the fixture's service lock") = Some(service);
    // What: a wrapped Git command run inside the worktree that holds the kept trash.
    // Why: every command scans the worktree for an unaccounted trash and wakes the service for what it records.
    let observed = run_wrapped(&fixture, worktree.as_path(), &["status"]);
    assert_eq!(
        observed.code,
        Some(0),
        "the wrapped status succeeds: {}",
        stderr_without_wait_notices(&observed)
    );
    // What: wait until the service has settled every record it was woken for.
    // Why: the service runs after the command returns, so a control must let its own work finish before judging it.
    settle_service_work(repo.as_path());
    let said: String = stderr_without_wait_notices(&observed);
    assert!(
        !said.contains(TRASH_PARENT),
        "the command says nothing about the kept trash: {said}"
    );
    let work: PathBuf = work_directory(repo.join(".git").as_path());
    for state in ["pending", "recovering", "claimed", "done", "failed"] {
        assert!(
            !has_trash_record(state_directory(work.as_path(), state).as_path()),
            "no trash record stands in {state}"
        );
    }
    assert!(
        copied.join("HEAD").is_file(),
        "the service leaves the copied Git administration standing"
    );
    assert!(
        set_aside.join("payload/token").is_file(),
        "the service leaves the set-aside directory standing"
    );
    assert!(
        trash.join(MANIFEST_FILE_NAME).is_file(),
        "the service leaves the trash's manifest standing"
    );
    remove(&fixture);
}
