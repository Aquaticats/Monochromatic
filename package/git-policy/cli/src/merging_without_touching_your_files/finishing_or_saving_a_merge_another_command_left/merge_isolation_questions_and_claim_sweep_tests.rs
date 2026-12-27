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
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::checking_whether_a_merge_landed_in_the_branch::{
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
///  A landed merge over uncommitted carried work is landed for carrying,
///  while the stricter question refuses to drop its record;
///  no push is owed where the settings name no remote to push to.
#[tokio::test]
async fn landed_over_carried_work_is_landed_without_a_push_where_no_remote_is_named() {
    let world: World = world("landed-over-carried-work-owes-a-push");
    let head: String = another_merge(&world);
    git(
        world.repo.as_path(),
        &["update-ref", "refs/heads/main", head.as_str()],
    );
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
    assert_eq!(
        count, 0,
        "a landed merge over carried work owes no push where no remote is named"
    );
}

/// What:
///  The capture filter removes head bytes only;
///  a person's edit in the same file and in another file stays.
/// Why:
///  A person's edit differs from both the old and the moved head's entry for its path,
///  so making the saved merge again over head bytes can never discard it.
#[test]
fn a_persons_edit_in_the_same_file_and_another_file_stays_out_of_the_head_bytes_removed() {
    use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::{
        Capture,
        CapturedFile,
        CapturedIndex,
        CapturedPath,
    };
    use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::stopped_merge_git_runs::capture_without_entries;

    let world: World = world("capture-filter-person-edit-same-and-other-file");
    let head: String = another_merge(&world);
    git(
        world.repo.as_path(),
        &["update-ref", "refs/heads/main", head.as_str()],
    );
    std::fs::write(world.repo.join("f.txt"), b"f.txt the person's edit\n")
        .expect("edit in the same file");
    std::fs::write(world.repo.join("u.txt"), b"u.txt another edit\n")
        .expect("edit in another file");
    let f_blob: String = git_text(world.repo.as_path(), &["hash-object", "-w", "--", "f.txt"]);
    let u_blob: String = git_text(world.repo.as_path(), &["hash-object", "-w", "--", "u.txt"]);
    let old_listing: String = git_text(
        world.repo.as_path(),
        &["ls-tree", "-r", "--full-tree", world.old_oid.as_str()],
    );
    let head_listing: String = git_text(
        world.repo.as_path(),
        &["ls-tree", "-r", "--full-tree", head.as_str()],
    );
    let capture = Capture {
        commit: String::from("capture"),
        reference: None,
        paths: vec![
            CapturedPath {
                path: b"f.txt".to_vec(),
                worktree: Some(CapturedFile {
                    mode: String::from("100644"),
                    raw: f_blob.clone(),
                    blob: f_blob.clone(),
                    permissions: None,
                }),
                index: Some(CapturedIndex {
                    mode: String::from("100644"),
                    oid: f_blob.clone(),
                }),
            },
            CapturedPath {
                path: b"u.txt".to_vec(),
                worktree: Some(CapturedFile {
                    mode: String::from("100644"),
                    raw: u_blob.clone(),
                    blob: u_blob.clone(),
                    permissions: None,
                }),
                index: Some(CapturedIndex {
                    mode: String::from("100644"),
                    oid: u_blob.clone(),
                }),
            },
        ],
    };
    let kept = capture_without_entries(
        &capture,
        old_listing.replace('\n', "\0").as_bytes(),
        head_listing.replace('\n', "\0").as_bytes(),
    )
    .expect("the person's edits remain in the capture");
    assert_eq!(kept.paths.len(), 2, "both edited paths stay");
    assert_eq!(kept.paths[0].path.as_slice(), b"f.txt".as_slice());
    assert_eq!(
        kept.paths[0]
            .worktree
            .as_ref()
            .expect("same file worktree edit")
            .blob,
        f_blob
    );
    assert_eq!(
        kept.paths[0]
            .index
            .as_ref()
            .expect("same file index edit")
            .oid,
        f_blob
    );
    assert_eq!(kept.paths[1].path.as_slice(), b"u.txt".as_slice());
    assert_eq!(
        kept.paths[1]
            .worktree
            .as_ref()
            .expect("other file worktree edit")
            .blob,
        u_blob
    );
    assert_eq!(
        kept.paths[1]
            .index
            .as_ref()
            .expect("other file index edit")
            .oid,
        u_blob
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

/// What:
///  A pull saved behind a held commit waits while another program holds the index.
/// Why:
///  A pull has no typed branch name,
///  and its record must not be dropped while the index is busy.
#[tokio::test]
async fn a_saved_pull_waits_while_another_program_holds_the_index() {
    let world: World = world("saved-pull-waits-behind-index-lock");
    std::fs::write(world.repo.join("m.txt"), b"m.txt moved\n").expect("the moved branch file");
    git(world.repo.as_path(), &["add", "--", "m.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=moved"],
    );
    let head: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let side_ref: &str = "refs/cli-git/kept/12";
    git(
        world.repo.as_path(),
        &["update-ref", side_ref, world.new_oid.as_str()],
    );
    let lock: std::path::PathBuf = world.git_dir.join("index.lock");
    std::fs::write(lock.as_path(), b"").expect("another program's index lock");
    let intent = MergeIntent {
        owner: dead_owner("saved-pull-waits-behind-index-lock"),
        repository_root: world.repo.clone(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: world.old_oid.clone(),
        new_oid: world.new_oid.clone(),
        side_ref: Some(String::from(side_ref)),
        carried: None,
        typed_ref: None,
        saved_behind_index_lock: true,
        conflict_paths: None,
    };
    let record = crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::write_merge_intent(
        world.git_dir.as_path(),
        &intent,
    )
    .expect("the saved pull record");
    let mut out: Vec<u8> = Vec::new();
    let action = a_branch_that_moved_awaiting(
        &place(&world),
        record.as_path(),
        &intent,
        head.as_str(),
        false,
        &mut out,
    )
    .await
    .expect("the saved pull waits");
    let said: String = String::from_utf8_lossy(out.as_slice()).into_owned();
    assert!(
        matches!(
            action,
            crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::MergeRecoveryAction::IndexHeld(_)
        ),
        "the saved pull stays waiting: {said}"
    );
    assert!(record.exists(), "the saved pull record stays: {said}");
    assert!(
        said.contains("waits for the index lock"),
        "the line says what it waits for: {said}"
    );
    std::fs::remove_file(lock.as_path()).expect("the lock goes");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(
        world.parent.as_path(),
    );
}

/// What:
///  Recovery reads a record again under its claim and settles the rewritten bytes.
/// Why:
///  A finisher that held the claim may have made the merge again and rewritten the record before releasing it.
#[test]
fn recovery_reads_a_record_again_under_its_claim() {
    let world: World = world("recovery-rereads-record-under-claim");
    std::fs::write(world.repo.join("m.txt"), b"m.txt moved\n").expect("the moved branch file");
    git(world.repo.as_path(), &["add", "--", "m.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=moved"],
    );
    let head: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let side_ref: &str = "refs/cli-git/kept/13";
    git(
        world.repo.as_path(),
        &["update-ref", side_ref, world.new_oid.as_str()],
    );
    let intent = MergeIntent {
        owner: dead_owner("recovery-rereads-record-under-claim"),
        repository_root: world.repo.clone(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: world.old_oid.clone(),
        new_oid: world.new_oid.clone(),
        side_ref: Some(String::from(side_ref)),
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
    let git_directory = world.git_dir.clone();
    let rewritten = intent.clone();
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::set(
        "recovery-owners-planned",
        std::rc::Rc::new(move || {
            let new_side_ref: &str = "refs/cli-git/kept/14";
            let fresh = MergeIntent {
                side_ref: Some(String::from(new_side_ref)),
                ..rewritten.clone()
            };
            crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::replace_merge_intent(
                git_directory.as_path(),
                &fresh,
            )
            .expect("the record rewritten under another finisher's claim");
        }),
    );
    let mut out: Vec<u8> = Vec::new();
    let settled = crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_records::recover_interrupted_merges(
        &place(&world),
        world.git_dir.as_path(),
        &mut out,
    );
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::clear();
    settled.expect("recovery");
    let said: String = String::from_utf8_lossy(out.as_slice()).into_owned();
    assert!(
        said.contains("refs/cli-git/kept/14"),
        "recovery settles the bytes written under the claim: {said}"
    );
    assert!(
        !said.contains("refs/cli-git/kept/13"),
        "recovery does not settle the bytes read before the claim: {said}"
    );
    assert!(!record.exists(), "the settled record goes: {said}");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(
        world.parent.as_path(),
    );
}
