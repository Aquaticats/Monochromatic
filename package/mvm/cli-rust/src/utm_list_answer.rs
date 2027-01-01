//! What:
//!     Answers `mvm --backend utm list` and its `ls` alias from the notes and states read over SSH to the Mac,
//!     printing today's rows,
//!     words and exit status without starting Node.
//! Why:
//!     The listing reads the hosts file,
//!     the Mac's notes and UTM's own list,
//!     clears ended machines and prints the rows through the shared row printer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/list-command.ts, backend/hosts/host-list.ts and backend/utm/utm-host-listing-operations.ts
//! ```

/// Declare ending a starter machine whose note is gone.
mod mac_end;
/// Declare process records,
/// folder checks and state questions on the Mac.
mod mac_process;
/// Declare the Mac machine states and gone-note clearing.
mod mac_states;
/// Declare ending a Linux machine UTM no longer lists.
mod utm_end;
/// Declare the UTM list call and its row parser.
mod utm_list;
/// Declare the UTM settings reader.
mod utm_settings;
/// Declare one bounded `utmctl` call.
mod utmctl;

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
use crate::gcloud_sizes_settings::SizesAnswer;

/// Import the verbose hand-over check and shared row printer.
use crate::beam_list_command::names_verbose;
/// Import the shared row printer.
use crate::beam_list_display::show_rows;
/// Import the row printer's machine type and prefix.
use crate::beam_list_reading::{
    Machine,
    VM_PREFIX,
};
/// Import the shared provider-record read a listing needs.
use crate::reading_provider_records_for_a_listing::worktrees_for_listing;

/// Import the host selection and its outcomes.
use crate::hosts_file_reading::{
    HostsSelection,
    select_hosts,
};

/// Import the shared host file and note helpers.
/// What:
///     `host_alias_of` reads the optional `--host` word and `refusal` builds today's failure answer.
///     Their sibling is the Hyper-V listing answer.
/// Why:
///     Both host listings accept the same global flag and failure shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // splitGlobalFlags and printListing's catch
/// ```
use crate::host_notes_and_files::host_backend_words::{
    host_alias_of,
    refusal,
};
/// Import the host root and note path helpers.
use crate::host_notes_and_files::host_files::HostOs;
/// Import the note type and state shared with the Hyper-V listing.
use crate::host_notes_and_files::note_json::{
    HostNote,
    NoteState,
};
/// Import the note read shared with the Hyper-V listing.
use crate::host_notes_and_files::notes::read_host_notes;
/// Import the state answer type shared with the Hyper-V listing.
use crate::host_notes_and_files::state_answer::StateAnswer;
/// Import the note file removal on the Mac.
use mac_states::remove_note_file;

/// Import the SSH host caller and its settings.
use crate::ssh_to_a_host::{
    HostSsh,
    SocketFolder,
    SshSettings,
    socket_folder,
};

/// Import the starter-note check.
use mac_process::is_mac_starter_note;
/// Import the Mac state question and gone-note clearing.
use mac_states::{
    ask_utm_and_mac_machine_states,
    clear_gone_mac_notes,
};
/// Import the UTM list call and machine ending.
use utm_end::{
    clear_orphan_machine_key_folders,
    end_utm_machine,
};
/// Import the UTM machine list call.
use utm_list::utm_list;
/// Import the UTM settings reader.
use utm_settings::UtmSettings;

/// Provider word this listing's sweep belongs to,
/// the backend kind word `utm` in `package/mvm/cli/src/backend/background-sweeps-for-a-command.ts:117`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UTM_PROVIDER = 'utm';
/// ```
const UTM_PROVIDER: &str = "utm";

/// What one Mac's listing answered.
/// What:
///     `OneMacListing` holds the identifiers its first note read names and the rows after clean-up.
///     Its sibling is today's `OneMacListing`.
/// Why:
///     The orphan key sweep needs the identifiers from the first read before the second read lists rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OneMacListing = { readonly machineIds: readonly string[]; readonly rows: readonly VmInfo[] };
/// ```
struct OneMacListing {
    /// Identifiers every note of the first read names.
    machine_ids: Vec<String>,
    /// Rows the listing prints after clean-up.
    rows: Vec<Machine>,
}

/// Clear a ready Linux note whose machine UTM no longer lists.
/// What:
///     `fn clear_utm_machine_note` ends the machine and removes its note only when clean-up proved it gone.
///     Its sibling is today's loop in `listOneMac`.
/// Why:
///     A note UTM no longer lists names a machine that ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = await endUtmMachine({ alias, note, os: 'macos' }); if (outcome.gone) await removeHostNote(...);
/// ```
fn clear_utm_machine_note(
    host: &mut HostSsh,
    alias: &str,
    settings: &UtmSettings,
    note: &HostNote,
) -> Result<(), String> {
    let gone: bool = end_utm_machine(host, alias, settings, note)?;
    if gone {
        remove_note_file(host, alias, note.attempt.as_str())?;
    }
    return Ok(());
}

/// List the noted machines of one Mac.
/// What:
///     `fn list_one_mac` reads notes once,
///     asks UTM's list,
///     clears gone starter and Linux notes,
///     then reads notes again and asks each machine's state for that Mac's rows.
///     Its sibling is today's `listOneMac`.
/// Why:
///     The double read sees a create note written while the listing waited,
///     and clearing happens before states are asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function listOneMac({ entry, signal }) { const notes = await readHostNotes(...); const rows = await utmList(...); await clearGoneMacNotes(...); ...; const listedRows = await listMachinesOnHost({ askStates: askUtmAndMacMachineStates, ... }); return { machineIds: ..., rows: listedRows }; }
/// ```
fn list_one_mac(
    host: &mut HostSsh,
    alias: &str,
    settings: &UtmSettings,
) -> Result<OneMacListing, String> {
    let notes: Vec<HostNote> = read_host_notes(host, alias, HostOs::Macos)?;
    let rows = utm_list(host, alias, settings)?;
    let listed: std::collections::HashSet<String> =
        rows.iter().map(|row| return row.uuid.clone()).collect();
    clear_gone_mac_notes(host, alias, settings, notes.as_slice())?;
    for note in notes.iter() {
        if is_mac_starter_note(note.folder.as_str()) {
            continue;
        }
        if note.state != NoteState::Ready {
            continue;
        }
        let Some(id) = note.machine_id.as_deref() else {
            continue;
        };
        if listed.contains(id) {
            continue;
        }
        clear_utm_machine_note(host, alias, settings, note)?;
    }
    let machine_ids: Vec<String> = notes
        .iter()
        .filter_map(|note| return note.machine_id.clone())
        .collect();
    let notes_after: Vec<HostNote> = read_host_notes(host, alias, HostOs::Macos)?;
    let answers: Vec<StateAnswer> = if notes_after.is_empty() {
        Vec::new()
    } else {
        ask_utm_and_mac_machine_states(host, alias, settings, notes_after.as_slice())?
    };
    let mut by_attempt: std::collections::HashMap<String, String> =
        std::collections::HashMap::new();
    for answer in answers.iter() {
        by_attempt.insert(answer.attempt.clone(), answer.state.clone());
    }
    let mut machines: Vec<Machine> = Vec::with_capacity(notes_after.len());
    for note in notes_after.iter() {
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
            provider: Some(String::from(UTM_PROVIDER)),
            owner: Some(note.computer.clone()),
            identifier: Option::None,
        });
    }
    return Ok(OneMacListing {
        machine_ids,
        rows: machines,
    });
}

/// Answer a `list` or `ls` call on the UTM backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer` reads the optional prefix,
///     hands over verbose calls and calls whose provider records need Node,
///     picks the host,
///     loads settings and the socket folder before `ssh` starts,
///     lists the Mac,
///     clears old orphan key folders when every Mac was listed,
///     and prints today's rows or failure.
///     Its sibling is today's `printListing` with the UTM backend.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerUtmList(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
) -> SizesAnswer {
    let prefix: Option<String> = matches.get_one::<String>("prefix").cloned();
    if names_verbose(raw_words) {
        return SizesAnswer::HandOver;
    }
    let host_name: Option<String> = host_alias_of(raw_words);
    let Some(worktrees) = worktrees_for_listing(UTM_PROVIDER) else {
        return SizesAnswer::HandOver;
    };
    let hosts = match select_hosts(UTM_PROVIDER, host_name.as_deref()) {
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
    let Some(settings) = SshSettings::load() else {
        return SizesAnswer::HandOver;
    };
    let Some(utm_settings) = UtmSettings::load() else {
        return SizesAnswer::HandOver;
    };
    match socket_folder() {
        SocketFolder::Ready {
            folder: _folder,
        } => {}
        SocketFolder::Refusal {
            message,
        } => return refusal("", message.as_str()),
        SocketFolder::HandOver => return SizesAnswer::HandOver,
    }
    let mut host_ssh: HostSsh = HostSsh::new(settings);
    let listing: OneMacListing =
        match list_one_mac(&mut host_ssh, entry.alias.as_str(), &utm_settings) {
            Ok(found) => found,
            Err(why) => {
                let warnings: String = host_ssh.take_warnings();
                let wrapped: String = format!("no host answered: host {}: {why}", entry.alias);
                return refusal(warnings.as_str(), wrapped.as_str());
            }
        };
    if host_name.is_none() {
        let named_ids: std::collections::HashSet<String> =
            listing.machine_ids.into_iter().collect();
        if let Err(why) = clear_orphan_machine_key_folders(&utm_settings, &named_ids) {
            let warnings: String = host_ssh.take_warnings();
            return refusal(warnings.as_str(), why.as_str());
        }
    }
    let warnings: String = host_ssh.take_warnings();
    return match show_rows(listing.rows.as_slice(), prefix.as_deref(), true, &worktrees) {
        Ok((stdout, side_stderr)) => SizesAnswer::Answered {
            stdout,
            stderr: format!("{warnings}{side_stderr}"),
            status: 0,
        },
        Err(message) => refusal(warnings.as_str(), message.as_str()),
    };
}
