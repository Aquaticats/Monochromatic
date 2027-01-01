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
mod cleanup;
/// Declare the machine state question and parser.
mod states;

/// Import the shared host file helpers under the names this folder used.
/// What:
///     These aliases keep `super::host_files` and `super::note_json` working for the listing's own files.
///     Its sibling is the shared module `crate::windows_host`.
/// Why:
///     The listing's files keep their names while the shared reader moves out.
use crate::windows_host::host_files;
/// Import the shared note types and parser under the listing's old module name.
use crate::windows_host::note_json;
/// Import the shared note reader under the listing's old module name.
#[allow(unused_imports)]
use crate::windows_host::notes;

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

/// Import the verbose hand-over check and shared row printer.
/// What:
///     `names_verbose` tells whether today's program would print a verbose failure,
///     and `show_rows` formats today's listing rows and side lines.
///     Their sibling is this module's refusal printer.
/// Why:
///     Verbose failures are handed over before a host is asked and rows keep today's columns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { showRows } from './list-command.ts';
/// ```
use crate::beam_list_command::names_verbose;
/// Import the shared display and machine types.
use crate::beam_list_display::show_rows;
/// Import the machine data the row printer reads.
use crate::beam_list_reading::{
    Machine,
    VM_PREFIX,
};
/// Import the shared provider-record read a listing needs.
/// What:
///     `worktrees_for_listing` checks the record folder,
/// waiting sweep line,
/// records,
/// computer mark and ended owners,
///     and answers the worktree words by machine name.
///     Its sibling is the Beam,
/// Podman and libvirt listings that call the same function.
/// Why:
///     Every listing answers beside plain records and hands over under the same conditions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createProviderRecordStore } from './backend/provider-records.ts';
/// ```
use crate::reading_provider_records_for_a_listing::worktrees_for_listing;

/// Import the hosts-file selection and its outcomes.
/// What:
///     `HostsSelection` says which hosts to ask or why none can be,
///     and `select_hosts` reads the file and picks them.
///     Their sibling is today's `hostsForBackend`.
/// Why:
///     A missing or damaged hosts file is refused before any host is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostsForBackend } from './backend/hosts/config.ts';
/// ```
use crate::hosts_file_reading::{
    HostsSelection,
    select_hosts,
};

/// Import the SSH host caller and its settings.
/// What:
///     `HostSsh` holds settings and warnings,
///     `SshSettings` loads them and `socket_folder` checks the runtime folder.
///     Their sibling is today's host SSH module.
/// Why:
///     One listing owns one caller with its caches and warnings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOnHost } from './backend/hosts/ssh-command-run.ts';
/// ```
use crate::ssh_to_a_host::{
    HostSsh,
    SocketFolder,
    SshSettings,
    socket_folder,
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
/// Import the note read and state question.
/// What:
///     `read_host_notes`,
/// `ask_machine_states` and `clear_gone_notes` read and maintain a host's notes.
///     Their sibling is today's `readHostNotes` and `hyperVMachineStates`.
/// Why:
///     The listing lists what these three answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readHostNotes } from './backend/hosts/host-note.ts';
/// ```
use notes::read_host_notes;
/// Import the state question and its answer type.
/// What:
///     `ask_machine_states` asks one host for every noted machine's state and `StateAnswer` holds one answer.
///     Their sibling is today's `hyperVMachineStates` and `HostMachineStateAnswer`.
/// Why:
///     The listing prints these states and clears ended ready notes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hyperVMachineStates } from './backend/hyper-v/operations.ts';
/// ```
use states::{
    StateAnswer,
    ask_machine_states,
};

/// Provider word this listing's sweep belongs to,
/// the backend kind word `hyper-v` in `package/mvm/cli/src/backend/background-sweeps-for-a-command.ts:117`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HYPER_V_PROVIDER = 'hyper-v';
/// ```
const HYPER_V_PROVIDER: &str = "hyper-v";

/// Read the last `--host` value before the `--` boundary.
/// What:
///     `fn host_alias_of(words: &[String]) -> Option<String>` answers the last alias named and nothing when absent or empty.
///     Its sibling is today's `splitGlobalFlags` host value.
/// Why:
///     A host backend accepts `--host` to name its computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostAliasOf(rawArgs) { let selected = ''; ... return selected === '' ? undefined : selected; }
/// ```
fn host_alias_of(words: &[String]) -> Option<String> {
    let boundary: usize = match words.iter().position(|word| return word == "--") {
        Some(index) => index,
        None => words.len(),
    };
    let mut host: Option<String> = Option::None;
    let mut index: usize = 0;
    while index < boundary {
        let word: &String = match words.get(index) {
            Some(found) => found,
            None => break,
        };
        if word == "--host" {
            let value: String = match words.get(index + 1) {
                Some(found) => found.clone(),
                None => String::new(),
            };
            host = if value.is_empty() {
                Option::None
            } else {
                Some(value)
            };
            index += 2;
            continue;
        }
        if let Some(value) = word.strip_prefix("--host=") {
            host = if value.is_empty() {
                Option::None
            } else {
                Some(value.to_owned())
            };
            index += 1;
            continue;
        }
        index += 1;
    }
    return host;
}

/// Build today's refusal answer for a message with any warnings before it.
/// What:
///     `fn refusal(warnings: String, message: String) -> SizesAnswer` answers status one with `mvm: ` and the message on standard error.
///     Its sibling is the answered listing with status zero.
/// Why:
///     Today's command line prints a thrown failure this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusal(message) { return { stdout: '', stderr: `mvm: ${message}\n`, status: 1 }; }
/// ```
fn refusal(
    warnings: &str,
    message: &str,
) -> SizesAnswer {
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: format!("{warnings}mvm: {message}\n"),
        status: 1,
    };
}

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
    let notes = read_host_notes(host, alias)?;
    let states: Vec<StateAnswer> = ask_machine_states(host, alias, notes.as_slice())?;
    let kept = clear_gone_notes(host, alias, notes.as_slice(), states.as_slice())?;
    let mut by_attempt: std::collections::HashMap<String, String> =
        std::collections::HashMap::new();
    for answer in states.iter() {
        by_attempt.insert(answer.attempt.clone(), answer.state.clone());
    }
    let mut machines: Vec<Machine> = Vec::with_capacity(kept.len());
    for note in kept.iter() {
        let fallback: &str = if note.state == note_json::NoteState::Ready {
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
        });
    }
    return Ok(machines);
}

/// Answer a `list` or `ls` call on the Hyper-V backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer` reads the optional prefix,
///     hands over verbose calls and calls whose provider records need Node,
///     picks the host,
///     loads settings and the socket folder before `ssh` starts,
///     lists the host and prints today's rows or failure.
///     Its sibling is today's `printListing` with the Hyper-V backend.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerHyperVList(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
) -> SizesAnswer {
    // What: the optional prefix clap validated.
    // Why:  a listing with it names only one round's machines.
    let prefix: Option<String> = matches.get_one::<String>("prefix").cloned();
    if names_verbose(raw_words) {
        return SizesAnswer::HandOver;
    }
    // What: the host alias the call named, when any.
    // Why:  a named host selects one entry from the hosts file.
    let host_name: Option<String> = host_alias_of(raw_words);
    // What: the worktree words by machine name, or a hand-over when the records need today's program.
    // Why:  all listings share these record checks and differ only in the provider word.
    let Some(worktrees) = worktrees_for_listing(HYPER_V_PROVIDER) else {
        return SizesAnswer::HandOver;
    };
    // What: the hosts to ask or why none can be asked.
    // Why:  a missing or damaged hosts file is refused before any host is asked.
    let hosts = match select_hosts(HYPER_V_PROVIDER, host_name.as_deref()) {
        HostsSelection::Ready {
            hosts,
        } => hosts,
        HostsSelection::Refusal {
            message,
        } => return refusal("", message.as_str()),
        HostsSelection::HandOver => return SizesAnswer::HandOver,
    };
    if hosts.len() != 1 {
        // Several hosts offering the backend are asked together in today's program; hand that case over before any host is asked.
        return SizesAnswer::HandOver;
    }
    let entry = match hosts.first() {
        Some(found) => found,
        None => return SizesAnswer::HandOver,
    };
    // What: the loaded SSH settings, or a hand-over when a variable is malformed.
    // Why:  today's program refuses a malformed variable before its host call.
    let Some(settings) = SshSettings::load() else {
        return SizesAnswer::HandOver;
    };
    // What: the socket folder check before any ssh starts.
    // Why:  an unusable runtime folder fails or warns before a host is asked.
    match socket_folder() {
        SocketFolder::Ready {
            folder: _folder,
        } => {}
        SocketFolder::Refusal {
            message,
        } => return refusal("", message.as_str()),
        SocketFolder::HandOver => return SizesAnswer::HandOver,
    }
    // What: the host caller with this listing's caches and warnings.
    // Why:  notes, states and clean-up share one alias plan and reach.
    let mut host_ssh: HostSsh = HostSsh::new(settings);
    let machines: Vec<Machine> = match list_machines_on_host(&mut host_ssh, entry.alias.as_str()) {
        Ok(found) => found,
        Err(why) => {
            let warnings: String = host_ssh.take_warnings();
            let wrapped: String = format!("no host answered: host {}: {why}", entry.alias);
            return refusal(warnings.as_str(), wrapped.as_str());
        }
    };
    let warnings: String = host_ssh.take_warnings();
    return match show_rows(machines.as_slice(), prefix.as_deref(), true, &worktrees) {
        Ok((stdout, side_stderr)) => SizesAnswer::Answered {
            stdout,
            stderr: format!("{warnings}{side_stderr}"),
            status: 0,
        },
        Err(message) => refusal(warnings.as_str(), message.as_str()),
    };
}
