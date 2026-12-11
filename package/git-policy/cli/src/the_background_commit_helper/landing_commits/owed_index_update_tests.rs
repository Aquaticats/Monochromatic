//! What:
//!  Controls for the settlement of a delivered owed index record whose named index file is gone:
//!  which records are settled,
//!  which are left where they are,
//!  and which worktree's configuration decides.
//! Why:
//!  Settling a record forgets which index entries its landing left,
//!  so the rule is narrow:
//!  only a record whose index file is not there,
//!  whose branch holds the commit the landing made,
//!  and whose repository does not ask for the record to be kept.
//!  Every other state still has an index update a command may pay,
//!  or a branch nothing here may speak for,
//!  and a control names each one by what it leaves behind.
//!  A drive that is not mounted answers the same way as a directory that was deleted,
//!  so one control holds a place that may return to the proof the service's sweep uses.

use super::*;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::finding_and_reading_the_settings_file::settings_file_of;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::Path;
use std::path::PathBuf;

/// The branch every record here names.
const THE_BRANCH: &str = "refs/heads/main";

/// The batch number every record here is filed under.
const BATCH: u64 = 7;

/// The file the record's landing changed.
const THE_LANDED_FILE: &str = "landed.txt";

/// The subject of the commit another branch holds and `main` does not.
const THE_SUBJECT_OF_THE_OTHER_BRANCH: &str = "a commit main does not hold";

/// One control's own repository,
/// with one commit on `main`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = { root, repository, gitDir, head };
/// ```
struct World {
    /// This control's fixture directory.
    root: PathBuf,
    /// The worktree whose records are settled.
    repository: PathBuf,
    /// That worktree's own Git directory,
    /// which holds the records.
    git_dir: PathBuf,
    /// The commit `main` names,
    /// which every delivered record here landed.
    head: String,
}

impl Drop for World {
    fn drop(&mut self) {
        remove(self.root.as_path());
    }
}

/// The repository,
/// its Git directory and its one commit,
/// for one control.
fn world(name: &str) -> World {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "repo");
    let git_dir: PathBuf = repo.join(".git");
    let head: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    return World {
        root,
        repository: repo,
        git_dir,
        head,
    };
}

/// The context a settlement asks Git in,
/// naming the repository of the control's own world.
fn context_of(world: &World) -> GitContext {
    let mut context: GitContext = git_context();
    context.common_dir = Some(world.git_dir.clone());
    return context;
}

/// A record of the index update a landing in `earlier` owes,
/// filed under that place's own Git directory.
fn record_of(
    earlier: &Path,
    landed: &str,
) -> Owed {
    return Owed {
        seq: BATCH,
        repository: earlier.to_path_buf(),
        git_dir: earlier.join(".git"),
        index: earlier.join(".git").join("index"),
        reference: String::from(THE_BRANCH),
        // The record's own landing stood between a branch value and the commit it made; the settlement reads the commit.
        old: String::from("the value the branch held before the landing"),
        new: String::from(landed),
        paths: vec![THE_LANDED_FILE.as_bytes().to_vec()],
        derived: false,
    };
}

/// What:
///  A record the checkout left where it stood,
///  carried into the Git directory a checkout that moved keeps now.
/// Why:
///  This is the state issue 6657 names:
///  the record stands in the Git directory of the place the checkout is at now,
///  and every path it holds names the place it stood before,
///  which no longer exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = write(recordOf(earlier, landed)); renameInto(directoryOf(standingGitDir), path);
/// ```
fn record_carried_into(
    standing_git_dir: &Path,
    owed: &Owed,
) -> PathBuf {
    let written: PathBuf = write(owed).expect("the record is written where the landing writes one");
    std::fs::create_dir_all(directory_of(standing_git_dir))
        .expect("the owed folder of the new place");
    let path: PathBuf =
        directory_of(standing_git_dir).join(written.file_name().expect("the record's own name"));
    std::fs::rename(written.as_path(), path.as_path())
        .expect("the checkout moved with its records");
    // The place the record names is the one the checkout left, so nothing of it stands any more. A control that needs
    //  something to stand there again makes it after this.
    let _gone: std::io::Result<()> = std::fs::remove_dir_all(owed.repository.as_path());
    return path;
}

/// The settled name one batch's record takes,
/// which no settlement may leave behind.
fn settled_name(world: &World) -> PathBuf {
    return settled_path_of(world.git_dir.as_path(), BATCH);
}

/// A commit `main` does not hold,
/// on a branch of its own.
fn a_commit_the_branch_does_not_hold(world: &World) -> String {
    git(
        world.repository.as_path(),
        &["checkout", "--quiet", "-b", "other"],
    );
    std::fs::write(
        world.repository.join(THE_LANDED_FILE),
        b"the other branch\n",
    )
    .expect("the file the other branch changes");
    git(world.repository.as_path(), &["add", "--", THE_LANDED_FILE]);
    git(
        world.repository.as_path(),
        &[
            "commit",
            "--quiet",
            "--message",
            THE_SUBJECT_OF_THE_OTHER_BRANCH,
        ],
    );
    let landed: String = git_text(world.repository.as_path(), &["rev-parse", "HEAD"]);
    git(world.repository.as_path(), &["checkout", "--quiet", "main"]);
    return landed;
}

/// What:
///  A record whose checkout moved stands for ever,
///  and the service settles one whose named index file is gone and whose landing the branch holds.
/// Why:
///  Nothing can install the index update any more,
///  and the entries the record names are the branch's own,
///  so no obligation is left to keep it for,
///  while `git monochromatic-git-policy-cli doctor` would name it after every landing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settled = settleDeliveredOrphanedRecords(git, gitDir); expect(settled).toEqual([{ seq: BATCH }]); expect(recordPath).not.toBeExisting();
/// ```
#[test]
fn a_delivered_record_whose_index_file_is_gone_is_settled() {
    let world: World = world("owed-delivered-settled");
    let earlier: PathBuf = world.root.join("a-checkout-that-moved");
    let owed: Owed = record_of(earlier.as_path(), world.head.as_str());
    let path: PathBuf = record_carried_into(world.git_dir.as_path(), &owed);
    let settled: Vec<DeliveredRecord> =
        settle_delivered_orphaned_records(&context_of(&world), world.git_dir.as_path());
    assert_eq!(
        settled,
        vec![DeliveredRecord {
            repository: world.repository.clone(),
            seq: BATCH,
            reference: String::from(THE_BRANCH),
            landed: world.head.clone(),
            index: owed.index.clone(),
            record: path.clone(),
        }],
        "the settlement answers what it settled, with everything a line about it names"
    );
    assert!(
        !path.exists(),
        "the record's owed name is gone: {}",
        path.display()
    );
    assert!(
        !settled_name(&world).exists(),
        "the settlement leaves no settled name behind"
    );
}

/// What:
///  A record whose named index file still stands is left where it is.
/// Why:
///  A command working in that index is the one that installs the update and settles the record,
///  and this worktree's service does not speak for an index it never wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settled = settleDeliveredOrphanedRecords(git, gitDir); expect(settled).toEqual([]); expect(recordPath).toBeExisting();
/// ```
#[test]
fn a_record_whose_index_file_stands_is_left() {
    let world: World = world("owed-delivered-index-stands");
    let elsewhere: PathBuf = world.root.join("another-index-holder");
    let owed: Owed = record_of(elsewhere.as_path(), world.head.as_str());
    let path: PathBuf = record_carried_into(world.git_dir.as_path(), &owed);
    std::fs::create_dir_all(owed.index.parent().expect("the index stands in a folder"))
        .expect("the place the index stands in");
    std::fs::write(owed.index.as_path(), b"an index a command wrote")
        .expect("the index file the record names");
    let settled: Vec<DeliveredRecord> =
        settle_delivered_orphaned_records(&context_of(&world), world.git_dir.as_path());
    assert!(
        settled.is_empty(),
        "a record whose index file stands is not settled: {settled:?}"
    );
    assert!(path.exists(), "the record is left where it is");
}

/// What:
///  A record whose landing `main` does not hold is left where it is.
/// Why:
///  The index update it owes was never made,
///  and the branch does not hold the commit the record names,
///  so settling it would forget an obligation the person still has to pay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settled = settleDeliveredOrphanedRecords(git, gitDir); expect(settled).toEqual([]); expect(recordPath).toBeExisting();
/// ```
#[test]
fn a_record_whose_landing_the_branch_does_not_hold_is_left() {
    let world: World = world("owed-delivered-not-an-ancestor");
    let elsewhere: PathBuf = world.root.join("a-checkout-that-moved");
    let owed: Owed = record_of(
        elsewhere.as_path(),
        a_commit_the_branch_does_not_hold(&world).as_str(),
    );
    let path: PathBuf = record_carried_into(world.git_dir.as_path(), &owed);
    let settled: Vec<DeliveredRecord> =
        settle_delivered_orphaned_records(&context_of(&world), world.git_dir.as_path());
    assert!(
        settled.is_empty(),
        "a record whose landing the branch does not hold is not settled: {settled:?}"
    );
    assert!(path.exists(), "the record is left where it is");
}

/// What:
///  A record whose branch Git cannot name is left where it is.
/// Why:
///  Nothing proves what the branch holds,
///  and a record is settled only on a branch Git answers for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settled = settleDeliveredOrphanedRecords(git, gitDir); expect(settled).toEqual([]); expect(recordPath).toBeExisting();
/// ```
#[test]
fn a_record_whose_branch_cannot_be_read_is_left() {
    let world: World = world("owed-delivered-no-branch");
    let elsewhere: PathBuf = world.root.join("a-checkout-that-moved");
    let mut owed: Owed = record_of(elsewhere.as_path(), world.head.as_str());
    owed.reference = String::from("refs/heads/a-branch-nothing-made");
    let path: PathBuf = record_carried_into(world.git_dir.as_path(), &owed);
    let settled: Vec<DeliveredRecord> =
        settle_delivered_orphaned_records(&context_of(&world), world.git_dir.as_path());
    assert!(
        settled.is_empty(),
        "a record whose branch cannot be read is not settled: {settled:?}"
    );
    assert!(path.exists(), "the record is left where it is");
}

/// What:
///  A record of a branch the record does not name is left where it is.
/// Why:
///  A record written before the branch existed,
///  or one whose branch key a build could not read,
///  names nothing this settlement may ask Git about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settled = settleDeliveredOrphanedRecords(git, gitDir); expect(settled).toEqual([]); expect(recordPath).toBeExisting();
/// ```
#[test]
fn a_record_that_names_no_branch_is_left() {
    let world: World = world("owed-delivered-unnamed-branch");
    let elsewhere: PathBuf = world.root.join("a-checkout-that-moved");
    let mut owed: Owed = record_of(elsewhere.as_path(), world.head.as_str());
    owed.reference = String::new();
    let path: PathBuf = record_carried_into(world.git_dir.as_path(), &owed);
    let settled: Vec<DeliveredRecord> =
        settle_delivered_orphaned_records(&context_of(&world), world.git_dir.as_path());
    assert!(
        settled.is_empty(),
        "a record that names no branch is not settled: {settled:?}"
    );
    assert!(path.exists(), "the record is left where it is");
}

/// What:
///  A place that may still come back keeps its record,
///  the way a drive that is not mounted keeps the pushes waiting for it.
/// Why:
///  An index file on a drive nothing has mounted yet is not gone,
///  and a settlement would forget the entries that index still owes once the drive returns.
///  The nearest directory above the index that exists holds nothing,
///  which is what a mount point waiting for its drive looks like,
///  so the proof the service's own sweep uses reads it as a place that may return.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settled = settleDeliveredOrphanedRecords(git, gitDir); expect(settled).toEqual([]); expect(recordPath).toBeExisting();
/// ```
#[test]
fn a_record_whose_index_place_may_return_is_left() {
    let world: World = world("owed-delivered-place-may-return");
    let mount_point: PathBuf = world.root.join("a-drive-nothing-mounts");
    let owed: Owed = record_of(mount_point.as_path(), world.head.as_str());
    let path: PathBuf = record_carried_into(world.git_dir.as_path(), &owed);
    // A mount point whose drive is not mounted: the directory answers and holds nothing.
    std::fs::create_dir_all(mount_point.as_path())
        .expect("the empty directory a mount point looks like");
    let settled: Vec<DeliveredRecord> =
        settle_delivered_orphaned_records(&context_of(&world), world.git_dir.as_path());
    assert!(
        settled.is_empty(),
        "a record whose index place may return is not settled: {settled:?}"
    );
    assert!(path.exists(), "the record is left where it is");
}

/// What:
///  A repository that asks for the records to be kept keeps every one of them.
/// Why:
///  `keepOrphanedOwedIndexRecords` is the person's own answer to the noise a record makes,
///  and the answer is the record staying where `git monochromatic-git-policy-cli doctor` names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeConfig({ keepOrphanedOwedIndexRecords: true }); const settled = settleDeliveredOrphanedRecords(git, gitDir); expect(settled).toEqual([]); expect(recordPath).toBeExisting();
/// ```
#[test]
fn a_repository_that_keeps_the_records_keeps_this_one() {
    let world: World = world("owed-delivered-kept-by-config");
    std::fs::write(
        settings_file_of(world.repository.as_path()),
        b"{\"keepOrphanedOwedIndexRecords\": true}\n",
    )
    .expect("the repository's configuration");
    let elsewhere: PathBuf = world.root.join("a-checkout-that-moved");
    let owed: Owed = record_of(elsewhere.as_path(), world.head.as_str());
    let path: PathBuf = record_carried_into(world.git_dir.as_path(), &owed);
    let settled: Vec<DeliveredRecord> =
        settle_delivered_orphaned_records(&context_of(&world), world.git_dir.as_path());
    assert!(
        settled.is_empty(),
        "a repository that keeps the records settles none: {settled:?}"
    );
    assert!(path.exists(), "the record is left where it is");
}

/// What:
///  A configuration that states `false` settles the record,
///  and so does a repository with no configuration file at all.
/// Why:
///  The default is the settling,
///  and a control that only ever saw a file state `true` could not tell a default from an unread file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeConfig({ keepOrphanedOwedIndexRecords: false }); expect(settleDeliveredOrphanedRecords(git, gitDir)).toHaveLength(1);
/// ```
#[test]
fn a_configuration_that_states_false_settles_the_record() {
    let world: World = world("owed-delivered-config-false");
    std::fs::write(
        settings_file_of(world.repository.as_path()),
        b"{\"keepOrphanedOwedIndexRecords\": false}\n",
    )
    .expect("the repository's configuration");
    let elsewhere: PathBuf = world.root.join("a-checkout-that-moved");
    let owed: Owed = record_of(elsewhere.as_path(), world.head.as_str());
    let path: PathBuf = record_carried_into(world.git_dir.as_path(), &owed);
    let settled: Vec<DeliveredRecord> =
        settle_delivered_orphaned_records(&context_of(&world), world.git_dir.as_path());
    assert_eq!(
        settled.len(),
        1,
        "a configuration that states false settles the record: {settled:?}"
    );
    assert!(!path.exists(), "the record's owed name is gone");
}

/// What:
///  A configuration that cannot be loaded settles nothing.
/// Why:
///  A setting nobody can read is no permission,
///  and the record is the only statement of which index entries its landing left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeConfig({ keepOrphanedOwedIndexRecords: 'yes' }); expect(settleDeliveredOrphanedRecords(git, gitDir)).toEqual([]);
/// ```
#[test]
fn a_configuration_that_cannot_be_loaded_settles_nothing() {
    let world: World = world("owed-delivered-config-unreadable");
    std::fs::write(
        settings_file_of(world.repository.as_path()),
        b"{\"keepOrphanedOwedIndexRecords\": \"yes\"}\n",
    )
    .expect("a configuration that states the wrong type");
    let elsewhere: PathBuf = world.root.join("a-checkout-that-moved");
    let owed: Owed = record_of(elsewhere.as_path(), world.head.as_str());
    let path: PathBuf = record_carried_into(world.git_dir.as_path(), &owed);
    let settled: Vec<DeliveredRecord> =
        settle_delivered_orphaned_records(&context_of(&world), world.git_dir.as_path());
    assert!(
        settled.is_empty(),
        "a configuration that cannot be loaded settles nothing: {settled:?}"
    );
    assert!(path.exists(), "the record is left where it is");
}

/// What:
///  A linked worktree's configuration is read from its own worktree,
///  not from the checkout that holds the common directory.
/// Why:
///  The Git directory of a linked worktree stands under the common directory's `worktrees`,
///  and only the back-pointer beside it names the worktree whose configuration decides.
///  A settlement that read the main checkout's file would settle a record the linked worktree keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(worktreeOfTheGitDirectory(linkedGitDir)).toEqual(topic); expect(settleDeliveredOrphanedRecords(git, linkedGitDir)).toEqual([]);
/// ```
#[test]
fn a_linked_worktrees_own_configuration_decides() {
    let world: World = world("owed-delivered-linked-worktree");
    let topic: PathBuf = world.root.join("topic");
    std::fs::create_dir_all(topic.as_path()).expect("the linked worktree");
    let linked: PathBuf = world.git_dir.join("worktrees").join("topic");
    std::fs::create_dir_all(linked.as_path()).expect("the linked worktree's Git directory");
    std::fs::write(
        linked.join("gitdir"),
        format!("gitdir: {}/.git\n", topic.display()).as_bytes(),
    )
    .expect("the back-pointer a linked worktree keeps");
    std::fs::write(
        settings_file_of(topic.as_path()),
        b"{\"keepOrphanedOwedIndexRecords\": true}\n",
    )
    .expect("the linked worktree's configuration");
    assert_eq!(
        worktree_of_the_git_directory(linked.as_path()),
        Some(topic.clone()),
        "the back-pointer names the worktree"
    );
    let elsewhere: PathBuf = world.root.join("a-checkout-that-moved");
    let owed: Owed = record_of(elsewhere.as_path(), world.head.as_str());
    let path: PathBuf = record_carried_into(linked.as_path(), &owed);
    let settled: Vec<DeliveredRecord> =
        settle_delivered_orphaned_records(&context_of(&world), linked.as_path());
    assert!(
        settled.is_empty(),
        "the linked worktree's own file keeps the record: {settled:?}"
    );
    assert!(path.exists(), "the record is left where it is");
}

/// What:
///  A Git directory no file on disk names a worktree of settles nothing,
///  and neither does one named for a worktree that is itself the record's place.
/// Why:
///  The configuration that decides stands at the worktree's top level,
///  and a Git directory made with `git init --separate-git-dir`,
///  whose back-pointer no file carries,
///  is one no configuration of this settlement's can be read from.
///  Guessing a worktree from a name is what would settle a record a person asked to keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(worktreeOfTheGitDirectory(separateDir)).toBeUndefined(); expect(settleDeliveredOrphanedRecords(git, separateDir)).toEqual([]);
/// ```
#[test]
fn a_git_directory_no_file_names_a_worktree_of_settles_nothing() {
    let world: World = world("owed-delivered-no-worktree");
    let separate: PathBuf = world.root.join("a-separate-git-dir");
    std::fs::create_dir_all(separate.as_path()).expect("a Git directory named by no worktree file");
    assert_eq!(
        worktree_of_the_git_directory(separate.as_path()),
        None,
        "nothing on disk says which worktree this Git directory belongs to"
    );
    let elsewhere: PathBuf = world.root.join("a-checkout-that-moved");
    let owed: Owed = record_of(elsewhere.as_path(), world.head.as_str());
    let path: PathBuf = record_carried_into(separate.as_path(), &owed);
    let settled: Vec<DeliveredRecord> =
        settle_delivered_orphaned_records(&context_of(&world), separate.as_path());
    assert!(
        settled.is_empty(),
        "nothing decides the configuration, so nothing is settled: {settled:?}"
    );
    assert!(path.exists(), "the record is left where it is");
}

/// What:
///  A record that cannot be read is left where it is,
///  and the records beside it that can be read are settled.
/// Why:
///  A record nothing can decode names no batch,
///  so a settlement has no name to rename and no landing to prove;
///  it is kept,
///  and the records of the same folder that can be read are not held back by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeUnreadable(gitDir, 8); expect(settleDeliveredOrphanedRecords(git, gitDir)).toHaveLength(1); expect(unreadablePath).toBeExisting();
/// ```
#[test]
fn a_record_that_cannot_be_read_is_left_beside_the_one_that_is_settled() {
    let world: World = world("owed-delivered-unreadable-beside");
    let elsewhere: PathBuf = world.root.join("a-checkout-that-moved");
    let owed: Owed = record_of(elsewhere.as_path(), world.head.as_str());
    let path: PathBuf = record_carried_into(world.git_dir.as_path(), &owed);
    let unreadable: PathBuf = directory_of(world.git_dir.as_path()).join("8.owed");
    std::fs::write(unreadable.as_path(), b"a record this build cannot read\n")
        .expect("a record that cannot be read");
    let settled: Vec<DeliveredRecord> =
        settle_delivered_orphaned_records(&context_of(&world), world.git_dir.as_path());
    assert_eq!(
        settled.len(),
        1,
        "the record that can be read is settled: {settled:?}"
    );
    assert!(!path.exists(), "the record's owed name is gone");
    assert!(
        unreadable.exists(),
        "the record that cannot be read is left where it is"
    );
}
