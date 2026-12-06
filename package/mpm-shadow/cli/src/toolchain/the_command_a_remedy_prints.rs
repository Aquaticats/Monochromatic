//! What:
//! The program,
//! the verb and the scope word of the command a printed remedy tells a person to run.
//! Why:
//! A remedy is the whole sentence a person is given,
//! and a global run's remedy that named a verb with no `-g` was a second refusal when it was pasted:
//! `mpm-shadow install --global --lockfile-only --offline` with no global lock printed
//! `run \`mpm-shadow update\` to resolve the plan's tools and write it`,
//! and that command, run as printed in a shell outside any checkout, exited 2 with
//! `no toolchain.plan.jsonc in <dir> or any parent directory;
//! run mpm-shadow inside the repository,
//! set MONOCHROMATIC_WORKTREE_ROOT,
//! or use --global`
//! (issue 6402,
//! measured 2026-11-11 in a disposable home that held a global plan and lock).
//! One function renders that word for every sentence,
//! so the verb a remedy names is the run's own and its scope word is spelled one way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-command-a-remedy-prints.ts
//! export function theCommand(scope: 'repo' | 'global', verb: string, args: string): string
//! ```

/// Imports `ScopeKind` from `super::scope`.
use super::scope::ScopeKind;

/// The name a sentence calls the program,
/// which is the name both scopes' installs put on `PATH`.
pub const PROGRAM_NAME: &str = "mpm-shadow";

/// What:
/// The name a checkout's own install puts on that checkout's `PATH` and a machine-wide install never does.
/// Why:
/// A worktree's plan links `mpm-shadow` a second time under this name,
/// so this tool's shadow of `mpm` is the command a person types in a checkout,
/// and a sentence printed there names it rather than the program a machine-wide run would need;
/// the two names are different because only the checkout's link makes `mpm` this tool
/// (`tests/printed_remedy/every_sentence_names_a_program_the_install_puts_on_path.rs`).
pub const TREE_PROGRAM_NAME: &str = "mpm";

/// What:
/// The command a printed remedy names:
/// the program,
/// the verb,
/// the scope word of the run that printed it,
/// and the arguments.
/// Why:
/// The scope word belongs after the verb
/// (`mpm-shadow update -g cargo:fastmod`,
/// `mpm-shadow install -g --lockfile-only --offline`)
/// and never in the sentence around it,
/// so a person pastes one command and it does what the run that printed it was doing.
/// A checkout's sentence is written with no scope word at all,
/// because `-g` is what a repository run never passes,
/// and the sentence therefore reads as it always did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theCommand(scope: 'repo' | 'global', verb: string, args: string): string {
///   const scopeWord = scope === 'global' ? ' -g' : '';
///   return `mpm-shadow ${verb}${scopeWord}${args === '' ? '' : ' ' + args}`;
/// }
/// ```
pub fn the_command(
    scope: ScopeKind,
    verb: &str,
    arguments: &str,
) -> String {
    // What: the scope word, as the text a command carries between its verb and its arguments:
    //  `""` for a checkout's run and `" -g"` for the machine's, the leading space included so the two
    //  arms below need no second spelling of it.
    // Why: `match` on an enum with a `&'static str` arm keeps the word in one place,
    //  and `-g` is the form every sentence this crate already printed for the machine-wide lock used.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scopeWord = scope === 'global' ? ' -g' : '';
    // ```
    let scope_word: &str = match scope {
        ScopeKind::Repo => "",
        ScopeKind::Global => " -g",
    };
    // What: a verb with no arguments ends the command, so the sentence is
    //  `mpm-shadow update` or `mpm-shadow update -g` with no trailing space to swallow in a Markdown sentence.
    // Why: a trailing space inside backticks is invisible in prose and a person who copies it copies the space.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (args === '') return `mpm-shadow ${verb}${scopeWord}`;
    // ```
    if arguments.is_empty() {
        return format!("{PROGRAM_NAME} {verb}{scope_word}");
    }
    // What: `format!` glues the pieces into one `String`, which the sentence that holds the command keeps.
    // Why: the scope word has to sit between the verb and the arguments, and the arguments are already text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `mpm-shadow ${verb}${scopeWord} ${args}`;
    // ```
    return format!("{PROGRAM_NAME} {verb}{scope_word} {arguments}");
}

/// What:
/// The command a checkout's sentence names:
/// the name that checkout's install links,
/// the verb and the arguments,
/// with no scope word,
/// because `-g` is what a repository run never passes.
/// Why:
/// A checkout's install links this tool's shadow of `mpm` in its own directory,
/// and that is the program the person's shell finds first there;
/// a machine-wide install puts no such name on `PATH`,
/// so the two scopes cannot share one spelling and a helper keeps the difference in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theCommandInACheckout(verb: string, args: string): string {
///   return `mpm ${verb}${args === '' ? '' : ' ' + args}`;
/// }
/// ```
pub fn the_command_in_a_checkout(
    verb: &str,
    arguments: &str,
) -> String {
    // What: a verb with no arguments ends the command, so no trailing space is copied with it.
    // Why: the sentence around this command is prose, and an invisible trailing space inside backticks is copied.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (args === '') return `mpm ${verb}`;
    // ```
    if arguments.is_empty() {
        return format!("{TREE_PROGRAM_NAME} {verb}");
    }
    // What: the command with its arguments after the verb.
    // Why: every checkout sentence this crate prints has the same order, so one builder keeps it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `mpm ${verb} ${args}`;
    // ```
    return format!("{TREE_PROGRAM_NAME} {verb} {arguments}");
}

/// What:
/// The step a repair names after the record of the locks this tool has read or written is mended:
/// the command that run was,
/// run again.
/// Why:
/// A record that cannot be read or written is mended by a hand,
/// not by a verb of this tool,
/// and every verb that reaches the record writes the machine-wide lock's line in it when its own step runs:
/// `install` and `update` as their lock step ends,
/// and a prune when it records the lock it read.
/// So the command that records the lock a person still needs is the command they were running,
/// and the sentence
/// names it rather than the words "the command again" that left them nothing to paste.
/// A caller that knows no command line (a test,
/// a caller that is not a verb of this tool) passes an empty text,
/// and the sentence keeps the older words rather than printing a command nobody ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theStepsAfterTheRecordIsMended(command: string): string {
///   return command === '' ? 'then run the command again' : `then run ${command} again`;
/// }
/// ```
pub fn the_steps_after_the_record_is_mended(command: &str) -> String {
    // What: a caller that knows no command line, which is a test or a step that is not a verb of this tool.
    // Why: printing a command this run never was would be a sentence a person cannot carry out, so the older words
    //  stand where the run's own words are not known.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (command === '') return 'then run the command again';
    // ```
    if command.is_empty() {
        return String::from("then run the command again");
    }
    return format!("then run `{command}` again");
}

/// The unit tests of the command a remedy prints.
#[cfg(test)]
#[path = "the_command_a_remedy_prints_tests.rs"]
mod tests;
