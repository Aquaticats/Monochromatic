//! What:
//!  Whether the invocation is the namespace's help question.
//! Why:
//!  The launcher's start asks before starting a session,
//!  so its answer skips the repository walk.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function asksForTheNamespaceHelp(arguments: OsString[]): boolean;
//! ```

use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::management_arguments::ManagementAction;
use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::management_arguments_choosing_the_commands_grammar::parse_management_arguments;
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::control_words_for_the_wrapper::{
    Controls,
    no_controls,
    strip_global_controls,
};
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments::{
    GlobalLayout,
    GlobalOutcome,
    global_layout,
};
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::COMMAND_WORD;
use std::ffi::OsString;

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
