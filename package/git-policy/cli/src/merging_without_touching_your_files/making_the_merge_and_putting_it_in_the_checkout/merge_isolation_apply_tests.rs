//! Controls for the lines the isolated merge's apply writes when another program holds the index.

use super::*;
/// The merge another command left open in this checkout,
/// which a line names instead of a lock.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_a_merge_that_is_open::AnOpenMerge;
/// The words a saved merge prints,
/// and what the endings state about the bytes the settle left where they are.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_apply_findings::{
    BytesAfterAFailedMerge,
    a_deferred_save_finding,
    a_merge_in_the_branch_whose_carry_waits,
    a_merge_partly_installed_behind_the_lock,
    a_merge_the_branch_moved_before_its_save,
    a_merge_the_branch_moved_under,
};
/// What stood in the checkout and the lines for a save that could not be kept or recorded.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_apply_findings_what_stood_in_the_checkout::{
    WhatStoodInTheCheckout,
    a_merge_that_could_not_be_kept,
    a_merge_whose_save_could_not_be_recorded,
};
/// The fixtures a linked worktree needs,
/// and the identity of a Git context.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};

/// What:
///  A merge that meets an index lock it may not clear says where its result is,
///  that the checkout is still to be finished,
///  what finishes it,
///  what the files hold and where the person's own bytes are.
/// Why:
///  The command exits 0 without the merge in the checkout,
/// so the line must say that plainly
///  (`doc/planning/cli-git-merge-and-repair-route-findings-on-main.md`,
/// finding 3;
/// the owner's answer for a live foreign `index.lock` at `SPEC.md:2187`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(aDeferredSaveFinding('feature', lock, 'refs/cli-git/kept/17', why, bytes)).toContain('refs/cli-git/kept/17');
/// ```
#[test]
fn the_line_of_a_saved_merge_names_the_side_ref_and_what_finishes_the_checkout() {
    let bytes: BytesAfterAFailedMerge<'_> = BytesAfterAFailedMerge {
        the_paths_were_cleared: true,
        kept_on: Some("refs/cli-git/carried/1"),
    };
    let said: String = a_deferred_save_finding(
        "feature",
        Path::new("/r/.git/index.lock"),
        "refs/cli-git/kept/1794200000000",
        &WhyTheMergeIsSaved::TheWaitEnded(std::time::Duration::from_secs(60)),
        &bytes,
    );
    assert!(
        said.starts_with("monochromatic-git-policy-cli: git merge feature: "),
        "{said}"
    );
    assert!(
        said.contains("/r/.git/index.lock"),
        "the lock is named: {said}"
    );
    assert!(
        said.contains("did not let go within 60 seconds"),
        "the wait is named: {said}"
    );
    assert!(
        said.contains("saved on refs/cli-git/kept/1794200000000"),
        "the side ref is named: {said}"
    );
    assert!(
        said.contains("The branch has not moved and nothing of the merge is in the checkout"),
        "the state is stated: {said}"
    );
    assert!(
        said.contains("hold the branch's content where your own bytes were"),
        "the files' state is stated: {said}"
    );
    assert!(
        said.contains("refs/cli-git/carried/1"),
        "where the bytes are is stated: {said}"
    );
    assert!(said.contains("exits 0"), "{said}");
    assert!(
        said.contains("The next git command in this worktree finishes the checkout"),
        "{said}"
    );
    assert!(
        said.contains("If no program is using this repository"),
        "the way out of a lock nothing releases: {said}"
    );
    // A lock this command may not clear at all waited no ceiling, so no seconds are claimed.
    let untouched: String = a_deferred_save_finding(
        "feature",
        Path::new("/r/.git/index.lock"),
        "refs/cli-git/kept/1",
        &WhyTheMergeIsSaved::NotTheCommandsToClear,
        &BytesAfterAFailedMerge {
            the_paths_were_cleared: false,
            kept_on: None,
        },
    );
    assert!(
        untouched.contains("is not one this command may clear"),
        "{untouched}"
    );
    assert!(
        !untouched.contains("seconds"),
        "no wait is claimed: {untouched}"
    );
    assert!(
        !untouched.contains("hold the branch's content"),
        "a merge that changed nothing claims no cleared path: {untouched}"
    );
}

/// What:
///  A merge whose commit could not be kept on a side ref says that it is not saved,
///  what the files hold,
///  and that the next command puts the person's own bytes back,
///  and never claims that nothing was changed.
/// Why:
///  Without the name the commit can be collected,
/// so the merge cannot promise a later finish;
/// the clear may already have written the branch's content over the person's edit,
/// so "Nothing was changed" would be false
///  (the review of `ce51914d2a`,
/// its first finding).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = aMergeThatCouldNotBeKept('feature', lock, bytes); expect(said).not.toContain('Nothing was changed');
/// ```
#[test]
fn the_line_of_a_merge_that_could_not_be_kept_says_what_stands() {
    let bytes: BytesAfterAFailedMerge<'_> = BytesAfterAFailedMerge {
        the_paths_were_cleared: true,
        kept_on: Some("refs/cli-git/carried/1"),
    };
    let said: String = a_merge_that_could_not_be_kept(
        "feature",
        &WhatStoodInTheCheckout::TheIndexLock(Path::new("/r/.git/index.lock")),
        &bytes,
    );
    assert!(said.contains("/r/.git/index.lock"), "{said}");
    assert!(said.contains("not saved for a later command"), "{said}");
    // What: the line names the lock as what stood in the way, and both parts of the save as what did not come.
    // Why:  the record's identifier and the side reference can each be what failed, so a line that named only the
    //       side reference told a person the wrong cause (the second-pass read of 0.6.1-alpha.63, finding K4).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(said).toContain("another program holds this repository's index");
    // expect(said).toContain('no side reference keeps its commit and no record finishes it later');
    // ```
    assert!(
        said.contains("another program holds this repository's index")
            && said.contains("no side reference keeps its commit and no record finishes it later"),
        "the line names the lock and neither part of the save: {said}"
    );
    assert!(
        said.contains("The branch has not moved and nothing of the merge is in the checkout"),
        "{said}"
    );
    assert!(
        said.contains("hold the branch's content where your own bytes were")
            && said.contains("refs/cli-git/carried/1"),
        "{said}"
    );
    assert!(
        said.contains("The next git command in this worktree puts your own bytes back"),
        "{said}"
    );
    assert!(
        said.contains("`git merge -- feature`"),
        "the command that repeats the merge is named: {said}"
    );
    assert!(
        said.contains(
            "If no program is using this repository, removing that lock lets a command run"
        ),
        "the way out of a lock nothing releases is named: {said}"
    );
    assert!(
        !said.contains("Nothing was changed"),
        "no line claims a checkout the clear changed: {said}"
    );
    // What: the same line with the merge another command left open as what stood in the way,
    //       which is the state the second-pass read's finding K4 names.
    // Why:  an open merge has no lock to remove and no `git merge --abort` is needed for a lock,
    //       so the two states may not share one sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const open = { mergeHead: ['a'.repeat(40)], unmergedPaths: [Buffer.from('one.txt')] };
    // const held = aMergeThatCouldNotBeKept('feature', lock, open, bytes);
    // expect(held).not.toContain("another program holds this repository's index");
    // ```
    // The object name the open merge's `MERGE_HEAD` holds, made up for this control.
    const THE_OPENS_HEAD: &str = "1111111111111111111111111111111111111111";
    let open: AnOpenMerge = AnOpenMerge {
        merge_head: vec![String::from(THE_OPENS_HEAD)],
        unmerged_paths: vec![Vec::from("one.txt")],
    };
    let held: String = a_merge_that_could_not_be_kept(
        "feature",
        &WhatStoodInTheCheckout::AnOpenMerge(&open),
        &bytes,
    );
    assert!(
        held.contains("the merge that is already open in this checkout (MERGE_HEAD ")
            && held
                .contains(") has not concluded, and this merge is not saved for a later command"),
        "the line names the open merge as what stood in the way: {held}"
    );
    assert!(
        !held.contains("another program holds this repository's index")
            && !held.contains("removing that lock lets a command run")
            && !held.contains("once that lock is free"),
        "no clause of the lock state stands in the open merge's state: {held}"
    );
    assert!(
        held.contains("once that merge has ended")
            && held.contains("Finish that merge with `git merge --continue` or `git commit`, or drop it with `git merge --abort`"),
        "the line says when the bytes come back and how the merge ends: {held}"
    );
}

/// What:
///  The line for a merge whose save could not be recorded names what stood in the checkout too,
///  so an open merge is not reported as an index lock.
/// Why:
///  This line opens with the hold its caller carries and closes with the step that ends that hold,
///  and the second-pass read of 0.6.1-alpha.63's finding K4 names it as well as its sister;
///  no control called it in the open merge's state,
///  so its own three clauses could drift from the code behind the sister's back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const open = { mergeHead: ['a'.repeat(40)], unmergedPaths: [Buffer.from('one.txt')] };
/// const said = aMergeWhoseSaveCouldNotBeRecorded('feature', lock, 'refs/cli-git/kept/1', merge, open, bytes);
/// expect(said).toContain('lands it once that merge has ended');
/// expect(said).not.toContain('removing that lock lets a command run');
/// ```
#[test]
fn the_line_of_a_merge_whose_save_could_not_be_recorded_names_the_open_merge_and_no_lock() {
    let bytes: BytesAfterAFailedMerge<'_> = BytesAfterAFailedMerge {
        the_paths_were_cleared: false,
        kept_on: Some("refs/cli-git/carried/1"),
    };
    // The object names this control makes up: the commit the open merge's `MERGE_HEAD` holds,
    // and the merge commit the side ref keeps.
    const THE_OPENS_HEAD: &str = "1111111111111111111111111111111111111111";
    const THE_MERGE_COMMIT: &str = "2222222222222222222222222222222222222222";
    let open: AnOpenMerge = AnOpenMerge {
        merge_head: vec![String::from(THE_OPENS_HEAD)],
        unmerged_paths: vec![Vec::from("one.txt")],
    };
    let said: String = a_merge_whose_save_could_not_be_recorded(
        "feature",
        &WhatStoodInTheCheckout::AnOpenMerge(&open),
        "refs/cli-git/kept/1",
        THE_MERGE_COMMIT,
        &bytes,
    );
    // What: the clause the line opens with is the open merge, not the lock the caller also carries.
    // Why:  the lock's path is the same in both states, so a person sent to remove it has no way on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(said).toContain('the merge that is already open in this checkout (MERGE_HEAD ');
    // expect(said).toContain(') has not concluded, and the record that would finish this merge later could not be written');
    // ```
    assert!(
        said.contains("the merge that is already open in this checkout (MERGE_HEAD ")
            && said.contains(
                ") has not concluded, and the record that would finish this merge later could not be written"
            ),
        "the line names the open merge as what stood in the way: {said}"
    );
    // What: the clause that says when the commit on the side ref can be landed names the open merge's end.
    // Why:  that commit is landable once the open merge has ended, and not when a lock is released.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(said).toContain('lands it once that merge has ended');
    // ```
    assert!(
        said.contains(&format!(
            "`git merge {THE_MERGE_COMMIT}` lands it once that merge has ended"
        )),
        "the line says when the commit kept on the side ref can be landed: {said}"
    );
    // What: the closing clause says how a person ends an open merge, which is not the lock's removal.
    // Why:  this is the clause that offered "removing that lock lets a command run" in the open merge's state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(said).toContain('Finish that merge with `git merge --continue` or `git commit`, or drop it with `git merge --abort`');
    // ```
    assert!(
        said.contains(
            "Finish that merge with `git merge --continue` or `git commit`, or drop it with `git merge --abort`"
        ),
        "the line says how the open merge is ended: {said}"
    );
    assert!(
        !said.contains("another program holds this repository's index")
            && !said.contains("removing that lock lets a command run")
            && !said.contains("once that lock is free"),
        "no clause of the lock state stands in the open merge's state: {said}"
    );
    assert!(
        said.contains("Its commit is kept on refs/cli-git/kept/1, which nothing removes"),
        "the line still names where the merge's commit is kept: {said}"
    );
}

/// What:
///  The line for a merge whose branch moved says the branch moved,
///  and never that it has not moved.
/// Why:
///  The same reading of `IndexHeld` reached this instant,
/// and the line it used to print claimed an unmoved branch and a finish the moved branch breaks
///  (the review of `ce51914d2a`,
/// its second finding).
///  Its ending is a refusal since issue 6473,
/// so the line also says that running the merge again is safe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = aMergeTheBranchMovedUnder('feature', lock, bytes); expect(said).not.toContain('has not moved');
/// ```
#[test]
fn the_line_of_a_merge_whose_branch_moved_states_the_move() {
    let bytes: BytesAfterAFailedMerge<'_> = BytesAfterAFailedMerge {
        the_paths_were_cleared: true,
        kept_on: Some("refs/cli-git/carried/1"),
    };
    let said: String =
        a_merge_the_branch_moved_under("feature", Path::new("/r/.git/index.lock"), &bytes);
    assert!(
        said.contains("the branch moved while this merge was prepared"),
        "{said}"
    );
    assert!(said.contains("this merge does not land"), "{said}");
    assert!(
        !said.contains("has not moved"),
        "the line never claims an unmoved branch: {said}"
    );
    assert!(said.contains("refs/cli-git/carried/1"), "{said}");
    assert!(
        said.contains("running the merge again is safe"),
        "the line says the next run is safe: {said}"
    );
    assert!(
        said.contains("onto the branch as it is now"),
        "the line says what a run merges onto: {said}"
    );
}

/// What:
///  The line for a merge the branch moved under before it could be saved names the branch,
///  says nothing of the merge landed,
///  and says that running the merge again is safe.
/// Why:
///  That ending is the refusal of issue 6473:
/// the merge is kept nowhere,
/// so the person has to read that it did not land
///  and that the next run is the whole remedy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = aMergeTheBranchMovedBeforeItsSave('fix/feature', 'main'); expect(said).toContain('main moved while this merge was prepared');
/// ```
#[test]
fn the_line_of_a_merge_the_branch_moved_under_before_its_save_names_the_branch_and_the_next_run() {
    let said: String = a_merge_the_branch_moved_before_its_save("fix/feature", "main");
    assert!(
        said.contains("main moved while this merge was prepared"),
        "{said}"
    );
    assert!(said.contains("this merge does not land"), "{said}");
    assert!(
        said.contains("nothing of the merge is in the checkout"),
        "{said}"
    );
    assert!(said.contains("Nothing of yours was changed"), "{said}");
    assert!(said.contains("running the merge again is safe"), "{said}");
    assert!(
        said.contains("merges fix/feature onto main as it is now"),
        "{said}"
    );
}

/// What:
///  The lines for a merge already in the branch and for one partly installed say which of the two stands.
/// Why:
///  A landed merge has only its carry left,
/// and a partly installed one is already in the checkout,
/// so neither may say that nothing of the merge is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(aMergeInTheBranch(...)).toContain('the merge is in the branch'); expect(aMergePartlyInstalled(...)).toContain('part of the merge');
/// ```
#[test]
fn the_lines_of_a_landed_merge_and_a_partly_installed_one_say_which_stands() {
    let bytes: BytesAfterAFailedMerge<'_> = BytesAfterAFailedMerge {
        the_paths_were_cleared: false,
        kept_on: Some("refs/cli-git/carried/1"),
    };
    let landed: String =
        a_merge_in_the_branch_whose_carry_waits("feature", Path::new("/r/.git/index.lock"), &bytes);
    assert!(landed.contains("the merge is in the branch"), "{landed}");
    assert!(landed.contains("carried into the files yet"), "{landed}");
    assert!(
        !landed.contains("nothing of the merge"),
        "a landed merge is in the checkout: {landed}"
    );
    let partly: String = a_merge_partly_installed_behind_the_lock(
        "feature",
        Path::new("/r/.git/index.lock"),
        &bytes,
    );
    assert!(
        partly.contains("part of the merge is in the index and the worktree"),
        "{partly}"
    );
    assert!(
        partly.contains("The next git command in this worktree finishes it"),
        "{partly}"
    );
    assert!(
        !partly.contains("nothing of the merge"),
        "a partly installed merge is in the checkout: {partly}"
    );
}

/// What:
///  A linked worktree's settlement place carries the repository's common Git directory,
///  apart from the worktree's own Git directory it writes through.
/// Why:
///  `RecoveryPlace.common_dir` names the directory every worktree of a repository shares,
///  and `RecoveryPlace.git_dir` the one of the worktree whose index recovery writes;
///  in a linked worktree the first is the main repository's `.git`
///  and the second lives under its `worktrees` directory.
///  A place that filled the shared field with the worktree's own directory would point every reader of
///  it at a directory that goes away with the worktree (`doc/decision/` has no record of the split;
///  `merge_isolation_recovery_steps.rs` states it on the type).
///  The session's common directory is the invocation's own answer,
///  and a session without one reads the worktree's `commondir` file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(recoveryPlace(session, gitDir, root).commonDir).toBe(mainRepositoryGitDir);
/// ```
#[test]
fn a_settlement_place_names_the_repositorys_common_git_directory() {
    let root: PathBuf = fixture("merge-apply-common-dir");
    let repo: PathBuf = repository(root.as_path(), "main");
    let worktree: PathBuf = root.join("linked");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            worktree.to_str().expect("a text path"),
            "--detach",
        ],
    );
    let git_dir: PathBuf = PathBuf::from(git_text(
        worktree.as_path(),
        &["rev-parse", "--absolute-git-dir"],
    ));
    let common_dir: PathBuf = PathBuf::from(git_text(
        worktree.as_path(),
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    ));
    assert_ne!(
        git_dir, common_dir,
        "a linked worktree keeps its own Git directory apart from the shared one"
    );
    let session: Session = Session {
        context: GitContext {
            common_dir: Some(common_dir.clone()),
            ..git_context()
        },
    };
    let place: RecoveryPlace =
        RecoveryPlace::settling(&session.context, git_dir.as_path(), worktree.as_path());
    assert_eq!(
        place.common_dir, common_dir,
        "the shared directory is what the session named"
    );
    assert_eq!(
        place.git_dir, git_dir,
        "the worktree's own directory is what recovery writes through"
    );
    // A session built without the invocation's answer reads the `commondir` file the worktree's Git directory holds.
    let bare: Session = Session {
        context: GitContext {
            common_dir: None,
            ..git_context()
        },
    };
    let read: RecoveryPlace =
        RecoveryPlace::settling(&bare.context, git_dir.as_path(), worktree.as_path());
    assert_eq!(
        read.common_dir, common_dir,
        "the worktree's own Git directory names the common one in its `commondir` file"
    );
    remove(root.as_path());
}

/// What:
///  The capture filter reads listings as bytes,
///  keeps a path that is not UTF-8,
///  and does one lookup per listing entry rather than a scan per captured path.
/// Why:
///  A repository has many more files than a capture has paths,
///  and a path from the repository is exact bytes.
#[test]
fn the_capture_filter_keeps_a_non_utf8_path_in_linear_work() {
    use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::{
        Capture,
        CapturedFile,
        CapturedPath,
    };
    let odd: Vec<u8> = vec![b'f', 0xff, b'.', b't', b'x', b't'];
    let capture: Capture = Capture {
        commit: String::from("c"),
        reference: None,
        paths: vec![CapturedPath {
            path: odd.clone(),
            worktree: Some(CapturedFile {
                mode: String::from("100644"),
                raw: String::from("raw"),
                blob: String::from("blob"),
                permissions: None,
            }),
            index: None,
        }],
    };
    let mut listing: Vec<u8> = Vec::new();
    for number in 0..2000 {
        listing
            .extend_from_slice(format!("100644 blob oid{number:04}	path-{number}.txt ").as_bytes());
    }
    listing.extend_from_slice(b"100644 blob blob	");
    listing.extend_from_slice(odd.as_slice());
    listing.push(0);
    crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::stopped_merge_git_runs::CAPTURE_LOOKUPS
        .store(0, std::sync::atomic::Ordering::SeqCst);
    let filtered = crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::stopped_merge_git_runs::capture_without_entries(&capture, &listing, &[]);
    let lookups = crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::stopped_merge_git_runs::CAPTURE_LOOKUPS
        .load(std::sync::atomic::Ordering::SeqCst);
    assert!(
        filtered.is_none(),
        "the non-UTF-8 path matched its own head entry and was dropped"
    );
    assert!(
        lookups <= 2002,
        "one lookup per listing entry, got {lookups}"
    );
}
