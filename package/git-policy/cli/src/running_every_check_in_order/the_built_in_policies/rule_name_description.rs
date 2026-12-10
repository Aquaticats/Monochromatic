//! What:
//!  Which branch and worktree names one Git command creates,
//!  read from the arguments alone.
//! Why:
//!  The name policy judges a name the moment a command makes it,
//!  and never a name that already exists:
//!  the commands are the three that create a branch explicitly (`git branch`,
//!  `git checkout -b` and `git switch -c`,
//!  with their force and orphan forms),
//!  and the worktree commands the owner's answer names (`git worktree add` and `git worktree move`).
//! Gotcha:
//!  A name Git copies from a remote branch (`git switch <name>` where one remote holds it) is left alone:
//!  that name already exists and Git only makes a local copy of it.
//!  A name that is not UTF-8 text is left to Git as well,
//!  because the rule's classifier reads text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! namesTheCommandCreates(['worktree', 'add', '-b', 'feat/ccc-push', '../ccc-push']);
//! // ['feat/ccc-push', 'ccc-push']
//! ```

use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_checkout_table::{
    CHECKOUT_TABLE,
    SWITCH_TABLE,
};
use crate::running_every_check_in_order::the_built_in_policies::rule_name_description_branch::{
    branch_names,
    checkout_names,
};
use crate::running_every_check_in_order::the_built_in_policies::rule_name_description_text::{
    last_path_component,
    text_of,
};
use crate::running_every_check_in_order::the_built_in_policies::rule_name_description_worktree_add::worktree_add_names;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments::command_tokens;
use std::ffi::OsString;

/// What:
///  `pub(crate) fn names_the_command_creates({ arguments }) -> Vec<String>` answers every branch and worktree name
///  one invocation creates.
///  `&[OsString]` borrows the arguments the wrapper received.
/// Why:
///  The name policy asks this once per command and judges every answer,
///  so the list of commands lives in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesTheCommandCreates({ arguments: args }): string[];
/// ```
pub(crate) fn names_the_command_creates(arguments: &[OsString]) -> Vec<String> {
    let Some((word, region)) = command_tokens(arguments) else {
        return Vec::<String>::new();
    };
    let subcommand: &[u8] = word.as_encoded_bytes();
    // What: Two `if` chains read the subcommand word and the action word after `worktree`, comparing the raw bytes of
    // each with Git's own spellings.
    // Why: `branch`, `checkout` and `switch` create a branch, and `worktree` holds `add` and `move`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (subcommand === 'branch') return branchNames({ region });
    // ```
    if subcommand == b"branch" {
        return branch_names(region);
    }
    if subcommand == b"checkout" {
        return checkout_names(CHECKOUT_TABLE, region);
    }
    if subcommand == b"switch" {
        return checkout_names(SWITCH_TABLE, region);
    }
    if subcommand == b"worktree" {
        // `add` and `move` are the two worktree actions that make a name.
        // What: `region.first()` is the action word; `.get(1..)` is every token after it, or an empty slice when
        // there is none.
        // Why: A bare `git worktree` holds no action word, and slicing past its end would stop the command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const action = region[0];
        // const after = region.slice(1);
        // ```
        let action: Option<&OsString> = region.first();
        let after: &[OsString] = region.get(1..).unwrap_or(&[]);
        if action.map(|written| return written.as_encoded_bytes()) == Some(&b"add"[..]) {
            return worktree_add_names(after);
        }
        if action.map(|written| return written.as_encoded_bytes()) == Some(&b"move"[..]) {
            return worktree_move_names(after);
        }
    }
    return Vec::<String>::new();
}

/// What:
///  `fn worktree_move_names({ region }) -> Vec<String>` answers the name a `git worktree move` gives:
///  the last part of its new path,
///  which is the second operand.
/// Why:
///  The owner's answer names `git worktree move`,
///  and the name it makes is the new path's;
///  the first operand names the worktree that already exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function worktreeMoveNames({ region }): string[];
/// ```
fn worktree_move_names(region: &[OsString]) -> Vec<String> {
    // What: The operands of `move` are read by dropping every token that starts with `-`, because none of its
    // options (`-f`, `--force`, `--relative-paths`) takes a separate value.
    // Why: The second operand is the new path, and the first is the worktree that already exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const operands = region.filter((token) => !text(token).startsWith('-') || text(token) === '-');
    // ```
    let mut operands: Vec<&OsString> = Vec::<&OsString>::new();
    for token in region {
        let bytes: &[u8] = token.as_encoded_bytes();
        if bytes.starts_with(b"-") && (bytes != b"-") {
            continue;
        }
        operands.push(token);
    }
    let Some(path) = operands.get(1) else {
        return Vec::<String>::new();
    };
    let component: &[u8] = last_path_component(path.as_encoded_bytes());
    let Some(name) = text_of(component) else {
        return Vec::<String>::new();
    };
    return vec![name];
}

///  Which names each command creates.
#[cfg(test)]
#[path = "rule_name_description_tests.rs"]
mod tests;
