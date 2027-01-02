//! What:
//!     Chooses the provider folder whose answer names the commands it answers,
//!     and returns nothing when that provider does not answer the command.
//! Why:
//!     Each provider names its own commands in its own folder,
//!     so a new command changes no file here;
//!     only a new provider adds one arm.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const answers = { beam: beamAnswer, gcloud: gcloudAnswer, ... };
//! // return answers[backendWord]?.(command, matches, rawWords);
//! ```

/// Import clap's parsed options of one command.
use clap::ArgMatches;

/// Import what an answer module returns.
/// What:
///     `SizesAnswer` is either an answer with both streams and a status or the wish to hand the call over.
/// Why:
///     The two cases become an answer or a hand-over of the whole command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SizesAnswer = { kind: 'answered'; stdout: string; stderr: string; status: number } | { kind: 'handOver' };
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Answer one command from the provider folder its backend word names.
/// What:
///     `fn answer_of_the_backend(command, backend_word, matches, raw_words) -> Option<SizesAnswer>`
///     hands the command to that provider's own `answer`,
///     and returns nothing when the backend word names no provider here or the provider does not answer the command.
///     Its sibling is the TypeScript program that answers every call no provider here answers.
/// Why:
///     Each provider reads its own files or asks its own provider,
///     and chooses its own commands and hand-over rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function answerOfTheBackend(command: string, backend: string, matches: Matches, rawWords: readonly string[]) {
///   const provider = PROVIDERS[backend];
///   return provider === undefined ? undefined : provider(command, matches, rawWords);
/// }
/// ```
pub(crate) fn answer_of_the_backend(
    command: &str,
    backend_word: &str,
    matches: &ArgMatches,
    raw_words: &[String],
) -> Option<SizesAnswer> {
    // What: the one provider folder the backend word names.
    // Why:  each provider names its own commands, so only the provider choice stands here.
    return match backend_word {
        "beam" => crate::beam::answer(command, matches, raw_words),
        "gcloud" => crate::gcloud::answer(command, matches, raw_words),
        "podman" => crate::podman::answer(command, matches, raw_words),
        "aws" => crate::aws::answer(command, matches, raw_words),
        "libvirt" => crate::libvirt::answer(command, matches, raw_words),
        "hyper-v" => crate::hyper_v::answer(command, matches, raw_words),
        "utm" => crate::utm::answer(command, matches, raw_words),
        "windows-sandbox" => crate::windows_sandbox::answer(command, matches, raw_words),
        "auto" => crate::answering_commands::auto_exec_answer::answer(command, matches, raw_words),
        // What: a backend word no folder here answers.
        // Why:  the call goes to today's program unchanged.
        _ => None,
    };
}
