//! What:
//!  The merge a command saved beside an open merge,
//!  made again by the next command on the head the open merge concluded at:
//!  the clean making,
//!  the conflict that keeps today's ending,
//!  a name that is gone,
//!  the person's own bytes in the way,
//!  and a capture that leaves the ending alone.
//! Why:
//!  The owner decided on 2026-12-04 what this state ends in
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "After the open merge is concluded,
//!  the next git command merges the typed branch again"),
//!  issue 7290 gives a merge saved behind a held index lock the same ending,
//!  and every state neither covers keeps the ending the tool already has:
//!  the saved commit on its side ref,
//!  named.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(outcomes[0].action).toEqual('completed'); expect(await keptRefs()).toEqual([]);
//! ```

use super::fixtures::{
    A_CONTROLS_MERGE,
    World,
    dead_owner,
    place,
    saved_beside_an_open_merge_of,
    world,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
    MergeIntent,
    waiting_marker,
    write_merge_intent,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::{
    IndexHeldAt,
    MergeRecoveryAction,
    MergeRecoveryOutcome,
};
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merges_made_again_on_a_moved_target::make_saved_merges_again;
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_questions::WhereTheSavedMergesAre;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::index_writer_forward_stage_corrections::stage_corrections_in_the_private_index;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::notices_of_saved_merges_not_made_again::the_wait_of;
use std::ffi::OsString;
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_records::recover_interrupted_merges;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use std::path::{
    Path,
    PathBuf,
};

/// The side ref a control's saved merge is kept on.
const THE_SIDE_REF: &str = "refs/cli-git/kept/7";

/// The ref the control typed,
/// which the world's own `feature` branch holds.
const THE_TYPED_REF: &str = "refs/heads/feature";

/// What:
///  The commit that concludes the open merge,
///  which is an unrelated file in the branch,
///  and the commit the branch names after it.
/// Why:
///  The conclusion is what moves the branch the saved merge was computed on,
///  and it is the head the make-again is computed on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aConclusionOn(world, file): string { write(world.repo, file, 'concluded'); git(['add', file]); git(['commit', '--quiet', '-m', 'concluded']); return revParse('main'); }
/// ```
fn a_conclusion_on(
    world: &World,
    file: &str,
) -> String {
    std::fs::write(world.repo.join(file), b"concluded\n").expect("the conclusion's file");
    git(world.repo.as_path(), &["add", "--", file]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=concluded", "--", file],
    );
    return git_text(world.repo.as_path(), &["rev-parse", "main"]);
}

/// What:
///  What a command does with the records:
///  make again what can be,
///  then recover,
///  and hand back recovery's outcomes.
/// Why:
///  A saved merge whose target moved is made again by the step before recovery,
///  so a control of either ending runs both as a command does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recoverAsACommandDoes = async (world, said) => { makeSavedMergesAgain(where(world), said); return recover(world, said); };
/// ```
fn recover_as_a_command_does(
    world: &World,
    said: &mut Vec<u8>,
) -> Vec<MergeRecoveryOutcome> {
    let at = place(world);
    let environment: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    let _made: bool = make_saved_merges_again(
        &WhereTheSavedMergesAre {
            git: &at.git,
            root: world.repo.as_path(),
            git_dir: world.git_dir.as_path(),
            common_dir: world.git_dir.as_path(),
            repository: &[],
            environment: environment.as_slice(),
            write_corrections: &stage_corrections_in_the_private_index,
            say_wait_each_command: false,
        },
        said,
    );
    return recover_interrupted_merges(&at, world.git_dir.as_path(), said)
        .expect("the command goes on");
}

/// What:
///  Every record in the worktree's record folder,
///  as the next command would list them.
/// Why:
///  A record that stayed is one the next command settles again,
///  and the make-again removes it once the merge is in the branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordsLeft = (world) => readdir(world.gitDir + '/monochromatic-git-policy-cli-merges').filter((n) => n.endsWith('.json'));
/// ```
fn records_left(world: &World) -> Vec<PathBuf> {
    return crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::list_merge_intents(world.git_dir.as_path())
        .expect("the record folder");
}

/// What:
///  The side refs the worktree keeps,
///  read the way a person lists them.
/// Why:
///  A control that reads one ref by name cannot tell a ref that went from a Git that failed,
///  and the fixture's own Git refuses to answer for a ref that names nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keptRefs = (world) => git('for-each-ref', '--format=%(refname)', 'refs/cli-git/kept').split('\n').filter(Boolean);
/// ```
fn kept_refs(world: &World) -> Vec<String> {
    let listed: String = git_text(
        world.repo.as_path(),
        &["for-each-ref", "--format=%(refname)", "refs/cli-git/kept"],
    );
    return listed
        .lines()
        .map(|line| return line.trim().to_owned())
        .filter(|name| return !name.is_empty())
        .collect();
}

/// What:
///  A saved merge beside an open merge whose branch has moved is made again on the head it now names:
///  the branch names a merge of the branch that was typed,
///  the side ref goes with the record,
///  and the line says what was done.
/// Why:
///  That is the ending the owner chose for this state,
///  and it is the one the controls of the tool did not have before:
///  the record went,
///  the side ref stayed,
///  and the line said the merge could not land as it was saved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = savedBesideAnOpenMerge(world, id, side, 'refs/heads/feature'); const concluded = aConclusionOn(world, 'z.txt');
/// const outcomes = await recover(...); expect(outcomes[0].action).toEqual('completed');
/// expect(parents('main')).toEqual([concluded, await revParse('feature')]); expect(await keptRefs()).toEqual([]); expect(exists(record)).toBe(false);
/// ```
#[test]
fn a_saved_merge_is_made_again_on_the_head_the_branch_moved_to() {
    let world: World = world("merge-recovery-made-again");
    let record: PathBuf =
        saved_beside_an_open_merge_of(&world, A_CONTROLS_MERGE, THE_SIDE_REF, THE_TYPED_REF, false);
    let feature: String = git_text(world.repo.as_path(), &["rev-parse", "feature"]);
    let concluded: String = a_conclusion_on(&world, "z.txt");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_as_a_command_does(&world, &mut said);
    let text: String = String::from_utf8(said).expect("the notices are UTF-8");
    assert_eq!(outcomes[0].action, MergeRecoveryAction::Completed);
    assert!(
        text.contains(&format!("the merge saved on {THE_SIDE_REF} was made again")),
        "the line says the merge was made again: {text}"
    );
    assert!(
        text.contains("feature merges cleanly into what main now holds"),
        "the line names what was merged and where: {text}"
    );
    assert!(
        text.contains(world.new_oid.as_str()),
        "the line names the commit that was saved first: {text}"
    );
    let landed: String = git_text(world.repo.as_path(), &["rev-parse", "main"]);
    let parents: Vec<String> = git_text(
        world.repo.as_path(),
        &["rev-list", "--parents", "-n", "1", landed.as_str()],
    )
    .split_whitespace()
    .skip(1)
    .map(String::from)
    .collect();
    assert_eq!(
        parents,
        vec![concluded, feature],
        "the branch names a merge of the branch that was typed on the head the conclusion made"
    );
    assert!(
        kept_refs(&world).is_empty(),
        "the side ref went with the record"
    );
    assert!(
        world.repo.join("dir/new.txt").exists(),
        "the merge the person typed is in the checkout"
    );
    assert!(!record.exists(), "the record is gone");
    assert!(
        records_left(&world).is_empty(),
        "nothing is left for the next command to settle"
    );
    git(world.repo.as_path(), &["fsck", "--strict", "--no-dangling"]);
    remove(world.parent.as_path());
}

/// A saved merge whose message has a closing word before an issue reference is made again and prints the warning.
#[test]
fn a_saved_merge_with_a_closing_word_is_made_again_and_warns() {
    let world: World = world("merge-recovery-made-again-closing-word");
    let feature: String = git_text(world.repo.as_path(), &["rev-parse", "feature"]);
    let tree: String = git_text(
        world.repo.as_path(),
        &["rev-parse", format!("{}^{{tree}}", world.new_oid).as_str()],
    );
    let new_oid: String = git_text(
        world.repo.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            world.old_oid.as_str(),
            "-p",
            feature.as_str(),
            "-m",
            "Fixes #8",
        ],
    );
    git(
        world.repo.as_path(),
        &["update-ref", "--no-deref", THE_SIDE_REF, new_oid.as_str()],
    );
    let intent: MergeIntent = MergeIntent {
        owner: dead_owner(A_CONTROLS_MERGE),
        repository_root: world.repo.clone(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: world.old_oid.clone(),
        new_oid: new_oid.clone(),
        side_ref: Some(String::from(THE_SIDE_REF)),
        carried: None,
        typed_ref: Some(String::from(THE_TYPED_REF)),
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
    let record: PathBuf =
        write_merge_intent(world.git_dir.as_path(), &intent).expect("the record of a saved merge");
    let concluded: String = a_conclusion_on(&world, "z.txt");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_as_a_command_does(&world, &mut said);
    let text: String = String::from_utf8(said).expect("the notices are UTF-8");
    assert_eq!(outcomes[0].action, MergeRecoveryAction::Completed);
    assert!(
        text.contains("monochromatic-git-policy-cli: warning: The closing word \"Fixes\""),
        "the warning reaches the command's output: {text}"
    );
    assert!(
        text.contains("#8"),
        "the warning names the reference: {text}"
    );
    let landed: String = git_text(world.repo.as_path(), &["rev-parse", "main"]);
    let parents: Vec<String> = git_text(
        world.repo.as_path(),
        &["rev-list", "--parents", "-n", "1", landed.as_str()],
    )
    .split_whitespace()
    .skip(1)
    .map(String::from)
    .collect();
    assert_eq!(parents, vec![concluded, feature]);
    assert!(!record.exists(), "the record is gone");
    remove(world.parent.as_path());
}

/// What:
///  A saved merge whose branch would conflict with the head it moved to waits with its record kept,
///  says what it waits for and how to finish it,
///  and lands when the conflict is gone.
/// Why:
///  A conflict can be settled by another commit on the target,
///  so the next command tries again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = savedBesideAnOpenMerge(world, id, side, 'refs/heads/feature'); const concluded = aConclusionOn(world, 'f.txt');
/// const outcomes = await recover(...); expect(outcomes).toEqual([]); expect(exists(record)).toBe(true);
/// expect(revParse('main')).toEqual(concluded);
/// ```
#[test]
fn a_saved_merge_that_would_conflict_waits_with_its_record_kept() {
    let world: World = world("merge-recovery-made-again-conflict");
    let record: PathBuf =
        saved_beside_an_open_merge_of(&world, A_CONTROLS_MERGE, THE_SIDE_REF, THE_TYPED_REF, false);
    // The typed branch changes `f.txt`, so a conclusion that changes it too is what the second merge conflicts with.
    let concluded: String = a_conclusion_on(&world, "f.txt");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_as_a_command_does(&world, &mut said);
    let text: String = String::from_utf8(said).expect("the notices are UTF-8");
    assert!(
        outcomes.is_empty(),
        "the record waits and is not settled: {outcomes:?} {text}"
    );
    assert!(
        text.contains("still waits") && text.contains("conflicts") && text.contains("f.txt"),
        "why it waits is said: {text}"
    );
    assert!(
        text.contains("git merge ") && text.contains(world.new_oid.as_str()),
        "how to finish it is said: {text}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        concluded,
        "the branch was not moved"
    );
    assert_eq!(
        kept_refs(&world),
        vec![String::from(THE_SIDE_REF)],
        "the saved commit is still on its side ref"
    );
    assert!(record.exists(), "the record stays for the next command");
    remove(world.parent.as_path());
}

/// What:
///  A saved merge whose typed ref is gone keeps the ending the tool has,
///  and the record of a release before this one is the same case.
/// Why:
///  The owner's answer merges the branch that was typed again,
///  which no command can do for a name that resolves to nothing or for a record that names no name at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = savedBesideAnOpenMerge(world, id, side, 'refs/heads/feature'); git(['branch', '-D', 'feature']);
/// const concluded = aConclusionOn(world, 'z.txt'); const outcomes = await recover(...);
/// expect(outcomes[0].action).toEqual('saved-branch-moved'); expect(revParse('main')).toEqual(concluded);
/// ```
#[test]
fn a_saved_merge_whose_typed_ref_is_gone_stays_on_its_side_ref() {
    let world: World = world("merge-recovery-made-again-ref-gone");
    let record: PathBuf =
        saved_beside_an_open_merge_of(&world, A_CONTROLS_MERGE, THE_SIDE_REF, THE_TYPED_REF, false);
    git(
        world.repo.as_path(),
        &["branch", "--delete", "--force", "feature"],
    );
    let concluded: String = a_conclusion_on(&world, "z.txt");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_as_a_command_does(&world, &mut said);
    assert_eq!(outcomes[0].action, MergeRecoveryAction::SavedBranchMoved);
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        concluded,
        "the branch was not moved"
    );
    assert!(
        !record.exists(),
        "the record goes, so nothing stops the next command"
    );
    assert_eq!(
        kept_refs(&world),
        vec![String::from(THE_SIDE_REF)],
        "the saved commit is still on its side ref"
    );
    remove(world.parent.as_path());
}

/// What:
///  A saved merge that waited for a conflict lands as it was saved once the branch is set back to where it was.
/// Why:
///  Recovery passes over a record whose marker says that it waits,
///  so a marker that outlived its reason would keep the merge from landing for good,
///  and nothing would say so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recover(world); git(['reset', '--hard', savedOn]); expect(recover(world)[0].action).toBe('completed');
/// ```
#[test]
fn a_waiting_merge_lands_when_the_branch_is_back_where_the_merge_was_saved() {
    let world: World = world("merge-recovery-made-again-set-back");
    let record: PathBuf =
        saved_beside_an_open_merge_of(&world, A_CONTROLS_MERGE, THE_SIDE_REF, THE_TYPED_REF, false);
    let _concluded: String = a_conclusion_on(&world, "f.txt");
    let mut said: Vec<u8> = Vec::new();
    let waiting = recover_as_a_command_does(&world, &mut said);
    assert!(
        waiting.is_empty() && waiting_marker(record.as_path()).exists(),
        "the merge waits for the conflict: {waiting:?}"
    );
    git(
        world.repo.as_path(),
        &["reset", "--quiet", "--hard", world.old_oid.as_str()],
    );
    let outcomes = recover_as_a_command_does(&world, &mut said);
    let text: String = String::from_utf8(said).expect("the notices are UTF-8");
    assert_eq!(outcomes.len(), 1, "the saved merge is settled: {text}");
    assert_eq!(outcomes[0].action, MergeRecoveryAction::Completed);
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]).trim(),
        world.new_oid,
        "the branch holds the merge as it was saved"
    );
    assert!(!record.exists(), "the record is gone");
    remove(world.parent.as_path());
}

/// What:
///  Two commits that conflicted are not merged a second time while neither side moved.
/// Why:
///  Every command of the worktree would pay for that merge,
///  and a merge typed meanwhile would be told that another one is installing.
///  The marker is given words of its own here,
///  so a line that carries them was read and not worked out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(marker, read(marker).replace(why, 'words of the marker')); expect(makeAgain(world)).toContain('words of the marker');
/// ```
#[test]
fn a_conflict_is_not_worked_out_again_while_neither_side_moved() {
    let world: World = world("merge-recovery-made-again-unmoved");
    let record: PathBuf =
        saved_beside_an_open_merge_of(&world, A_CONTROLS_MERGE, THE_SIDE_REF, THE_TYPED_REF, false);
    let _concluded: String = a_conclusion_on(&world, "f.txt");
    let mut first: Vec<u8> = Vec::new();
    let _waiting = recover_as_a_command_does(&world, &mut first);
    let mut wait = the_wait_of(record.as_path()).expect("the marker of the conflict");
    assert!(
        wait.commits.is_some(),
        "the marker names the commits it was tried with: {wait:?}"
    );
    wait.why = String::from("words only this marker holds");
    std::fs::write(waiting_marker(record.as_path()), wait.as_text()).expect("the marker");
    let environment: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    let at = place(&world);
    let where_it_is: WhereTheSavedMergesAre<'_> = WhereTheSavedMergesAre {
        git: &at.git,
        root: world.repo.as_path(),
        git_dir: world.git_dir.as_path(),
        common_dir: world.git_dir.as_path(),
        repository: &[],
        environment: environment.as_slice(),
        write_corrections: &stage_corrections_in_the_private_index,
        say_wait_each_command: true,
    };
    let mut unmoved: Vec<u8> = Vec::new();
    let _none: bool = make_saved_merges_again(&where_it_is, &mut unmoved);
    let unmoved_text: String = String::from_utf8(unmoved).expect("the notices are UTF-8");
    assert!(
        unmoved_text.contains("words only this marker holds"),
        "the marker answers while neither side moved: {unmoved_text}"
    );
    let _later: String = a_conclusion_on(&world, "y.txt");
    let mut moved: Vec<u8> = Vec::new();
    let _still_none: bool = make_saved_merges_again(&where_it_is, &mut moved);
    let moved_text: String = String::from_utf8(moved).expect("the notices are UTF-8");
    assert!(
        moved_text.contains("conflicts") && !moved_text.contains("words only this marker holds"),
        "a branch that moved is merged again: {moved_text}"
    );
    assert!(record.exists(), "the merge still waits");
    remove(world.parent.as_path());
}

/// What:
///  A typed branch that was set back leaves the saved merge on its side ref and says so.
/// Why:
///  The branch then names only commits the target holds,
///  so nothing but the side ref names the commit that was to be merged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// git(['branch', '--force', 'feature', savedOn]); recover(world); expect(keptRefs(world)).toEqual([THE_SIDE_REF]);
/// ```
#[test]
fn a_typed_branch_that_was_set_back_leaves_the_merge_on_its_side_ref() {
    let world: World = world("merge-recovery-made-again-typed-set-back");
    let record: PathBuf =
        saved_beside_an_open_merge_of(&world, A_CONTROLS_MERGE, THE_SIDE_REF, THE_TYPED_REF, false);
    git(
        world.repo.as_path(),
        &["branch", "--force", "feature", world.old_oid.as_str()],
    );
    let concluded: String = a_conclusion_on(&world, "z.txt");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_as_a_command_does(&world, &mut said);
    let text: String = String::from_utf8(said).expect("the notices are UTF-8");
    assert!(text.contains("was set back"), "it is said: {text}");
    assert_eq!(outcomes.len(), 1, "the record is settled: {text}");
    assert_eq!(outcomes[0].action, MergeRecoveryAction::SavedBranchMoved);
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        concluded,
        "the branch was not moved"
    );
    assert_eq!(
        kept_refs(&world),
        vec![String::from(THE_SIDE_REF)],
        "the saved commit is still on its side ref"
    );
    assert!(!record.exists(), "the record is gone");
    remove(world.parent.as_path());
}

/// What:
///  A record that names no ref that was typed keeps the ending the tool has,
///  which is what a record written by the release before this one gets.
/// Why:
///  The name the make-again resolves is the one field a record of version 2 does not carry,
///  and a merge nothing can be made again for stays where it was saved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = savedBesideAnOpenMerge(world, id, side); const concluded = aConclusionOn(world, 'z.txt');
/// const outcomes = await recover(...); expect(outcomes[0].action).toEqual('saved-branch-moved'); expect(revParse('main')).toEqual(concluded);
/// ```
#[test]
fn a_record_that_names_no_typed_ref_stays_on_its_side_ref() {
    let world: World = world("merge-recovery-made-again-no-ref");
    git(
        world.repo.as_path(),
        &[
            "update-ref",
            "--no-deref",
            THE_SIDE_REF,
            world.new_oid.as_str(),
        ],
    );
    let intent: MergeIntent = MergeIntent {
        owner: dead_owner(A_CONTROLS_MERGE),
        repository_root: world.repo.clone(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: world.old_oid.clone(),
        new_oid: world.new_oid.clone(),
        side_ref: Some(String::from(THE_SIDE_REF)),
        carried: None,
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
    let record: PathBuf =
        write_merge_intent(world.git_dir.as_path(), &intent).expect("the record of a saved merge");
    let concluded: String = a_conclusion_on(&world, "z.txt");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_as_a_command_does(&world, &mut said);
    assert_eq!(outcomes[0].action, MergeRecoveryAction::SavedBranchMoved);
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        concluded,
        "the branch was not moved"
    );
    assert!(!record.exists(), "the record is gone");
    remove(world.parent.as_path());
}

/// What:
///  A saved merge whose second merge would write over a path holding the person's own bytes keeps the ending the
///  tool has,
///  and their bytes are still there.
/// Why:
///  No merge of this command writes over the person's own work,
///  and the put-back the ending the tool has performs leaves those bytes where they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = savedBesideAnOpenMerge(world, id, side, 'refs/heads/feature'); const concluded = aConclusionOn(world, 'z.txt');
/// write(world.repo, 'f.txt', 'the person');
/// const outcomes = await recover(...); expect(outcomes[0].action).toEqual('saved-branch-moved'); expect(read('f.txt')).toEqual('the person');
/// ```
#[test]
fn a_saved_merge_over_the_persons_own_bytes_stays_on_its_side_ref() {
    let world: World = world("merge-recovery-made-again-personal-bytes");
    let record: PathBuf =
        saved_beside_an_open_merge_of(&world, A_CONTROLS_MERGE, THE_SIDE_REF, THE_TYPED_REF, false);
    let concluded: String = a_conclusion_on(&world, "z.txt");
    std::fs::write(world.repo.join("f.txt"), b"the person's own line\n")
        .expect("the person's file");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_as_a_command_does(&world, &mut said);
    let text: String = String::from_utf8(said).expect("the notices are UTF-8");
    assert!(
        outcomes.is_empty(),
        "the record waits and is not settled: {outcomes:?} {text}"
    );
    assert!(
        text.contains("still waits") && text.contains("uncommitted changes"),
        "why it waits is said: {text}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        concluded,
        "the branch was not moved"
    );
    assert_eq!(
        std::fs::read_to_string(world.repo.join("f.txt")).expect("the person's file"),
        "the person's own line\n",
        "their bytes are exactly where they were"
    );
    assert!(record.exists(), "the record stays for the next command");
    assert_eq!(kept_refs(&world), vec![String::from(THE_SIDE_REF)]);
    remove(world.parent.as_path());
}

/// What:
///  A saved merge whose record captured the person's own work leaves the ending to the tool,
///  because the put-back of those bytes is what that ending does.
/// Why:
///  The make-again would write the merge's paths over a capture's bytes,
///  and the owner's writing about a lock that kept them is the ending that puts them back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = savedBesideAnOpenMerge(world, id, side, 'refs/heads/feature', capture); const concluded = aConclusionOn(world, 'z.txt');
/// const outcomes = await recover(...); expect(outcomes[0].action).toEqual('saved-branch-moved'); expect(revParse('main')).toEqual(concluded);
/// ```
#[test]
fn a_saved_merge_that_captured_the_persons_work_stays_on_its_side_ref() {
    let world: World = world("merge-recovery-made-again-capture");
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    std::fs::write(world.repo.join("f.txt"), b"the person's own line\n")
        .expect("the person's file");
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
        &[
            "update-ref",
            "--no-deref",
            THE_SIDE_REF,
            world.new_oid.as_str(),
        ],
    );
    let intent: MergeIntent = MergeIntent {
        owner: dead_owner(A_CONTROLS_MERGE),
        repository_root: world.repo.clone(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: world.old_oid.clone(),
        new_oid: world.new_oid.clone(),
        side_ref: Some(String::from(THE_SIDE_REF)),
        carried: Some(capture),
        typed_ref: Some(String::from(THE_TYPED_REF)),
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
    let record: PathBuf =
        write_merge_intent(world.git_dir.as_path(), &intent).expect("the record of a saved merge");
    let concluded: String = a_conclusion_on(&world, "z.txt");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_as_a_command_does(&world, &mut said);
    assert_eq!(outcomes[0].action, MergeRecoveryAction::SavedBranchMoved);
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        concluded,
        "the branch was not moved"
    );
    assert!(!record.exists(), "the record is gone");
    remove(world.parent.as_path());
}
/// What:
///  Capture the person's work at `f.txt`,
///  put the branch's content back as the merge's clear does,
///  save the merge over it on its side ref,
///  move `main` past that merge,
///  and recover as the next command does.
/// Why:
///  The deletion controls differ only in what they did to `f.txt` before the capture,
///  and all of them end through the saved merge being made again or kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [concluded, record, outcomes, said] = recoverASavedMergeOverCapturedF(world);
/// ```
fn recover_a_saved_merge_over_captured_f(
    world: &World
) -> (String, PathBuf, Vec<MergeRecoveryOutcome>, String) {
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
    // The clear before Git's update puts the branch's content back in the file and index, so the saved merge
    // left the checkout clean before its branch moved and the capture is the only holder of the person's work.
    std::fs::write(world.repo.join("f.txt"), b"f.txt base\n").expect("the branch's file");
    git(world.repo.as_path(), &["add", "--", "f.txt"]);
    git(
        world.repo.as_path(),
        &[
            "update-ref",
            "--no-deref",
            THE_SIDE_REF,
            world.new_oid.as_str(),
        ],
    );
    let intent: MergeIntent = MergeIntent {
        owner: dead_owner(A_CONTROLS_MERGE),
        repository_root: world.repo.clone(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: world.old_oid.clone(),
        new_oid: world.new_oid.clone(),
        side_ref: Some(String::from(THE_SIDE_REF)),
        carried: Some(capture),
        typed_ref: Some(String::from(THE_TYPED_REF)),
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
    let record: PathBuf =
        write_merge_intent(world.git_dir.as_path(), &intent).expect("the record of a saved merge");
    let concluded: String = a_conclusion_on(world, "z.txt");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_as_a_command_does(world, &mut said);
    let text: String = String::from_utf8(said).expect("the notices are UTF-8");
    return (concluded, record, outcomes, text);
}

/// What:
///  A saved merge over a file the person deleted only in the worktree is not made again,
///  and the deletion stays unstaged.
/// Why:
///  The capture's absent worktree layer is the person's work while the moved head still holds the path,
///  and making the merge again would put the file back without a word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = world('merge-recovery-made-again-keeps-worktree-deletion');
/// rm(world.repo + '/f.txt'); const [concluded, record, outcomes, said] = recover(world);
/// expect(outcomes[0].action).toBe('saved-branch-moved'); expect(repo + '/f.txt').not.toExist(); expect(status('f.txt')).toBe(' D f.txt');
/// ```
#[test]
fn a_saved_merge_over_a_worktree_deletion_is_not_made_again() {
    let world: World = world("merge-recovery-made-again-keeps-worktree-deletion");
    std::fs::remove_file(world.repo.join("f.txt"))
        .expect("the person deletes f.txt from the worktree");
    let (concluded, record, outcomes, text) = recover_a_saved_merge_over_captured_f(&world);
    assert_eq!(outcomes.len(), 1, "the saved merge is settled: {text}");
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::SavedBranchMoved,
        "the merge is not made again: {text}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        concluded,
        "the branch was not moved"
    );
    assert!(!world.repo.join("f.txt").exists(), "the file stays deleted");
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["status", "--porcelain=v1", "--", "f.txt"]
        ),
        " D f.txt",
        "the deletion stays only in the worktree"
    );
    assert!(
        !record.exists(),
        "the record is gone after the capture is restored"
    );
    assert_eq!(
        kept_refs(&world),
        vec![String::from(THE_SIDE_REF)],
        "the saved commit stays on its side ref"
    );
    remove(world.parent.as_path());
}

/// What:
///  A saved merge over a file the person deleted in the worktree and staged is not made again,
///  and the deletion stays staged.
/// Why:
///  Both captured layers are absent,
///  and an absent layer differs from the moved head's entry for the path,
///  so the deletion is work to keep rather than nothing taken aside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = world('merge-recovery-made-again-keeps-staged-deletion');
/// gitRm(world.repo, 'f.txt'); const [concluded, record, outcomes, said] = recover(world);
/// expect(outcomes[0].action).toBe('saved-branch-moved'); expect(status('f.txt')).toBe('D  f.txt');
/// ```
#[test]
fn a_saved_merge_over_a_staged_deletion_is_not_made_again() {
    let world: World = world("merge-recovery-made-again-keeps-staged-deletion");
    git(world.repo.as_path(), &["rm", "--quiet", "--", "f.txt"]);
    let (concluded, record, outcomes, text) = recover_a_saved_merge_over_captured_f(&world);
    assert_eq!(outcomes.len(), 1, "the saved merge is settled: {text}");
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::SavedBranchMoved,
        "the merge is not made again: {text}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        concluded,
        "the branch was not moved"
    );
    assert!(!world.repo.join("f.txt").exists(), "the file stays deleted");
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["status", "--porcelain=v1", "--", "f.txt"]
        ),
        "D  f.txt",
        "the deletion stays staged"
    );
    assert!(
        !record.exists(),
        "the record is gone after the capture is restored"
    );
    assert_eq!(
        kept_refs(&world),
        vec![String::from(THE_SIDE_REF)],
        "the saved commit stays on its side ref"
    );
    remove(world.parent.as_path());
}

/// What:
///  A saved merge over a file whose worktree layer and index layer differ,
///  a staged deletion with the file still in the worktree,
///  is not made again and keeps both layers apart.
/// Why:
///  The matching worktree layer is dropped while the absent index layer differs from the moved head,
///  and making the merge again would put the index entry back without a word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = world('merge-recovery-made-again-keeps-two-layers-apart');
/// gitRmCached(world.repo, 'f.txt'); const [concluded, record, outcomes, said] = recover(world);
/// expect(outcomes[0].action).toBe('saved-branch-moved'); expect(read('f.txt')).toBe('f.txt base\n'); expect(status('f.txt')).toBe('D  f.txt');
/// ```
#[test]
fn a_saved_merge_over_two_differing_layers_is_not_made_again() {
    let world: World = world("merge-recovery-made-again-keeps-two-layers-apart");
    git(
        world.repo.as_path(),
        &["rm", "--quiet", "--cached", "--", "f.txt"],
    );
    let (concluded, record, outcomes, text) = recover_a_saved_merge_over_captured_f(&world);
    assert_eq!(outcomes.len(), 1, "the saved merge is settled: {text}");
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::SavedBranchMoved,
        "the merge is not made again: {text}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        concluded,
        "the branch was not moved"
    );
    assert_eq!(
        std::fs::read_to_string(world.repo.join("f.txt")).expect("the worktree file"),
        "f.txt base\n",
        "the worktree layer stays as it was"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &[
                "status",
                "--porcelain=v1",
                "--untracked-files=no",
                "--",
                "f.txt"
            ]
        ),
        "D  f.txt",
        "the index layer stays deleted"
    );
    assert!(
        !record.exists(),
        "the record is gone after the capture is restored"
    );
    assert_eq!(
        kept_refs(&world),
        vec![String::from(THE_SIDE_REF)],
        "the saved commit stays on its side ref"
    );
    remove(world.parent.as_path());
}

/// A branch that moved after the pass before recovery looked leaves the saved merge waiting,
/// and the next command makes it again.
#[test]
fn a_saved_merge_the_branch_moved_past_after_the_pass_waits_for_the_next_command() {
    let world: World = world("merge-recovery-made-again-moved-after-the-pass");
    let record: PathBuf =
        saved_beside_an_open_merge_of(&world, A_CONTROLS_MERGE, THE_SIDE_REF, THE_TYPED_REF, false);
    let _concluded: String = a_conclusion_on(&world, "z.txt");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("the command goes on");
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::IndexHeld(IndexHeldAt {
            the_merges_entries_in_the_checkout: false,
            landed: false,
            branch_moved: true,
        })
    );
    assert!(record.exists(), "the merge is still saved");
    let next = recover_as_a_command_does(&world, &mut said);
    assert_eq!(next[0].action, MergeRecoveryAction::Completed);
    assert!(!record.exists(), "the record is gone");
    remove(world.parent.as_path());
}

/// A Git process that cannot start leaves the saved merge waiting,
/// says what it waits for once,
/// and does not end the record.
#[test]
fn a_saved_merge_waits_when_a_git_process_cannot_start() {
    let world: World = world("merge-recovery-made-again-git-missing");
    let record: PathBuf =
        saved_beside_an_open_merge_of(&world, A_CONTROLS_MERGE, THE_SIDE_REF, THE_TYPED_REF, true);
    let _concluded: String = a_conclusion_on(&world, "z.txt");
    let at = place(&world);
    let mut git: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext = at.git.clone();
    git.real_git = world.parent.join("no-git-program");
    let environment: Vec<(OsString, OsString)> = Vec::new();
    let where_it_is: WhereTheSavedMergesAre<'_> = WhereTheSavedMergesAre {
        git: &git,
        root: world.repo.as_path(),
        git_dir: world.git_dir.as_path(),
        common_dir: world.git_dir.as_path(),
        repository: &[],
        environment: environment.as_slice(),
        write_corrections: &stage_corrections_in_the_private_index,
        say_wait_each_command: false,
    };
    let mut said: Vec<u8> = Vec::new();
    let _made: bool = make_saved_merges_again(&where_it_is, &mut said);
    let text: String = String::from_utf8(said).expect("the notices are UTF-8");
    assert!(
        text.contains("still waits") && text.contains("Git process"),
        "the line says what it waits for: {text}"
    );
    assert!(
        !text.contains("was not made again"),
        "the merge is not ended for good: {text}"
    );
    assert!(record.exists(), "the record stays for the next command");
    let mut again: Vec<u8> = Vec::new();
    let _made_again: bool = make_saved_merges_again(&where_it_is, &mut again);
    let again_text: String = String::from_utf8(again).expect("the notices are UTF-8");
    assert!(
        !again_text.contains("still waits") && text.contains("Git process"),
        "the wait line is not repeated by every command: {again_text}"
    );
    assert!(record.exists(), "the record still waits");
    remove(world.parent.as_path());
}

/// What:
///  A Git refusal that carries the words of a start failure ends the record,
///  and a start failure whose words do not say so waits.
/// Why:
///  What happened to the Git process decides the ending,
///  never the words it printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(fromGitAnswer(refused('could not start'))).toEqual(not(...)); expect(fromGitAnswer(couldNotStart('gone'))).toEqual(wait(...));
/// ```
#[test]
fn the_kind_of_a_git_failure_decides_and_its_words_do_not() {
    use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::GitAnswerFailure;
    use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_commit::again_stop_from_a_git_failure;
    let refused = again_stop_from_a_git_failure(GitAnswerFailure::Refused(String::from(
        "a message that says could not start",
    )));
    assert!(
        matches!(refused, crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_questions::AgainStop::Not(text) if text.contains("could not start")),
        "a refusal ends the record whatever its words are"
    );
    let start = again_stop_from_a_git_failure(GitAnswerFailure::CouldNotStart(String::from(
        "no such file",
    )));
    assert!(
        matches!(start, crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::saved_merge_made_again_questions::AgainStop::Wait(text) if text.contains("no such file")),
        "a start failure waits whatever its words are"
    );
}

/// What:
///  A saved merge waiting on a conflict is said once at a command that does not move the branch,
///  and again at every command that moves or publishes it.
/// Why:
///  The person whose branch it is needs the line at each command that changes that branch,
///  while other commands do not repeat it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const w = conflictWorld(); expect(run(w, false).includes('still waits')).toBe(true); expect(run(w, false).includes('still waits')).toBe(false); expect(run(w, true).includes('still waits')).toBe(true); expect(run(w, true).includes('still waits')).toBe(true);
/// ```
#[test]
fn a_waiting_saved_merge_is_said_again_at_every_move_and_publish() {
    let world: World = world("merge-recovery-made-again-wait-repeat");
    let record: PathBuf =
        saved_beside_an_open_merge_of(&world, A_CONTROLS_MERGE, THE_SIDE_REF, THE_TYPED_REF, true);
    let _concluded: String = a_conclusion_on(&world, "f.txt");
    let at = place(&world);
    let environment: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    let say_each = |each: bool| -> String {
        let mut said: Vec<u8> = Vec::new();
        let _made: bool = make_saved_merges_again(
            &WhereTheSavedMergesAre {
                git: &at.git,
                root: world.repo.as_path(),
                git_dir: world.git_dir.as_path(),
                common_dir: world.git_dir.as_path(),
                repository: &[],
                environment: environment.as_slice(),
                write_corrections: &stage_corrections_in_the_private_index,
                say_wait_each_command: each,
            },
            &mut said,
        );
        return String::from_utf8(said).expect("the notices are UTF-8");
    };
    let first: String = say_each(false);
    let second: String = say_each(false);
    let moved_one: String = say_each(true);
    let moved_two: String = say_each(true);
    assert!(
        first.contains("still waits"),
        "the first command says it: {first}"
    );
    assert!(
        !second.contains("still waits"),
        "another command does not repeat it: {second}"
    );
    assert!(
        moved_one.contains("still waits"),
        "a moving command says it: {moved_one}"
    );
    assert!(
        moved_two.contains("still waits"),
        "the next moving command says it again: {moved_two}"
    );
    assert!(record.exists(), "the record stays");
    remove(world.parent.as_path());
}

/// What:
///  A stand-in Git that answers 128 to the lookup of one name and runs the real Git otherwise.
/// Why:
///  Exit 128 is a failed question,
///  not a name that is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shim = (parent, name) => executable(parent + '/git-answers-128', `#!/bin/sh\nfor a in "$@"; do [ "$a" = '${name}' ] && exit 128; done\nexec ${REAL_GIT} "$@"`);
/// ```
fn git_that_answers_128_for(
    parent: &Path,
    name: &str,
) -> PathBuf {
    let shim: PathBuf = parent.join("git-answers-128");
    let script: String = format!(
        "#!/bin/sh\nfor argument in \"$@\"; do\n  if [ \"$argument\" = '{name}' ]; then\n    exit 128\n  fi\ndone\nexec {REAL_GIT} \"$@\"\n",
        REAL_GIT = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT,
        name = name
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(shim.as_path(), script.as_bytes());
    return shim;
}

/// What:
///  A Git stand-in that refuses to delete one side ref for the first attempt only.
/// Why:
///  A deletion another command's lock blocked must leave the record for the next command to retry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shim = (parent, ref) => executable(parent + '/git-refuses-delete', `#!/bin/sh\nfor a in "$@"; do [ "$a" = update-ref ] && ... exit 1; done\nexec ${REAL_GIT} "$@"`);
/// ```
fn git_that_refuses_the_side_deletion(parent: &Path) -> PathBuf {
    let shim: PathBuf = parent.join("git-refuses-side-delete");
    let script: String = format!(
        "#!/bin/sh\ndeletes=no\nfor argument in \"$@\"; do\n  if [ \"$argument\" = update-ref ]; then\n    deletes=yes\n  fi\ndone\nif [ \"$deletes\" = yes ]; then\n  exit 1\nfi\nexec {REAL_GIT} \"$@\"\n",
        REAL_GIT = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(shim.as_path(), script.as_bytes());
    return shim;
}

/// What:
///  A lookup that exits 128 leaves the record and the side ref alone.
/// Why:
///  Only exit 1 means the person gave the saved merge up;
///  a failed question must not forget the merge without a word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = savedWorld(); conclude(); const shim = answers128(world, THE_SIDE_REF); makeAgain(shim); expect(exists(record)).toBe(true); expect(revParse(THE_SIDE_REF)).toEqual(world.newOid);
/// ```
#[test]
fn a_failed_lookup_of_the_side_ref_leaves_the_record_and_the_ref() {
    let world: World = world("merge-recovery-made-again-lookup-128");
    let record: PathBuf =
        saved_beside_an_open_merge_of(&world, A_CONTROLS_MERGE, THE_SIDE_REF, THE_TYPED_REF, true);
    let _concluded: String = a_conclusion_on(&world, "z.txt");
    // The merge was already offered for giving up, so a side ref that is gone would end its record:
    // without this marker the record stays whatever the lookup says, and the control proves nothing.
    std::fs::write(waiting_marker(record.as_path()), b"").expect("the marker of a waiting merge");
    let shim: PathBuf = git_that_answers_128_for(world.parent.as_path(), THE_SIDE_REF);
    let at = place(&world);
    let mut git = at.git.clone();
    git.real_git = shim;
    let environment: Vec<(OsString, OsString)> = Vec::new();
    let mut said: Vec<u8> = Vec::new();
    let _made: bool = make_saved_merges_again(
        &WhereTheSavedMergesAre {
            git: &git,
            root: world.repo.as_path(),
            git_dir: world.git_dir.as_path(),
            common_dir: world.git_dir.as_path(),
            repository: &[],
            environment: environment.as_slice(),
            write_corrections: &stage_corrections_in_the_private_index,
            say_wait_each_command: false,
        },
        &mut said,
    );
    assert!(record.exists(), "the record stays when the lookup failed");
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", THE_SIDE_REF]).trim(),
        world.new_oid,
        "the side ref stays when the lookup failed"
    );
    remove(world.parent.as_path());
}

/// What:
///  A side ref deletion that fails leaves the record and the ref for the next command,
///  and the next command with a working Git deletes both.
/// Why:
///  The record goes only if the side ref could be deleted or is gone;
///  no name may be left that nothing speaks of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = savedWorld(); setMainToSavedMerge(); makeAgain(refusingShim); expect(exists(record)).toBe(true); expect(revParse(THE_SIDE_REF)).toEqual(world.newOid); makeAgain(real); expect(exists(record)).toBe(false); expect(sideRefGone()).toBe(true);
/// ```
#[test]
fn a_side_ref_that_could_not_be_deleted_keeps_the_record_for_the_next_command() {
    let world: World = world("merge-recovery-made-again-side-delete-fails");
    let record: PathBuf =
        saved_beside_an_open_merge_of(&world, A_CONTROLS_MERGE, THE_SIDE_REF, THE_TYPED_REF, true);
    git(
        world.repo.as_path(),
        &["update-ref", "refs/heads/main", world.new_oid.as_str()],
    );
    let tree: String = git_text(
        world.repo.as_path(),
        &["rev-parse", format!("{}^{{tree}}", world.new_oid).as_str()],
    );
    let later: String = git_text(
        world.repo.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            world.new_oid.as_str(),
            "-m",
            "after the hand merge",
        ],
    );
    git(
        world.repo.as_path(),
        &["update-ref", "refs/heads/main", later.as_str()],
    );
    let shim: PathBuf = git_that_refuses_the_side_deletion(world.parent.as_path());
    let at = place(&world);
    let mut git = at.git.clone();
    git.real_git = shim;
    let environment: Vec<(OsString, OsString)> = Vec::new();
    let mut said: Vec<u8> = Vec::new();
    let _made: bool = make_saved_merges_again(
        &WhereTheSavedMergesAre {
            git: &git,
            root: world.repo.as_path(),
            git_dir: world.git_dir.as_path(),
            common_dir: world.git_dir.as_path(),
            repository: &[],
            environment: environment.as_slice(),
            write_corrections: &stage_corrections_in_the_private_index,
            say_wait_each_command: false,
        },
        &mut said,
    );
    assert!(
        record.exists(),
        "the record stays when the side ref could not be deleted"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", THE_SIDE_REF]).trim(),
        world.new_oid,
        "the side ref still stands"
    );
    let mut again: Vec<u8> = Vec::new();
    let _made_again: bool = make_saved_merges_again(
        &WhereTheSavedMergesAre {
            git: &at.git,
            root: world.repo.as_path(),
            git_dir: world.git_dir.as_path(),
            common_dir: world.git_dir.as_path(),
            repository: &[],
            environment: environment.as_slice(),
            write_corrections: &stage_corrections_in_the_private_index,
            say_wait_each_command: false,
        },
        &mut again,
    );
    assert!(!record.exists(), "the next command removes the record");
    assert!(
        !record.with_extension("waiting").exists(),
        "the wait marker goes with it"
    );
    assert_eq!(
        kept_refs(&world),
        Vec::<String>::new(),
        "no side ref is left"
    );
    remove(world.parent.as_path());
}

/// What:
///  A cut put-back whose branch moved is finished onto the moved head before the saved merge is made again,
///  so the saved merge lands on the head that moved instead of calling the merge's own files the person's changes.
/// Why:
///  The make-again pass met the old merge's leftover files as uncommitted changes and left the put-back unfinished for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cut put-back with no carried edits; branch moves; first command finishes put-back, second makes merge again and lands it
/// ```
#[test]
fn a_cut_put_back_after_the_branch_moved_is_finished_before_the_saved_merge_is_made_again() {
    let world: World = world("merge-recovery-cut-putback-branch-moved");
    let record: PathBuf = {
        git(
            world.repo.as_path(),
            &[
                "read-tree",
                "-u",
                "-m",
                world.old_oid.as_str(),
                world.new_oid.as_str(),
            ],
        );
        git(
            world.repo.as_path(),
            &[
                "update-ref",
                "--no-deref",
                THE_SIDE_REF,
                world.new_oid.as_str(),
            ],
        );
        let intent: MergeIntent = MergeIntent {
            owner: dead_owner(A_CONTROLS_MERGE),
            repository_root: world.repo.clone(),
            target_ref: Some(String::from("refs/heads/main")),
            old_oid: world.old_oid.clone(),
            new_oid: world.new_oid.clone(),
            side_ref: Some(String::from(THE_SIDE_REF)),
            carried: None,
            typed_ref: Some(String::from(THE_TYPED_REF)),
            saved_behind_index_lock: true,
            conflict_paths: None,
        };
        let record: PathBuf =
            write_merge_intent(world.git_dir.as_path(), &intent).expect("the record");
        crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::mark_install_started(record.as_path())
            .expect("the install marker");
        crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::mark_put_back_started(record.as_path())
            .expect("the putting-back marker");
        record
    };
    let concluded: String = a_conclusion_on(&world, "z.txt");
    let mut first_said: Vec<u8> = Vec::new();
    let first: Vec<MergeRecoveryOutcome> = recover_as_a_command_does(&world, &mut first_said);
    let first_text: String = String::from_utf8_lossy(first_said.as_slice()).into_owned();
    assert_eq!(first.len(), 1, "the record is settled: {first_text}");
    assert_eq!(
        first[0].action,
        MergeRecoveryAction::IndexHeld(IndexHeldAt {
            the_merges_entries_in_the_checkout: false,
            landed: false,
            branch_moved: true,
        }),
        "the put-back is finished and the saved merge waits: {first_text}"
    );
    assert!(
        record.exists(),
        "the saved merge stays for the next command: {first_text}"
    );
    assert!(
        !crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::put_back_marker_exists(record.as_path()),
        "the putting-back marker is gone: {first_text}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        concluded,
        "the branch stays where it moved: {first_text}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--porcelain=v1"]),
        "",
        "the checkout matches the moved head, with none of the merge left over: {first_text}"
    );
    let mut second_said: Vec<u8> = Vec::new();
    let second: Vec<MergeRecoveryOutcome> = recover_as_a_command_does(&world, &mut second_said);
    let second_text: String = String::from_utf8_lossy(second_said.as_slice()).into_owned();
    assert_eq!(
        second[0].action,
        MergeRecoveryAction::Completed,
        "the saved merge is made again and lands: {second_text}"
    );
    let landed: String = git_text(world.repo.as_path(), &["rev-parse", "main"]);
    assert_ne!(
        landed.trim(),
        concluded,
        "the branch names the merge: {second_text}"
    );
    let feature: String = git_text(world.repo.as_path(), &["rev-parse", "feature"]);
    let parents: Vec<String> = git_text(
        world.repo.as_path(),
        &["rev-list", "--parents", "-n", "1", landed.as_str()],
    )
    .split_whitespace()
    .skip(1)
    .map(String::from)
    .collect();
    assert_eq!(
        parents,
        vec![concluded, feature],
        "the merge has the moved head as its first parent: {second_text}"
    );
    assert!(
        !record.exists(),
        "the record goes once the merge lands: {second_text}"
    );
    assert!(
        kept_refs(&world).is_empty(),
        "the side ref goes with the record: {second_text}"
    );
    remove(world.parent.as_path());
}
