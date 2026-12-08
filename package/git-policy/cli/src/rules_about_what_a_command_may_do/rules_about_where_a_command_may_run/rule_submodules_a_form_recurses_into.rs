//! What:
//!  Whether a guarded form moves each submodule's worktree,
//!  which the guard has to read inside those submodules,
//!  because the outer status is not the question.
//! Why:
//!  `git checkout --force --recurse-submodules <tree>`,
//!  `git switch --discard-changes --recurse-submodules <tree>`,
//!  `git reset --hard --recurse-submodules`,
//!  `git read-tree --reset -u --recurse-submodules <tree>`
//!  and `git restore --recurse-submodules -- <submodule>` move each submodule to the commit the target tree records,
//!  writing that submodule's own worktree,
//!  and a repository that sets `submodule.<name>.ignore` hides what stands there from the outer status.
//!  Measured with Git 2.56.1 in throwaway repositories with `submodule.sub.ignore=all`:
//!  each of those forms replaced a tracked edit inside the submodule and left its untracked and ignored files alone.
//!  Git also recurses when the configuration `submodule.recurse` is true and the region says nothing,
//!  which is why a silent region is its own answer here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // recursionIntoSubmodules('ResetHard', ['--hard', '--recurse-submodules', 'topic']) === 'asked'
//! ```

/// The `git checkout` table and its recursion row.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_checkout_table::{
    CHECKOUT_TABLE,
    RECURSE_SUBMODULES as CHECKOUT_RECURSE_SUBMODULES,
    SWITCH_TABLE,
};
/// The `git read-tree` table and its recursion row.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_discard::{
    READ_TREE_TABLE,
    RECURSE_SUBMODULES as READ_TREE_RECURSE_SUBMODULES,
    is_equals,
    spells_long,
};
/// The parse of one command's own option table.
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::reading_a_command_line_option_by_option::parse_options;
/// The question one tokenized region answers about `--recurse-submodules`.
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::questions_about_typed_options::recurse_submodules;
/// The shapes the tokenizer answers with.
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::{
    DEFAULT_MODE,
    ParsedOptions,
};
/// The `git reset` table and its recursion row.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_reset::{
    RECURSE_SUBMODULES as RESET_RECURSE_SUBMODULES,
    RESET_TABLE,
};
/// The forms the policy guards.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
use std::ffi::OsString;

/// What:
///  Whether one guarded form moves each submodule's worktree,
///  and where that answer came from.
///  An `enum` is a closed set of named alternatives.
/// Why:
///  A form that cannot reach a submodule needs no reading of one at all,
///  a region that turned the recursion off loses nothing inside a submodule,
///  and a silent region leaves the answer to the repository's configuration,
///  which only a Git question can read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecursionIntoSubmodules = 'not-this-form' | 'offered' | 'asked' | 'silent';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RecursionIntoSubmodules {
    /// The form writes no submodule's worktree,
    /// whatever its region says.
    NotThisForm,
    /// The form can,
    ///  and the region turned the recursion off with `--no-recurse-submodules` or `=no`.
    Offered,
    /// The form can,
    ///  and the region asked for it.
    Asked,
    /// The form can,
    ///  and the region never spelled the option,
    ///  so the repository's `submodule.recurse` decides.
    Silent,
}

/// What:
///  The answer `--recurse-submodules` left in one tokenized region.
///  `u16` is that option's row in the table the region was read with.
/// Why:
///  The four questions below differ only by which table they read,
///  so the mapping from the option's answer to the enum lives once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerOf(parsed: ParsedOptions, region: string[], id: number): RecursionIntoSubmodules;
/// ```
fn answer_of(
    parsed: &ParsedOptions,
    region: &[OsString],
    id: u16,
) -> RecursionIntoSubmodules {
    return match recurse_submodules(parsed, region, id) {
        Some(true) => RecursionIntoSubmodules::Asked,
        Some(false) => RecursionIntoSubmodules::Offered,
        None => RecursionIntoSubmodules::Silent,
    };
}

/// What:
///  Whether the form `command` moves each submodule's worktree,
///  read from its own region.
///  `&[OsString]` borrows the tokens after the word the guard decided about.
/// Why:
///  A form Git refuses for another reason discards nothing,
///  so a region its own table cannot read is answered as one that never recurses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recursionIntoSubmodules(command: GuardedCommand, region: string[]): RecursionIntoSubmodules;
/// ```
pub(crate) fn recursion_into_submodules(
    command: GuardedCommand,
    region: &[OsString],
) -> RecursionIntoSubmodules {
    let parsed: ParsedOptions = match command {
        GuardedCommand::CheckoutPaths => {
            match parse_options(region, CHECKOUT_TABLE, DEFAULT_MODE, &[]) {
                Ok(parsed) => parsed,
                Err(_) => return RecursionIntoSubmodules::NotThisForm,
            }
        }
        GuardedCommand::SwitchForce => {
            match parse_options(region, SWITCH_TABLE, DEFAULT_MODE, &[]) {
                Ok(parsed) => parsed,
                Err(_) => return RecursionIntoSubmodules::NotThisForm,
            }
        }
        GuardedCommand::ResetHard => match parse_options(region, RESET_TABLE, DEFAULT_MODE, &[]) {
            Ok(parsed) => parsed,
            Err(_) => return RecursionIntoSubmodules::NotThisForm,
        },
        GuardedCommand::ReadTree => match parse_options(region, READ_TREE_TABLE, DEFAULT_MODE, &[])
        {
            Ok(parsed) => parsed,
            Err(_) => return RecursionIntoSubmodules::NotThisForm,
        },
        // `git restore` has no option table here, and its one spelling for this is its own long option.
        GuardedCommand::RestoreWorktree => return restore_recursion(region),
        _ => return RecursionIntoSubmodules::NotThisForm,
    };
    let id: u16 = match command {
        GuardedCommand::CheckoutPaths => CHECKOUT_RECURSE_SUBMODULES,
        GuardedCommand::SwitchForce => CHECKOUT_RECURSE_SUBMODULES,
        GuardedCommand::ResetHard => RESET_RECURSE_SUBMODULES,
        GuardedCommand::ReadTree => READ_TREE_RECURSE_SUBMODULES,
        _ => return RecursionIntoSubmodules::NotThisForm,
    };
    return answer_of(&parsed, region, id);
}

/// What:
///  Whether a `git restore` region moves a submodule's worktree.
/// Why:
///   `restore --recurse-submodules -- <submodule>` restored that submodule's worktree to the commit the
///  superproject records,
///  replacing its tracked edit (measured with Git 2.56.1),
///  and `submodule.recurse` had the same effect,
///  so a region that never spells the option leaves the answer to the configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoreRecursion(region: string[]): RecursionIntoSubmodules;
/// ```
fn restore_recursion(region: &[OsString]) -> RecursionIntoSubmodules {
    let mut answer: RecursionIntoSubmodules = RecursionIntoSubmodules::Silent;
    for token in region {
        let bytes: &[u8] = token.as_encoded_bytes();
        // `--` ends the options, so every token after it is a path.
        if bytes == b"--" {
            return answer;
        }
        // The negation is its own long option, so it is read before the option it negates.
        if spells_long(bytes, "--no-recurse-submodules", 4) {
            answer = RecursionIntoSubmodules::Offered;
            continue;
        }
        if !spells_long(bytes, "--recurse-submodules", 4) {
            continue;
        }
        let value: &[u8] = match bytes.iter().position(is_equals) {
            Some(at) => bytes.get(at + 1..).unwrap_or_default(),
            None => b"",
        };
        let off: bool = matches!(value, b"no" | b"off" | b"false" | b"0");
        answer = if off {
            RecursionIntoSubmodules::Offered
        } else {
            RecursionIntoSubmodules::Asked
        };
    }
    return answer;
}

/// One guard's reading of the five forms that can move a submodule,
/// and the option that says so.
#[cfg(test)]
#[path = "rule_submodules_a_form_recurses_into_tests.rs"]
mod tests;
