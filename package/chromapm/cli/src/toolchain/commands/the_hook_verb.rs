//! What:
//! `chromapm hook bash`,
//! `chromapm hook zsh`,
//! `chromapm hook fish` and `chromapm hook pwsh`:
//! print the shell text a start file loads to put a checkout's folders on `PATH` after `cd`.
//! Why:
//! A person writes `eval "$(chromapm hook bash)"` in a start file,
//! so the command prints exactly the text and nothing else on standard output,
//! and needs no plan or checkout of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function hookVerb(matches: ParsedArgs): number {
//!   const shell = matches.getOne('shell');
//!   const text = hookText(shell);
//!   if (text === undefined) return report(new Error(`unknown shell ${shell}`));
//!   return report(text).status === 'whole' ? 0 : 1;
//! }
//! ```

/// Imports `ArgMatches` from `clap`,
/// the parsed command line this verb reads its shell argument from.
use clap::ArgMatches;

/// Imports `ToolchainError` from `super::super::error`,
/// the failure type an unknown shell answers with if the parser ever lets one through.
use super::super::error::ToolchainError;
/// Imports the hook text lookup from `super::super::the_shell_hooks_of_a_checkouts_folder_list`.
use super::super::the_shell_hooks_of_a_checkouts_folder_list::hook_text;
/// Imports the error printer from `super::what_every_verb_prints`.
use super::what_every_verb_prints::report;

/// What:
/// Runs `hook` with the arguments `matches` and returns the exit code.
/// Why:
/// Its whole product is the printed text,
/// so a text that did not reach standard output whole is the command's failure,
/// and an unknown shell name prints the refusal every verb uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function hookVerb(matches: ParsedArgs): number {
///   const shell = matches.getOne('shell');
///   const text = hookText(shell);
///   if (text === undefined) return report(new ToolchainError('usage', [`chromapm hook: unknown shell ${shell}`]));
///   const reached = report(text);
///   return reached.theStatusWhenTheReportIsTheOnlyProduct(0);
/// }
/// ```
pub(super) fn hook_verb(matches: &ArgMatches) -> i32 {
    // What: the shell name is the one required positional argument the parser checked against its allowed names.
    // Why: A missing or unknown name is the parser's refusal, and the fallback below still answers in one sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shell = matches.getOne('shell') ?? '';
    // ```
    let shell: &str = match matches.get_one::<String>("shell") {
        Some(name) => name.as_str(),
        None => "",
    };
    let text: &'static str = match hook_text(shell) {
        Some(found) => found,
        None => {
            return report(&ToolchainError::config(format!(
                "chromapm hook: no hook is written for the shell {shell:?}; choose bash, fish, pwsh or zsh"
            )));
        }
    };
    let reached: crate::notices::TheReportReachedTheStream = crate::notices::report(text);
    return reached.the_status_when_the_report_is_the_only_product(0);
}
