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
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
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
        cleanup: false,
        corrections: Vec::new(),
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
///  Ask Git to write both links and report where it put the registration.
/// Why:
///  The file in the checkout starts with `gitdir: `.
///  The file in the registration contains just a path.
///  Letting Git write both catches a reader which confuses the two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// git(repo, ['worktree', 'add', paths, '--lock', '--detach', topic, 'HEAD']);
/// return gitText(topic, ['rev-parse', '--absolute-git-dir']);
/// ```
fn registration(
    world: &World,
    topic: &Path,
    paths: &str,
) -> PathBuf {
    // Lend the fixture's path to Git for this one call.
    let name: &str = topic.to_str().expect("the fixture path is text");
    git(
        world.repository.as_path(),
        &["worktree", "add", paths, "--lock", "--detach", name, "HEAD"],
    );
    // Keep the answer as a path after the text goes out of scope.
    return PathBuf::from(git_text(topic, &["rev-parse", "--absolute-git-dir"]));
}

/// The linked worktree alone decides to keep the record and later to settle it.
fn linked_settings_decide(paths: &str) {
    let world: World = world("owed-delivered-linked-worktree");
    let topic: PathBuf = world.root.join("topic");
    // Git writes its registration in whichever form this control asks for.
    let linked: PathBuf = registration(&world, topic.as_path(), paths);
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
    // Swap which checkout keeps the record. A failed lookup must fail this half.
    std::fs::rename(
        settings_file_of(topic.as_path()),
        settings_file_of(world.repository.as_path()),
    )
    .expect("only the main checkout now keeps records");
    // Ask the service about the same batch again with the changed settings.
    let paid = settle_delivered_orphaned_records(&context_of(&world), linked.as_path());
    assert_eq!(paid.len(), 1, "the linked checkout allows settlement");
    assert!(!path.exists(), "the linked checkout's record is gone");
}

/// An absolute registration uses the linked checkout's configuration in both directions.
#[test]
fn a_linked_worktrees_own_configuration_decides() {
    linked_settings_decide("--no-relative-paths");
}

/// Resolve a relative path from the registration that contains it.
#[test]
fn a_linked_worktrees_relative_registration_reaches_its_own_configuration() {
    linked_settings_decide("--relative-paths");
}

/// A checkout whose own link no longer agrees cannot authorize settlement.
#[test]
fn a_stale_registration_keeps_the_record() {
    let world: World = world("owed-stale-registration");
    let topic: PathBuf = world.root.join("topic");
    // The registration is real, but the checkout's link now points to the main directory.
    let linked = registration(&world, topic.as_path(), "--no-relative-paths");
    std::fs::write(
        topic.join(".git"),
        format!("gitdir: {}\n", world.git_dir.display()),
    )
    .expect("replace the checkout's link");
    assert_eq!(worktree_of_the_git_directory(linked.as_path()), None);
    let earlier = world.root.join("moved");
    let owed = record_of(earlier.as_path(), world.head.as_str());
    let path = record_carried_into(linked.as_path(), &owed);
    let paid = settle_delivered_orphaned_records(&context_of(&world), linked.as_path());
    assert!(paid.is_empty());
    assert!(path.exists());
}

/// What:
///  Read the service's answer and the file together for an update it must keep.
/// Why:
///  A rename that failed used to leave the file in place while the answer claimed success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(settleDeliveredOrphanedRecords(git, gitDir)).toEqual([]);
/// expect(readFile(path)).toEqual(original);
/// ```
fn still_owed(
    world: &World,
    path: &Path,
) {
    // Read exactly the bytes the service must leave behind.
    let original = std::fs::read(path).expect("the active record");
    // Only a successful rename earns a line in the settlement log.
    let paid = settle_delivered_orphaned_records(&context_of(world), world.git_dir.as_path());
    assert!(paid.is_empty(), "unexpected settlement {paid:?}");
    assert_eq!(std::fs::read(path).expect("the record stays"), original);
}

/// The rename is the point at which the obligation ends.
#[test]
fn a_failed_rename_never_claims_a_settlement() {
    let world = world("owed-rename-refused");
    let earlier = world.root.join("moved");
    let owed = record_of(earlier.as_path(), world.head.as_str());
    let path = record_carried_into(world.git_dir.as_path(), &owed);
    // A file cannot be renamed over a directory, even when run as root.
    std::fs::create_dir(settled_name(&world)).expect("deny the rename");
    still_owed(&world, path.as_path());
}

/// What:
///  Place a link at the index name,
///  first dangling and then in a loop.
/// Why:
///  Reading through either link fails,
///  but the name and the obligation still stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// symlink(missing, index); stillOwed(world, path);
/// symlink(index, missing); stillOwed(world, path);
/// ```
#[cfg(unix)]
#[test]
fn an_index_link_with_no_readable_target_keeps_its_record() {
    let world = world("owed-index-link");
    let earlier = world.root.join("moved");
    let owed = record_of(earlier.as_path(), world.head.as_str());
    let path = record_carried_into(world.git_dir.as_path(), &owed);
    // Both links live inside this test's own folder.
    std::fs::create_dir_all(owed.git_dir.as_path()).expect("make the index folder");
    let missing = earlier.join("missing");
    std::os::unix::fs::symlink(missing.as_path(), owed.index.as_path()).expect("dangling index");
    still_owed(&world, path.as_path());
    std::os::unix::fs::symlink(owed.index.as_path(), missing.as_path()).expect("close the loop");
    still_owed(&world, path.as_path());
}

/// A loop in a parent gives an error distinct from a missing leaf.
#[cfg(unix)]
#[test]
fn an_unreadable_index_path_is_no_proof_of_absence() {
    let world = world("owed-index-parent-loop");
    let earlier = world.root.join("moved");
    let owed = record_of(earlier.as_path(), world.head.as_str());
    let path = record_carried_into(world.git_dir.as_path(), &owed);
    // A loop makes the lookup fail even for a privileged caller.
    std::os::unix::fs::symlink(earlier.as_path(), earlier.as_path()).expect("loop in a parent");
    still_owed(&world, path.as_path());
}

/// A copied record cannot settle a different file with its batch number.
#[test]
fn a_record_named_for_a_different_batch_cannot_erase_the_original() {
    let world = world("owed-batch-mismatch");
    let earlier = world.root.join("moved");
    let owed = record_of(earlier.as_path(), world.head.as_str());
    let original = record_carried_into(world.git_dir.as_path(), &owed);
    // Keep the delivered content only in the file with the wrong batch name.
    let other = path_of(world.git_dir.as_path(), BATCH + 1);
    std::fs::rename(original.as_path(), other.as_path()).expect("misfile the delivered record");
    std::fs::write(original.as_path(), b"unreadable and still owed").expect("an unreadable record");
    still_owed(&world, original.as_path());
    assert!(other.exists(), "the misfiled record also stays");
}

/// A revision expression can resolve without proving the branch or the landing in the record.
#[test]
fn a_revision_expression_cannot_stand_in_for_a_branch() {
    let world = world("owed-branch-expression");
    let earlier = world.root.join("moved");
    let mut owed = record_of(earlier.as_path(), world.head.as_str());
    // Git will peel this expression to the real branch tip.
    owed.reference = format!("{THE_BRANCH}^{{commit}}");
    let path = record_carried_into(world.git_dir.as_path(), &owed);
    still_owed(&world, path.as_path());
}

/// A tag can point at the right commit without being a branch that received a landing.
#[test]
fn a_tag_at_the_landing_is_not_a_branch() {
    let world = world("owed-tag");
    git(world.repository.as_path(), &["tag", "release"]);
    let mut owed = record_of(&world.root.join("moved"), &world.head);
    owed.reference = String::from("refs/tags/release");
    let path = record_carried_into(&world.git_dir, &owed);
    still_owed(&world, path.as_path());
}

/// `HEAD` resolves today but can move independently of the landing.
#[test]
fn a_moving_name_cannot_identify_the_landed_commit() {
    let world = world("owed-moving-name");
    let moving = record_of(&world.root.join("moved"), "HEAD");
    let path = record_carried_into(&world.git_dir, &moving);
    still_owed(&world, path.as_path());
}

/// What:
///  A graft can give an unrelated commit the appearance of an ancestor.
/// Why:
///  The service must judge the history the repository can deliver to another checkout.
///  The ordinary Git call proves this fixture actually changes the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// git('replace', '--graft', tip, otherRoot); git('merge-base', '--is-ancestor', otherRoot, tip);
/// expect(stillOwed(otherRoot)).toBe(true);
/// ```
#[test]
fn a_replacement_cannot_supply_the_missing_ancestor() {
    let world = world("owed-local-graft");
    let repo = world.repository.as_path();
    let other = git_text(
        repo,
        &[
            "commit-tree",
            "HEAD^{tree}",
            "-m",
            THE_SUBJECT_OF_THE_OTHER_BRANCH,
        ],
    );
    git(repo, &["replace", "--graft", &world.head, &other]);
    git(repo, &["merge-base", "--is-ancestor", &other, &world.head]);
    let owed = record_of(&world.root.join("moved"), &other);
    let path = record_carried_into(&world.git_dir, &owed);
    still_owed(&world, path.as_path());
}

/// A later commit on the same branch still carries the landing as an ancestor.
#[test]
fn a_later_tip_keeps_the_landing_delivered() {
    let world = world("owed-ancestor");
    let repo = world.repository.as_path();
    let owed = record_of(&world.root.join("moved"), &world.head);
    let path = record_carried_into(&world.git_dir, &owed);
    git(
        repo,
        &["commit", "--allow-empty", "--message", "after the landing"],
    );
    assert_ne!(git_text(repo, &["rev-parse", THE_BRANCH]), world.head);
    let settled = settle_delivered_orphaned_records(&context_of(&world), &world.git_dir);
    assert_eq!(settled.len(), 1, "{settled:?}");
    assert!(!path.exists(), "the landing is part of the branch");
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
