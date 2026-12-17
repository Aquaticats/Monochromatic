//! What:
//!  Remove every wrapper control from one invocation,
//!  before and after the subcommand,
//!       and say how the command's own arguments were read.
//! Why:
//!  Detecting a control and removing it must be one act.
//!  This module is the only place
//!      that removes wrapper tokens:
//!  positions come from Git's own option table of the command where one is ported,
//!  and are deleted by position,
//!  so a control never reaches Git and a message,
//!  value or path that spells a control is never removed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const { args, controls, reading } = stripWrapperControls(rawArgs);
//! ```

/// What:
///  `use` brings names from sibling files into this file;
///  `super::` means "the parent module",
///  where every sibling file of this crate is declared.
/// Why:
///   Each command module reads its region with Git's table and reports where wrapper tokens sat;
///  this module only collects those positions and deletes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseAddRegion } from './command_add.ts';
/// import { withoutTokens } from './command_options_query.ts';
/// ```
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_add::parse_add_region;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_branch_create::{
    branch_creation_command,
    parse_branch_creation_region,
};
use crate::running_the_real_git_program::what_clean_deletes_and_which_config_file_is_read_or_written::command_clean::parse_clean_region;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_commit::parse_commit_region;
use crate::running_the_real_git_program::what_clean_deletes_and_which_config_file_is_read_or_written::command_config::parse_config_region;
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::{OptionError, WrapperOccurrence};
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::questions_about_typed_options::{
    WrapperFlags,
    without_tokens,
};
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_push::parse_push_region;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_reset::parse_reset_region;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_stash::parse_stash_region;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_status::parse_status_region;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_worktree::changes_worktree_registrations;
/// Both spellings of the namespace word:
/// `current` is `monochromatic-git-policy-cli`,
/// `earlier` the retired `cli-git`.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::COMMAND_WORD;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments::{
    GlobalLayout,
    GlobalOutcome,
    global_layout,
    option_tokens,
};
/// The namespace's own grammar,
/// which is the one list of the spellings its help question takes.
use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::management_arguments::ManagementAction;
/// The grammar that reads the command word and every operand after it.
use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::management_arguments_choosing_the_commands_grammar::parse_management_arguments;
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::control_words_for_the_wrapper::{
    CONTROL_SPELLINGS,
    ControlMeaning,
    Controls,
    control_flags,
    control_meaning,
    no_controls,
    record_control,
    strip_global_controls,
};
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::PolicyId;
/// What:
///  `OsString` is owned operating-system text of raw bytes.
///  Sibling the reader might expect:
///  `String`,
///  which must be valid UTF-8.
/// Why:
///   Arguments may hold bytes that are not UTF-8 and are forwarded unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string, but byte-preserving.
/// ```
use std::ffi::OsString;
/// The same boolean spellings the wrapper accepts when reading Git settings.
use crate::running_the_real_git_program::reading_one_git_setting_the_way_git_reads_it::config_snapshot_value_conversions::canonical_bool;

/// What:
///  How the tokens after the subcommand were read.
///  An `enum` is a closed set of named alternatives;
///  `Refused` carries Git's refusal.
///  `#[derive(...)]` asks the compiler to generate copying,
///  debug printing and `==`.
/// Why:
///   The caller must know whether controls were found with Git's own grammar,
///  only at the start of the region,
///  or not at all because Git refuses the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RegionReading = { kind: 'no-command' | 'table' | 'leading-only' } | { kind: 'refused'; error: OptionError };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegionReading {
    /// Git runs no subcommand,
    ///  so there is no region.
    NoCommand,
    /// The command's Git 2.56.0 option table read the whole region.
    Table,
    /// No table is ported for this command:
    ///  only the tokens directly after the subcommand word,
    ///  which no option can claim as its value,
    ///  were examined.
    LeadingOnly,
    /// Git 2.56.0 itself refuses the region;
    ///  only leading tokens were examined.
    Refused(OptionError),
}

/// What:
///  One invocation with its wrapper controls taken out.
///  A `struct` is a record with named fields;
///  `Vec<OsString>` is an owned argument list.
/// Why:
///   Every later stage reads these arguments,
///  which hold nothing Git does not know,
///       and reads the controls' effect from `controls`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StrippedInvocation = { args: string[]; layout: GlobalLayout; controls: Controls; reading: RegionReading };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StrippedInvocation {
    /// The arguments Git may receive:
    ///  no wrapper control in option position remains.
    pub arguments: Vec<OsString>,
    /// Where the subcommand of `arguments` sits and what Git does with the prefix.
    pub layout: GlobalLayout,
    /// What the removed controls asked for.
    pub controls: Controls,
    /// How the command region was read.
    pub reading: RegionReading,
}

/// What:
///  What a command's own escape hatch means,
///  the hatch being the first entry of the flag list its module builds.
/// Why:
///   `git commit` has a hatch for a fixed transform,
///  not for a policy;
///  the other commands' hatches escape a policy;
///  some commands have none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnHatch = { kind: 'none' | 'commit-only' } | { kind: 'policy'; policy: PolicyId };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum OwnHatch {
    /// The command module declares no hatch of its own.
    None,
    /// `--no-enforce-only` of `git commit`.
    CommitOnly,
    /// A hatch that escapes this policy.
    Policy(PolicyId),
}

/// What:
///  Wrapper tokens one table reading found,
///  and what the command's own hatch means.
/// Why:
///   The positions are deleted and the meanings recorded by one shared function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TableControls = { flags: WrapperFlags; own: OwnHatch };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
struct TableControls {
    /// Own-hatch positions and every other control,
    ///  by region token index.
    flags: WrapperFlags,
    /// The meaning of the own-hatch positions.
    own: OwnHatch,
}

/// What:
///  Wrap the occurrences of a module that declares no hatch of its own.
///       `Vec::<usize>::new()` is an empty owned list (`usize` is the list index type).
/// Why:
///   `push`,
///  `status` and `config` report every wrapper token with the caller's own list index,
///  so nothing is an own hatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutOwnHatch = (other: WrapperOccurrence[]): TableControls => ({ flags: { escape: [], other }, own: 'none' });
/// ```
fn without_own_hatch(other: Vec<WrapperOccurrence>) -> TableControls {
    return TableControls {
        flags: WrapperFlags {
            escape: Vec::<usize>::new(),
            other,
        },
        own: OwnHatch::None,
    };
}

/// What:
///  Read the region with the command's Git table,
///  when one is ported.
///  `&[u8]` borrows the subcommand word's bytes;
///  `&[&[u8]]` borrows the control spellings.
///       `Result<Option<T>, E>` is "Git's refusal,
///  or a reading,
///  or no table for this word".
/// Why:
///   Only Git's grammar knows which token is an option and which is an option's value.
/// Gotcha:
///  A trailing `?` returns Git's refusal to our caller,
///  or unwraps the reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTable(word: string, region: string[], flags: string[]): TableControls | undefined; // throws OptionError
/// ```
fn read_table(
    word: &[u8],
    region: &[OsString],
    flags: &[&[u8]],
) -> Result<Option<TableControls>, OptionError> {
    if word == b"commit" {
        // `Ok(Some(x))` is success carrying a present value.
        return Ok(Some(TableControls {
            flags: parse_commit_region(region, flags)?.wrapper,
            own: OwnHatch::CommitOnly,
        }));
    }
    if word == b"add" {
        return Ok(Some(TableControls {
            flags: parse_add_region(region, flags)?.wrapper,
            own: OwnHatch::Policy(PolicyId::AddExplicit),
        }));
    }
    if word == b"reset" {
        return Ok(Some(TableControls {
            flags: parse_reset_region(region, flags)?.wrapper,
            own: OwnHatch::Policy(PolicyId::LinkedWorktreeOnly),
        }));
    }
    if word == b"clean" {
        return Ok(Some(TableControls {
            flags: parse_clean_region(region, flags)?.wrapper,
            own: OwnHatch::Policy(PolicyId::LinkedWorktreeOnly),
        }));
    }
    if word == b"stash" {
        return Ok(Some(TableControls {
            flags: parse_stash_region(region, flags)?.wrapper,
            own: OwnHatch::Policy(PolicyId::LinkedWorktreeOnly),
        }));
    }
    // `if let Some(command) = ...` runs only for `branch`, `checkout` and `switch`.
    if let Some(command) = branch_creation_command(word) {
        return Ok(Some(TableControls {
            flags: parse_branch_creation_region(command, region, flags)?.wrapper,
            own: OwnHatch::Policy(PolicyId::BranchWorktreeOnly),
        }));
    }
    if word == b"push" {
        return Ok(Some(without_own_hatch(
            parse_push_region(region, flags)?.wrapper,
        )));
    }
    if word == b"status" {
        return Ok(Some(without_own_hatch(
            parse_status_region(region, flags)?.wrapper,
        )));
    }
    if word == b"config" {
        return Ok(Some(without_own_hatch(
            parse_config_region(region, flags)?.wrapper,
        )));
    }
    // `Ok(None)` is success carrying "no table for this command".
    return Ok(None);
}

/// What:
///  Record what a table reading found and return the region positions to delete.
///       `&mut Controls` lends the record for writing.
/// Why:
///   An own hatch and a general control are deleted the same way;
///  only their recorded effect differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordTableControls(found: TableControls, controls: Controls): number[];
/// ```
fn record_table_controls(
    found: &TableControls,
    controls: &mut Controls,
) -> Vec<usize> {
    // `.clone()` copies the own-hatch positions into the list this function returns.
    let mut positions: Vec<usize> = found.flags.escape.clone();
    if !found.flags.escape.is_empty() {
        // `match` picks one arm per variant; the compiler refuses a forgotten variant.
        match found.own {
            OwnHatch::None => {}
            OwnHatch::CommitOnly => controls.commit_only_escaped = true,
            OwnHatch::Policy(policy) => record_control(controls, ControlMeaning::Escape(policy)),
        }
    }
    // `for occurrence in &found.flags.other` borrows each general control in argument order.
    for occurrence in &found.flags.other {
        record_control(controls, CONTROL_SPELLINGS[occurrence.flag].meaning);
        positions.push(occurrence.token);
    }
    return positions;
}

/// What:
///  Record and return the positions of the controls directly after the subcommand.
/// Why:
///   The first token after the subcommand word,
///  and each token after a control,
///  cannot be the value of an option,
///  whatever the command's grammar is.
///  Further on,
///  only a ported table can tell an option from a value,
///  so the scan stops at the first token that is not a control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leadingControls(region: string[], controls: Controls): number[];
/// ```
fn leading_controls(
    region: &[OsString],
    controls: &mut Controls,
) -> Vec<usize> {
    let mut positions: Vec<usize> = Vec::<usize>::new();
    // `.iter().enumerate()` yields `(index, token)` pairs in order.
    for (index, token) in region.iter().enumerate() {
        // `.as_encoded_bytes()` lends the raw bytes; `let Some(x) = ... else` leaves the loop.
        let Some(meaning) = control_meaning(token.as_encoded_bytes()) else {
            break;
        };
        record_control(controls, meaning);
        positions.push(index);
    }
    return positions;
}

/// What:
///  Record and return the control positions of a command that has no ported table.
/// Why:
///   `git worktree add` and `git worktree move` take the worktree-copy opt-out,
///  which callers write after the second word.
///  That word is a subcommand,
///  so the token
///       after it cannot be an option's value either,
///  and the same leading scan applies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function untabledControls(word: string, region: string[], controls: Controls): number[];
/// ```
fn untabled_controls(
    word: &[u8],
    region: &[OsString],
    controls: &mut Controls,
) -> Vec<usize> {
    let mut positions: Vec<usize> = leading_controls(region, controls);
    // The first token that is not a control sits right after the leading controls.
    let second_word: usize = positions.len();
    if word == b"worktree" && changes_worktree_registrations(&region[second_word..]) {
        let after: usize = second_word + 1;
        // Positions of the inner scan count from `after`, so each is shifted back.
        for position in leading_controls(&region[after..], controls) {
            positions.push(position + after);
        }
    }
    return positions;
}

/// What:
///  Remove every wrapper control from one invocation.
///  `&[OsString]` borrows the arguments after the program name.
/// Why:
///   Controls before the subcommand go first,
///  because Git's global-option reader would otherwise report them as unknown options and every policy decision built
///       on it would leave the command alone.
///  Then the command's own table,
///  when ported
///       and when Git accepts the region,
///  says where the remaining controls sit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stripWrapperControls(args: string[]): StrippedInvocation;
/// ```
pub fn strip_wrapper_controls(arguments: &[OsString]) -> StrippedInvocation {
    // `mut` allows the scans below to add to the record.
    let mut controls: Controls = no_controls();
    // `&mut controls` lends the record for writing.
    let global_clean: Vec<OsString> = strip_global_controls(arguments, &mut controls);
    // `.as_slice()` lends the owned list as a borrowed view.
    let layout: GlobalLayout = global_layout(global_clean.as_slice());
    if layout.outcome != GlobalOutcome::Command {
        return StrippedInvocation {
            arguments: global_clean,
            layout,
            controls,
            reading: RegionReading::NoCommand,
        };
    }
    let region_start: usize = layout.prefix_len + 1;
    // `&global_clean[n..]` borrows the tokens from index `n` on.
    let region: &[OsString] = &global_clean[region_start..];
    let flags: Vec<&'static [u8]> = control_flags();
    // `.as_encoded_bytes()` lends the raw bytes of the subcommand word.
    let word: &[u8] = global_clean[layout.prefix_len].as_encoded_bytes();
    let table: Result<Option<TableControls>, OptionError> =
        read_table(word, region, flags.as_slice());
    // `match` unpacks the three outcomes into the positions to delete and the reading.
    let (positions, reading): (Vec<usize>, RegionReading) = match table {
        Ok(Some(found)) => (
            record_table_controls(&found, &mut controls),
            RegionReading::Table,
        ),
        Ok(None) => (
            untabled_controls(word, region, &mut controls),
            RegionReading::LeadingOnly,
        ),
        Err(error) => (
            leading_controls(region, &mut controls),
            RegionReading::Refused(error),
        ),
    };
    return StrippedInvocation {
        arguments: without_tokens(global_clean.as_slice(), region_start, positions.as_slice()),
        layout,
        controls,
        reading,
    };
}

/// What:
///  The raw bytes of the command word of an invocation that names a command.
///       `&StrippedInvocation` borrows the invocation;
///  `&[u8]` borrows the word's bytes.
/// Why:
///   Every later decision starts from the command word,
///  read in one place.
/// Gotcha:
///  The caller must have seen that the invocation names a command;
///  without one there is no word and this function panics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandWord(stripped: StrippedInvocation): string { return stripped.args[stripped.layout.prefixLen]; }
/// ```
pub fn command_word(stripped: &StrippedInvocation) -> &[u8] {
    // `.as_encoded_bytes()` lends the raw bytes of the token.
    return stripped.arguments[stripped.layout.prefix_len].as_encoded_bytes();
}

/// What:
///  The tokens after the command word of an invocation that names a command.
///       `&[OsString]` borrows those tokens.
/// Why:
///   The refusal frontier and the push gate both read the command's own options;
///       taking the region from one function keeps the two from reading different tokens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandRegion(stripped: StrippedInvocation): string[] { return stripped.args.slice(stripped.layout.prefixLen + 1); }
/// ```
pub fn command_region(stripped: &StrippedInvocation) -> &[OsString] {
    // `&list[n..]` borrows the tokens from index `n` on.
    return &stripped.arguments[stripped.layout.prefix_len + 1..];
}

/// What:
///  Whether the invocation is the namespace's help question,
///  `git monochromatic-git-policy-cli --help`,
///  whose whole answer is a constant compiled into the program.
///  `arguments` is a borrowed list this function neither owns nor changes,
///  and `bool` is the answer.
/// Why:
///  The wrapper's start makes its pass over the repository's lock files before it plans an invocation,
///  and that pass walks every folder of the Git directory tree.
///  Measured 2026-11-29 on this machine,
///  one `git monochromatic-git-policy-cli --help` inside this checkout cost 1163.3 ms,
///  against 5.1 ms in a folder outside any repository,
///  with 5,093 directory reads against 3
///  (`doc/troubleshooting/pi-run-starts-that-ended-without-a-run.md`,
///  "A start refused because the wrapper answered slowly").
///  The question is also the first thing a launcher asks before it starts a session,
///  so the one invocation whose answer reads no repository skips that pass.
///  This answer is what tells it apart from every command that reads one,
///  which is why it reads the words the way Git's own global options leave them
///  and then asks the namespace's grammar,
///  rather than matching a spelling here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function asksForTheNamespaceHelp(arguments: OsString[]): boolean {
///   const layout = globalLayout(stripGlobalControls(arguments).clean);
///   if (layout.outcome !== 'command') return false;
///   const words = stripGlobalControls(arguments).clean.slice(layout.prefixLen);
///   if (words[0] !== 'monochromatic-git-policy-cli' && words[0] !== 'cli-git') return false;
///   return parseManagementArguments(words.slice(1)).kind === 'help';
/// }
/// ```
pub(crate) fn asks_for_the_namespace_help(arguments: &[OsString]) -> bool {
    // What: `no_controls()` is the record of the wrapper-only tokens with nothing asked for yet,
    //  and `mut` is what lets the reader below fill it.
    // Why:  The reader needs a record to write into,
    //  and this answer has nothing else to say about the tokens it removes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let controls: Controls = noControls();
    // ```
    let mut controls: Controls = no_controls();
    // What: `strip_global_controls` borrows the arguments read-only,
    //  and answers the words with those tokens removed as a `Vec<OsString>` this function owns.
    // Why:  Git's own reading stops at those tokens,
    //  so the namespace word has to be looked for behind them,
    //  or it is hidden from this answer and the pass runs where it need not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clean: OsString[] = stripGlobalControls(arguments, controls);
    // ```
    let clean: Vec<OsString> = strip_global_controls(arguments, &mut controls);
    // What: `global_layout` borrows the cleaned words and answers where the subcommand starts.
    // Why:  The namespace word is a subcommand,
    //  so its position is whatever Git's own global options leave,
    //  which is the position every other decision here reads it at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const layout: GlobalLayout = globalLayout(clean);
    // ```
    let layout: GlobalLayout = global_layout(clean.as_slice());
    // What: `GlobalOutcome::Command` is the variant that says the words name a subcommand,
    //  and `!=` compares the two variants because the enum derives `PartialEq`.
    // Why:  A `--version` or a bare `-C` without a command reaches no namespace word,
    //  so answering `true` would skip the pass for an invocation about to run Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (layout.outcome !== 'command') return false;
    // ```
    if layout.outcome != GlobalOutcome::Command {
        return false;
    }
    // What: `clean.get(a..)` borrows the words from the subcommand on as an `Option<&[OsString]>`,
    //  and `unwrap_or_default()` answers an empty borrowed slice where the range runs past the end.
    // Why:  These words start at the subcommand,
    //  so borrowing keeps the list and its positions together instead of counting again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words: OsString[] = clean.slice(layout.prefixLen) ?? [];
    // ```
    let words: &[OsString] = clean.get(layout.prefix_len..).unwrap_or_default();
    // What: `.first()` borrows the list's first word as an `Option<&OsString>`,
    //  and `let ... else` runs the block after the `else` where that answer is `None`.
    // Why:  A subcommand the layout found is at least one word,
    //  and a list with none cannot be this question.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const namespace = words[0];
    // if (namespace === undefined) return false;
    // ```
    let Some(namespace) = words.first() else {
        return false;
    };
    // What: `*namespace == COMMAND_WORD.current` compares operating-system text with plain text whatever bytes the argument
    //  holds (`*` reads the borrowed word's own value),
    //  and `||` is "either spelling".
    // Why:  The earlier spelling prints the same constant and pays the same walk,
    //  and any other subcommand reaches Git or a policy that reads the repository.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const isNamespace: boolean = namespace === COMMAND_WORD.current || namespace === COMMAND_WORD.earlier;
    // if (!isNamespace) return false;
    // ```
    let is_namespace: bool =
        (*namespace == COMMAND_WORD.current) || (*namespace == COMMAND_WORD.earlier);
    if !is_namespace {
        return false;
    }
    // What: `words.get(1..)` borrows every word after the namespace word,
    //  which is what the namespace's grammar reads.
    // Why:  The grammar is the crate's one list of help spellings,
    //  so the words it reads are these and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest: OsString[] = words.slice(1);
    // ```
    let rest: &[OsString] = words.get(1..).unwrap_or_default();
    // What: `if let Ok(ManagementAction::Help) = ...` runs the block only when the grammar answers help,
    //  and every other answer,
    //  a refusal included,
    //  falls to the `return false` after it.
    // Why:  A word after the help flag is refused by this same grammar without touching a repository,
    //  and a command word such as `check` reads one,
    //  so both keep the pass rather than being guessed at here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parseManagementArguments(rest).kind === 'help') return true;
    // return false;
    // ```
    if let Ok(ManagementAction::Help) = parse_management_arguments(rest) {
        return true;
    }
    return false;
}

/// What:
///  The subcommands of Git that take no lock of the repository a command runs in,
///  so no lock of theirs can have been left behind by a killed command.
/// Why:
///  The wrapper's start clears the locks a killed command left,
///  and that pass costs what the repository holds:
///  a walk of its Git directories and one reading of its record folder.
///  These commands write neither the index,
///  nor a reference,
///  nor `HEAD`,
///  nor `packed-refs`,
///  nor the shallow file,
///  nor the list of the reftable backend's tables,
///  which are the locks that pass exists for,
///  so a command of theirs neither meets one of them nor leaves one,
///  and the pass buys it nothing.
///  Measured on a disposable fixture with its index stat-dirty,
///  under `strace --follow-forks` and real Git 2.56.1,
///  each word below opened no path ending in `.lock`,
///  where `git status --short` and `git add` opened `.git/index.lock`
///  and `git commit` also opened `.git/HEAD.lock` and `.git/refs/heads/main.lock`
///  (`doc/which-forwarded-commands-take-no-lock.md`,
///  which names each word's own source).
///  Each of Git 2.56.0's own files for these words holds no occurrence of the word `lock` at all
///  (`repos/git/git@v2.56.0`:
///  `builtin/cat-file.c`,
///  `builtin/for-each-ref.c`,
///  `builtin/log.c`,
///  `builtin/ls-tree.c`,
///  `builtin/merge-base.c`,
///  `builtin/rev-list.c`,
///  `builtin/rev-parse.c` and `version.c`).
///  A word whose command has a form that writes is not here at all:
///  `git symbolic-ref HEAD` reads and `git symbolic-ref HEAD refs/heads/x` writes,
///  `git describe --dirty` takes the index lock where `git describe` does not
///  (`builtin/describe.c`,
///  `repo_hold_locked_index`),
///  and none of them is skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUBCOMMANDS_THAT_TAKE_NO_LOCK = ['cat-file', 'for-each-ref', 'log', 'ls-tree', 'merge-base', 'rev-list', 'rev-parse', 'show', 'version'];
/// ```
const SUBCOMMANDS_THAT_TAKE_NO_LOCK: [&[u8]; 9] = [
    // `git cat-file`: reads one object or one object's type, and writes the object store never.
    b"cat-file",
    // `git for-each-ref`: lists references, and takes no reference lock to do it.
    b"for-each-ref",
    // `git log`: walks commits, and writes no file of the repository.
    b"log",
    // `git ls-tree`: prints one tree's entries, and writes nothing.
    b"ls-tree",
    // `git merge-base`: finds the common ancestor of two commits, and writes nothing.
    b"merge-base",
    // `git rev-list`: walks commits and prints them, and writes nothing.
    b"rev-list",
    // `git rev-parse`: reads a name and prints what it names, and writes nothing.
    b"rev-parse",
    // `git show`: prints one object, and writes nothing.
    b"show",
    // `git version`: prints the version, and reads no repository at all.
    b"version",
];

/// What:
///  Whether Git received a single false value for its optional locks switch.
/// Why:
///  An editor can request a read-only status through the environment.
///  An absent or malformed value cannot prove that the command skips the lock.
///  A duplicate could resolve differently when forwarded through a child process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const disabled = values.length === 1 && canonicalBool(values[0]) === false;
/// ```
fn optional_locks_are_disabled(environment: &[(OsString, OsString)]) -> bool {
    let mut settings = environment
        .iter()
        .filter(|(name, _)| return name == "GIT_OPTIONAL_LOCKS");
    let Some((_, value)) = settings.next() else {
        return false;
    };
    return settings.next().is_none()
        && canonical_bool(Some(value.as_encoded_bytes())) == Some(false);
}

/// What:
///  Which locks one invocation may take of the repository it runs in.
///  `None` is an answer that touches no lock,
///  `OptionalIndexOnly` Git's `status` with optional locks enabled,
///  and `Required` every other answer,
///  including one whose words this reader cannot place.
/// Why:
///  A command that takes only Git's optional `index.lock` goes on when it cannot take that lock,
///  so it needs no walk of every Git directory before it starts;
///  the full walk stays for every command that must take a lock,
///  so an abandoned lock is still found by the command it would stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LocksAnAnswerMayTake = 'none' | 'optionalIndexOnly' | 'required';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LocksAnAnswerMayTake {
    /// The invocation's whole answer touches no lock of the repository.
    None,
    /// Git's `status` asks only for its optional `index.lock` and goes on without it.
    OptionalIndexOnly,
    /// The invocation may take or meet a lock of the repository,
    /// so the full pass stays.
    Required,
}

/// What:
///  Which locks one invocation may take:
///  none for the namespace's help question and Git's global queries,
///  Git's optional `index.lock` only for `status` with optional locks enabled,
///  and required for every other answer.
/// Why:
///  The wrapper's start meets the locks a killed command left before the command reaches Git,
///  and that pass costs what the repository holds:
///  a walk to `MOST_ENTRIES` entries of every Git directory and one reading of the record folder,
///  which in this repository is 1,756,015 records costing about 1.2 s of every Git command
///  (issue 6923,
///  measured 2026-12-05T01:06:42-05:00).
///  An invocation whose answer touches no lock gains nothing from that pass,
///  so it skips it whole and reads no record and lists no directory.
///  A `status` with optional locks enabled asks only for the index lock,
///  which Git skips when it cannot take it,
///  so its start looks only where its own index lock stands and reads records only when that lock exists.
///  The full walk stays for every command that must take a lock,
///  so an abandoned lock is still found by the command it would stop.
///  This is the one question the start asks,
///  so a later invocation that may skip part of the pass is added here and nowhere else,
///  and the namespace's own help question keeps its answer inside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function locksAnAnswerMayTake(args: string[], environment: Environment): LocksAnAnswerMayTake {
///   if (asksForTheNamespaceHelp(args)) return 'none';
///   const clean = stripGlobalControls(args);
///   const layout = globalLayout(clean);
///   if (layout.outcome === 'query') return 'none';
///   if (layout.outcome !== 'command') return 'required';
///   if (clean[layout.prefixLen] === 'status') {
///     const disabled = optionTokens(clean.slice(0, layout.prefixLen)).includes('--no-optional-locks')
///       || optionalLocksAreDisabled(environment);
///     return disabled ? 'none' : 'optionalIndexOnly';
///   }
///   return SUBCOMMANDS_THAT_TAKE_NO_LOCK.includes(clean[layout.prefixLen]) ? 'none' : 'required';
/// }
/// ```
pub(crate) fn locks_an_answer_may_take(
    arguments: &[OsString],
    environment: &[(OsString, OsString)],
) -> LocksAnAnswerMayTake {
    // A control record for the wrapper-only tokens `strip_global_controls` removes, which this answer has nothing else to
    //  say about.
    let mut controls: Controls = no_controls();
    // Whether the invocation is the namespace's own help question, whose whole answer is a constant.
    if asks_for_the_namespace_help(arguments) {
        return LocksAnAnswerMayTake::None;
    }
    // The words with the wrapper-only tokens removed, which is where Git's own reading of the options begins.
    let clean: Vec<OsString> = strip_global_controls(arguments, &mut controls);
    // Where Git's subcommand starts, or which question Git answers instead of running one.
    let layout: GlobalLayout = global_layout(clean.as_slice());
    // A global query is answered by Git before it reads any repository: `--version`, `--help`, `--exec-path`, a path of the
    //  documentation or the command inventory. None of them writes a file, so none can meet a lock.
    if layout.outcome == GlobalOutcome::Query {
        return LocksAnAnswerMayTake::None;
    }
    // A missing value, an option Git refuses and a list with no subcommand all end in Git's own words, which the start
    //  cannot decide from here; they keep the full pass.
    if layout.outcome != GlobalOutcome::Command {
        return LocksAnAnswerMayTake::Required;
    }
    // The words from the subcommand on, which is the whole region this answer reads.
    let words: &[OsString] = clean.get(layout.prefix_len..).unwrap_or_default();
    // A command layout with no word after it cannot happen, and a list with none is no command this answer knows.
    let Some(word) = words.first() else {
        return LocksAnAnswerMayTake::Required;
    };
    // Git compares the command name as raw bytes.
    let bytes: &[u8] = word.as_encoded_bytes();
    // Git's cmd_status asks for the index lock only with optional locks enabled.
    // Read only global option names. A directory after -C and a path after status
    // can both be named --no-optional-locks without disabling the index write.
    if bytes == b"status" {
        // Whether the global option or the environment told Git to skip its optional index lock.
        let disabled: bool = option_tokens(&clean[..layout.prefix_len])
            .into_iter()
            .any(|option| return option.as_encoded_bytes() == b"--no-optional-locks")
            || optional_locks_are_disabled(environment);
        if disabled {
            return LocksAnAnswerMayTake::None;
        }
        // Ordinary status asks only for Git's optional index lock, which Git goes on without when it cannot take it.
        return LocksAnAnswerMayTake::OptionalIndexOnly;
    }
    // Whether the subcommand is one of the words that take no lock; `contains` compares the borrowed bytes of each.
    if SUBCOMMANDS_THAT_TAKE_NO_LOCK.contains(&bytes) {
        return LocksAnAnswerMayTake::None;
    }
    // Every other answer may take or meet a lock, so it keeps the full pass.
    return LocksAnAnswerMayTake::Required;
}

/// What:
///  Whether one invocation's whole answer touches no lock of the repository it runs in,
///  so the pass over the repository's lock files changes nothing it could say.
/// Why:
///  A command that takes no lock meets none and leaves none,
///  so the start can skip both the full walk and the optional index lock lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theAnswerTakesNoLock(args: string[], environment: Environment): boolean {
///   return locksAnAnswerMayTake(args, environment) === 'none';
/// }
/// ```
#[cfg(test)]
pub(crate) fn the_answer_takes_no_lock(
    arguments: &[OsString],
    environment: &[(OsString, OsString)],
) -> bool {
    // The answer is true only when the parsed invocation asks for no lock at all.
    return locks_an_answer_may_take(arguments, environment) == LocksAnAnswerMayTake::None;
}

/// What:
///  Whether one invocation asks only for Git's optional `index.lock`.
/// Why:
///  Such a command goes on when it cannot take that lock,
///  so its start looks only where its own index lock stands instead of walking every Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theAnswerTakesOnlyAnOptionalLock(args: string[], environment: Environment): boolean {
///   return locksAnAnswerMayTake(args, environment) === 'optionalIndexOnly';
/// }
/// ```
#[cfg(test)]
pub(crate) fn the_answer_takes_only_an_optional_lock(
    arguments: &[OsString],
    environment: &[(OsString, OsString)],
) -> bool {
    // The answer is true only for ordinary status with optional locks enabled.
    return locks_an_answer_may_take(arguments, environment)
        == LocksAnAnswerMayTake::OptionalIndexOnly;
}

/// Position,
///  value and separator controls stay out of the release executable.
#[cfg(test)]
#[path = "wrapper_invocation_tests.rs"]
mod tests;
