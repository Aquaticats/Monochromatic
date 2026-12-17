//! What:
//!  Which of the two index marks a guarded form writes over,
//!  and so which changes of the worktree the guard has to compare itself,
//!  because the status it reads will not.
//! Why:
//!  `git status` does not compare the worktree copy of an entry the index marks assume-unchanged or skip-worktree,
//!  so the policy's one dirtiness reading reports a clean worktree while such an entry holds the person's bytes,
//!  and a form that writes the worktree replaces them with no copy kept anywhere.
//!  Which forms do so is Git's own behaviour,
//!  measured with Git 2.56.1 in throwaway repositories:
//!  `reset --hard`,
//!  a forced `checkout`,
//!  `checkout -- <path>`,
//!  `switch --discard-changes`,
//!  `restore`,
//!  `read-tree --reset -u`,
//!  `checkout-index --force` in the worktree,
//!  `rm --force` and `mv --force` all write over an assume-unchanged entry's file,
//!  while `reset --keep`,
//!  `reset --merge`,
//!  `read-tree -m -u` and the two forms that only move `HEAD`
//!  leave it alone or make Git refuse the command itself first.
//!  A skip-worktree entry is written only by the spellings that name it:
//!  `checkout --ignore-skip-worktree-bits -- <path>`,
//!  `restore --ignore-skip-worktree-bits -- <path>`,
//!  `checkout-index --force --ignore-skip-worktree-bits`
//!  and a forced `git rm`,
//!  whose `--sparse` spelling reaches the entry.
//!  Every other form leaves the entry's file as the person wrote it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // marksTheFormWritesOver('ResetHard', ['--hard', 'topic']) === { assumeUnchanged: true, skipWorktree: false }
//! ```

/// The `git checkout` table and its row for the spelling that writes skip-worktree entries.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_checkout_table::{
    CHECKOUT_TABLE,
    IGNORE_SKIP_WORKTREE_BITS as CHECKOUT_IGNORE_SKIP_WORKTREE_BITS,
};
/// The `git read-tree` table and its `-u` row.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_discard::{
    READ_TREE_TABLE,
    UPDATE,
    spells_long,
};
/// The `git checkout-index` table,
///  its `--prefix` row and the one spelling that writes skip-worktree entries.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_discard_written_paths::{
    CHECKOUT_INDEX_TABLE,
    IGNORE_SKIP_WORKTREE_BITS,
    PREFIX,
};
/// The parse of one command's own option table.
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::reading_a_command_line_option_by_option::parse_options;
/// The final-state questions over a tokenized region.
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::questions_about_typed_options::{
    is_enabled,
    value_bytes,
};
/// The shapes the tokenizer answers with.
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::{
    DEFAULT_MODE,
    ParsedOptions,
};
/// The `git reset` mode.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_reset::{
    ResetMode,
    parse_reset_region,
};
/// The forms the policy guards.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
use std::ffi::OsString;

/// What:
///  The changes the guard must compare itself before this form runs:
///  whether it writes over the entries the index marks assume-unchanged,
///  and whether it writes over the entries it marks skip-worktree.
///  A `struct` is a record with named fields.
/// Why:
///   The two marks are written by different sets of forms,
///  so one answer per mark lets the refusal name the mark it found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MarksTheFormWritesOver = { assumeUnchanged: boolean; skipWorktree: boolean };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MarksTheFormWritesOver {
    /// Whether the form writes worktree files over the entries marked assume-unchanged.
    pub assume_unchanged: bool,
    /// Whether the form writes the entries marked skip-worktree,
    ///  which only the spellings naming them do.
    pub skip_worktree: bool,
}

/// What:
///  Which marks the form `command` writes over,
///  read from its own region.
///  `&[OsString]` borrows the tokens after the word the guard decided about.
/// Why:
///   A form that writes nothing over a marked entry loses nothing behind a mark,
///  so the guard asks no Git question for it,
///  and a region Git refuses is the refusal and is read as writing nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function marksTheFormWritesOver(command: GuardedCommand, region: string[]): MarksTheFormWritesOver;
/// ```
pub(crate) fn marks_the_form_writes_over(
    command: GuardedCommand,
    region: &[OsString],
) -> MarksTheFormWritesOver {
    let writes_nothing: MarksTheFormWritesOver = MarksTheFormWritesOver {
        assume_unchanged: false,
        skip_worktree: false,
    };
    return match command {
        // Only `--hard` writes the worktree over the entry; `--keep` and `--merge` leave it.
        GuardedCommand::ResetHard => {
            let hard: bool = match parse_reset_region(region, &[]) {
                Ok(facts) => matches!(facts.mode, Some(ResetMode::Hard)),
                Err(_) => false,
            };
            MarksTheFormWritesOver {
                assume_unchanged: hard,
                skip_worktree: false,
            }
        }
        // A checkout that overwrites writes whatever file its tree or its paths name.
        GuardedCommand::CheckoutPaths => MarksTheFormWritesOver {
            assume_unchanged: true,
            skip_worktree: checkout_names_skip_worktree_entries(region),
        },
        GuardedCommand::SwitchForce | GuardedCommand::Move => MarksTheFormWritesOver {
            assume_unchanged: true,
            skip_worktree: false,
        },
        // A forced removal is asked about both marks: its `--sparse` spelling deletes a skip-worktree entry,
        //  and one question for every forced removal keeps the rare state safe without telling spellings apart.
        GuardedCommand::Remove => MarksTheFormWritesOver {
            assume_unchanged: true,
            skip_worktree: true,
        },
        // A restore writes the paths it names, and Git writes a skip-worktree entry only when the
        //  region asks for it with its own long option.
        GuardedCommand::RestoreWorktree => MarksTheFormWritesOver {
            assume_unchanged: true,
            skip_worktree: restore_names_skip_worktree_entries(region),
        },
        // A read writes worktree files only with `-u`.
        GuardedCommand::ReadTree => {
            let writes: bool = match parse_options(region, READ_TREE_TABLE, DEFAULT_MODE, &[]) {
                Ok(parsed) => is_enabled(&parsed, UPDATE),
                Err(_) => false,
            };
            MarksTheFormWritesOver {
                assume_unchanged: writes,
                skip_worktree: false,
            }
        }
        // A checkout-index with a prefix writes beside the worktree instead of into it,
        //  where no entry of the index stands.
        GuardedCommand::CheckoutIndex => {
            match parse_options(region, CHECKOUT_INDEX_TABLE, DEFAULT_MODE, &[]) {
                Ok(parsed) if !writes_beside_the_worktree(&parsed, region) => {
                    MarksTheFormWritesOver {
                        assume_unchanged: true,
                        skip_worktree: is_enabled(&parsed, IGNORE_SKIP_WORKTREE_BITS),
                    }
                }
                Ok(_) | Err(_) => writes_nothing,
            }
        }
        _ => writes_nothing,
    };
}

/// What:
///  Whether a `git checkout` region names the entries the index marks skip-worktree.
/// Why:
///   `checkout --ignore-skip-worktree-bits -- <path>` writes an entry Git otherwise leaves alone
///  (measured with Git 2.56.1:
///  it replaced the entry's file while `checkout -- <path>` refused the path),
///  and the row that says so is the checkout table's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkoutNamesSkipWorktreeEntries(region: string[]): boolean;
/// ```
fn checkout_names_skip_worktree_entries(region: &[OsString]) -> bool {
    return match parse_options(region, CHECKOUT_TABLE, DEFAULT_MODE, &[]) {
        Ok(parsed) => is_enabled(&parsed, CHECKOUT_IGNORE_SKIP_WORKTREE_BITS),
        Err(_) => false,
    };
}

/// What:
///  Whether a `git restore` region names the entries the index marks skip-worktree.
/// Why:
///   `git restore` has no option table here,
///  and its one spelling for those entries is `--ignore-skip-worktree-bits`,
///  which Git accepts abbreviated and with no value
///  (measured with Git 2.56.1:
///  `restore --ignore-skip-worktree-bits -- f.txt` replaced a skip-worktree
///  entry's file while `restore -- f.txt` refused the path).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoreNamesSkipWorktreeEntries(region: string[]): boolean;
/// ```
fn restore_names_skip_worktree_entries(region: &[OsString]) -> bool {
    for token in region {
        let bytes: &[u8] = token.as_encoded_bytes();
        // `--` ends the options, so every token after it is a path.
        if bytes == b"--" {
            return false;
        }
        if spells_long(bytes, "--ignore-skip-worktree-bits", 4) {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether a `git checkout-index` region writes under a prefix that is not the worktree itself.
/// Why:
///   `checkout-index --prefix=out/ --all` writes `out/<path>` and leaves every file of the worktree where it is,
///  which the guard's own texts name as the way to get copies without touching the worktree;
///  `--prefix=` and `--prefix=./` join to the path itself and write over it,
///  so only a prefix whose remainder names something is read as writing elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writesBesideTheWorktree(parsed: ParsedOptions, region: string[]): boolean;
/// ```
fn writes_beside_the_worktree(
    parsed: &ParsedOptions,
    region: &[OsString],
) -> bool {
    let mut elsewhere: bool = false;
    for occurrence in &parsed.occurrences {
        if occurrence.id != PREFIX {
            continue;
        }
        let written: bool = match occurrence.value {
            Some(value) => !names_the_worktree_itself(value_bytes(region, value)),
            // `--prefix` takes a required value, so a use without one is a region Git refuses.
            None => true,
        };
        elsewhere = written;
    }
    return elsewhere;
}

/// What:
///  Whether a prefix joins a path to itself,
///  as an empty prefix,
///  `/` or `./` does.
/// Why:
///   The prefix is prepended to each path of the index,
///  so whatever is left after every leading `./` and `/` is what it adds in front of the worktree path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesTheWorktreeItself(prefix: Buffer): boolean;
/// ```
fn names_the_worktree_itself(prefix: &[u8]) -> bool {
    let mut rest: &[u8] = prefix;
    loop {
        if let Some(after) = rest.strip_prefix(b"./") {
            rest = after;
            continue;
        }
        let Some(after) = rest.strip_prefix(b"/") else {
            return rest.is_empty();
        };
        rest = after;
    }
}

/// One guard's reading of the option tables,
///  its own region and the two spellings that write a skip-worktree entry.
#[cfg(test)]
#[path = "rule_worktree_the_marks_the_index_hides_tests.rs"]
mod tests;
