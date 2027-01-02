//! What:
//!     Answers `mvm --backend windows-sandbox list` and its `ls` alias from the notes and open sandboxes read over SSH,
//!     printing today's rows,
//!     words and exit status without starting Node.
//! Why:
//!     The listing reads the hosts file,
//!     each host's notes and one open-sandbox question,
//!     and prints the rows through the shared row printer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/list-command.ts, backend/hosts/host-list.ts and backend/windows-sandbox/end-sandbox.ts
//! ```

/// Declare the open-sandbox identifier parser.
#[path = "sandbox_identifiers.rs"]
pub(crate) mod sandbox_identifiers;
/// Declare the sandbox task.
#[path = "sandbox_task.rs"]
pub(crate) mod sandbox_task;
/// Declare the PowerShell scripts one task runs and answers with.
#[path = "sandbox_task_scripts.rs"]
pub(crate) mod sandbox_task_scripts;
/// Declare the open-sandbox state question.
#[path = "states.rs"]
pub(crate) mod states;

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

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// home,
/// streams and terminal width.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     The shared host listing reads every host fact from this caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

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
///     Notes and open-sandbox questions share one caller and its warnings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOnHost } from './backend/hosts/ssh-command-run.ts';
/// ```
use crate::starting_programs_and_ssh::ssh_to_a_host::HostSsh;

/// Import the shared note read and note state.
/// What:
///     `read_host_notes` and `NoteState` read a host's notes and tell ready from making.
///     Their sibling is today's `readHostNotes` and `HostNote`.
/// Why:
///     The rows and state answers come from these notes.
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

/// Import the state question.
/// What:
///     `ask_sandbox_states` asks the host which sandboxes are open and maps each note to running or ended.
///     Its sibling is today's `askSandboxStates`.
/// Why:
///     The listing prints these states and keeps today's fallback for notes of another backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askSandboxStates } from './backend/windows-sandbox/end-sandbox.ts';
/// ```
use states::ask_sandbox_states;

/// Provider word this listing's sweep and rows belong to,
/// the backend kind word `windows-sandbox` in `package/mvm/cli/src/backend/host-backend-kind.ts:12`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOWS_SANDBOX_PROVIDER = 'windows-sandbox';
/// ```
const WINDOWS_SANDBOX_PROVIDER: &str = "windows-sandbox";

/// List the machines one host's notes record.
/// What:
///     `fn list_machines_on_host` reads notes and their sandbox states and builds the rows today's listing prints.
///     Its sibling is today's `listMachinesOnHost` for Windows Sandbox.
/// Why:
///     One host's rows carry its name as region,
///     its note's computer as owner and `windows-sandbox` as provider,
///     and this listing cleans nothing up.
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
    let states: Vec<StateAnswer> = if notes.is_empty() {
        Vec::new()
    } else {
        ask_sandbox_states(host, alias, notes.as_slice())?
    };
    let mut by_attempt: std::collections::HashMap<String, String> =
        std::collections::HashMap::new();
    for answer in states.iter() {
        by_attempt.insert(answer.attempt.clone(), answer.state.clone());
    }
    let mut machines: Vec<Machine> = Vec::with_capacity(notes.len());
    for note in notes.iter() {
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
            provider: Some(String::from(WINDOWS_SANDBOX_PROVIDER)),
            owner: Some(note.computer.clone()),
            identifier: Option::None,
            template_name: Option::None,
        });
    }
    return Ok(machines);
}

/// Answer a `list` or `ls` call on the Windows Sandbox backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer` hands the call to the shared host listing flow with this backend's provider word and row builder.
///     Its sibling is today's `printListing` with the Windows Sandbox backend.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerWindowsSandboxList(matches, rawWords): Promise<SizesAnswer> { return await answerHostListing(matches, rawWords, 'windows-sandbox', listMachinesOnHost); }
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
        WINDOWS_SANDBOX_PROVIDER,
        list_machines_on_host,
    );
}
