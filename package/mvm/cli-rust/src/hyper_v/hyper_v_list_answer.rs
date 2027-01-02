//! What:
//!     Answers `mvm --backend hyper-v list` and its `ls` alias from the notes and states read over SSH,
//!     printing today's rows,
//!     words and exit status without starting Node.
//! Why:
//!     The listing reads the hosts file,
//!     each host's notes and state answers,
//!     clears ended machines and prints the rows through the shared row printer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/list-command.ts, backend/hosts/host-list.ts and backend/hyper-v/operations.ts
//! ```

/// Declare the ended-machine clean-up.
#[path = "cleanup.rs"]
mod cleanup;
/// Declare the machine state question and parser.
#[path = "states.rs"]
mod states;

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
/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's words,
///environment,
///working folder,
///home and output streams.
///     Its sibling is this process's own value for other providers not moved yet.
/// Why:
///     Each Hyper-V listing reads its records,
///hosts,
///settings and rows for who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the answer type shared with the command line dispatcher.
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the shared host listing flow.
/// What:
///     `answer_host_listing` reads the hosts file,
///     hands over the cases the Rust program does not word and prints the rows.
///     Its sibling is today's `printListing` with a host backend.
/// Why:
///     Hyper-V and Windows Sandbox list a host's notes the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
use crate::answering_host_commands::host_list_answering::answer_host_listing_for;

/// Import the machine data the row printer reads.
/// What:
///     `Machine` holds one displayed machine and `VM_PREFIX` is the text mvm's names begin with.
///     Their sibling is today's `VmInfo` and `config.ts`.
/// Why:
///     The listing prints one row per note after the shared printer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { VmInfo } from './list.ts';
/// ```
use crate::reading_words_and_printing::machine_listing_record::{
    Machine,
    VM_PREFIX,
};

/// Import the SSH host caller type.
/// What:
///     `HostSsh` holds settings and warnings for one listing.
///     Its sibling is today's module-level SSH settings.
/// Why:
///     Notes and states share one caller and its warnings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOnHost } from './backend/hosts/ssh-command-run.ts';
/// ```
use crate::starting_programs_and_ssh::ssh_to_a_host::HostSsh;

/// Import the shared note read,
/// note state and state answer.
/// What:
///     `read_host_notes`,
/// `NoteState` and `StateAnswer` read a host's notes and hold one state answer.
///     Their sibling is today's `readHostNotes` and `HostMachineStateAnswer`.
/// Why:
///     Hyper-V and Windows Sandbox share the note reader and the state answer shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readHostNotes } from './backend/hosts/host-note.ts';
/// ```
use crate::starting_programs_and_ssh::notes_on_a_host::{
    HostOs,
    NoteState,
    StateAnswer,
    read_host_notes,
};
/// Import the ended-machine clean-up.
/// What:
///     `clear_gone_notes` cleans ended ready notes and removes the notes whose clean-up proved gone.
///     Its sibling is today's `clearGoneNotes`.
/// Why:
///     The listing prints only notes that stay after clean-up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { clearGoneNotes } from './backend/hosts/host-list.ts';
/// ```
use cleanup::clear_gone_notes;
/// Import the state question.
/// What:
///     `ask_machine_states` asks one host for every noted machine's state.
///     Its sibling is today's `hyperVMachineStates`.
/// Why:
///     The listing prints these states and clears ended ready notes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hyperVMachineStates } from './backend/hyper-v/operations.ts';
/// ```
use states::ask_machine_states;

/// Provider word this listing's sweep belongs to,
/// the backend kind word `hyper-v` in `package/mvm/cli/src/backend/background-sweeps-for-a-command.ts:117`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HYPER_V_PROVIDER = 'hyper-v';
/// ```
const HYPER_V_PROVIDER: &str = "hyper-v";

/// List the machines one host's notes record.
/// What:
///     `fn list_machines_on_host` reads notes and states,
///     clears ended ready notes and builds the rows today's listing prints.
///     Its sibling is today's `listMachinesOnHost` for Hyper-V.
/// Why:
///     One host's rows carry its name as region,
///     its note's computer as owner and `hyper-v` as provider.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function listMachinesOnHost({ alias, hostSsh }) { ... }
/// ```
fn list_machines_on_host(
    host: &mut HostSsh,
    alias: &str,
) -> Result<Vec<Machine>, String> {
    let notes = read_host_notes(host, alias, HostOs::Windows)?;
    let states: Vec<StateAnswer> = ask_machine_states(host, alias, notes.as_slice())?;
    let kept = clear_gone_notes(host, alias, notes.as_slice(), states.as_slice())?;
    let mut by_attempt: std::collections::HashMap<String, String> =
        std::collections::HashMap::new();
    for answer in states.iter() {
        by_attempt.insert(answer.attempt.clone(), answer.state.clone());
    }
    let mut machines: Vec<Machine> = Vec::with_capacity(kept.len());
    for note in kept.iter() {
        let fallback: &str = if note.state == NoteState::Ready {
            "recorded"
        } else {
            "making"
        };
        let state: String = match by_attempt.get(note.attempt.as_str()) {
            Some(found) => found.clone(),
            None => String::from(fallback),
        };
        machines.push(Machine {
            full_name: format!("{VM_PREFIX}{}", note.name),
            status: state,
            region: Some(alias.to_owned()),
            terminates_at: Option::None,
            vcpus: Option::None,
            memory_gib: Option::None,
            reason: Option::None,
            provider: Some(String::from(HYPER_V_PROVIDER)),
            owner: Some(note.computer.clone()),
            identifier: Option::None,
            template_name: Option::None,
        });
    }
    return Ok(machines);
}

/// Answer a `list` or `ls` call on the Hyper-V backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer` hands the call to the shared host listing flow with this backend's provider word and row builder.
///     Its sibling is today's `printListing` with the Hyper-V backend.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerHyperVList(matches, rawWords): Promise<SizesAnswer> { return await answerHostListing(matches, rawWords, 'hyper-v', listMachinesOnHost); }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
    who: &WhoAsked,
) -> SizesAnswer {
    return answer_host_listing_for(
        who,
        matches,
        raw_words,
        HYPER_V_PROVIDER,
        list_machines_on_host,
    );
}
