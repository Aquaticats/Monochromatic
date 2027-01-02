//! What:
//!     Answers `mvm --backend libvirt list` and its `ls` alias from one `virsh list --all` call,
//!     printing today's rows,
//!     errors and exit status without starting Node.
//! Why:
//!     The listing reads virsh's table and each machine's recorded size,
//!     reads the provider records for worktrees and ended owners,
//!     and hands the call over before libvirt starts when today's program would start the session daemon,
//!     read provider records it cannot answer beside,
//!     or print a verbose or host failure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/list-command.ts, list.ts and backend/libvirt/index.ts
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
///which this one becomes when the listing answers.
/// Why:
///     The dispatcher matches on these two variants without loading this module's details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the two hand-over checks shared with the Beam listing.
/// What:
///     `names_verbose` and `names_host` tell whether today's program would print a verbose failure or refuse a host alias.
///     Their sibling is the libvirt command runner.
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

/// Import the libvirt command runner and its answer kinds.
/// What:
///     `run_listing` asks the daemon question and runs one listing,
///     and `ListingAnswer` tells an answered listing from a failure or a hand-over.
///     Their sibling is today's `virsh` and `list` pair.
/// Why:
///     A hand-over happens before anything is printed,
/// while a failed command keeps today's message and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { list } from './list.ts';
/// ```
use crate::libvirt::libvirt_list_command::{
    ListingAnswer,
    run_listing,
};

/// Import libvirt's answer reader.
/// What:
///     `libvirt_list` turns one virsh table into owned machines with their recorded sizes.
///     Its sibling is the runner that starts virsh.
/// Why:
///     The dispatcher prints the machines the shared row printer formats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { list } from './list.ts';
/// ```
use crate::libvirt::libvirt_list_reading::libvirt_list;

/// Import the shared provider-record read a listing needs.
/// What:
///     `worktrees_for_listing` checks the record folder,
///waiting sweep line,
/// records,
/// computer mark and ended owners,
///     and answers the worktree words by machine name.
///     Its sibling is the Beam and Podman listings that call the same function with their provider word.
/// Why:
///     All three listings answer beside plain records and hand over under the same conditions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createProviderRecordStore } from './backend/provider-records.ts';
/// ```
/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's words,
///environment,
///working folder,
///home and output streams.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     Each listing reads its records,
///runs virsh and prints rows for who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the provider-record read for who asked.
use crate::files_and_records_of_this_computer::reading_provider_records_for_a_listing::worktrees_for_listing_for;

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

/// Provider word this listing's sweep belongs to,
/// the backend kind word `libvirt` in `package/mvm/cli/src/background-sweeps-for-a-command.ts:117`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIBVIRT_PROVIDER = 'libvirt';
/// ```
const LIBVIRT_PROVIDER: &str = "libvirt";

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

/// Answer a `list` or `ls` call on the libvirt backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer(matches: &ArgMatches, raw_words: &[String]) -> SizesAnswer` reads the optional prefix,
///     reads the provider records for worktrees and ended owners,
///     hands over before libvirt starts when today's program would,
///     runs one listing and prints today's rows or failure.
///     Its sibling is today's `printListing` with the libvirt backend's `list`.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerLibvirtList(matches, rawWords): Promise<SizesAnswer> { ... }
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
    // Why:  all listings share these record checks and differ only in the provider word.
    let Some(worktrees) = worktrees_for_listing_for(who, LIBVIRT_PROVIDER) else {
        return SizesAnswer::HandOver;
    };
    // What: the listing's answer, failure message or hand-over.
    // Why:  a hand-over must happen before anything is printed or libvirt is listed twice.
    let listing = run_listing(who);
    let table: String = match listing {
        ListingAnswer::HandOver => return SizesAnswer::HandOver,
        ListingAnswer::Failed {
            message,
        } => return refusal(message),
        ListingAnswer::Answered {
            table,
        } => table,
    };
    let machines = libvirt_list(who, table.as_str());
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
