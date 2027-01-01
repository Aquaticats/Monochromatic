//! Controls of the wrapper command's half of the leftover folder rule:
//!  a failed removal record leaves durable proof and queues a background lookup without comparing,
//!  a command with no proof opens no queue record however many settled records stand,
//!  a kept folder is looked at again only when main moved or its blocker changed,
//!  and a folder no record proves is never queued or removed.

use super::*;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::worktree_removal_item;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_a_folder_a_failed_removal_left::the_folders_a_failed_removal_left;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_folder::LEFTOVER_FOLDER_CHECKED;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_proofs::{
    LeftoverBlocker,
    LeftoverProof,
    leftover_identity,
    leftover_identity_of,
    proof_path,
    read_proofs,
    stamp_of_relative,
    write_proof,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_records::leftover_work_item;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_requeue::requeue_leftovers_for_a_command;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::take_reads;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    DONE,
    FAILED,
    PENDING,
    state_directory,
};
use std::path::PathBuf;

/// What:
///  A repository on main with a `.gitignore` and a leftover folder whose files are all removable.
/// Why:
///  The command half's controls need a real repository to prove provenance is written there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRepositoryAndLeftover(name: string): { common: PathBuf; folder: PathBuf }
/// ```
fn a_repository_and_leftover(name: &str) -> (PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join(".gitignore"), b"*.log\n").expect("main's ignore rules");
    std::fs::write(repo.join("tracked.txt"), b"main\n").expect("a tracked file");
    git(repo.as_path(), &["add", ".gitignore", "tracked.txt"]);
    git(
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=init",
            "--",
            ".gitignore",
            "tracked.txt",
        ],
    );
    let folder: PathBuf = root.join("leftover");
    std::fs::create_dir_all(folder.as_path()).expect("the leftover folder");
    std::fs::write(folder.join("one.log"), b"a log\n").expect("an ignored file");
    std::fs::write(folder.join("tracked.txt"), b"main\n").expect("a file equal to main");
    return (repo.join(".git"), folder);
}

/// What:
///  The current commit of main in the fixture's repository.
/// Why:
///  A proof records the commit the last look compared with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const main = gitText(repo, ['rev-parse', 'refs/heads/main']);
/// ```
fn main_commit_of(common: &Path) -> String {
    return monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text(
        common.parent().expect("the main checkout"),
        &["rev-parse", "refs/heads/main"],
    );
}

/// What:
///  Write the proof of a kept folder whose blocker is `own.txt`.
/// Why:
///  A control seeds the proof the last look would have left for one kept folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeProof(common, { target: folder, identity, main, blocker: { relative: Buffer.from('own.txt'), stamp } });
/// ```
fn proof_kept_by_own_file(
    common: &Path,
    folder: &Path,
) -> LeftoverProof {
    let target: String = folder.display().to_string();
    let identity: String = leftover_identity(folder).expect("the leftover identity");
    let stamp: String = stamp_of_relative(folder, b"own.txt").expect("the blocker stamp");
    let proof: LeftoverProof = LeftoverProof {
        target,
        identity,
        main: Some(main_commit_of(common)),
        blocker: Some(LeftoverBlocker {
            relative: b"own.txt".to_vec(),
            stamp,
        }),
    };
    write_proof(common, &proof).expect("the proof record");
    return proof;
}

/// What:
///  The failed removal record of one folder in the fixture's failed state.
/// Why:
///  The conversion reads the same record a real failed removal wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failedRemovalRecord(common: string, folder: string): PathBuf
/// ```
fn failed_removal_record(
    common: &Path,
    folder: &Path,
) -> PathBuf {
    let registration: PathBuf = common.join("worktrees").join("a-registration-that-went");
    let item: WorkItem = worktree_removal_item(common, folder, registration.as_path());
    let failed: PathBuf = state_directory(work_directory(common).as_path(), FAILED);
    std::fs::create_dir_all(failed.as_path()).expect("the failed state folder");
    let record: PathBuf = failed.join(item.id());
    write_private_file_unsynced(record.as_path(), item.encode().as_bytes())
        .expect("the failed removal record");
    return record;
}

/// What:
///  Write `count` settled records of another kind into `done` and `failed`.
/// Why:
///  A command with no leftover proof must open none of them however many stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settledPushRecords(common: string, count: number): void
/// ```
fn settled_push_records(
    common: &Path,
    start: usize,
    count: usize,
) {
    let work: PathBuf = work_directory(common);
    let template: WorkItem = WorkItem {
        kind: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Push,
        repository: common.to_path_buf(),
        git_dir: common.to_path_buf(),
        branch_ref: String::from("refs/heads/topic"),
        oid: String::from("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
        parent: String::from("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
        created: String::from("2026-12-15T00:00:00.000Z"),
        tries: 0,
        transport: false,
    };
    for state in [DONE, FAILED] {
        let directory: PathBuf = state_directory(work.as_path(), state);
        std::fs::create_dir_all(directory.as_path()).expect("the settled state folder");
        for index in start..start + count {
            let path: PathBuf = directory.join(format!("push-record-of-another-kind-{index:04}"));
            write_private_file_unsynced(path.as_path(), template.encode().as_bytes())
                .expect("a settled record of another kind");
        }
    }
}

/// What:
///  The wrapper command reads a failed removal record,
///  writes the proof,
///  queues the leftover lookup,
///  says the old sentence once,
///  and leaves the folder for the service.
/// Why:
///  The person's command must not wait for the comparison,
///  and a kill after it leaves the folder reachable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = theFoldersAFailedRemovalLeft(common, () => true); expect(answer.queued).toBe(true);
/// ```
#[test]
fn a_failed_removal_record_queues_the_lookup_without_comparing() {
    let (common, folder): (PathBuf, PathBuf) = a_repository_and_leftover("leftover-command-queues");
    let record: PathBuf = failed_removal_record(common.as_path(), folder.as_path());
    let mut said: Vec<String> = Vec::new();
    let answer = the_folders_a_failed_removal_left(common.as_path(), &mut |line: &str| {
        said.push(line.to_owned());
        return true;
    });
    assert_eq!(
        answer.taken, 1,
        "the failed record is taken with its sentence"
    );
    assert_eq!(said.len(), 1, "the old sentence is said once: {said:?}");
    assert!(answer.queued, "the command queues the background lookup");
    assert!(
        !record.exists(),
        "the failed record goes once the proof holds the folder"
    );
    let target: String = folder.display().to_string();
    assert!(
        proof_path(common.as_path(), target.as_str()).is_file(),
        "the small proof folder holds the folder's proof"
    );
    let item: WorkItem =
        leftover_work_item(common.as_path(), target.as_str()).expect("the provenance item");
    let pending: PathBuf =
        state_directory(work_directory(common.as_path()).as_path(), PENDING).join(item.id());
    assert!(
        pending.is_file(),
        "the lookup is queued for the service at {}",
        pending.display()
    );
    assert!(
        folder.is_dir(),
        "the command made no comparison and removed nothing"
    );
    assert!(
        folder.join("tracked.txt").is_file(),
        "the folder is untouched"
    );
    let _ = LEFTOVER_FOLDER_CHECKED;
}

/// What:
///  A command with no leftover proof opens no record of a long settled queue.
/// Why:
///  The command's cost must not grow with the number of records in the queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const small = opens(...); settledPushRecords(common, 1200); const large = opens(...); expect(large).toEqual(small);
/// ```
#[test]
fn a_command_with_no_leftover_proof_opens_no_queue_record() {
    let (common, _folder): (PathBuf, PathBuf) =
        a_repository_and_leftover("leftover-command-queue-size");
    settled_push_records(common.as_path(), 0, 5);
    let _ignored: Vec<PathBuf> = take_reads();
    assert!(
        !requeue_leftovers_for_a_command(&git_context(), common.as_path()),
        "no proof queues nothing"
    );
    let small: Vec<PathBuf> = take_reads();
    assert!(
        small.is_empty(),
        "with a few settled records the command opened {} record files: {small:?}",
        small.len()
    );
    settled_push_records(common.as_path(), 5, 1_200);
    let _discarded_small: Vec<PathBuf> = take_reads();
    assert!(
        !requeue_leftovers_for_a_command(&git_context(), common.as_path()),
        "no proof still queues nothing with thousands of records"
    );
    let large: Vec<PathBuf> = take_reads();
    assert!(
        large.is_empty(),
        "with thousands of settled records the command opened {} record files: {large:?}",
        large.len()
    );
}

/// What:
///  A kept folder is not queued again after a command that changed nothing,
///  and is queued after main moved or its blocker changed.
/// Why:
///  A look can answer differently only when main moved or the entry that kept the folder changed or went.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// proofKeptByOwnFile(common, folder); expect(requeue(...)).toBe(false); commitOnMain(); expect(requeue(...)).toBe(true);
/// ```
#[test]
fn a_kept_leftover_is_queued_again_only_when_main_or_its_blocker_moved() {
    let (common, folder): (PathBuf, PathBuf) =
        a_repository_and_leftover("leftover-command-requeue-when-moved");
    std::fs::write(folder.join("own.txt"), b"mine\n").expect("the blocker file");
    proof_kept_by_own_file(common.as_path(), folder.as_path());
    let item: WorkItem =
        leftover_work_item(common.as_path(), folder.display().to_string().as_str())
            .expect("the provenance item");
    let work: PathBuf = work_directory(common.as_path());
    let pending: PathBuf = state_directory(work.as_path(), PENDING).join(item.id());
    let _ignored: Vec<PathBuf> = take_reads();
    assert!(
        !requeue_leftovers_for_a_command(&git_context(), common.as_path()),
        "an unchanged main and an unchanged blocker queue no second look"
    );
    assert!(
        !pending.exists(),
        "no lookup is queued when nothing changed"
    );
    let repo: PathBuf = common.parent().expect("the main checkout").to_path_buf();
    std::fs::write(repo.join("moved-on-main.txt"), b"new main\n").expect("a new file on main");
    git(repo.as_path(), &["add", "moved-on-main.txt"]);
    git(
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=main moved",
            "--",
            "moved-on-main.txt",
        ],
    );
    assert!(
        requeue_leftovers_for_a_command(&git_context(), common.as_path()),
        "main moved, so the kept folder is looked at again"
    );
    assert!(pending.is_file(), "the new lookup waits in pending");

    // A blocker that changed queues another look even while main stays where it is.
    let _removed: Result<(), std::io::Error> = std::fs::remove_file(pending.as_path());
    let done: PathBuf = state_directory(work.as_path(), DONE).join(item.id());
    std::fs::create_dir_all(done.parent().expect("the done state folder"))
        .expect("the done state folder");
    write_private_file_unsynced(done.as_path(), item.encode().as_bytes())
        .expect("a settled record");
    let proof: LeftoverProof = proof_kept_by_own_file(common.as_path(), folder.as_path());
    let blocker: &LeftoverBlocker = proof.blocker.as_ref().expect("the blocker");
    assert_eq!(blocker.relative, b"own.txt");
    std::fs::write(folder.join("own.txt"), b"changed mine\n").expect("the blocker changes");
    assert!(
        requeue_leftovers_for_a_command(&git_context(), common.as_path()),
        "a blocker that changed queues another look"
    );
    assert!(pending.is_file(), "the blocker's lookup waits in pending");
}

/// What:
///  A proof written by an older wrapper without a birth time keeps its old meaning.
/// Why:
///  Its digest named the folder by device and inode,
///  so the folder is still recognised as that leftover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// proofKeptByOwnFile(common, folder); writeProof(common, { ...proof, identity: identityOf(folder, device, inode) }); expect(requeue(...)).toBe(false); expect(readProofs(common)).toHaveLength(1);
/// ```
#[test]
fn a_proof_written_without_a_birth_time_keeps_its_old_meaning() {
    use std::os::unix::fs::MetadataExt as _;
    let (common, folder): (PathBuf, PathBuf) =
        a_repository_and_leftover("leftover-command-old-proof");
    std::fs::write(folder.join("own.txt"), b"mine\n").expect("the blocker file");
    let proof: LeftoverProof = proof_kept_by_own_file(common.as_path(), folder.as_path());
    let found: std::fs::Metadata = std::fs::symlink_metadata(folder.as_path()).expect("the folder");
    let legacy: String = leftover_identity_of(folder.as_path(), found.dev(), found.ino(), None);
    write_proof(
        common.as_path(),
        &LeftoverProof {
            identity: legacy,
            ..proof
        },
    )
    .expect("the old proof record");
    let _ignored: Vec<PathBuf> = take_reads();
    assert!(
        !requeue_leftovers_for_a_command(&git_context(), common.as_path()),
        "the folder an old proof names is still that leftover"
    );
    assert_eq!(
        read_proofs(common.as_path()).len(),
        1,
        "the old proof is kept"
    );
}

/// What:
///  A proof whose folder is gone is dropped without queueing.
/// Why:
///  A finished removal is not compared again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// proofKeptByOwnFile(common, folder); rmSync(folder); expect(requeue(...)).toBe(false); expect(readProofs(common)).toEqual([]);
/// ```
#[test]
fn a_proof_whose_folder_is_gone_is_dropped() {
    let (common, folder): (PathBuf, PathBuf) =
        a_repository_and_leftover("leftover-command-gone-folder");
    std::fs::write(folder.join("own.txt"), b"mine\n").expect("the blocker file");
    proof_kept_by_own_file(common.as_path(), folder.as_path());
    std::fs::remove_dir_all(folder.as_path()).expect("the folder goes");
    let _ignored: Vec<PathBuf> = take_reads();
    assert!(
        !requeue_leftovers_for_a_command(&git_context(), common.as_path()),
        "a folder that is gone is not queued again"
    );
    assert!(
        read_proofs(common.as_path()).is_empty(),
        "the proof of a gone folder is dropped"
    );
}

/// What:
///  A person's folder beside the worktrees,
///  which no proof names,
///  is never queued or removed.
/// Why:
///  A folder no record proves is not a leftover,
///  whatever its name or place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(requeueLeftoversForACommand(context, common)).toBe(false); expect(existsSync(personFolder)).toBe(true);
/// ```
#[test]
fn a_folder_no_record_proves_is_never_queued() {
    let (common, _leftover): (PathBuf, PathBuf) =
        a_repository_and_leftover("leftover-command-person-folder");
    let person: PathBuf = common
        .parent()
        .expect("the repository's folder")
        .join(".claude/worktrees/person-made");
    std::fs::create_dir_all(person.as_path()).expect("a person's folder");
    std::fs::write(person.join("notes.txt"), b"mine\n").expect("a person's file");
    assert!(
        !requeue_leftovers_for_a_command(&git_context(), common.as_path()),
        "no proof queues anything for a person's folder"
    );
    assert_eq!(
        std::fs::read(person.join("notes.txt")).expect("the person's file"),
        b"mine\n",
        "the person's folder is untouched"
    );
}
