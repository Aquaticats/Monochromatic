//! What:
//!     Answers `mvm --backend beam list` and its `ls` alias from one `beam vm list` call,
//!     printing today's rows,
//!     errors and exit status without starting Node.
//! Why:
//!     The listing reads one Beam answer,
//!     reads the provider records for worktrees and ended owners,
//!     masks everything that looks like an address or identifier,
//!     and hands the call over before starting Beam when a sweep line waits,
//!     a run-owned owner has ended,
//!     or a record or folder is not the plain case this program knows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/list-command.ts, backend/beam/destroy-and-list.ts and machine-presence.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and home folder.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The listing reads the caller's records folder and prints rows at its terminal width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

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

/// Import more names from the shared module.
use crate::beam::beam_list_command::run_listing;
/// Import the hand-over checks and one listing runner.
/// What:
///     `run_listing` runs one Beam call,
///     and `names_verbose` and `names_host` spot calls today's program handles differently.
///     Their sibling is the display module that prints the answer.
/// Why:
///     Each condition hands over before Beam starts,
/// so no call asks Beam twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listBeamMachines } from './backend/beam/machine-presence.ts';
/// ```
use crate::reading_words_and_printing::command_argument_flags::{
    names_host,
    names_verbose,
};

/// Import the row printer.
/// What:
///     `show_rows` formats today's listing rows and side lines.
///     Its sibling is this module's refusal printer.
/// Why:
///     Both complete and incomplete listings display their readable rows through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { showRows } from './list-command.ts';
/// ```
use crate::reading_words_and_printing::printing_machine_listing_rows::show_rows_for;

/// Import Beam's answer reader and failure kinds.
/// What:
///     `machines_from_list_answer` parses the listing answer,
///     `Machine` is one readable row and `ListFailure` says why a listing failed.
///     Their sibling is the runner that starts Beam.
/// Why:
///     The answer prints readable rows before an incomplete listing fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { machinesFromListAnswer } from './backend/beam/records.ts';
/// ```
use crate::beam::beam_list_reading::{
    ListFailure,
    machines_from_list_answer,
};
/// Import more names from the shared module.
use crate::reading_words_and_printing::machine_listing_record::Machine;

/// Import the shared provider-record read a listing needs.
/// What:
///     `worktrees_for_listing` checks the record folder,
/// waiting sweep line,
/// records,
/// computer mark and ended owners,
///     and answers the worktree words by machine name.
///     Its sibling is the Podman listing that calls the same function with its provider word.
/// Why:
///     Both listings answer beside plain records and hand over under the same conditions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createProviderRecordStore } from './backend/provider-records.ts';
/// ```
use crate::files_and_records_of_this_computer::reading_provider_records_for_a_listing::worktrees_for_listing_for;

/// Provider word this listing's sweep belongs to,
/// the backend kind word `beam` in `package/mvm/cli/src/background-sweeps-for-a-command.ts:117`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_PROVIDER = 'beam';
/// ```
const BEAM_PROVIDER: &str = "beam";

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

/// Answer a `list` or `ls` call on the Beam backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer(matches: &ArgMatches, raw_words: &[String], who: &WhoAsked) -> SizesAnswer` reads the optional prefix,
///     reads the provider records for worktrees and ended owners,
///     hands over before starting Beam when a sweep line waits,
///     a run-owned owner has ended,
///     or a record or folder is not plain,
///     runs one listing and prints today's rows or failure.
///     Its sibling is today's `printListing` with `beamList`.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerBeamList(matches, rawWords): Promise<SizesAnswer> { ... }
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
    let Some(worktrees) = worktrees_for_listing_for(who, BEAM_PROVIDER) else {
        return SizesAnswer::HandOver;
    };
    // What: Beam's answer, or a hand-over when its command variable is malformed or it could not start.
    // Why:  today's program prints the precise configuration or missing-program refusal,
    // and no Beam call is repeated by today's program after a hand-over.
    let Some(answer) = run_listing(who) else {
        return SizesAnswer::HandOver;
    };
    // What: the readable machines or the listing failure.
    // Why:  failures use today's words and an incomplete listing shows its readable rows first.
    let outcome: Result<Vec<Machine>, ListFailure> = machines_from_list_answer(&answer);
    match outcome {
        Ok(machines) => {
            return match show_rows_for(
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
            };
        }
        Err(ListFailure::Failed {
            message,
        }) => return refusal(message),
        Err(ListFailure::Incomplete {
            machines,
            summary,
        }) => {
            // What: the rows and side lines the incomplete listing prints before its failure.
            // Why:  today's program shows readable rows before it exits one.
            let (stdout, rows_stderr) = match show_rows_for(
                who,
                machines.as_slice(),
                prefix.as_deref(),
                false,
                &worktrees,
            ) {
                Ok(printed) => printed,
                Err(message) => return refusal(message),
            };
            // What: today's failure line after any rows side line.
            // Why:  the listing ends nonzero with the safe summary.
            let stderr: String = format!("{rows_stderr}mvm: {summary}\n");
            return SizesAnswer::Answered {
                stdout,
                stderr,
                status: 1,
            };
        }
    }
}
