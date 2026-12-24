//! What:
//!  The spellings and the texts of the abort and skip refusals.
//! Why:
//!  A refusal is the whole answer now that nothing is copied,
//!  so every piece of it is checked here:
//!  the command as typed,
//!  its opt-out in the one place the wrapper strips it,
//!  the quit form that keeps the work,
//!  each path's own kind and the count past the bound,
//!  and the two readings that answer for Git itself.
//!  A skip is told apart from an abort:
//!  one restores the state before the operation,
//! the other goes on with the next commit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(discardRefusalText({ operation: 'merge', ends: 'abort', paths })).toContain('git merge --abort');
//! ```

use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::ApartFromTheMerge;
use super::{
    abort_command_text,
    discard_refusal_text,
    discarded_list,
    hatch_command_text,
    ignored_file_refusal_text,
    quit_command_text,
    unreadable_refusal_text,
    untracked_file_text,
};
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_abort_operation::{
    AbortOperation,
    OperationEnd,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::how_many_paths_a_message_names::SHARED_PATHS_NAMED;
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::DiscardBaseline;

/// Every operation names its command in the spelling a person typed,
///  and a skip names its own command.
#[test]
fn every_operation_names_its_command() {
    assert_eq!(
        abort_command_text(AbortOperation::Merge, OperationEnd::Abort),
        "git merge --abort"
    );
    assert_eq!(
        abort_command_text(AbortOperation::Rebase, OperationEnd::Abort),
        "git rebase --abort"
    );
    assert_eq!(
        abort_command_text(AbortOperation::Pick, OperationEnd::Abort),
        "git cherry-pick --abort or git revert --abort"
    );
    assert_eq!(
        abort_command_text(AbortOperation::Am, OperationEnd::Abort),
        "git am --abort"
    );
    assert_eq!(
        abort_command_text(AbortOperation::Rebase, OperationEnd::Skip),
        "git rebase --skip"
    );
    assert_eq!(
        abort_command_text(AbortOperation::Pick, OperationEnd::Skip),
        "git cherry-pick --skip or git revert --skip"
    );
    assert_eq!(
        abort_command_text(AbortOperation::Am, OperationEnd::Skip),
        "git am --skip"
    );
}

/// The opt-out is spelled directly after the subcommand,
///  which is the only position the wrapper strips it from.
#[test]
fn every_operation_names_its_opt_out_after_the_subcommand() {
    assert_eq!(
        hatch_command_text(AbortOperation::Merge, OperationEnd::Abort),
        "git merge --no-enforce-worktree --abort"
    );
    assert_eq!(
        hatch_command_text(AbortOperation::Rebase, OperationEnd::Abort),
        "git rebase --no-enforce-worktree --abort"
    );
    assert_eq!(
        hatch_command_text(AbortOperation::Pick, OperationEnd::Abort),
        "git cherry-pick --no-enforce-worktree --abort"
    );
    assert_eq!(
        hatch_command_text(AbortOperation::Am, OperationEnd::Abort),
        "git am --no-enforce-worktree --abort"
    );
    assert_eq!(
        hatch_command_text(AbortOperation::Rebase, OperationEnd::Skip),
        "git rebase --no-enforce-worktree --skip"
    );
    assert_eq!(
        hatch_command_text(AbortOperation::Pick, OperationEnd::Skip),
        "git cherry-pick --no-enforce-worktree --skip"
    );
    assert_eq!(
        hatch_command_text(AbortOperation::Am, OperationEnd::Skip),
        "git am --no-enforce-worktree --skip"
    );
}

/// Every operation that can be aborted has a quit form that keeps the work,
///  and a skipped operation is stopped with the same one.
#[test]
fn every_operation_names_its_quit_form() {
    assert_eq!(quit_command_text(AbortOperation::Merge), "git merge --quit");
    assert_eq!(
        quit_command_text(AbortOperation::Rebase),
        "git rebase --quit"
    );
    assert_eq!(
        quit_command_text(AbortOperation::Pick),
        "git cherry-pick --quit or git revert --quit"
    );
    assert_eq!(quit_command_text(AbortOperation::Am), "git am --quit");
}

/// A path is described by the listing that named it:
///  an edit in the worktree,
/// a staged edit,
/// a staged deletion,
///  and,
/// for a merge,
/// a staged resolution whose content stands nowhere else.
#[test]
fn each_path_carries_the_kind_of_work_standing_there() {
    assert_eq!(
        discarded_list(
            DiscardBaseline::RecordedResult,
            &[b"a.txt".to_vec()],
            &[b"a.txt".to_vec()],
            &[],
            &Default::default()
        ),
        "a.txt (a resolution or edit you made since Git stopped at the conflict; a staged resolution)"
    );
    assert_eq!(
        discarded_list(
            DiscardBaseline::RecordedResult,
            &[],
            &[b"new.txt".to_vec()],
            &[],
            &Default::default()
        ),
        "new.txt (content only the index holds)"
    );
    assert_eq!(
        discarded_list(
            DiscardBaseline::OperationStart,
            &[b"a.txt".to_vec()],
            &[],
            &[],
            &Default::default()
        ),
        "a.txt (an edit you made since the operation began)"
    );
    assert_eq!(
        discarded_list(
            DiscardBaseline::OperationStart,
            &[],
            &[b"b.txt".to_vec()],
            &[],
            &Default::default()
        ),
        "b.txt (content the index holds)"
    );
    assert_eq!(
        discarded_list(
            DiscardBaseline::OperationStart,
            &[b"c.txt".to_vec()],
            &[b"c.txt".to_vec()],
            &[],
            &Default::default()
        ),
        "c.txt (an edit you made since the operation began; a staged edit)"
    );
    // A path the operation is still stopped at in a state Git recorded no result for: neither kind is true of it,
    //  because what stands there may be the conflict text Git wrote.
    assert_eq!(
        discarded_list(
            DiscardBaseline::OperationStart,
            &[b"conflict.txt".to_vec()],
            &[],
            &[b"conflict.txt".to_vec()],
            &Default::default()
        ),
        "conflict.txt (a conflicted path)"
    );
}

/// A refusal that counted a conflicted path says why the wrapper could not judge it,
///  and one that counted none says nothing about a recorded result.
#[test]
fn a_conflicted_path_says_why_the_wrapper_could_not_judge_it() {
    let with: String = discard_refusal_text(
        AbortOperation::Merge,
        OperationEnd::Abort,
        AbortOperation::Merge,
        DiscardBaseline::OperationStart,
        &[b"conflict.txt".to_vec()],
        &[],
        &[b"conflict.txt".to_vec()],
        &Default::default(),
    );
    assert!(with.contains("conflict.txt (a conflicted path)"), "{with}");
    assert!(
        with.contains("Git recorded no result for the conflict it stopped at, so nothing proves such a path holds the text Git wrote rather than a resolution of yours."),
        "{with}"
    );
    assert!(
        with.contains("git merge --quit"),
        "the way out that keeps the work: {with}"
    );
    assert!(
        with.contains("git merge --no-enforce-worktree --abort"),
        "the opt-out: {with}"
    );
    let without: String = discard_refusal_text(
        AbortOperation::Merge,
        OperationEnd::Abort,
        AbortOperation::Merge,
        DiscardBaseline::RecordedResult,
        &[b"a.txt".to_vec()],
        &[],
        &[],
        &Default::default(),
    );
    assert!(!without.contains("Git recorded no result"), "{without}");
}

/// The list names a bounded number of paths and counts the rest.
#[test]
fn the_list_is_bounded_and_counts_the_rest() {
    let mut paths: Vec<Vec<u8>> = Vec::<Vec<u8>>::new();
    for number in 0..SHARED_PATHS_NAMED + 3 {
        paths.push(format!("p{number}.txt").into_bytes());
    }
    let listed: String = discarded_list(
        DiscardBaseline::OperationStart,
        paths.as_slice(),
        &[],
        &[],
        &Default::default(),
    );
    assert!(listed.contains("p0.txt"), "{listed}");
    assert!(
        listed.contains(&format!("and {} more paths", 3)),
        "{listed}"
    );
    assert!(
        !listed.contains(&format!("p{}.txt", SHARED_PATHS_NAMED + 2)),
        "{listed}"
    );
    assert_eq!(
        listed
            .matches("an edit you made since the operation began")
            .count(),
        SHARED_PATHS_NAMED,
        "{listed}"
    );
}

/// A refusal names the command,
/// each path,
/// the quit form and the opt-out,
///  and never claims a copy was made.
#[test]
fn the_refusal_names_both_ways_out_and_promises_no_copy() {
    let text: String = discard_refusal_text(
        AbortOperation::Rebase,
        OperationEnd::Abort,
        AbortOperation::Rebase,
        DiscardBaseline::OperationStart,
        &[b"a.txt".to_vec()],
        &[],
        &[],
        &Default::default(),
    );
    assert!(
        text.starts_with("monochromatic-git-policy-cli: git rebase --abort is refused"),
        "{text}"
    );
    assert!(
        text.contains("a.txt (an edit you made since the operation began)"),
        "{text}"
    );
    assert!(
        text.contains("Nothing was changed, and nothing was copied."),
        "{text}"
    );
    assert!(text.contains("git rebase --quit"), "{text}");
    assert!(
        text.contains("git rebase --no-enforce-worktree --abort"),
        "{text}"
    );
    assert!(!text.contains("saved"), "no sentence claims a copy: {text}");
    assert!(!text.contains('\n'), "the finding is one line: {text}");
}

/// A skip says it goes on with the next commit,
///  never that the state before the operation comes back.
#[test]
fn a_skip_says_it_goes_on() {
    let text: String = discard_refusal_text(
        AbortOperation::Am,
        OperationEnd::Skip,
        AbortOperation::Am,
        DiscardBaseline::OperationStart,
        &[b"a.txt".to_vec()],
        &[],
        &[],
        &Default::default(),
    );
    assert!(
        text.contains("git am --skip goes on without the commit or patch it stopped at"),
        "{text}"
    );
    assert!(!text.contains("restores the state before it"), "{text}");
    assert!(
        text.contains("git am --quit"),
        "the skip is stopped with the operation's own quit: {text}"
    );
}

/// An untracked file at a path the restored tree tracks is Git's own refusal,
///  and the words say so and name the file.
#[test]
fn an_untracked_file_is_named_as_gits_own_refusal() {
    let text: String = untracked_file_text(
        AbortOperation::Merge,
        OperationEnd::Abort,
        AbortOperation::Merge,
        "HEAD",
        &[String::from("victim.txt")],
    );
    assert!(text.contains("Git itself refuses it here"), "{text}");
    assert!(text.contains("victim.txt"), "{text}");
    assert!(
        text.contains("Git will not write that tree while it is there"),
        "{text}"
    );
    assert!(
        text.contains("mv <path> <somewhere else>"),
        "the way out: {text}"
    );
    assert!(
        text.contains("git merge --abort"),
        "the command as typed: {text}"
    );
    assert!(
        !text.contains("no-enforce-worktree"),
        "Git's own refusal is the answer here: {text}"
    );
}

/// A skip's reset refuses that same file,
///  so the words name the skip as typed and the tree it would have written.
#[test]
fn a_skips_untracked_file_is_named_as_gits_refusal_too() {
    let text: String = untracked_file_text(
        AbortOperation::Rebase,
        OperationEnd::Skip,
        AbortOperation::Rebase,
        "HEAD",
        &[String::from("victim.txt")],
    );
    assert!(
        text.contains("git rebase --skip is refused because Git itself refuses it here"),
        "{text}"
    );
    assert!(text.contains("writes the tree of HEAD"), "{text}");
    assert!(text.contains("victim.txt"), "{text}");
    assert!(
        text.contains("The rebase in progress still waits"),
        "{text}"
    );
}

/// The ignored-file refusal keeps the shared sentence and says the operation still waits.
#[test]
fn the_ignored_file_refusal_names_the_waiting_operation() {
    let text: String = ignored_file_refusal_text(
        String::from("monochromatic-git-policy-cli: the .env is ignored"),
        AbortOperation::Rebase,
    );
    assert!(
        text.starts_with("monochromatic-git-policy-cli: the .env is ignored"),
        "{text}"
    );
    assert!(
        text.contains("The rebase in progress still waits, and nothing was changed."),
        "{text}"
    );
}

/// A reading that failed says which command is refused,
/// why,
///  and gives the quit form as the advice rather than the opt-out,
///  because the command and its opt-out both send Git to the path that could not be read.
#[test]
fn an_unreadable_reading_names_the_reason_and_the_way_out_that_holds() {
    let text: String = unreadable_refusal_text(
        AbortOperation::Rebase,
        OperationEnd::Abort,
        AbortOperation::Rebase,
        "Git records it in /r/.git/rebase-merge/orig-head, which is not a regular file",
    );
    assert!(
        text.contains(
            "git rebase --abort is refused because the wrapper could not read what it would discard"
        ),
        "{text}"
    );
    assert!(text.contains("not a regular file"), "{text}");
    assert!(
        text.contains("use git rebase --quit"),
        "the advice that needs nothing of that path: {text}"
    );
    assert!(
        text.contains("Git then reads that path itself"),
        "the opt-out is named with what it does: {text}"
    );
}

/// A staged path the merge did not change is named for what is known of it,
/// with the command that keeps it,
/// whether or not the worktree listing names it too.
#[test]
fn staged_work_that_is_no_part_of_the_merge_is_named_so_with_the_command_that_keeps_it() {
    let text: String = discard_refusal_text(
        AbortOperation::Merge,
        OperationEnd::Abort,
        AbortOperation::Merge,
        DiscardBaseline::RecordedResult,
        &[b"a b.txt".to_vec()],
        &[b"a b.txt".to_vec()],
        &[],
        &ApartFromTheMerge {
            as_staged: vec![b"a b.txt".to_vec()],
            edited_since: Vec::new(),
        },
    );
    assert!(
        text.contains("a b.txt (staged work that is not part of the merge)"),
        "{text}"
    );
    assert!(
        text.contains("`git commit --message <message> -- 'a b.txt'`"),
        "{text}"
    );
    assert!(!text.contains("since Git stopped"), "{text}");
}
