//! What:
//!  Finishing a saved merge over the person's own edits:
//!  a branch another program moved away from,
//!  a private name a killed carry left,
//!  edits newer than the capture,
//!  carried onto the moved head,
//!  a save at the copy's path during the scan,
//!  and the ref a settle leaves naming the merge.
//! Why:
//!  The person's work in the paths a merge changes is what the carry exists for,
//!  so a settle either carries it or says where it kept it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(read('f.txt')).toContain(thePersonsLine); expect(refs()).toContain(sideRef);
//! ```

use super::super::*;
use super::fixtures::{
    World,
    an_earlier_releases_name,
    dead_owner,
    half_carried,
    place,
    record_with_a_capture,
    world,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
    intent_path,
    write_merge_intent,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::{
    IndexHeldAt,
    MergeRecoveryAction,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use std::path::PathBuf;

use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_records::recover_interrupted_merges;
/// What:
///  A branch another program moved away from the merge is settled,
///  and the person's captured edit comes back into its file.
/// Why:
///  `git merge-base --is-ancestor` says "no" with status 1 and nothing on standard error,
/// and the recovery read that from the failure text,
/// which holds only what Git printed,
/// so "the merge is not in the branch" was taken for a failure to read:
///  the merge exited 2,
///  every later command in the worktree exited 2 with the same record,
/// the person's edit was left only on a capture ref nothing names,
///  and the only way forward was to remove the record by hand
///  (a cross-vendor audit of alpha.10,
/// its third finding).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const capture = keepCapture(captureWork(['f.txt'])); record(capture); checkout('f.txt'); commit('other.txt', 'another tool'); const outcomes = await recover(...); expect(outcomes[0].action).toBe('branch-moved'); expect(read('f.txt')).toEqual(personBytes); expect(exists(record)).toBe(false);
/// ```
#[test]
fn a_branch_another_program_moved_away_from_the_merge_is_not_a_refusal() {
    let world: World = world("merge-recovery-branch-moved-away");
    let id: &str = "2a2a2a2a-0000-4000-8000-0000000000a2";
    let person: &[u8] = b"f.txt base\nthe person's line\n";
    std::fs::write(world.repo.join("f.txt"), person).expect("the person's edit");
    let context = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    let capture: crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture =
        crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_ref::keep_capture(
            &context,
            world.repo.as_path(),
            &crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_carry::capture_work(
                &context,
                world.repo.as_path(),
                &[b"f.txt".to_vec()],
            )
            .expect("the capture"),
        )
        .expect("kept");
    let record: PathBuf = record_with_a_capture(&world, id, &capture);
    // The clear the merge makes before Git's update, and then a commit another program makes on the branch.
    git(
        world.repo.as_path(),
        &["checkout", "--quiet", "--", "f.txt"],
    );
    std::fs::write(world.repo.join("other.txt"), b"another tool's file\n")
        .expect("the other program's file");
    git(world.repo.as_path(), &["add", "--", "other.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=another tool"],
    );
    let head: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    assert_ne!(
        head.trim(),
        world.new_oid,
        "the branch no longer names the merge"
    );
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("the command must not stop");
    let text: String = String::from_utf8(said).expect("the notices are UTF-8");
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::BranchMoved,
        "the move is settled, not refused: {text}"
    );
    assert_eq!(
        std::fs::read(world.repo.join("f.txt")).expect("f.txt"),
        person,
        "the person's edit is back in its file: {text}"
    );
    assert!(
        !record.exists(),
        "the record goes with the settled merge: {text}"
    );
    remove(world.parent.as_path());
}

/// What:
///  The name a killed carry wrote its bytes under is removed when the merge is finished,
///  so the worktree holds no half-applied result.
/// Why:
///  A kill between writing those bytes and renaming them into place leaves an untracked
///  `.cli-git-carry-*` file beside the path,
/// and nothing ended it:
/// later commands put the path back and exit 0,
/// and the copy stayed
///  for good (a cross-vendor audit of alpha.10,
/// its fifth finding).
///  The bytes are a temporary of the placing,
/// made again by the next carry and held in the object store either way,
/// so the name goes with the merge that wrote it and no other merge's does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const capture = halfCarried(world); private = carryName('f.txt', id); write(private, 'made again'); await recover(...); expect(exists(private)).toBe(false); expect(exists(record)).toBe(false);
/// ```
#[test]
fn a_private_name_a_killed_carry_left_is_removed_when_the_merge_finishes() {
    let world: World = world("merge-recovery-carry-name-left");
    let id: &str = "2b2b2b2b-0000-4000-8000-0000000000b2";
    let _capture: crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture = half_carried(&world, id);
    let record: PathBuf =
        crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::intent_path(world.git_dir.as_path(), id);
    let left: PathBuf = world.repo.join(format!(
        ".cli-git-carry-{}-{}-{}-0-1",
        crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_take_aside_names::name_key("f.txt"),
        crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_take_aside_names::name_key(id),
        std::process::id()
    ));
    std::fs::write(left.as_path(), b"f.txt feature\nthe person's line\n")
        .expect("the bytes the killed placing had written");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("recovery");
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::AlreadyLanded,
        "the merge is the branch's"
    );
    assert!(
        !record.exists(),
        "the record goes once the merge is finished"
    );
    assert!(
        !left.exists(),
        "the name a killed carry left goes with the merge that wrote it"
    );
    assert_eq!(
        std::fs::read(world.repo.join("f.txt")).expect("f.txt"),
        b"f.txt feature\n",
        "the file holds the merge's own bytes, which nothing proves are not a save made after a kill"
    );
    remove(world.parent.as_path());
}

/// What:
///  A merge saved behind an index lock that never began is installed when the lock is gone,
///  even though the person's own edits stand in the paths it changes,
///  and their work is carried into the file.
/// Why:
///  A merge that waits out a held `index.lock` saves itself on a ref and exits 0,
/// and the next command must finish it.
///  Where the person has unsaved edits in the merge's paths,
/// the finish refused for ever:
/// every command exited 0 with "was not finished ... was interrupted while Git updated these files",
/// the branch never advanced,
/// and the only ways offered were to discard the edit or to abandon the merge
/// (a cross-vendor audit of alpha.10,
/// its fourth finding).
///  The capture the record keeps holds the file's bytes and its mode,
/// so installing the merge over them loses nothing,
/// and the carry writes them back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = world(); write('f.txt', personEdit); const capture = keepCapture(captureWork(['f.txt'])); updateRef('refs/cli-git/kept/9', world.newOid); record({ carried: capture, sideRef: 'refs/cli-git/kept/9' }); const outcomes = await recover(...); expect(outcomes[0].action).toBe('completed'); expect(read('f.txt')).toEqual(merged); expect(exists(record)).toBe(false); expect(refExists('refs/cli-git/kept/9')).toBe(false);
/// ```
#[test]
fn a_saved_merge_over_the_persons_kept_edits_is_installed_and_carries_them() {
    let world: World = world("merge-recovery-saved-behind-a-lock");
    let id: &str = "2c2c2c2c-0000-4000-8000-0000000000c2";
    let side_ref: &str = "refs/cli-git/kept/9";
    std::fs::write(world.repo.join("f.txt"), b"f.txt base\nthe person's line\n")
        .expect("the person's edit");
    let context = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    let capture: crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture =
        crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_ref::keep_capture(
            &context,
            world.repo.as_path(),
            &crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_carry::capture_work(
                &context,
                world.repo.as_path(),
                &[b"f.txt".to_vec()],
            )
            .expect("the capture"),
        )
        .expect("kept");
    git(
        world.repo.as_path(),
        &["update-ref", side_ref, world.new_oid.as_str()],
    );
    let intent: MergeIntent = MergeIntent {
        owner: dead_owner(id),
        repository_root: world.repo.clone(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: world.old_oid.clone(),
        new_oid: world.new_oid.clone(),
        side_ref: Some(String::from(side_ref)),
        carried: Some(capture),
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
    let record: PathBuf = write_merge_intent(world.git_dir.as_path(), &intent).expect("the record");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("the command must not stop");
    let text: String = String::from_utf8(said).expect("the notices are UTF-8");
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::Completed,
        "the saved merge is finished: {text}"
    );
    assert_eq!(
        std::fs::read(world.repo.join("f.txt")).expect("f.txt"),
        b"f.txt feature\nthe person's line\n",
        "the merge's line and the person's line are both in the file: {text}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "refs/heads/main"]),
        world.new_oid,
        "the branch names the merge"
    );
    assert!(
        !record.exists(),
        "the record goes once the merge landed: {text}"
    );
    let kept_refs: String = git_text(
        world.repo.as_path(),
        &["for-each-ref", "--format=%(refname)", "refs/cli-git"],
    );
    assert!(
        !kept_refs.contains(side_ref),
        "the ref that kept the merge goes with the record: {kept_refs} {text}"
    );
    remove(world.parent.as_path());
}

/// What:
///  The same,
/// for a path whose bytes are newer than the capture the record saved:
///  nothing is written over them,
///  the saved commit stays on its ref,
///  and the line says what to run.
/// Why:
///  The capture holds the file as the merge found it,
/// and the person may have saved again since.
///  Installing the merge would take the file aside and remove it once the merge's content stood there,
/// so their newest bytes would be gone;
/// the record settles instead,
/// the merge's commit stays on its ref,
/// and the line names that ref and the `git merge` command that makes the merge on what the file holds now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const capture = keepCapture(captureWork(['f.txt'])); write('f.txt', newerEdit); updateRef('refs/cli-git/kept/9', newOid); record({ carried: capture, sideRef }); const outcomes = await recover(...); expect(outcomes[0].action).toBe('deferred'); expect(read('f.txt')).toEqual(newerEdit); expect(exists(record)).toBe(false); expect(refExists(sideRef)).toBe(true);
/// ```
#[test]
fn a_saved_merge_whose_paths_hold_edits_newer_than_its_capture_settles_and_names_the_ref() {
    let world: World = world("merge-recovery-saved-newer-edit");
    let id: &str = "2d2d2d2d-0000-4000-8000-0000000000d2";
    let side_ref: &str = "refs/cli-git/kept/10";
    let person: &[u8] = b"f.txt base\nthe person's line\ntheir later line\n";
    std::fs::write(world.repo.join("f.txt"), b"f.txt base\nthe person's line\n")
        .expect("the person's edit");
    let context = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    let capture: crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture =
        crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_ref::keep_capture(
            &context,
            world.repo.as_path(),
            &crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_carry::capture_work(
                &context,
                world.repo.as_path(),
                &[b"f.txt".to_vec()],
            )
            .expect("the capture"),
        )
        .expect("kept");
    // The save after the capture, which the merge cannot see.
    std::fs::write(world.repo.join("f.txt"), person).expect("the later save");
    git(
        world.repo.as_path(),
        &["update-ref", side_ref, world.new_oid.as_str()],
    );
    let intent: MergeIntent = MergeIntent {
        owner: dead_owner(id),
        repository_root: world.repo.clone(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: world.old_oid.clone(),
        new_oid: world.new_oid.clone(),
        side_ref: Some(String::from(side_ref)),
        carried: Some(capture),
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
    let record: PathBuf = write_merge_intent(world.git_dir.as_path(), &intent).expect("the record");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("the command must not stop");
    let text: String = String::from_utf8(said).expect("the notices are UTF-8");
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::DeferredRefused,
        "the merge settles, it does not refuse: {text}"
    );
    assert_eq!(
        std::fs::read(world.repo.join("f.txt")).expect("f.txt"),
        person,
        "the newer save is untouched: {text}"
    );
    assert!(
        !record.exists(),
        "the record goes, so no later command meets it again: {text}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "--verify", side_ref]),
        world.new_oid,
        "the saved merge commit stays on its ref: {text}"
    );
    assert!(
        text.contains(side_ref),
        "the line names the ref that keeps the merge: {text}"
    );
    assert!(
        text.contains(&format!("git merge {}", world.new_oid)),
        "the line says how to make the merge: {text}"
    );
    remove(world.parent.as_path());
}

/// What:
///  A merge that landed and was then built on carries the person's captured edit onto the moved head,
///  instead of reading the record it wrote before the head moved.
/// Why:
///  The reading of what Git's update left belongs to the instant of that update;
/// after another command commits on top of the merge,
///  every captured path holds that commit's file and no longer the entry the reading names,
/// so a carry that judged the moved head by the old reading left the person's line out of the file
///  and removed the record that named it.
/// The moved head is read here,
/// so the entry standing at the path is the one the carry judges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const capture = halfCarried(world); writeLandedRecord(...); commit('later head'); await recover(...); expect(read('f.txt')).toContain("the person's line");
/// ```
#[test]
fn a_merge_built_on_after_it_landed_carries_the_persons_edit_onto_the_moved_head() {
    let world: World = world("merge-recovery-carry-onto-stale-landed");
    let id: &str = "61616161-0000-4000-8000-000000000061";
    let _capture = half_carried(&world, id);
    let landed = crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_landed::landed_of(
        world.repo.as_path(),
        &[b"f.txt".to_vec()],
    );
    crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_landed::write_landed_record(
        world.git_dir.as_path(),
        id,
        landed.as_slice(),
    );
    std::fs::write(
        world.repo.join("f.txt"),
        b"f.txt written by the later commit\n",
    )
    .expect("the later edit");
    git(world.repo.as_path(), &["add", "--", "f.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=later head"],
    );
    let record = intent_path(world.git_dir.as_path(), id);
    let outcomes =
        recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut Vec::new())
            .expect("recovery");
    let after = std::fs::read(world.repo.join("f.txt")).expect("f.txt");
    assert!(
        String::from_utf8_lossy(after.as_slice()).contains("the person's line"),
        "the captured edit was neither carried nor left in a named copy: f.txt holds {after:?}, the record {} exists: {}",
        record.display(),
        record.exists()
    );
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::AlreadyLanded,
        "the merge landed and the moved head was carried onto"
    );
    remove(world.parent.as_path());
}

/// What:
///  A save at the copy's own path,
/// made after the bytes were compared,
/// keeps the copy.
/// Why:
///  The copy is removed because the file at its path holds the same bytes;
/// a save that arrives between that comparison and the
///  unlink leaves the copy the only name of the older uncommitted bytes,
/// so the last look before the removal asks the path again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write('f.txt', unique); write(aside, unique); keepCopy(aside); hooks.set('copy-scanned', () => write('f.txt', newer)); await recover(...); expect(exists(aside)).toBe(true);
/// ```
#[test]
fn a_save_at_the_copys_path_during_the_scan_keeps_the_copy() {
    let world: World = world("merge-recovery-copy-location-save");
    let location: PathBuf = world.repo.join("f.txt");
    let aside: PathBuf = an_earlier_releases_name(location.as_path());
    let unique: &[u8] = b"uncommitted bytes held only in these two entries\n";
    std::fs::write(location.as_path(), unique).expect("the location");
    std::fs::write(aside.as_path(), unique).expect("the copy");
    crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_kept_copies::keep_the_copy(
        world.git_dir.as_path(),
        location.as_path(),
        aside.as_path(),
    );
    let saved: PathBuf = location.clone();
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::set(
        "copy-scanned",
        std::rc::Rc::new(move || {
            std::fs::write(saved.as_path(), b"a newer save made during recovery\n")
                .expect("the concurrent save");
        }),
    );
    let attempted =
        recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut Vec::new());
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::clear();
    attempted.expect("recovery");
    let after = std::fs::read(location.as_path()).expect("the newer save");
    assert!(
        aside.exists(),
        "recovery deleted the only remaining name of the old uncommitted bytes, and the path holds {:?}",
        String::from_utf8_lossy(after.as_slice())
    );
    remove(world.parent.as_path());
}

/// What:
///  A saved merge settled over the person's newer edits leaves a ref that still names its commit.
/// Why:
///  The record goes and the line says the merge commit is kept on the side ref,
/// so a ref that another command repointed would leave the merge commit reachable by nothing and the line false:
/// the commit is kept on a name of this command's own while the record still exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// capture(); write('f.txt', newer); updateRef(sideRef, newOid); record(sideRef); updateRef(sideRef, oldOid); await recover(...); expect(for-each-ref --contains newOid).not.toBe('');
/// ```
#[test]
fn settling_a_saved_merge_keeps_a_ref_that_names_the_merge() {
    let world: World = world("merge-recovery-saved-merge-repointed-ref");
    let id: &str = "63636363-0000-4000-8000-000000000063";
    let side_ref: &str = "refs/cli-git/kept/63";
    std::fs::write(world.repo.join("f.txt"), b"f.txt base\nthe person's line\n")
        .expect("the captured edit");
    let context = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    let capture = crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_ref::keep_capture(
        &context,
        world.repo.as_path(),
        &crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_carry::capture_work(
            &context,
            world.repo.as_path(),
            &[b"f.txt".to_vec()],
        )
        .expect("the capture"),
    )
    .expect("kept");
    std::fs::write(
        world.repo.join("f.txt"),
        b"a newer edit after the capture\n",
    )
    .expect("the newer edit");
    git(
        world.repo.as_path(),
        &["update-ref", side_ref, world.new_oid.as_str()],
    );
    let intent: MergeIntent = MergeIntent {
        owner: dead_owner(id),
        repository_root: world.repo.clone(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: world.old_oid.clone(),
        new_oid: world.new_oid.clone(),
        side_ref: Some(String::from(side_ref)),
        carried: Some(capture),
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
    let record = write_merge_intent(world.git_dir.as_path(), &intent).expect("the record");
    git(
        world.repo.as_path(),
        &["update-ref", side_ref, world.old_oid.as_str()],
    );
    let outcomes =
        recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut Vec::new())
            .expect("recovery");
    let containing = git_text(
        world.repo.as_path(),
        &[
            "for-each-ref",
            "--format=%(refname)",
            "--contains",
            world.new_oid.as_str(),
        ],
    );
    assert!(
        !record.exists(),
        "the record goes, so no later command meets it again"
    );
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::DeferredRefused,
        "the merge is settled over the person's newer edit"
    );
    assert!(
        !containing.trim().is_empty(),
        "the saved merge commit {:?} has no ref after recovery removed its record",
        world.new_oid
    );
    remove(world.parent.as_path());
}

/// What:
///  A resumed put-back restores the person's captured edit after its steps,
///  even when that edit equals the merge's content.
/// Why:
///  Restoring first let the steps read the edit as the merge's file and write the old content over it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cut put-back with an edit equal to the merge's; recover; expect(read('f.txt')).toEqual(personBytes)
/// ```
#[test]
fn a_resumed_put_back_restores_an_edit_that_equals_the_merges_after_its_steps() {
    let world: World = world("merge-recovery-resumed-putback-edit-equals-merge");
    let id: &str = "4a4a4a4a-0000-4000-8000-0000000000aa";
    let side_ref: &str = "refs/cli-git/kept/aa";
    let person: &[u8] = b"f.txt feature\n";
    std::fs::write(world.repo.join("f.txt"), person)
        .expect("the person's edit equals the merge's file");
    let context = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    let capture: crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture =
        crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_ref::keep_capture(
            &context,
            world.repo.as_path(),
            &crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_carry::capture_work(
                &context,
                world.repo.as_path(),
                &[b"f.txt".to_vec()],
            )
            .expect("the capture"),
        )
        .expect("kept");
    git(
        world.repo.as_path(),
        &["checkout", "--quiet", "--", "f.txt"],
    );
    git(
        world.repo.as_path(),
        &[
            "read-tree",
            "-m",
            "-u",
            world.old_oid.as_str(),
            world.new_oid.as_str(),
        ],
    );
    git(
        world.repo.as_path(),
        &["update-ref", "--no-deref", side_ref, world.new_oid.as_str()],
    );
    let intent: MergeIntent = MergeIntent {
        owner: dead_owner(id),
        repository_root: world.repo.clone(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: world.old_oid.clone(),
        new_oid: world.new_oid.clone(),
        side_ref: Some(String::from(side_ref)),
        carried: Some(capture),
        typed_ref: None,
        saved_behind_index_lock: true,
        conflict_paths: None,
    };
    let record: PathBuf = write_merge_intent(world.git_dir.as_path(), &intent).expect("the record");
    crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::mark_install_started(record.as_path())
        .expect("the install marker");
    crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::mark_put_back_started(record.as_path())
        .expect("the putting-back marker");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("the resumed put-back finishes before the reference lock wait");
    let text: String = String::from_utf8_lossy(said.as_slice()).into_owned();
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::IndexHeld(IndexHeldAt {
            the_merges_entries_in_the_checkout: false,
            landed: false,
            branch_moved: false,
        }),
        "the saved merge waits whole after its steps: {text}"
    );
    assert_eq!(
        std::fs::read(world.repo.join("f.txt")).expect("f.txt"),
        person,
        "the person's edit is back in its file: {text}"
    );
    assert!(
        !crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::put_back_marker_exists(record.as_path()),
        "the putting-back marker is gone: {text}"
    );
    assert!(
        record.exists(),
        "the saved record stays for the next command"
    );
    remove(world.parent.as_path());
}

/// What:
///  A cut put-back whose branch moved is finished onto the moved head,
///  restores the person's captured edit,
///  and keeps the merge on its side ref.
/// Why:
///  A saved merge with begun files was refused for ever after the branch moved,
///  and the person's edit stayed out of its file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cut put-back with carried edit; branch moves; recover -> saved-branch-moved; f equals personBytes; sideRef holds merge
/// ```
#[test]
fn a_cut_put_back_after_the_branch_moved_restores_the_persons_edits_and_keeps_the_merge_on_its_side_ref()
 {
    let world: World = world("merge-recovery-cut-putback-branch-moved-carried");
    let id: &str = "4b4b4b4b-0000-4000-8000-0000000000bb";
    let side_ref: &str = "refs/cli-git/kept/bb";
    let person: &[u8] = b"f.txt base\nthe person's line\n";
    std::fs::write(world.repo.join("f.txt"), person).expect("the person's edit");
    let context = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    let capture: crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture =
        crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_ref::keep_capture(
            &context,
            world.repo.as_path(),
            &crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_carry::capture_work(
                &context,
                world.repo.as_path(),
                &[b"f.txt".to_vec()],
            )
            .expect("the capture"),
        )
        .expect("kept");
    git(
        world.repo.as_path(),
        &["checkout", "--quiet", "--", "f.txt"],
    );
    git(
        world.repo.as_path(),
        &[
            "read-tree",
            "-m",
            "-u",
            world.old_oid.as_str(),
            world.new_oid.as_str(),
        ],
    );
    git(
        world.repo.as_path(),
        &["update-ref", "--no-deref", side_ref, world.new_oid.as_str()],
    );
    let intent: MergeIntent = MergeIntent {
        owner: dead_owner(id),
        repository_root: world.repo.clone(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: world.old_oid.clone(),
        new_oid: world.new_oid.clone(),
        side_ref: Some(String::from(side_ref)),
        carried: Some(capture),
        typed_ref: None,
        saved_behind_index_lock: true,
        conflict_paths: None,
    };
    let record: PathBuf = write_merge_intent(world.git_dir.as_path(), &intent).expect("the record");
    crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::mark_install_started(record.as_path())
        .expect("the install marker");
    crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::mark_put_back_started(record.as_path())
        .expect("the putting-back marker");
    std::fs::write(world.repo.join("z.txt"), b"another command's file\n")
        .expect("the other command's file");
    git(world.repo.as_path(), &["add", "--", "z.txt"]);
    git(
        world.repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=another command",
            "--",
            "z.txt",
        ],
    );
    let moved: String = git_text(world.repo.as_path(), &["rev-parse", "main"]);
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("the cut put-back is finished onto the moved head");
    let text: String = String::from_utf8_lossy(said.as_slice()).into_owned();
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::SavedBranchMoved,
        "the saved merge is kept on its side ref: {text}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        moved,
        "the branch stays at the commit that moved it: {text}"
    );
    assert_eq!(
        std::fs::read(world.repo.join("f.txt")).expect("f.txt"),
        person,
        "the person's edit is back in its file: {text}"
    );
    assert_eq!(
        std::fs::read(world.repo.join("z.txt")).expect("z.txt"),
        b"another command's file\n",
        "the moved head's file stands: {text}"
    );
    assert!(
        !world.repo.join("dir/new.txt").exists(),
        "the merge's added file is gone: {text}"
    );
    assert_eq!(
        std::fs::read(world.repo.join("gone.txt")).expect("gone.txt"),
        b"gone.txt base\n",
        "the moved head's file is back: {text}"
    );
    assert!(
        !record.exists(),
        "the record goes once the put-back is finished: {text}"
    );
    assert!(
        !record.with_extension("putting-back").exists(),
        "the putting-back marker goes too: {text}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", side_ref]).trim(),
        world.new_oid,
        "the merge commit stays on its side ref: {text}"
    );
    remove(world.parent.as_path());
}

/// What:
///  A carry that fails after the merge landed stops the command and says the branch holds the merge.
///  It names where the edits are kept for a record with no side ref.
/// Why:
///  The refusal took the branch that lets a command go on.
///  It said this command wrote nothing of the merge,
///  while the branch already held the merge,
///  and the person's captured edits were only in the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const capture = halfCarried(world, id); write('.gitattributes', 'f.txt filter=broken'); config('filter.broken.clean', 'false'); config('filter.broken.required', 'true'); const refused = await recover(...).catch(e => e); expect(refused.message).toContain('holds the merge'); expect(refused.message).toContain(record); expect(exists(record)).toBe(true);
/// ```
#[test]
fn a_carry_that_fails_after_the_merge_landed_says_the_branch_holds_it_and_stops_the_command() {
    let world: World = world("merge-recovery-failed-carry-after-landing");
    let id: &str = "64646464-0000-4000-8000-000000000064";
    let capture = half_carried(&world, id);
    let record: PathBuf = intent_path(world.git_dir.as_path(), id);
    let reference: String = capture
        .reference
        .clone()
        .expect("the capture was kept on a ref");
    std::fs::write(world.repo.join(".gitattributes"), b"f.txt filter=broken\n")
        .expect("the attribute file");
    git(
        world.repo.as_path(),
        &["config", "filter.broken.clean", "false"],
    );
    git(
        world.repo.as_path(),
        &["config", "filter.broken.required", "true"],
    );
    let mut said: Vec<u8> = Vec::new();
    let refused = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect_err("a failed carry after the merge landed stops the command");
    assert!(
        refused.0.contains("holds the merge"),
        "it says the branch holds the merge: {}",
        refused.0
    );
    assert!(
        refused.0.contains(&world.new_oid) && refused.0.contains("refs/heads/main"),
        "it names the branch and the merge commit: {}",
        refused.0
    );
    assert!(
        refused.0.contains(record.to_string_lossy().as_ref()),
        "it names the record that keeps the edits: {}",
        refused.0
    );
    assert!(
        refused.0.contains(&reference),
        "it names the capture ref that holds their bytes: {}",
        refused.0
    );
    assert!(
        !refused.0.contains("wrote nothing of it"),
        "it never says this command wrote nothing of the merge: {}",
        refused.0
    );
    assert!(record.exists(), "the record keeps the edits: {}", refused.0);
    assert_eq!(
        std::fs::read(world.repo.join("f.txt")).expect("f.txt"),
        b"f.txt feature\n",
        "the merge's file stands until the carry can put the edits back: {}",
        refused.0
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        world.new_oid,
        "the branch holds the merge: {}",
        refused.0
    );
    let _ = std::fs::remove_file(world.repo.join(".gitattributes"));
    remove(world.parent.as_path());
}
