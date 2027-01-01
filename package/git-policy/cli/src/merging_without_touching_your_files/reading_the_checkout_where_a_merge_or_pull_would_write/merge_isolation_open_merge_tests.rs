//! Controls for the merge another command left open in this checkout:
//!  the state it is read from,
//!  the marker of another operation that keeps it native Git's,
//!  the wait's bound and its sentences,
//!  and the bytes the wait must leave exactly as they were.
//! Each runs real Git in a disposable repository.

use super::*;
/// The markers of the operations that are not a merge,
/// which this file keeps because it is declared before the round's own list.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_a_merge_that_is_open::OTHER_OPERATIONS;
/// The sentence that names the merge another command left open.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_open_merge_words::the_merge_that_is_open;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::ffi::OsString;
use std::path::PathBuf;

/// A session over the repository at `repo`,
/// the way an attempt makes one.
fn session_in(repo: &Path) -> Session {
    let mut context: GitContext = git_context();
    context.global_prefix = vec![OsString::from("-C"), repo.as_os_str().to_owned()];
    return Session {
        context,
    };
}

/// No watch is set,
/// so a control reaches its stated bound without depending on inotify.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noWatch = (_dir: string) => undefined;
/// ```
fn no_watch(_directory: &Path) -> Option<Watch> {
    return None;
}

/// What:
///  A repository whose `main` and `other` both change `one.txt` and `two.txt`,
///  so a merge of `other` stops on a conflict in both,
///  and whose `feature` changes `free.txt`,
///  which neither of them touches.
/// Why:
///   The state this file is about is a merge that stopped on a conflict and was left open,
///  and a control about a second merge needs a branch whose paths the open merge holds,
///  beside one whose paths it does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aCheckoutWithTwoConflictingPaths(name): [PathBuf, PathBuf];
/// ```
fn a_checkout_with_two_conflicting_paths(name: &str) -> (PathBuf, PathBuf) {
    let parent: PathBuf = fixture(name);
    let repo: PathBuf = repository(parent.as_path(), "repo");
    for file in ["one.txt", "two.txt", "free.txt"] {
        std::fs::write(repo.join(file), format!("{file} base\n")).expect("file");
        git(repo.as_path(), &["add", "--", file]);
    }
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    git(repo.as_path(), &["switch", "--quiet", "--create", "other"]);
    for file in ["one.txt", "two.txt"] {
        std::fs::write(repo.join(file), format!("{file} other\n")).expect("file");
    }
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=other work"],
    );
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    git(
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("free.txt"), b"free.txt feature\n").expect("file");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=feature work"],
    );
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    for file in ["one.txt", "two.txt"] {
        std::fs::write(repo.join(file), format!("{file} main\n")).expect("file");
    }
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main work"],
    );
    return (parent, repo);
}

/// What:
///  The repository with a merge of `other` stopped on its conflict and left open.
/// Why:
///   Native Git writes `MERGE_HEAD` and the conflict stages and concludes nothing,
///  which is the state the wait is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leaveTheMergeOfOtherOpen(repo) { gitOutput(repo, ['merge','--no-edit','other']); }
/// ```
fn leave_the_merge_of_other_open(repo: &Path) {
    let merged: std::process::Output = git_output(repo, &["merge", "--no-edit", "other"]);
    assert_eq!(
        merged.status.code(),
        Some(1),
        "the merge stops on its conflict: {}",
        String::from_utf8_lossy(&merged.stderr)
    );
}

/// The paths of a state as text,
/// for a reading that names them.
fn paths_as_text(paths: &[Vec<u8>]) -> Vec<String> {
    let mut named: Vec<String> = Vec::with_capacity(paths.len());
    for path in paths {
        named.push(String::from_utf8(path.clone()).expect("a UTF-8 path"));
    }
    return named;
}

/// What:
///  Every byte the merge that is open holds:
///  its `MERGE_HEAD`,
///  the index with its conflict stages,
///  and the two conflicted files as the worktree holds them.
/// Why:
///   A control that says the open merge was left exactly as it was compares this reading before and after,
///  and the index is read as bytes because that is where the unmerged entries are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theOpenMergesBytes(repo): Buffer[]; // [MERGE_HEAD, index, one.txt, two.txt]
/// ```
fn the_open_merges_bytes(repo: &Path) -> Vec<Vec<u8>> {
    let git_dir: PathBuf = repo.join(".git");
    let mut kept: Vec<Vec<u8>> = Vec::new();
    for path in ["MERGE_HEAD", "index"] {
        kept.push(std::fs::read(git_dir.join(path)).expect("a file of the open merge"));
    }
    for path in ["one.txt", "two.txt"] {
        kept.push(std::fs::read(repo.join(path)).expect("a conflicted file"));
    }
    return kept;
}

/// What:
///  A merge another command left open in this checkout is read as that merge:
///  the object name its `MERGE_HEAD` holds and the paths its index left unmerged,
///  and it is gone once the merge is aborted.
/// Why:
///   These two facts are what every sentence of the wait is built from,
///  and a state that outlived an abort would hold a merge that no longer exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const open = anOpenMerge({ session, gitDir }); expect(open.mergeHead).toEqual([otherTip]); expect(open.unmergedPaths).toEqual(['one.txt','two.txt']);
/// ```
#[test]
fn the_merge_that_is_open_is_read_with_its_head_and_its_unmerged_paths() {
    let (parent, repo): (PathBuf, PathBuf) =
        a_checkout_with_two_conflicting_paths("open-merge-read");
    leave_the_merge_of_other_open(repo.as_path());
    let git_dir: PathBuf = repo.join(".git");
    let session: Session = session_in(repo.as_path());
    assert!(
        a_merge_is_open_in(git_dir.as_path()),
        "MERGE_HEAD alone is a merge that has not concluded"
    );
    let open = an_open_merge(&session, git_dir.as_path()).expect("a merge is open");
    assert_eq!(
        open.merge_head,
        vec![git_text(repo.as_path(), &["rev-parse", "other"])]
    );
    assert_eq!(
        paths_as_text(open.unmerged_paths.as_slice()),
        vec![String::from("one.txt"), String::from("two.txt")]
    );
    assert!(
        open.holds(b"one.txt") && !open.holds(b"free.txt"),
        "the open merge holds its own two paths and not the feature's"
    );
    assert_eq!(
        the_merge_that_is_open(&open),
        format!(
            "the merge that is already open in this checkout (MERGE_HEAD {}; its index holds 2 unmerged paths (one.txt, \
             two.txt))",
            open.merge_head[0]
        )
    );
    git(repo.as_path(), &["merge", "--abort"]);
    assert!(!a_merge_is_open_in(git_dir.as_path()));
    assert_eq!(an_open_merge(&session, git_dir.as_path()), None);
    remove(parent.as_path());
}

/// What:
///  A marker of another operation in progress beside `MERGE_HEAD` keeps the whole state native Git's.
/// Why:
///   A rebase,
///  a cherry-pick and a revert write their own markers,
///  and `MERGE_HEAD` may stand beside one of them;
///  the wrapper leaves every one of those to native Git,
///  so the wait must not read such a checkout as a merge it may hold a second merge for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdir('.git/rebase-merge'); expect(aMergeIsOpenIn(repo)).toBe(false);
/// ```
#[test]
fn a_marker_of_another_operation_beside_merge_head_is_native_gits() {
    let (parent, repo): (PathBuf, PathBuf) =
        a_checkout_with_two_conflicting_paths("open-merge-other-marker");
    leave_the_merge_of_other_open(repo.as_path());
    let git_dir: PathBuf = repo.join(".git");
    let session: Session = session_in(repo.as_path());
    std::fs::create_dir(git_dir.join("rebase-merge")).expect("a rebase's own marker");
    assert!(!a_merge_is_open_in(git_dir.as_path()));
    assert_eq!(an_open_merge(&session, git_dir.as_path()), None);
    std::fs::remove_dir(git_dir.join("rebase-merge")).expect("the marker goes");
    assert!(a_merge_is_open_in(git_dir.as_path()));
    remove(parent.as_path());
}

/// What:
///  The wait names the merge that is open,
///  ends at its bound,
///  and leaves that merge's bytes exactly as they were.
/// Why:
///   The person has to be able to tell a queued merge from a hung one,
///  nothing waits for ever,
///  and the whole point of the state is that the merge that is open is not touched:
///  its `MERGE_HEAD`,
///  its unmerged index entries and the files someone is resolving by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = bytes(); const said = wait({ ceiling: 300ms }); expect(said.kind).toBe('still-open'); expect(bytes()).toEqual(before);
/// ```
#[test]
fn the_wait_names_the_open_merge_and_ends_at_its_bound_leaving_it_alone() {
    let (parent, repo): (PathBuf, PathBuf) =
        a_checkout_with_two_conflicting_paths("open-merge-wait-bound");
    leave_the_merge_of_other_open(repo.as_path());
    let git_dir: PathBuf = repo.join(".git");
    let session: Session = session_in(repo.as_path());
    let before: Vec<Vec<u8>> = the_open_merges_bytes(repo.as_path());
    let mut said: Vec<u8> = Vec::new();
    let waited: OpenMergeWait = wait_while_a_merge_is_open_within(
        WhatTheWaitIsFor::CompletedMerge("feature"),
        &session,
        git_dir.as_path(),
        Duration::from_millis(300),
        Cadence::from_interval(Duration::from_millis(100)),
        &mut said,
        &no_watch,
    );
    let text: String = String::from_utf8_lossy(said.as_slice()).into_owned();
    match waited {
        OpenMergeWait::StillOpen {
            open,
            ..
        } => {
            assert_eq!(
                paths_as_text(open.unmerged_paths.as_slice()),
                vec![String::from("one.txt"), String::from("two.txt")]
            );
        }
        other => panic!("the merge was still open at the bound: {other:?}"),
    }
    assert!(
        text.contains(
            "git merge feature waits for the merge that is already open in this checkout ("
        ),
        "the first line names what is waited for as a thing, with its heads and its paths: {text}"
    );
    assert!(
        !text.contains(
            "waits for the merge that is already open in this checkout has not concluded"
        ),
        "the first line holds no clause where the thing it waits for belongs: {text}"
    );
    assert!(
        text.contains(
            "If that merge is aborted, the next git command here lands the saved merge and the side reference goes."
        ),
        "the first line says what the next git command does after that merge is aborted: {text}"
    );
    // What: the next command's two endings, the second of which is every state where the merge cannot be made again.
    // Why:  the make-again declines a conflict, a branch that names nothing or is already in the head, a fast-forward, the
    //       person's own bytes at a path the merge writes, a signed or unreadable saved commit, and a held index, so a line
    //       that names only the conflict tells a person the saved merge is lost in the others.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(text).toContain('it keeps the saved merge on its side reference and names it');
    // expect(text).toContain('the saved commit is signed or cannot be read');
    // ```
    assert!(
        text.contains(
            "If that merge is concluded, the next git command here merges the branch you typed again on the head it made, \
             and the side reference goes where that merge can be made again; where it cannot (what you typed would \
             conflict there, names nothing any more, or is already in the head it made, would only fast-forward, your own \
             bytes stand at a path it writes, the saved commit is signed or cannot be read, or another program holds the \
             index; or another reason the command finds), it keeps the saved merge on its side reference and names it."
        ),
        "the first line says what the next git command does after that merge is concluded, in every state where the saved \
         merge cannot be made again: {text}"
    );
    assert!(
        text.contains("MERGE_HEAD") && text.contains("one.txt, two.txt"),
        "the line names the MERGE_HEAD and the unmerged paths: {text}"
    );
    assert!(
        text.contains("is still open after") && text.contains("seconds"),
        "the bound says what it found: {text}"
    );
    // What: the last line promises a save only where a save comes, and says who names the other endings.
    // Why:  a merge beside an open merge can be refused before it is saved, and the last line said the merge is saved where
    //       nothing is, so the person read a promise the lines after it broke.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(text).toContain('where it is not saved, or is refused instead, the lines after this one say why');
    // ```
    assert!(
        text.contains(
            "so this merge stops waiting and is finished beside the checkout: it is saved on a side reference and this \
             command exits 0; where it is not saved, or is refused instead, the lines after this one say why; that merge was \
             left exactly as it was."
        ),
        "the bound's line says the merge is finished beside the checkout and that the lines after it say \
         what stopped it otherwise: {text}"
    );
    assert_eq!(
        the_open_merges_bytes(repo.as_path()),
        before,
        "the merge that is open stands byte for byte"
    );
    remove(parent.as_path());
}

/// What:
///  The wait in front of a command the wrapper passes to Git says what becomes of THAT command:
///  what it waits for,
///  for how long at most,
///  and what happens in each ending,
///  and it promises no saved merge in any of its three lines.
/// Why:
///   Nothing of such a command is saved:
///  Git runs the whole command unchanged once the open merge ends inside the wait,
///  and refuses it on the checkout the open merge still holds when it does not.
///  The plain merge's lines say the opposite of both,
///  so a person who read them here would wait for a side reference that never stands,
///  and would expect status 0 from a command that ends with Git's own status.
///  The three lines are read together because a person reads them together:
///  the notice as it comes,
///  the clause it repeats,
///  and the line the bound writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = wait({ what: forwardedCommand('git merge --ff-only ahead'), ceiling: 2s });
/// expect(said.text).toContain('passed to Git exactly as it was typed, with nothing saved in either ending');
/// expect(said.text).not.toContain('saved on a side reference');
/// ```
#[test]
fn a_forwarded_commands_wait_says_what_becomes_of_that_command() {
    let (parent, repo): (PathBuf, PathBuf) =
        a_checkout_with_two_conflicting_paths("open-merge-forwarded-wait-words");
    leave_the_merge_of_other_open(repo.as_path());
    let git_dir: PathBuf = repo.join(".git");
    let session: Session = session_in(repo.as_path());
    let before: Vec<Vec<u8>> = the_open_merges_bytes(repo.as_path());
    let mut said: Vec<u8> = Vec::new();
    let waited: OpenMergeWait = wait_while_a_merge_is_open_within(
        WhatTheWaitIsFor::ForwardedCommand("git merge --ff-only ahead"),
        &session,
        git_dir.as_path(),
        Duration::from_secs(2),
        Cadence::from_interval(Duration::from_millis(100)),
        &mut said,
        &no_watch,
    );
    let text: String = String::from_utf8_lossy(said.as_slice()).into_owned();
    assert!(
        matches!(waited, OpenMergeWait::StillOpen { .. }),
        "the merge was still open at the bound: {waited:?}"
    );
    assert!(
        text.contains(
            "git merge --ff-only ahead waits for the merge that is already open in this checkout ("
        ),
        "the first line names the command as it was typed and the merge it waits for: {text}"
    );
    assert!(
        text.contains(
            "for at most 2 seconds, and then this command is passed to Git exactly as it was typed, with nothing saved in \
             either ending."
        ),
        "the first line says how long at most it waits, that the command then goes to Git as typed, and that nothing is \
         saved either way: {text}"
    );
    assert!(
        text.contains("Git runs this command on the checkout that merge leaves"),
        "the first line says what happens when the open merge ends within the wait: {text}"
    );
    // What: the ending Git gives, with no reason of the wrapper's own attached to it.
    // Why:  beside an open merge Git refuses some shapes as a usage error (`git merge -q --abort` exits 129), so a line that
    //       says Git refuses because a merge has not concluded names a reason Git did not give.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(text).toContain('where Git refuses it in its own words, and nothing here is changed');
    // ```
    assert!(
        text.contains(
            "where Git refuses it in its own words, and nothing here is changed: where those words name the open merge, run \
             this command again once that merge has ended."
        ),
        "the first line says Git's own words decide the ending and the reason: {text}"
    );
    assert!(
        text.contains(
            "still waits for the merge that is already open in this checkout ("
        ) && text.contains(
            " seconds so far; it is waited for at most 2 seconds, and after that this command is passed to Git exactly as it \
             was typed, with nothing saved."
        ),
        "the repeat says the same about the bound in one clause, and never that a merge is saved: {text}"
    );
    assert!(
        text.contains(
            "so git merge --ff-only ahead stops waiting and is passed to Git exactly as it was typed, with nothing saved; \
             that merge was left exactly as it was."
        ),
        "the line the bound writes says the command goes to Git as typed, that nothing is saved and that the open merge was \
         left alone: {text}"
    );
    // What: the line the bound writes leaves the reason for the refusal to Git's own words too.
    // Why:  Git ends this command with its own message, which for a shape like `git merge -q --abort` is a usage error and
    //       not the open merge, so the line says whose words say why and when running it again is the remedy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(text).toContain('Git refuses this command on the checkout the open merge holds, in its own words, which follow');
    // ```
    assert!(
        text.contains(
            "Git refuses this command on the checkout the open merge holds, in its own words, which follow; where those \
             words name the open merge, run this command again once that merge has ended."
        ),
        "the line the bound writes says the ending is Git's own and when a second run is the remedy: {text}"
    );
    for promise in [
        "side reference",
        "saved beside the checkout",
        "lands the saved merge",
        "this command exits 0",
    ] {
        assert!(
            !text.contains(promise),
            "no line of this wait promises a saved merge, and {promise:?} is one: {text}"
        );
    }
    assert_eq!(
        the_open_merges_bytes(repo.as_path()),
        before,
        "the merge that is open stands byte for byte"
    );
    remove(parent.as_path());
}

/// What:
///  The wait ends when the merge that is open concludes,
///  rather than at its ceiling.
/// Why:
///   A merge that concludes inside the wait is the case where the second merge runs on the new head,
///  so the wait must end on that event.
///  The control states the two endings that are both this event:
///  the wait looked before the conclusion (`Concluded`) or after it (`None`),
///  and what it may not be is the ceiling,
///  which stands thirty seconds away from the conclusion it makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// thread(() => concludeTheMerge()); const waited = wait({ ceiling: 30s }); expect(waited.kind).not.toBe('still-open');
/// ```
#[test]
fn the_wait_ends_when_the_open_merge_concludes() {
    let (parent, repo): (PathBuf, PathBuf) =
        a_checkout_with_two_conflicting_paths("open-merge-wait-concluded");
    leave_the_merge_of_other_open(repo.as_path());
    let git_dir: PathBuf = repo.join(".git");
    let session: Session = session_in(repo.as_path());
    let concluding: PathBuf = repo.clone();
    let concluded = std::thread::spawn(move || {
        // The person resolves both paths and concludes the merge, exactly as they would.
        std::thread::sleep(Duration::from_millis(200));
        for file in ["one.txt", "two.txt"] {
            std::fs::write(concluding.join(file), format!("{file} resolved\n")).expect("file");
        }
        git(concluding.as_path(), &["add", "--", "one.txt", "two.txt"]);
        git(
            concluding.as_path(),
            &["commit", "--quiet", "--message=concluded"],
        );
    });
    let mut said: Vec<u8> = Vec::new();
    let waited: OpenMergeWait = wait_while_a_merge_is_open_within(
        WhatTheWaitIsFor::CompletedMerge("feature"),
        &session,
        git_dir.as_path(),
        Duration::from_secs(30),
        Cadence::from_interval(Duration::from_millis(100)),
        &mut said,
        &no_watch,
    );
    concluded.join().expect("the merge is concluded");
    assert!(
        matches!(waited, OpenMergeWait::Concluded(_) | OpenMergeWait::None),
        "the wait ended on the merge's own conclusion: {waited:?}"
    );
    assert!(!a_merge_is_open_in(git_dir.as_path()));
    assert_eq!(
        git_text(
            repo.as_path(),
            &["rev-list", "--parents", "-n", "1", "HEAD"]
        )
        .split_whitespace()
        .count(),
        3,
        "the branch names a merge commit"
    );
    remove(parent.as_path());
}

/// What:
///  The markers that say a checkout is not a plain merge are the ones the round leaves to native Git,
///  less `MERGE_HEAD` itself.
/// Why:
///   The list in `merge_isolation_a_merge_that_is_open.rs` is written before the round's own constant is declared,
///  because the folder's file order forbids one file to use a file listed after it,
///  so the list is a copy,
///  and a copy of a list drifts:
///  this control fails on the day either list learns a marker the other lacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(OTHER_OPERATIONS).toEqual(IN_PROGRESS_MARKERS.filter((name) => name !== MERGE_HEAD));
/// ```
#[test]
fn the_markers_of_other_operations_are_the_ones_the_round_knows() {
    let mut the_rounds: Vec<&str> = Vec::new();
    for name in crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::IN_PROGRESS_MARKERS {
        if *name != MERGE_HEAD {
            the_rounds.push(name);
        }
    }
    assert_eq!(OTHER_OPERATIONS, the_rounds.as_slice());
}
