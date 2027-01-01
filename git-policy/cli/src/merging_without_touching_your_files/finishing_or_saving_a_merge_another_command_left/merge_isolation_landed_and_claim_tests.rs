//! What:
//!  The controls for a merge whose work the branch already holds under another commit,
//!  and for a record whose carried work or conflict answers are not in the branch.
//! Why:
//!  A second finisher used to make a saved merge again on a moved target,
//!  and dropping a record whose work is not in `HEAD` would lose that work.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(await landed(record, head)).toBe(true);
//! expect(await landed(recordWithPersonEdit, head)).toBe(false);
//! ```

use super::super::*;
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::checking_whether_a_merge_landed_in_the_branch::the_merge_is_in_the_branch_awaiting;
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_records::recover_interrupted_merges_awaiting;
use super::fixtures::{
    World,
    dead_owner,
    place,
    world,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::write_merge_intent;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use std::path::PathBuf;

/// The merge of the world's two branches under another message and commit identifier.
fn another_merge_of_the_same_tree(world: &World) -> String {
    let tree: String = git_text(
        world.repo.as_path(),
        &["rev-parse", &format!("{}^{{tree}}", world.new_oid)],
    );
    return git_text(
        world.repo.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            world.old_oid.as_str(),
            "-p",
            "feature",
            "-m",
            "the same merge made by another command",
        ],
    );
}

/// What:
///  A saved merge whose second parent moved into the branch under another commit identifier counts as landed.
/// Why:
///  The finisher in the red round made the merge again because it checked only its own commit.
#[tokio::test]
async fn a_merge_made_again_under_another_commit_counts_as_landed() {
    let world: World = world("a-merge-made-again-under-another-commit-counts-as-landed");
    let head: String = another_merge_of_the_same_tree(&world);
    git(
        world.repo.as_path(),
        &["update-ref", "refs/heads/main", head.as_str()],
    );
    let intent = MergeIntent {
        owner: dead_owner("a-merge-made-again-under-another-commit-counts-as-landed"),
        repository_root: world.repo.clone(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: world.old_oid.clone(),
        new_oid: world.new_oid.clone(),
        side_ref: Some(String::from("refs/cli-git/kept/7")),
        carried: None,
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
    let place = place(&world);
    assert!(
        the_merge_is_in_the_branch_awaiting(&place, world.repo.as_path(), &intent, head.as_str())
            .await
            .expect("the judgement"),
        "the merge's second parent is in the branch"
    );
    git(
        world.repo.as_path(),
        &["update-ref", "refs/cli-git/kept/7", world.new_oid.as_str()],
    );
    let record: PathBuf = write_merge_intent(world.git_dir.as_path(), &intent).expect("the record");
    let mut out: Vec<u8> = Vec::new();
    let outcomes = recover_interrupted_merges_awaiting(&place, world.git_dir.as_path(), &mut out)
        .await
        .expect("the recovery");
    assert_eq!(outcomes.len(), 1, "one record was settled");
    assert!(!record.exists(), "the landed record goes");
    assert!(
        git_text(
            world.repo.as_path(),
            &["for-each-ref", "--format=%(refname)", "refs/cli-git/kept/7"],
        )
        .is_empty(),
        "the side ref of the landed merge goes"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "refs/heads/main"]),
        head,
        "the branch is left where the other finisher moved it"
    );
}

/// What:
///  A record whose carried work is not in `HEAD` is not landed,
///  and neither is a conflict's answers or a merge whose second parent is in no branch.
/// Why:
///  Dropping those records would lose the person's saved work or their conflict answers.
#[tokio::test]
async fn a_record_whose_work_is_not_in_the_branch_stays() {
    let world: World = world("a-record-whose-work-is-not-in-the-branch-stays");
    let head: String = another_merge_of_the_same_tree(&world);
    git(
        world.repo.as_path(),
        &["update-ref", "refs/heads/main", head.as_str()],
    );
    let place = place(&world);
    std::fs::write(world.repo.join("f.txt"), b"f.txt base\nthe person's line\n")
        .expect("the person's edit");
    let repo: std::path::PathBuf = world.repo.clone();
    let capture = std::thread::spawn(move || {
        let context = git_context();
        let captured =
            crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_carry::capture_work(
                &context,
                repo.as_path(),
                &[b"f.txt".to_vec()],
            )
            .map_err(|error| return format!("{error}"))?;
        return crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_ref::keep_capture(
            &context,
            repo.as_path(),
            &captured,
        )
        .map_err(|error| return format!("{error}"));
    })
    .join()
    .expect("the capture thread")
    .expect("the capture");
    let carried = MergeIntent {
        owner: dead_owner("carried-not-in-head"),
        repository_root: world.repo.clone(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: world.old_oid.clone(),
        new_oid: world.new_oid.clone(),
        side_ref: Some(String::from("refs/cli-git/kept/8")),
        carried: Some(capture),
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
    assert!(
        !the_merge_is_in_the_branch_awaiting(
            &place,
            world.repo.as_path(),
            &carried,
            head.as_str(),
        )
        .await
        .expect("the judgement"),
        "the person's carried edit is not in the branch"
    );
    let conflict = MergeIntent {
        conflict_paths: Some([b"f.txt".to_vec()].into_iter().collect()),
        carried: None,
        ..carried.clone()
    };
    assert!(
        !the_merge_is_in_the_branch_awaiting(
            &place,
            world.repo.as_path(),
            &conflict,
            head.as_str(),
        )
        .await
        .expect("the judgement"),
        "a conflict's answers are held only by its recorded paths"
    );
    let tree: String = git_text(
        world.repo.as_path(),
        &["rev-parse", &format!("{}^{{tree}}", world.new_oid)],
    );
    let one_parent: String = git_text(
        world.repo.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            world.old_oid.as_str(),
            "-m",
            "a commit with no second parent",
        ],
    );
    let missing: MergeIntent = MergeIntent {
        new_oid: one_parent,
        side_ref: Some(String::from("refs/cli-git/kept/9")),
        carried: None,
        conflict_paths: None,
        ..carried.clone()
    };
    assert!(
        !the_merge_is_in_the_branch_awaiting(
            &place,
            world.repo.as_path(),
            &missing,
            head.as_str(),
        )
        .await
        .expect("the judgement"),
        "a commit with no second parent is not landed by its parent"
    );
}
