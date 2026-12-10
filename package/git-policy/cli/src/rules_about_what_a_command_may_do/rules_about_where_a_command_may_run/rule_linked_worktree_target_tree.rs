//! What:
//!  The tree a guarded form writes into the worktree.
//! Why:
//!   Whether an ignored file or an untracked one the worktree holds is replaced depends on the tree the form
//!  writes,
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
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_checkout_table::{
    CHECKOUT_TABLE,
    SWITCH_TABLE,
};
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_discard::{
    READ_TREE_TABLE,
    restore_source,
    revision_before_paths,
};
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::OptionSpec;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_reset::RESET_TABLE;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
use std::ffi::OsString;

/// What:
///  The tree a guarded form writes into the worktree.
///  A `struct` is a record with named
///       fields.
/// Why:
///   Whether an ignored file the worktree holds is replaced depends on the tree the form writes,
///  so
///       the question has to carry the revision the command names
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
}

/// What:
///  The tree a guarded form writes into the worktree,
///  when the form replaces an ignored file that
///       tree tracks whatever `--no-overwrite-ignore` says;
///  nothing for every other form.
///  `&[OsString]` borrows the tokens after the subcommand.
/// Why:
///   A forced `checkout`,
///  a forced `switch` and a hard `reset` overwrite an ignored file whose path their target
///       tree tracks,
///  and an ignored file is where a person keeps their environment and their local
///       secrets;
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
            });
        }
        _ => return None,
    };
    return Some(TargetTree {
        revision: revision_before_paths(region, table),
    });
}
