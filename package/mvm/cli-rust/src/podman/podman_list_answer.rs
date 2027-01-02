//! What:
//!     Answers `mvm --backend podman list` and its `ls` alias from one Podman listing call,
//!     printing today's rows,
//!     errors and exit status without starting Node.
//! Why:
//!     The listing reads one Podman answer and prints it like every backend's listing,
//!     and hands the call over before starting Podman when provider records exist.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/list-command.ts and backend/podman/lifecycle.ts
//! ```

/// Import clap's parsed option values of the `list` command.
/// What:
///     `ArgMatches` holds each option's value by its id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The optional `--prefix` was validated by clap and is read here by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed `args` object returned by runSync(parser, ...).
/// ```
use clap::ArgMatches;

/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether a listing call was answered or is handed over.
///     Its sibling is the general answer type of every command,
/// which this one becomes when the listing answers.
/// Why:
///     The dispatcher matches on these two variants without loading this module's details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the hand-over checks and listing runner shared with the Beam listing.
/// What:
///     `run_listing` starts Podman and `names_verbose` and `names_host` spot calls today's program handles differently.
///     Their sibling is the display module that prints the answer.
/// Why:
///     Each condition hands over before Podman starts,
/// so no call asks Podman twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { podmanList } from './backend/podman/lifecycle.ts';
/// ```
use crate::podman::podman_command::run_listing;

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// working folder,
/// streams and ending request.
///     Its sibling is this process's own value,
/// which a server builds once for each caller.
/// Why:
///     A Podman listing reads its records and command from who asked and prints to who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the two hand-over checks shared with the Beam listing.
/// What:
///     `names_verbose` and `names_host` tell whether today's program would print a verbose failure or refuse a host alias.
///     Their sibling is the Podman command runner.
/// Why:
///     Those calls hand over before anything starts or prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
use crate::reading_words_and_printing::command_argument_flags::{
    names_host,
    names_verbose,
};

/// Import the shared provider-record read a listing needs.
/// What:
///     `worktrees_for_listing` checks the record folder,
/// waiting sweep line,
/// records,
/// computer mark and ended owners,
///     and answers the worktree words by machine name.
///     Its sibling is the Beam listing that calls the same function with its provider word.
/// Why:
///     Both listings answer beside plain records and hand over under the same conditions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createProviderRecordStore } from './backend/provider-records.ts';
/// ```
use crate::files_and_records_of_this_computer::reading_provider_records_for_a_listing::worktrees_for_listing_for;

/// Provider word this listing's sweep belongs to,
/// the backend kind word `podman` in `package/mvm/cli/src/background-sweeps-for-a-command.ts:117`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PODMAN_PROVIDER = 'podman';
/// ```
const PODMAN_PROVIDER: &str = "podman";

/// Import the row printer.
/// What:
///     `show_rows` formats today's listing rows and side lines.
///     Its sibling is this module's refusal printer.
/// Why:
///     Prefix filtering and column widths stay identical to every backend's listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { showRows } from './list-command.ts';
/// ```
use crate::reading_words_and_printing::printing_machine_listing_rows::show_rows_for;

/// Import Podman's answer reader.
/// What:
///     `podman_list` turns one Podman answer into machines or today's failure sentence.
///     Its sibling is the runner that starts Podman.
/// Why:
///     The dispatcher prints either the machines or the failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { podmanList } from './backend/podman/lifecycle.ts';
/// ```
use crate::podman::podman_list_reading::podman_list;

/// Build today's refusal answer for a message.
/// What:
///     `fn refusal(message: String) -> SizesAnswer` answers exit status one
///     with `mvm: ` and the message on standard error and nothing on standard output.
///     Its sibling is the answered listing with status zero.
/// Why:
///     Today's command line prints a thrown failure exactly this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusal(message) { return { stdout: '', stderr: `mvm: ${message}\n`, status: 1 }; }
/// ```
fn refusal(message: String) -> SizesAnswer {
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: format!("mvm: {message}\n"),
        status: 1,
    };
}

/// Answer a `list` or `ls` call on the Podman backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer(matches: &ArgMatches, raw_words: &[String]) -> SizesAnswer` reads the optional prefix,
///     hands over before starting Podman when today's program reads provider records or handles a verbose or host call,
///     runs one listing and prints today's rows or failure.
///     Its sibling is today's `printListing` with `podmanList`.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerPodmanList(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
    who: &WhoAsked,
) -> SizesAnswer {
    // What: the optional prefix clap validated.
    // Why:  a listing with it names only one round's machines.
    let prefix: Option<String> = matches.get_one::<String>("prefix").cloned();
    if names_verbose(raw_words) || names_host(raw_words) {
        return SizesAnswer::HandOver;
    }
    // What: the worktree words by machine name, or a hand-over when the records need today's program.
    // Why:  both listings share these record checks and differ only in the provider word.
    let Some(worktrees) = worktrees_for_listing_for(who, PODMAN_PROVIDER) else {
        return SizesAnswer::HandOver;
    };
    // What: Podman's answer, or a hand-over when its command variable is malformed or it could not start.
    // Why:  today's program prints the precise configuration or missing-program refusal,
    // and no Podman call is repeated by today's program after a hand-over.
    let Some(answer) = run_listing(who) else {
        return SizesAnswer::HandOver;
    };
    return match podman_list(&answer) {
        Ok(machines) => match show_rows_for(
            who,
            machines.as_slice(),
            prefix.as_deref(),
            true,
            &worktrees,
        ) {
            Ok((stdout, stderr)) => SizesAnswer::Answered {
                stdout,
                stderr,
                status: 0,
            },
            Err(message) => refusal(message),
        },
        Err(message) => refusal(message),
    };
}
