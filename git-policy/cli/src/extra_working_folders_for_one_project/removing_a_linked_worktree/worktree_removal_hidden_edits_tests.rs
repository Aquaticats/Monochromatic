//! What:
//!  Controls of the hidden-edits reading for a worktree whose index is absent:
//!  a cut-off add whose folder holds only its own `.git` file may go,
//!  a file beside that `.git` file keeps the worktree and is named,
//!  and an add that still holds its claim is not touched.
//! Why:
//!  The reading keeps a worktree it cannot compare with an index,
//!  and issue 7002 met a worktree whose add was cut off before its index was written:
//!  its folder held nothing but `.git`,
//!  its branch stood in main,
//!  and a plain removal was refused.
//!  The controls show both the case that may go and the cases that must still be kept.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(await hiddenEditsBeneath(context, [taken], common)).toEqual([]);
//! expect(await hiddenEditsBeneath(context, [taken], common)).toContain('notes.txt');
//! ```

use super::hidden_edits_beneath;
use crate::converting_the_main_checkout::single_owner_claim::{
    ClaimOutcome,
    take_claim,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim::claim_stage_for_add;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_keeps_git_work::Taken;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    claim_prefix,
    home_folder,
    open_or_create_home,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;

/// What:
///  One fixture repository and a linked worktree Git registered without a checkout,
///  so its folder holds only its own `.git` file and its registration holds no index.
/// Why:
///  This is the state an add that was cut off before its checkout leaves,
///  and every control of this file asks about its hidden edits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = aRegisteredWorktreeWithoutAnIndex('hidden-edits');
/// ```
struct ARegisteredWorktreeWithoutAnIndex {
    /// The fixture root the control removes when it ends.
    fixture: PathBuf,
    /// The worktree whose folder holds only its `.git` file.
    worktree: PathBuf,
    /// The repository's common Git directory.
    common: PathBuf,
    /// The worktree's own Git directory.
    admin: PathBuf,
}

/// What:
///  The fixture every control here works on.
/// Why:
///  Git writes the pointer and the registration,
///  and `--no-checkout` leaves the index unwritten and the folder holding only the pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRegisteredWorktreeWithoutAnIndex(name: string): ARegisteredWorktreeWithoutAnIndex;
/// ```
fn a_registered_worktree_without_an_index(name: &str) -> ARegisteredWorktreeWithoutAnIndex {
    let fixture: PathBuf = fixture(name);
    let repository: PathBuf = repository(fixture.as_path(), "repo");
    git(
        repository.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--no-checkout",
            "-b",
            "topic",
            "../topic",
        ],
    );
    let worktree: PathBuf =
        std::fs::canonicalize(fixture.join("topic")).expect("the worktree's canonical path");
    let common: PathBuf = std::fs::canonicalize(repository.join(".git"))
        .expect("the common Git directory's canonical path");
    let admin: PathBuf = common.join("worktrees").join("topic");
    return ARegisteredWorktreeWithoutAnIndex {
        fixture,
        worktree,
        common,
        admin,
    };
}

/// What:
///  The hidden-edits answer for the fixture's one worktree.
/// Why:
///  Every control asks the one reader the removal asks,
///  over the worktree the fixture registered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function hiddenEditsOf(made: ARegisteredWorktreeWithoutAnIndex): Promise<string[]>;
/// ```
fn hidden_edits_of(made: &ARegisteredWorktreeWithoutAnIndex) -> Result<Vec<String>, String> {
    let place: Taken = Taken {
        root: made.worktree.clone(),
        admin: made.admin.clone(),
    };
    return hidden_edits_beneath(&git_context(), &[place], made.common.as_path());
}

/// What:
///  A worktree whose add was cut off before its index was written may be removed:
///  its folder holds nothing but its own `.git` file,
///  so no marked entry can hide an edit there.
/// Why:
///  This is issue 7002's state:
///  the folder and its registration stood,
///  and a plain `git worktree remove` was refused until the person forced it.
#[test]
fn a_cut_off_add_whose_folder_holds_only_its_git_file_has_no_hidden_edits() {
    let made: ARegisteredWorktreeWithoutAnIndex =
        a_registered_worktree_without_an_index("hidden-edits-cut-off");
    assert!(
        made.worktree.join(".git").is_file(),
        "Git wrote the worktree's pointer"
    );
    assert!(
        !made.admin.join("index").exists(),
        "the checkout that writes the index never ran"
    );
    assert_eq!(
        hidden_edits_of(&made),
        Ok(Vec::new()),
        "a folder holding only its own .git file has no hidden edit to keep"
    );
    remove(made.fixture.as_path());
}

/// What:
///  An indexless worktree whose checked-out files match `HEAD` has no hidden edit,
///  and a changed tracked file keeps it and is named.
/// Why:
///  An add cut off before its index was published leaves checked-out files without an index (issue 7002),
///  and only comparing them with `HEAD` tells their clean state from a person's edit.
#[test]
fn an_indexless_worktree_with_checked_out_files_has_no_hidden_edits_until_one_is_changed() {
    let fixture_path: PathBuf = fixture("hidden-edits-checked-out-files");
    let repository_path: PathBuf = repository(fixture_path.as_path(), "repo");
    std::fs::write(repository_path.join("tracked.txt"), b"tracked\n").expect("a tracked file");
    git(repository_path.as_path(), &["add", "--", "tracked.txt"]);
    git(
        repository_path.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=tracked",
            "--",
            "tracked.txt",
        ],
    );
    git(
        repository_path.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../topic"],
    );
    let worktree: PathBuf =
        std::fs::canonicalize(fixture_path.join("topic")).expect("the worktree's canonical path");
    let common: PathBuf = std::fs::canonicalize(repository_path.join(".git"))
        .expect("the common Git directory's canonical path");
    let admin: PathBuf = common.join("worktrees").join("topic");
    std::fs::remove_file(admin.join("index").as_path())
        .expect("the index is taken away before it was published");
    let made: ARegisteredWorktreeWithoutAnIndex = ARegisteredWorktreeWithoutAnIndex {
        fixture: fixture_path,
        worktree,
        common,
        admin,
    };
    assert_eq!(
        hidden_edits_of(&made),
        Ok(Vec::new()),
        "an indexless worktree whose files match HEAD has no hidden edit"
    );
    std::fs::write(made.worktree.join("tracked.txt").as_path(), b"changed\n")
        .expect("the tracked file is changed");
    let refused: String =
        hidden_edits_of(&made).expect_err("a changed tracked file keeps the worktree");
    assert!(refused.contains("tracked.txt"), "{refused}");
    remove(made.fixture.as_path());
}

/// What:
///  A file of any kind beside the `.git` file keeps the worktree,
///  and the refusal names that file.
/// Why:
///  A folder that holds a person's file is not the empty underlay an interrupted add leaves,
///  so the removal still refuses and tells the person which file stands in the way.
#[test]
fn a_file_beside_the_git_file_keeps_the_worktree_and_is_named() {
    let made: ARegisteredWorktreeWithoutAnIndex =
        a_registered_worktree_without_an_index("hidden-edits-extra-file");
    std::fs::write(
        made.worktree.join("notes.txt").as_path(),
        b"a person's note\n",
    )
    .expect("a file beside the pointer");
    let refused: String =
        hidden_edits_of(&made).expect_err("a folder holding another file keeps the worktree");
    assert!(
        refused.contains("notes.txt"),
        "the refusal names the file in the folder: {refused}"
    );
    remove(made.fixture.as_path());
}

/// What:
///  A worktree whose ZFS clone slot still has a live add claim is kept,
///  and one whose claim was released is not.
/// Why:
///  The wrapper tells an add that is still at work from one that was cut off by the slot claim's owner,
///  and a live owner may still be writing the checkout:
///  the controls show both the live claim that keeps the worktree and the released claim that lets it go.
#[test]
fn a_live_zfs_add_claim_keeps_the_worktree_and_a_released_one_lets_it_go() {
    let made: ARegisteredWorktreeWithoutAnIndex =
        a_registered_worktree_without_an_index("hidden-edits-live-zfs-claim");
    let home: PathBuf = home_folder(made.common.as_path());
    let _home: std::fs::File =
        open_or_create_home(made.common.as_path()).expect("the record home opens");
    let mut claim: crate::converting_the_main_checkout::single_owner_claim::OwnerClaim =
        match take_claim(home.as_path(), claim_prefix("topic").as_os_str())
            .expect("the control takes the slot's claim")
        {
            ClaimOutcome::Held(held) => held,
            ClaimOutcome::Busy(owner) => {
                panic!(
                    "the fixture's slot is already claimed by process {}",
                    owner.pid
                )
            }
        };
    let kept: String = hidden_edits_of(&made).expect_err("a live slot claim keeps the worktree");
    assert!(
        kept.contains("still at work"),
        "the refusal says the add is still at work: {kept}"
    );
    claim
        .release()
        .expect("the control releases the slot's claim");
    assert_eq!(
        hidden_edits_of(&made),
        Ok(Vec::new()),
        "a released claim proves the add was cut off, so the folder may go"
    );
    remove(made.fixture.as_path());
}

/// What:
///  A worktree whose ordinary add still holds a live stage claim is kept,
///  and one whose claim was released is not.
/// Why:
///  An ordinary add records its destination in a stage claim before Git starts,
///  and its live owner may still be making the worktree:
///  the same rule keeps this worktree and lets it go once the claim is gone.
#[test]
fn a_live_ordinary_add_claim_keeps_the_worktree_and_a_released_one_lets_it_go() {
    let made: ARegisteredWorktreeWithoutAnIndex =
        a_registered_worktree_without_an_index("hidden-edits-live-ordinary-claim");
    let claim = claim_stage_for_add(made.common.as_path(), made.worktree.as_path())
        .expect("the control takes an ordinary add's claim");
    let kept: String =
        hidden_edits_of(&made).expect_err("a live ordinary add claim keeps the worktree");
    assert!(
        kept.contains("still at work"),
        "the refusal says the add is still at work: {kept}"
    );
    claim
        .release()
        .expect("the control releases the ordinary add's claim");
    assert_eq!(
        hidden_edits_of(&made),
        Ok(Vec::new()),
        "once the ordinary add's claim is gone the folder may go"
    );
    remove(made.fixture.as_path());
}
