//! What:
//!  The controls for the two questions a moved branch asks:
//!  work landed for carrying and pushing,
//!  and whether a record may go when a merge began here;
//!  and the controls that claim siblings are not records and orphan claims go.
//! Why:
//!  A partly installed merge's record must stay while its files are in the checkout,
//!  and a landed merge over uncommitted work still owes its push.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(await landedOnlyBySecondParent(carried, head)).toBe(true);
//! expect(await mayDrop(begun, landed, record)).toBe(false);
//! expect(await listMergeIntents(gitDir)).not.toContain(claim);
//! ```

use super::super::*;
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_handing_over_finished_merges::owe_the_push_if_the_branch_holds_the_merge_awaiting;
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_a_branch_that_moved::a_branch_that_moved_awaiting;
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_reads::{
    the_merge_commit_or_its_second_parent_is_in_the_branch_awaiting,
    the_merge_is_in_the_branch_awaiting,
};
use super::fixtures::{
    World,
    dead_owner,
    place,
    world,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::list_merge_intents;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_record_claim::{
    record_claim_path,
    sweep_claims_without_records,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_record_names::is_merge_record_name;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::encode_transaction_owner;

/// Another merge of the world's two branches,
/// under another commit identifier.
fn another_merge(world: &World) -> String {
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
            "another finisher's merge",
        ],
    );
}

/// What:
///  A merge that began here and whose work the branch holds keeps its record with today's refusal.
/// Why:
///  Its index entries and files would be nobody's if the record went at once.
#[tokio::test]
async fn a_begun_landed_merge_keeps_its_record_and_side_ref() {
    let world: World = world("a-begun-landed-merge-keeps-its-record-and-side-ref");
    let head: String = another_merge(&world);
    git(
        world.repo.as_path(),
        &["update-ref", "refs/heads/main", head.as_str()],
    );
    git(
        world.repo.as_path(),
        &["update-ref", "refs/cli-git/kept/10", world.new_oid.as_str()],
    );
    let intent = MergeIntent {
        owner: dead_owner("a-begun-landed-merge-keeps-its-record-and-side-ref"),
        repository_root: world.repo.clone(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: world.old_oid.clone(),
        new_oid: world.new_oid.clone(),
        side_ref: Some(String::from("refs/cli-git/kept/10")),
        carried: None,
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
    let record: std::path::PathBuf =
        crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::write_merge_intent(
            world.git_dir.as_path(),
            &intent,
        )
        .expect("the record");
    let place = place(&world);
    let mut out: Vec<u8> = Vec::new();
    let refused = a_branch_that_moved_awaiting(
        &place,
        record.as_path(),
        &intent,
        head.as_str(),
        true,
        &mut out,
    )
    .await;
    assert!(refused.is_err(), "a begun merge keeps today's refusal");
    assert!(record.exists(), "its record stays");
    assert!(
        !git_text(
            world.repo.as_path(),
            &[
                "for-each-ref",
                "--format=%(refname)",
                "refs/cli-git/kept/10"
            ],
        )
        .is_empty(),
        "its side ref stays"
    );
}

/// What:
///  A landed merge over uncommitted carried work is landed for carrying and pushing,
///  while the stricter question refuses to drop its record.
#[tokio::test]
async fn landed_over_carried_work_owes_a_push_but_its_record_does_not_go() {
    let world: World = world("landed-over-carried-work-owes-a-push");
    let head: String = another_merge(&world);
    git(
        world.repo.as_path(),
        &["update-ref", "refs/heads/main", head.as_str()],
    );
    std::fs::write(world.repo.join("f.txt"), b"f.txt base\nthe person's line\n")
        .expect("the person's edit");
    let repo: std::path::PathBuf = world.repo.clone();
    let capture = tokio::task::spawn_blocking(move || {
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
    .await
    .expect("the capture job")
    .expect("the capture");
    let intent = MergeIntent {
        owner: dead_owner("landed-over-carried-work-owes-a-push"),
        repository_root: world.repo.clone(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: world.old_oid.clone(),
        new_oid: world.new_oid.clone(),
        side_ref: Some(String::from("refs/cli-git/kept/11")),
        carried: Some(capture),
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
    let place = place(&world);
    assert!(
        !the_merge_is_in_the_branch_awaiting(&place, world.repo.as_path(), &intent, head.as_str(),)
            .await
            .expect("the strict question"),
        "the carried bytes are not in the commit"
    );
    assert!(
        the_merge_commit_or_its_second_parent_is_in_the_branch_awaiting(
            &place,
            world.repo.as_path(),
            &intent,
            head.as_str(),
        )
        .await
        .expect("the landed question"),
        "the merge's second parent is in the branch"
    );
    owe_the_push_if_the_branch_holds_the_merge_awaiting(&place, world.repo.as_path(), &intent)
        .await
        .expect("the push record is written");
    let work = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(
        world.git_dir.as_path(),
    );
    let pending = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(
        work.as_path(),
        "pending",
    );
    let count: usize = std::fs::read_dir(pending.as_path())
        .map(|entries| return entries.flatten().count())
        .unwrap_or(0);
    assert!(
        count > 0,
        "a landed merge over carried work owes a push record"
    );
}

/// What:
///  Claims and clearing names are never records,
///  and a dead claim whose record is gone is removed while a record's claim stays.
/// Why:
///  A killed finisher's claim must not show up as a merge and must not stay for ever after its record is gone.
#[test]
fn claim_files_are_not_records_and_orphan_claims_are_removed() {
    let world: World = world("claim-files-are-not-records-and-orphans-go");
    let folder = crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::intent_directory(
        world.git_dir.as_path(),
    );
    std::fs::create_dir_all(folder.as_path()).expect("the folder");
    let record = folder.join("22222222-0000-4000-8000-000000000002.json");
    std::fs::write(record.as_path(), b"{}\n").expect("the record");
    let live_claim = record_claim_path(record.as_path());
    std::fs::write(live_claim.as_path(), b"not json\n").expect("a claim beside the record");
    let dead = dead_owner("orphan-claim");
    let orphan_claim = folder.join("33333333-0000-4000-8000-000000000003.claim");
    std::fs::write(orphan_claim.as_path(), encode_transaction_owner(&dead))
        .expect("the orphan claim");
    let orphan_clearing = folder.join(".claim-clearing-1-0-0");
    std::fs::write(orphan_clearing.as_path(), encode_transaction_owner(&dead))
        .expect("the clearing name");
    assert!(!is_merge_record_name(
        orphan_claim.to_string_lossy().as_ref()
    ));
    assert!(!is_merge_record_name(
        orphan_clearing.to_string_lossy().as_ref()
    ));
    let listed: Vec<std::path::PathBuf> =
        list_merge_intents(world.git_dir.as_path()).expect("the listing");
    assert_eq!(listed, vec![record.clone()], "only the record is listed");
    sweep_claims_without_records(world.git_dir.as_path()).expect("the sweep");
    assert!(live_claim.exists(), "a claim of a record still there stays");
    assert!(
        !orphan_claim.exists(),
        "a dead claim whose record is gone goes"
    );
    assert!(!orphan_clearing.exists(), "a dead clearing name goes");
}
