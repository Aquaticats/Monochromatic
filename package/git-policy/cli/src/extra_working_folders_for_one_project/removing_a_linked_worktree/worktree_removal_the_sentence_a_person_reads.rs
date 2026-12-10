//! What:
//!  The records of a worktree that a sentence a person reads is written from,
//!  and the sentence itself:
//!  one object the removal would leave named by nothing,
//!  what names it now,
//!  why that dies with the worktree,
//!  and the command that keeps it.
//! Why:
//!  A person decides about their own commit,
//!  so the reason a kept worktree prints has to say which object it is and what to run,
//!  and a stopped `git notes merge` is kept by a command of its own rather than by a branch
//!  (`worktree_removal_a_notes_merge_that_stopped.rs`).
//!  The reading that finds these objects is
//!  `worktree_removal_keeps_git_work.rs` and the five siblings it was split into:
//!  `worktree_removal_the_lines_of_a_reflog.rs`,
//!  `worktree_removal_the_entries_gits_own_expiry_keeps.rs`,
//!  `worktree_removal_the_names_that_die_with_the_worktree.rs`,
//!  `worktree_removal_the_names_that_survive_it.rs`,
//!  and `worktree_removal_what_no_surviving_name_reaches.rs`,
//!  which ask this file for the words of one of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Held = { object: string; kind: string; holder: string };
//! const said: string = sentence(root, held);
//! ```

// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_a_notes_merge_that_stopped::the_sentence_a_stopped_notes_merge_reads;`
//           imports the words a stopped notes merge is kept by.
// Why:      that state has a next step of its own, and the file that reads its records owns those words.
//
// In TS you'd write (pseudocode):
// ```ts
// import { theSentenceAStoppedNotesMergeReads } from './worktree_removal_a_notes_merge_that_stopped';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_a_notes_merge_that_stopped::the_sentence_a_stopped_notes_merge_reads;
// What:     `use std::path::Path;` imports the borrowed path type (its owned sibling is `PathBuf`).
// Why:      the worktree the command runs in is lent to the sentence, never kept.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::Path;

/// How many digits of an object a sentence shows.
/// Why:
///  A person matches an object by the prefix Git prints beside it,
///  and twelve digits are that prefix with room to be unambiguous.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHOWN_DIGITS = 12;
/// ```
const SHOWN_DIGITS: usize = 12;

/// What:
///  One object the worktree's own state names,
///  what it is,
///  and what names it there.
/// Why:
///  A sentence about a commit and a sentence about a tag are different sentences,
///  and the holder is what tells a person where the name came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Held = { object: string; kind: string; holder: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Held {
    /// The object,
    /// as Git prints its full name.
    pub(crate) object: String,
    /// What Git says it is:
    /// `commit`,
    /// `tag`,
    /// `tree` or `blob`.
    pub(crate) kind: String,
    /// What names it here,
    /// as the person reads it.
    pub(crate) holder: String,
}

/// What:
///  The sentence for one object a removal would leave named by nothing.
/// Why:
///  A person decides about their own commit,
///  so the sentence names the object,
///  what names it now,
///  why that dies with the removal,
///  and the one command that gives it a name that outlives the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sentence(root, held) // 'its detached HEAD names the commit 0f1af2e0f295, ...'
/// ```
pub(crate) fn sentence(
    root: &Path,
    held: &Held,
) -> String {
    let short: &str = &held.object[..SHOWN_DIGITS.min(held.object.len())];
    // The path is quoted where it enters the command the person copies: a path with a space, a quote, a dollar sign
    // or a line break otherwise turns that command into another one.
    let quoted: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(root.as_os_str().as_encoded_bytes());
    // The word a person chooses is a value the command names, so it is built through the one helper that ends the
    // command's options before it: a name that begins with a dash otherwise becomes another option of `git branch`.
    let named: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(b"<a name you choose>");
    if held.kind == "commit" {
        if let Some(said) =
            the_sentence_a_stopped_notes_merge_reads(root, held.holder.as_str(), short)
        {
            // What:     the sentence for a commit a stopped notes merge holds, in the words of that state.
            // Why:      a branch is not what keeps it: the person finishes the merge or ends it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return said;
            // ```
            return said;
        }
        // What:     the sentence for a commit no name that outlives the worktree reaches.
        // Why:      a branch is the name Git can hold for a commit, and the command that makes one is the way forward.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `${holder} names the commit ${short}, ...`;
        // ```
        return format!(
            "{} names the commit {short}, and no name that outlives the worktree reaches it, so a removal would delete \
             the only name it has and `git gc --prune=now` would take it. Give it a name of your own first, with `git branch \
             {named} {short}` run in {quoted}, then remove the worktree again",
            held.holder
        );
    }
    // What:     the sentence for an object that is no commit.
    // Why:      reachability answers for a commit alone, so the object is kept as it stands and a tag is the one name
    //           Git can hold for a tree or a blob.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${holder} names the ${kind} ${short}, ...`;
    // ```
    return format!(
        "{} names the {kind} {short}, which is no commit and which nothing proves outlives the removal. Give it a name \
         of your own first, with `git tag {named} {short}` run in {quoted} (a tag may name an object of that kind), then \
         remove the worktree again",
        held.holder,
        kind = held.kind,
    );
}

/// The controls of this sentence stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_the_sentence_a_person_reads_tests.rs"]
mod tests;
