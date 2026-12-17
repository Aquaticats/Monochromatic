//! What:
//!  The tree a guarded form writes into the worktree.
//! Why:
//!   Whether an ignored file or an untracked one the worktree holds is replaced depends on the tree the form writes,
//!  so the question has to carry the revision the command names,
//!  or nothing when it names none.
//!  It lives beside `rule_linked_worktree.rs` so that file stays within its line bound
//!  (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // targetTree('ResetHard', ['--hard', 'topic']) === { revision: 'topic' }
//! ```

/// The tables the forms that write a tree are read with.
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::{
    Boundary,
    DEFAULT_MODE,
    OptionSpec,
    ParsedOptions,
};
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::questions_about_typed_options::{
    last_occurrence,
    positional_tokens,
};
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::reading_a_command_line_option_by_option::parse_options;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_checkout_table::{
    CHECKOUT_TABLE,
    GUESS,
    SWITCH_TABLE,
};
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_discard::{
    READ_TREE_TABLE,
    restore_source,
    revision_before_paths,
};
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_reset::RESET_TABLE;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
use std::ffi::OsString;

/// What:
///  The tree a guarded form writes into the worktree.
///  A `struct` is a record with named fields.
/// Why:
///   Whether an ignored file the worktree holds is replaced depends on the tree the form writes,
///  so the question has to carry the revision the command names
///  or nothing when it names none (every form
///       that names no tree writes `HEAD`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TargetTree = { revision?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TargetTree {
    /// The revision the command names,
    ///  or nothing for `HEAD`.
    pub revision: Option<OsString>,
    /// How the form's own Git command resolves a revision word,
    ///  which decides the tree the guard reads.
    pub form: TreeWordForm,
}

/// What:
///  How one guarded form resolves the revision word it carries.
///  A `struct` is a record with named fields;
///  each field is true or false.
/// Why:
///  `checkout` and `switch` take a local branch of a name both a branch and a tag,
///  guess a remote-tracking branch of a short name,
///  and accept a symmetric range as the merge base,
///  while `reset` and `read-tree` read the tag and accept no range;
///  a whole-tree form also refuses a word that names no commit itself before writing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TreeWordForm = { prefers_a_local_branch: boolean; guesses_a_remote_branch: boolean; a_symmetric_range_names_the_merge_base: boolean; the_word_must_name_a_commit: boolean };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TreeWordForm {
    /// Whether `refs/heads/<name>` wins over a tag of that name,
    /// as it does for `checkout` and `switch`.
    pub prefers_a_local_branch: bool,
    /// Whether the form guesses a local branch from a single remote-tracking branch of that name.
    pub guesses_a_remote_branch: bool,
    /// Whether a symmetric range `A...B` names the merge base Git writes for this form.
    pub a_symmetric_range_names_the_merge_base: bool,
    /// Whether Git refuses a word that names no commit itself before writing anything.
    pub the_word_must_name_a_commit: bool,
}

impl TreeWordForm {
    /// What:
    ///  The form an already stored revision names,
    ///  with no branch,
    ///  tag or guess reading.
    ///  A `const` is a value built at compile time.
    /// Why:
    ///  An abort restores a commit read from the operation's own state file,
    ///  which is one stored object and never a branch a command guesses.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const AS_A_STORED_OBJECT = { prefers_a_local_branch: false, guesses_a_remote_branch: false, a_symmetric_range_names_the_merge_base: false, the_word_must_name_a_commit: false };
    /// ```
    pub const AS_A_STORED_OBJECT: TreeWordForm = TreeWordForm {
        prefers_a_local_branch: false,
        guesses_a_remote_branch: false,
        a_symmetric_range_names_the_merge_base: false,
        the_word_must_name_a_commit: false,
    };
}

/// What:
///  The tree a guarded form writes into the worktree,
///  when the form replaces an ignored file that tree tracks whatever `--no-overwrite-ignore` says;
///  nothing for every other form.
///  `&[OsString]` borrows the tokens after the subcommand.
/// Why:
///   A forced `checkout`,
///  a forced `switch` and a hard `reset` overwrite an ignored file whose path their target tree tracks,
///  and an ignored file is where a person keeps their environment and their local secrets;
///  the token that may name another tree comes from that command's own option table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetTree(command: GuardedCommand, region: string[]): TargetTree | undefined;
/// ```
pub fn target_tree(
    command: GuardedCommand,
    region: &[OsString],
) -> Option<TargetTree> {
    // `match` picks the one table the decided form belongs to; `other` is every form that writes no tree.
    let table: &[OptionSpec] = match command {
        GuardedCommand::ResetHard => RESET_TABLE,
        GuardedCommand::CheckoutPaths => CHECKOUT_TABLE,
        GuardedCommand::SwitchForce => SWITCH_TABLE,
        GuardedCommand::ReadTree => READ_TREE_TABLE,
        // `restore` restores `HEAD`'s content unless its own `--source` names another tree.
        GuardedCommand::RestoreWorktree => {
            return Some(TargetTree {
                revision: restore_source(region),
                form: TreeWordForm {
                    prefers_a_local_branch: true,
                    guesses_a_remote_branch: false,
                    a_symmetric_range_names_the_merge_base: true,
                    the_word_must_name_a_commit: false,
                },
            });
        }
        _ => return None,
    };
    let revision: Option<OsString> = revision_before_paths(region, table);
    let form: TreeWordForm = match command {
        // `reset` reads a revision as `rev-parse` does, without preferring a branch or accepting a range,
        //  and its whole-tree modes write only a commit.
        GuardedCommand::ResetHard => TreeWordForm {
            prefers_a_local_branch: false,
            guesses_a_remote_branch: false,
            a_symmetric_range_names_the_merge_base: false,
            the_word_must_name_a_commit: true,
        },
        // `read-tree` takes a tree or commit and reads a tag of a name before a branch.
        GuardedCommand::ReadTree => TreeWordForm {
            prefers_a_local_branch: false,
            guesses_a_remote_branch: false,
            a_symmetric_range_names_the_merge_base: false,
            the_word_must_name_a_commit: false,
        },
        GuardedCommand::CheckoutPaths => checkout_form(region),
        // `switch --force` and `--discard-changes` write a whole tree by moving `HEAD`.
        GuardedCommand::SwitchForce => switch_form(region),
        _ => TreeWordForm::AS_A_STORED_OBJECT,
    };
    return Some(TargetTree {
        revision,
        form,
    });
}

/// What:
///  The word resolution form of a `git checkout` region.
///  `&[OsString]` borrows the region's tokens.
/// Why:
///  With `--` or two positional words the form names paths and takes a tree object,
///  while one word without a path boundary writes a whole tree and needs a commit;
///  a form with `--no-guess` or `checkout.guess=false` never guesses a remote branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkoutForm(region): TreeWordForm;
/// ```
fn checkout_form(region: &[OsString]) -> TreeWordForm {
    // A region Git refuses still gets the widest form, so nothing is read as safe unlooked.
    let Ok(parsed) = parse_options(region, CHECKOUT_TABLE, DEFAULT_MODE, &[]) else {
        return TreeWordForm {
            prefers_a_local_branch: true,
            guesses_a_remote_branch: true,
            a_symmetric_range_names_the_merge_base: true,
            the_word_must_name_a_commit: true,
        };
    };
    let path_form: bool = matches!(parsed.boundary, Boundary::DashDash(_))
        || positional_tokens(&parsed, region.len()).len() > 1;
    if path_form {
        return TreeWordForm {
            prefers_a_local_branch: true,
            guesses_a_remote_branch: false,
            a_symmetric_range_names_the_merge_base: true,
            the_word_must_name_a_commit: false,
        };
    }
    return TreeWordForm {
        prefers_a_local_branch: true,
        guesses_a_remote_branch: guess_is_on(&parsed),
        a_symmetric_range_names_the_merge_base: true,
        the_word_must_name_a_commit: true,
    };
}

/// What:
///  The word resolution form of a `git switch` region that overwrites.
///  `&[OsString]` borrows the region's tokens.
/// Why:
///  A switch always moves `HEAD` to a commit,
///  prefers a local branch of the name,
///  accepts a symmetric range as the merge base and guesses a remote branch unless `--no-guess`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function switchForm(region): TreeWordForm;
/// ```
fn switch_form(region: &[OsString]) -> TreeWordForm {
    // A region Git refuses still gets the widest form, so nothing is read as safe unlooked.
    let Ok(parsed) = parse_options(region, SWITCH_TABLE, DEFAULT_MODE, &[]) else {
        return TreeWordForm {
            prefers_a_local_branch: true,
            guesses_a_remote_branch: true,
            a_symmetric_range_names_the_merge_base: true,
            the_word_must_name_a_commit: true,
        };
    };
    return TreeWordForm {
        prefers_a_local_branch: true,
        guesses_a_remote_branch: guess_is_on(&parsed),
        a_symmetric_range_names_the_merge_base: true,
        the_word_must_name_a_commit: true,
    };
}

/// What:
///  Whether the last `--guess` or `--no-guess` of a parsed region leaves guessing on.
///  `&ParsedOptions` borrows the tokenized region;
///  `bool` is true when guessing is on.
/// Why:
///  Git accepts several spellings and the last one decides,
///  as its own option table does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const guessOn = (parsed) => { const last = parsed.occurrences.filter(o=>o.id===GUESS).at(-1); return last === undefined || !last.negated; };
/// ```
fn guess_is_on(parsed: &ParsedOptions) -> bool {
    // The last stated GUESS row decides; no row means Git's default of guessing on.
    if let Some(last) = last_occurrence(parsed, GUESS) {
        return !last.negated;
    }
    return true;
}
