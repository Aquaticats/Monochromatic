//! What:
//!  Whether one invocation is the question `git monochromatic-git-policy-cli --help`,
//!  whose whole answer is a constant compiled into the program.
//! Why:
//!  The wrapper makes its pass over the repository's lock files at its start and cannot know what it was asked until it
//!  has planned the invocation, so an answer that touches no repository paid that pass too:
//!  measured 2026-11-29 under this machine's I/O pressure, one `git monochromatic-git-policy-cli --help` in this checkout
//!  took 1163.3 ms against 5.1 ms for the same question asked in a folder outside any repository
//!  (`doc/troubleshooting/pi-run-starts-that-ended-without-a-run-2026-11-26.md`,
//!  "A start refused because the wrapper answered slowly"),
//!  and the same question is the first thing a launcher asks before it starts a session.
//!  So the pass is skipped for exactly this question,
//!  and nothing else about an invocation changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function asksForTheNamespaceHelp(args: OsString[]): boolean;
//! ```

/// What:
///  `ManagementAction` is what the namespace's grammar decided an invocation is,
///  and `parse_management_arguments` is that grammar;
///  `ManagementAction::Help` is its answer for `--help` or `-h` alone.
/// Why:
///   The question here is exactly "does the namespace's own grammar answer help", so asking the grammar keeps one list of
///  spellings in the crate instead of a second list that could drift from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ManagementAction, parseManagementArguments } from './management_arguments.ts';
/// ```
use crate::management_arguments::{
    ManagementAction,
    parse_management_arguments,
};

/// What:
///  `Controls` is the record of what the wrapper-only tokens before the subcommand asked for,
///  `no_controls()` is that record with nothing asked for,
///  and `strip_global_controls` is the one reader that removes those tokens and fills the record.
/// Why:
///   The namespace word is read after those tokens for the same reason every later decision reads it there:
///  `git -C /x monochromatic-git-policy-cli --help` is the same question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Controls, noControls, stripGlobalControls } from './wrapper_controls.ts';
/// ```
use crate::wrapper_controls::{
    Controls,
    no_controls,
    strip_global_controls,
};

/// What:
///  `GlobalLayout` says where the subcommand starts and whether the words before it form a command at all,
///  `GlobalOutcome::Command` is the answer that says they do,
///  and `global_layout` is the reader that works it out over Git 2.56.0's global options.
/// Why:
///   The namespace word sits where a subcommand sits, so the position it is read at comes from the same reader Git's own
///  arguments are parsed with, and a prefix that names no command answers "not this question" without a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GlobalLayout, GlobalOutcome, globalLayout } from './global_arguments.ts';
/// ```
use crate::global_arguments::{
    GlobalLayout,
    GlobalOutcome,
    global_layout,
};

/// What:
///  `COMMAND_WORD` holds both spellings of the namespace word:
///  `current` is `monochromatic-git-policy-cli` and `earlier` is the retired `cli-git`.
///  A `&'static str` is text baked into the program for its whole run; the sibling `String` is owned and growable.
/// Why:
///   The earlier spelling is answered by the same code with one notice line, so it prints the same constant and pays the
///  same walk, and asking for it must skip the walk too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COMMAND_WORD } from './wrapper_names_old_and_new.ts';
/// ```
use crate::wrapper_names_old_and_new::COMMAND_WORD;

/// What:
///  `OsString` is owned operating-system text of raw bytes, and its sibling `String` must be valid UTF-8.
/// Why:
///   An argument may hold bytes that are not UTF-8, and this reader only ever compares whole words, so it never has to
///  decode them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string, but byte-preserving.
/// ```
use std::ffi::OsString;

/// What:
///  `fn asks_for_the_namespace_help(arguments: &[OsString]) -> bool` answers whether these words, which are the
///  arguments after the program's own name, are the namespace word followed by the namespace's own help request.
///  `&[OsString]` is a borrowed list this function neither owns nor changes; the sibling `Vec<OsString>` is owned, and
///  borrowing is what lets the caller keep its arguments after the call.
///  `bool` is `true` or `false`; the sibling `Option<()>` would carry no more.
/// Why:
///   The wrapper's start runs its pass over the repository's Git directories before it plans an invocation, and this
///  answer is what lets the one question whose answer is a constant skip that pass
///  (`entry.rs`, `run_an_invocation`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function asksForTheNamespaceHelp(arguments: OsString[]): boolean {
///   const { clean } = stripGlobalControls(arguments);
///   const layout = globalLayout(clean);
///   if (layout.outcome !== 'command') return false;
///   const words = clean.slice(layout.prefixLen);
///   const isNamespace = words[0] === COMMAND_WORD.current || words[0] === COMMAND_WORD.earlier;
///   if (!isNamespace) return false;
///   return parseManagementArguments(words.slice(1)).kind === 'help';
/// }
/// ```
pub(crate) fn asks_for_the_namespace_help(arguments: &[OsString]) -> bool {
    // What: `no_controls()` is the record of the wrapper-only tokens with nothing asked for yet, and `mut` is what lets
    //  the reader below fill it. A record rather than a list because each token means something to a later policy.
    // Why:  The reader needs a record to write into, and this call has nothing else to say about the tokens it removes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let controls: Controls = noControls();
    // ```
    let mut controls: Controls = no_controls();
    // What: `strip_global_controls` borrows the arguments read-only and answers the words with those tokens removed, as a
    //  `Vec<OsString>` this function owns.
    // Why:  Git's own reading stops at those tokens, so the namespace word has to be looked for behind them or it is
    //  hidden from this answer and the pass runs where it need not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clean: OsString[] = stripGlobalControls(arguments, controls);
    // ```
    let clean: Vec<OsString> = strip_global_controls(arguments, &mut controls);
    // What: `global_layout` borrows the cleaned words and answers where the subcommand starts.
    // Why:  The namespace word is a subcommand, so its position is whatever Git's own global options leave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const layout: GlobalLayout = globalLayout(clean);
    // ```
    let layout: GlobalLayout = global_layout(clean.as_slice());
    // What: `GlobalOutcome::Command` is the variant that says the words name a subcommand; `!=` compares the two
    //  variants because the enum derives `PartialEq`.
    // Why:  A `--version` or a bare `-C` without a command reaches no namespace word, so answering `true` would skip the
    //  pass for an invocation that is about to run Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (layout.outcome !== 'command') return false;
    // ```
    if layout.outcome != GlobalOutcome::Command {
        return false;
    }
    // What: `clean.get(a..)` borrows the words from the subcommand on as an `Option<&[OsString]>`, and
    //  `unwrap_or_default()` answers an empty borrowed slice where the range runs past the end.
    // Why:  The words this answer is about start at the subcommand, so the borrowing keeps the list and its positions
    //  together instead of counting again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words: OsString[] = clean.slice(layout.prefixLen) ?? [];
    // ```
    let words: &[OsString] = clean.get(layout.prefix_len..).unwrap_or_default();
    // What: `.first()` borrows the list's first word as an `Option<&OsString>`, and `let ... else` runs the block after
    //  the `else` where that answer is `None`.
    // Why:  A subcommand the layout found is at least one word, and a list with none cannot be the question.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const namespace = words[0];
    // if (namespace === undefined) return false;
    // ```
    let Some(namespace) = words.first() else {
        return false;
    };
    // What: `*namespace == COMMAND_WORD.current` compares the operating-system text with the plain text whatever bytes
    //  the argument holds (`*` reads the borrowed word's own value); `&&` is "both spellings".
    // Why:  Any other subcommand reaches Git or a policy, which reads the repository, so the pass must run for it.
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
    // What: `words.get(1..)` borrows every word after the namespace word, which is what the namespace's grammar reads.
    // Why:  The grammar is the crate's one list of help spellings, so the words it reads are the words after the
    //  namespace word and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest: OsString[] = words.slice(1);
    // ```
    let rest: &[OsString] = words.get(1..).unwrap_or_default();
    // What: `if let Ok(ManagementAction::Help) = ...` runs the block only when the grammar answers help; every other
    //  answer, including a refused one, falls to the `return false` after it.
    // Why:  A word after the help flag is refused by this same grammar without touching a repository, and a command word
    //  such as `check` reads one, so both must keep the pass rather than be guessed at here.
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

/// The controls of this answer, kept out of the release executable.
#[cfg(test)]
#[path = "namespace_help_question_tests.rs"]
mod tests;
