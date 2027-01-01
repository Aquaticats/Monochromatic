//! What:
//!  The branch names `git branch`,
//!  `git checkout` and `git switch` create explicitly.
//! Why:
//!  These are the branch-creating commands the owner's answer names,
//!  and each names its new branch in an option (`-b`,
//!  `-B`,
//!  `-c`,
//!  `-C`,
//!  `--orphan`) or,
//!  for `--track`,
//!  as the one operand.
//!  A name Git copies from a remote branch is left alone,
//!  because that name already exists.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! branchNames({ region: ['-b', 'feat/ccc-push', 'main'] }); // ['feat/ccc-push']
//! ```

use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_branch_mode::branch_creates;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_branch_table::{
    BRANCH_TABLE,
    COPY,
    COPY_FORCE,
};
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_branch_target::creates_explicitly;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_checkout_table::{
    NEW_BRANCH,
    NEW_BRANCH_FORCE,
    ORPHAN,
    TRACK,
};
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::reading_a_command_line_option_by_option::parse_options;
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::questions_about_typed_options::{
    is_enabled,
    is_stated,
    last_occurrence,
    positional_tokens,
    value_bytes,
};
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::{
    DEFAULT_MODE,
    OptionSpec,
    ParsedOptions,
};
use crate::running_every_check_in_order::the_built_in_policies::rule_name_description_text::text_of;
use crate::understanding_the_git_command_you_typed::spellings_that_switch_the_wrapper_off::escape_hatch_spellings::{
    BRANCH_WORKTREE_ESCAPE_HATCH,
    NAME_DESCRIPTION_ESCAPE_HATCH,
};
use std::ffi::OsString;

/// What:
///  `pub(crate) const REGION_FLAGS: &[&[u8]]` is the one list of wrapper-only flags a branch region may carry:
///  the branch-worktree hatch and this policy's own.
///  `&[&[u8]]` is a borrowed,
///  read-only list of borrowed bytes;
///  the sibling `[&[u8]; 2]` would carry a hand-counted length every added flag has to edit.
/// Why:
///  `git branch`,
///  `git checkout` and `git switch` are tokenized with one list,
///  and a hatch that remained would otherwise read as a branch name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REGION_FLAGS = [BRANCH_WORKTREE_ESCAPE_HATCH, ESCAPE_HATCH].map((flag) => encode(flag));
/// ```
pub(crate) const REGION_FLAGS: &[&[u8]] = &[
    BRANCH_WORKTREE_ESCAPE_HATCH.as_bytes(),
    NAME_DESCRIPTION_ESCAPE_HATCH.as_bytes(),
];

/// What:
///  `fn branch_names({ region }) -> Vec<String>` answers the names one `git branch` region creates.
/// Why:
///  `git branch <name>` creates that name,
///  `git branch -c <old> <new>` creates the second,
///  and any other form creates nothing,
///  which is what `branch_creates` decides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function branchNames({ region }): string[];
/// ```
pub(crate) fn branch_names(region: &[OsString]) -> Vec<String> {
    // What: `parse_options(...)` answers `Result<ParsedOptions, OptionError>`;
    //       `let Ok(...) else` returns when Git would refuse the region.
    // Why:  A region Git refuses makes no name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = parseOptions(region, BRANCH_TABLE, DEFAULT_MODE, REGION_FLAGS);
    // if (parsed === undefined) return [];
    // ```
    let Ok(parsed) = parse_options(region, BRANCH_TABLE, DEFAULT_MODE, REGION_FLAGS) else {
        return Vec::<String>::new();
    };
    let positionals: Vec<usize> = positional_tokens(&parsed, region.len());
    if !branch_creates(&parsed, positionals.len()) {
        return Vec::<String>::new();
    }
    // What: `is_enabled(parsed, COPY) || is_stated(parsed, COPY_FORCE)` asks whether this is a copy,
    //       which takes a source name and a new name.
    // Why:  A copy's first operand is the branch copied from, and only the second is new.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copies = isEnabled(parsed, COPY) || isStated(parsed, COPY_FORCE);
    // ```
    let copies: bool = is_enabled(&parsed, COPY) || is_stated(&parsed, COPY_FORCE);
    let token: Option<usize> = if copies {
        positionals.get(1).copied()
    } else {
        positionals.first().copied()
    };
    let Some(token_index) = token else {
        return Vec::<String>::new();
    };
    let Some(name) = text_of(region[token_index].as_encoded_bytes()) else {
        return Vec::<String>::new();
    };
    return vec![name];
}

/// What:
///  `fn created_branch_names({ parsed, region }) -> Vec<String>` answers the branch name an explicit creation of
///  `git checkout` or `git switch` named.
///  `&ParsedOptions` borrows the tokenized region.
/// Why:
///  `-b`,
///  `-B`,
///  `-c`,
///  `-C` and `--orphan` each carry the new name,
///  and `--track` without one of them takes the name from the single operand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createdBranchNames({ parsed, region }): string[];
/// ```
fn created_branch_names(
    parsed: &ParsedOptions,
    region: &[OsString],
) -> Vec<String> {
    // What: `[NEW_BRANCH, NEW_BRANCH_FORCE, ORPHAN]` is a fixed array of the three option identifiers that name a
    //       new branch; the loop walks it by value because `u16` is `Copy`.
    // Why:  The last of them written is the one Git creates.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const id of [NEW_BRANCH, NEW_BRANCH_FORCE, ORPHAN]) { /* ... */ }
    // ```
    for id in [NEW_BRANCH, NEW_BRANCH_FORCE, ORPHAN] {
        let Some(occurrence) = last_occurrence(parsed, id) else {
            continue;
        };
        if occurrence.negated {
            continue;
        }
        let Some(value) = occurrence.value else {
            continue;
        };
        let Some(name) = text_of(value_bytes(region, value)) else {
            return Vec::<String>::new();
        };
        // What: `vec![name]` is a one-item list holding the name.
        // Why:  One option names one branch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [name];
        // ```
        return vec![name];
    }
    if !is_stated(parsed, TRACK) {
        return Vec::<String>::new();
    }
    // What: The `--track` form names no branch itself, so Git takes the single operand as the new name.
    // Why:  Without this `git switch --track origin/x` would judge nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const positionals = positionalTokens(parsed, region.length);
    // ```
    let positionals: Vec<usize> = positional_tokens(parsed, region.len());
    let Some(token) = positionals.first() else {
        return Vec::<String>::new();
    };
    let Some(name) = text_of(region[*token].as_encoded_bytes()) else {
        return Vec::<String>::new();
    };
    return vec![name];
}

/// What:
///  `fn checkout_names({ table, region }) -> Vec<String>` answers the name a `git checkout` or `git switch`
///  creates explicitly.
///  `&[OptionSpec]` borrows the command's own option table.
/// Why:
///  The two commands share one reading because their option identifiers are the same,
///  and a guessed name is left alone because the remote already holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkoutNames({ table, region }): string[];
/// ```
pub(crate) fn checkout_names(
    table: &[OptionSpec],
    region: &[OsString],
) -> Vec<String> {
    let Ok(parsed) = parse_options(region, table, DEFAULT_MODE, REGION_FLAGS) else {
        return Vec::<String>::new();
    };
    if !creates_explicitly(&parsed) {
        return Vec::<String>::new();
    }
    return created_branch_names(&parsed, region);
}
