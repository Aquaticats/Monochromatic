//! What:
//!  The rejection texts for a forced form whose paths hold entries Git did not put there:
//!  the tree it writes over an untracked file,
//!  and the path a forced `mv` or `checkout-index` replaces.
//! Why:
//!   These two refusals are about entries no repository holds,
//!  which the tracked state the usual text describes never names;
//!  they live beside `rule_linked_worktree_messages.rs` so that file stays within its line bound
//!  (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`),
//!  and the shared list of named paths and tree names lives here for both.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // untrackedFileMessage({ command, revision, paths: ['b.txt'] })
//! ```

/// The sentence every text ends with.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rejection_texts_of_the_linked_worktree_rule::HATCH_ADVICE;
/// How a text names the guarded form,
/// what it can destroy,
/// and the alternatives.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rejection_texts_of_the_linked_worktree_rule::describe;
/// The list of named paths and the tree name the texts here share with `rule_linked_worktree_messages.rs`.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rejection_texts_of_the_linked_worktree_rule::{
    named_paths,
    tree_name,
};
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
use std::ffi::OsStr;

/// What:
///  The rejection text for a forced form whose target tree tracks a path where the worktree holds
///  an entry Git did not put there.
///  `&[String]` borrows those entries;
///  `Option<&OsStr>` is the revision the command named.
/// Why:
///   The tracked state of the worktree is clean,
///  so the usual text would say it is dirty;
///  this one names the untracked files the command would replace with the tree's content,
///  and a nested repository among them loses its whole history and its uncommitted work,
///  which no copy of the outer repository holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function untrackedFileMessage({ command, revision, paths }): string;
/// ```
pub(crate) fn untracked_file_message(
    command: GuardedCommand,
    revision: Option<&OsStr>,
    paths: &[String],
) -> String {
    let (name, _risk, instead): (&str, &str, &str) = describe(command);
    return format!(
        "monochromatic-git-policy-cli: {name} is rejected because this worktree holds {}, which the tree of {tree} \
         tracks: Git would replace the content of {them} with the content that tree carries, and nothing else holds \
         {their} bytes. Only the tracked state of the worktree is clean. {instead} {HATCH_ADVICE}",
        named_paths(paths),
        tree = tree_name(revision),
        them = if paths.len() == 1 { "it" } else { "them" },
        their = if paths.len() == 1 { "its" } else { "their" },
    );
}

/// What:
///  The rejection text for a forced `git mv` or `git checkout-index` whose written path holds
///  an entry Git did not put there.
///  `&[String]` borrows those entries.
/// Why:
///   These two forms write the paths their own command line names rather than a tree's,
///  so the text says where the entries stand instead of naming a tree,
///  and an ignored file among them is the person's own environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryInTheWayMessage({ command, paths }): string;
/// ```
pub(crate) fn entry_in_the_way_message(
    command: GuardedCommand,
    paths: &[String],
) -> String {
    let (name, _risk, instead): (&str, &str, &str) = describe(command);
    return format!(
        "monochromatic-git-policy-cli: {name} is rejected because {}, which this command would write, holds {} that \
         Git did not put there: the write would replace {} and nothing else holds {} bytes. {instead} {HATCH_ADVICE}",
        if paths.len() == 1 {
            "the path it writes"
        } else {
            "the paths it writes"
        },
        named_paths(paths),
        if paths.len() == 1 { "it" } else { "them" },
        if paths.len() == 1 { "its" } else { "their" },
    );
}
