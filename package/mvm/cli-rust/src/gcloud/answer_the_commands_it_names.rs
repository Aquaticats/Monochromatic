//! What:
//!     Answers the commands the Google Cloud folder names and returns nothing for any other command.
//! Why:
//!     A new Google Cloud command changes only this file and the Google Cloud answer it points at,
//!     so commands of other providers never touch it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export function answer(command: string, matches: Matches, rawWords: string[]) {
//! //   switch (command) { /* this provider's commands */ default: return undefined; }
//! // }
//! ```

/// Import who asked for this command.
/// What:
///     `WhoAsked` holds one caller's words,
/// environment,
/// working folder,
/// home,
/// streams and wish to end.
///     Its sibling is this provider's answer,
/// which does not read it yet.
/// Why:
///     The dispatcher hands every provider the same asker,
/// and each provider moves onto it in turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import clap's parsed options of one command.
use clap::ArgMatches;

/// Import the answer type every command answer returns.
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the Google Cloud answers this folder names.
use crate::gcloud::{
    gcloud_destroy_answer::answer as gcloud_destroy_answer,
    gcloud_exec_answer::answer as gcloud_exec_answer,
    gcloud_list_answer::answer as gcloud_list_answer,
    gcloud_remove_template_answer::answer as gcloud_remove_template_answer,
    gcloud_sizes_answer::answer as gcloud_sizes_answer,
};

/// Answer one command the Google Cloud folder names,
/// or return nothing for any other command.
/// What:
///     `pub(crate) fn answer(command, matches, raw_words) -> Option<SizesAnswer>`
///     matches the command word against this provider's commands and calls its answer module.
/// Why:
///     The provider decides which commands it answers,
///     and an unmatched word goes back to the dispatcher as nothing so the call is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function answer(command: string, matches: Matches, rawWords: string[]): SizesAnswer | undefined {
///   switch (command) { ... default: return undefined; }
/// }
/// ```
pub(crate) fn answer(
    command: &str,
    matches: &ArgMatches,
    raw_words: &[String],
    who: &WhoAsked,
) -> Option<SizesAnswer> {
    return match command {
        // What: the answer this folder gives for "sizes".
        // Why:  the provider's own module decides the answer or hand-over.
        "sizes" => Some(gcloud_sizes_answer(matches, who)),
        // What: the same for "list" | "ls".
        // Why:  the provider's own module decides the answer or hand-over.
        "list" | "ls" => Some(gcloud_list_answer(matches, raw_words, who)),
        // What: the same for "destroy" | "rm".
        // Why:  the provider's own module decides the answer or hand-over.
        "destroy" | "rm" => Some(gcloud_destroy_answer(matches, raw_words, who)),
        // What: the same for "exec".
        // Why:  the provider's own module decides the answer or hand-over.
        "exec" => Some(gcloud_exec_answer(matches, raw_words, who)),
        // What: the same for "remove-template".
        // Why:  the provider's own module decides the answer or hand-over.
        "remove-template" => Some(gcloud_remove_template_answer(matches, raw_words, who)),
        // What: a command this provider does not name is not answered here.
        // Why:  the dispatcher lets today's program answer every other command.
        _ => None,
    };
}
