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
use crate::gcloud_sizes_settings::SizesAnswer;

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
use crate::beam_list_command::{
    names_host,
    names_verbose,
    run_listing,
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
use crate::beam_list_display::show_rows;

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
use crate::beam_list_reading::{
    ListFailure,
    Machine,
    machines_from_list_answer,
};

/// Import the record-folder readers.
/// What:
///     `provider_records_dir` finds the folder,
///     `sweep_line_waits_for` spots a pending sweep line,
///     `records_in` reads every plain record,
///     `owner_is_alive` checks a recorded owner,
///     and `ProviderRecord` carries the fields those reads need.
///     Its sibling is the TypeScript provider-record store.
/// Why:
///     A listing needs worktrees from every record and hands over when an owner ended or a read is uncertain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createProviderRecordStore } from './backend/provider-records.ts';
/// ```
use crate::reading_provider_records::{
    ProviderRecord,
    computer_mark,
    owner_is_alive,
    provider_records_dir,
    records_in,
    sweep_line_waits_for,
};

/// Import the map from machine name to worktree words.
/// What:
///     `HashMap` looks up worktree words by machine name in constant expected time.
///     Its sibling `BTreeMap` keeps keys sorted instead of hashed.
/// Why:
///     Each printed row asks whether a record names its machine's worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const worktrees = new Map<string, string>();
/// ```
use std::collections::HashMap;

/// Provider word this listing's sweep belongs to,
/// the backend kind word `beam` in `package/mvm/cli/src/background-sweeps-for-a-command.ts:117`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_PROVIDER = 'beam';
/// ```
const BEAM_PROVIDER: &str = "beam";

/// Collect the worktree words each record names,
/// by machine name.
/// What:
///     `fn worktrees_by_machine_name` answers one worktree text per machine name,
///     or nothing when two records name the same machine with different worktrees.
///     Its sibling is the `Map` today's `printListing` fills from the record list.
/// Why:
///     A listing row prints the worktree its record names,
///     and two different answers for one name would depend on folder order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function worktreesByMachineName(records) { const map = new Map(); for (const r of records) if (r.worktree !== undefined) { if (map.has(r.name) && map.get(r.name) !== r.worktree) return undefined; map.set(r.name, r.worktree); } return map; }
/// ```
fn worktrees_by_machine_name(records: &[ProviderRecord]) -> Option<HashMap<String, String>> {
    // What: the worktree words seen so far, keyed by unprefixed machine name.
    // Why:  every printed row looks its worktree up by the name it prints.
    let mut worktrees: HashMap<String, String> = HashMap::new();
    for record in records {
        let Some(worktree) = record.worktree.as_ref() else {
            continue;
        };
        if let Some(previous) = worktrees.get(record.name.as_str()) {
            if previous != worktree {
                return None;
            }
            continue;
        }
        worktrees.insert(record.name.clone(), worktree.clone());
    }
    return Some(worktrees);
}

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
///     `pub(crate) fn answer(matches: &ArgMatches, raw_words: &[String]) -> SizesAnswer` reads the optional prefix,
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
) -> SizesAnswer {
    // What: the optional prefix clap validated.
    // Why:  a listing with it names only one round's machines.
    let prefix: Option<String> = matches.get_one::<String>("prefix").cloned();
    if names_verbose(raw_words) || names_host(raw_words) {
        return SizesAnswer::HandOver;
    }
    // What: the provider-record folder today's program reads.
    // Why:  a folder this program cannot locate is handed over for today's program to resolve.
    let Some(records_dir) = provider_records_dir() else {
        return SizesAnswer::HandOver;
    };
    // What: whether a pending sweep line waits for this provider.
    // Why:  today's program prints and claims it, so this program must hand over before printing anything.
    if sweep_line_waits_for(records_dir.as_path(), BEAM_PROVIDER) != Some(false) {
        return SizesAnswer::HandOver;
    }
    // What: every plain record in the folder, or nothing when the read is uncertain.
    // Why:  worktrees come from this list and an uncertain folder or record is handed over.
    let Some(records) = records_in(records_dir.as_path()) else {
        return SizesAnswer::HandOver;
    };
    // What: the mark of this computer.
    // Why:  a run-owned record of another computer is skipped by today's sweep.
    let Some(mark) = computer_mark() else {
        return SizesAnswer::HandOver;
    };
    for record in records.iter() {
        if record.provider != BEAM_PROVIDER || !record.run_owned {
            continue;
        }
        if record.computer.as_deref().unwrap_or("") != mark.as_str() {
            continue;
        }
        // What: whether this record's owner still lives.
        // Why:  an ended owner or an uncertain answer starts a sweep worker in today's program.
        if owner_is_alive(record) != Some(true) {
            return SizesAnswer::HandOver;
        }
    }
    // What: the worktree words each machine name carries, or nothing on duplicate conflict.
    // Why:  every listing row prints the worktree its record names.
    let Some(worktrees) = worktrees_by_machine_name(records.as_slice()) else {
        return SizesAnswer::HandOver;
    };
    // What: Beam's answer, or a hand-over when its command variable is malformed or it could not start.
    // Why:  today's program prints the precise configuration or missing-program refusal,
    // and no Beam call is repeated by today's program after a hand-over.
    let Some(answer) = run_listing() else {
        return SizesAnswer::HandOver;
    };
    // What: the readable machines or the listing failure.
    // Why:  failures use today's words and an incomplete listing shows its readable rows first.
    let outcome: Result<Vec<Machine>, ListFailure> = machines_from_list_answer(&answer);
    match outcome {
        Ok(machines) => {
            return match show_rows(machines.as_slice(), prefix.as_deref(), true, &worktrees) {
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
            let (stdout, rows_stderr) =
                match show_rows(machines.as_slice(), prefix.as_deref(), false, &worktrees) {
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
