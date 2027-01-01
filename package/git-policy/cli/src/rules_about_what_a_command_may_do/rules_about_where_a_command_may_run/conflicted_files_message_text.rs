//! What:
//!  The wording of the refusal of a `checkout` or `restore` that would replace work a person wrote
//!  while a merge,
//!  a rebase,
//!  a cherry-pick or a revert waits.
//! Why:
//!   It names only the files that hold such work,
//!  says only what is true of each,
//!  says that no copy is kept,
//!  and gives the way to settle a conflict and the opt-out.
//!  It sits apart from `rejection_texts_of_the_linked_worktree_rule.rs`
//!  so that file stays within the linter's line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! conflictedFilesMessageText({ name, risk, operationWord, inMainWorktree, conflicted, edited, unrecorded });
//! ```

/// The paths a message names before it counts the rest.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::how_many_paths_a_message_names::SHARED_PATHS_NAMED;

/// What:
///  The text that counts what is left after the paths a refusal names.
///  `usize` is the unsigned count of paths beyond the limit.
/// Why:
///   One phrasing keeps the bound and its count the same in both clauses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function suffixOf(more: number): string;
/// ```
fn suffix_of(more: usize) -> String {
    if more == 0 {
        return String::new();
    }
    return format!(", and {more} more");
}

/// What:
///  The refusal text for a conflict-side form,
///  naming only the conflicted and edited paths that hold work a person wrote.
/// Why:
///   The text is one answer of the linked-worktree-only policy,
///  and a file that still holds Git's recorded result is not named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function conflictedFilesMessageText({ name, risk, operationWord, inMainWorktree, conflicted, edited, unrecorded }): string;
/// ```
pub(crate) fn conflicted_files_message_text(
    name: &str,
    risk: &str,
    operation_word: &str,
    in_main_worktree: bool,
    conflicted: &[String],
    edited: &[String],
    unrecorded: bool,
) -> String {
    let place: &str = if in_main_worktree {
        "in the main git worktree"
    } else {
        "because this worktree has uncommitted changes to tracked files"
    };
    let mut conflicted_named: Vec<String> = Vec::new();
    let mut edited_named: Vec<String> = Vec::new();
    let mut conflicted_more: usize = 0;
    let mut edited_more: usize = 0;
    for path in conflicted {
        if conflicted_named.len() + edited_named.len() >= SHARED_PATHS_NAMED {
            conflicted_more += 1;
            continue;
        }
        conflicted_named.push(format!("`{path}`"));
    }
    for path in edited {
        if conflicted_named.len() + edited_named.len() >= SHARED_PATHS_NAMED {
            edited_more += 1;
            continue;
        }
        edited_named.push(format!("`{path}`"));
    }
    let total: usize = conflicted.len() + edited.len();
    let (subject, pronoun, them): (&str, &str, &str) = if total == 1 {
        ("it holds", "its", "it")
    } else {
        ("they hold", "their", "them")
    };
    let listed_conflicted: String = format!(
        "{}{}",
        conflicted_named.join(", "),
        suffix_of(conflicted_more)
    );
    let listed_edited: String = format!("{}{}", edited_named.join(", "), suffix_of(edited_more));
    let work: String = if !conflicted_named.is_empty() && unrecorded {
        format!(
            "The {} in progress left {listed_conflicted} with an unmerged index entry, and nothing proves the text there is Git's own rather than a resolution or edit you made since, which would exist nowhere else: this command replaces {pronoun} content, and it keeps no copy of {them}. ",
            operation_word
        )
    } else if !conflicted_named.is_empty() && edited_named.is_empty() {
        format!(
            "The {} in progress left {listed_conflicted} with an unmerged index entry, and {subject} the resolution or edit you made since Git stopped at the conflict, which exists nowhere else: this command replaces {pronoun} content, and it keeps no copy of {them}. ",
            operation_word
        )
    } else if conflicted_named.is_empty() {
        format!(
            "The {} in progress did not stop at {listed_edited}, which holds an uncommitted edit you made, which exists nowhere else: this command replaces {pronoun} content, and it keeps no copy of {them}. ",
            operation_word
        )
    } else {
        format!(
            "The {} in progress left {listed_conflicted} with an unmerged index entry, and {subject} the resolution or edit you made since Git stopped at the conflict; {listed_edited} holds an uncommitted edit you made, which exists nowhere else: this command replaces {pronoun} content, and it keeps no copy of {them}. ",
            operation_word
        )
    };
    let keep: String = if conflicted_named.is_empty() {
        format!(
            "To keep the uncommitted edit in {listed_edited}, commit it or copy the file aside first; `git diff -- <path>` prints the file as it stands. "
        )
    } else {
        String::from(
            "To settle the conflict and keep what you wrote, edit the file, stage it (`git add -- <paths>`) and commit the result with no paths (`git commit --message <message>`); `git show :1:<path>`, `git show :2:<path>` and `git show :3:<path>` print the base and the two sides, and `git diff -- <path>` prints the file as it stands. ",
        )
    };
    return format!(
        "monochromatic-git-policy-cli: {name} is rejected {place}: {risk}. {work}{keep}If you have decided to replace {them} on purpose, copy the file first \
         (`cp -- <path> <path>.before-the-opt-out`) and pass `--no-enforce-worktree` directly after the subcommand: the \
         command then runs exactly as real Git runs it, and no copy is kept; `cp -- <path>.before-the-opt-out <path>` puts \
         your file back afterwards, and you can delete the copy then."
    );
}
