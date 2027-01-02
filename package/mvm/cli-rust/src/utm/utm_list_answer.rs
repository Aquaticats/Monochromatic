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
#[path = "mac_end.rs"]
mod mac_end;
/// Declare the Mac machine states and gone-note clearing.
#[path = "mac_states.rs"]
mod mac_states;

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

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's words,
///environment,
///working folder,
///home and output streams.
///     Its sibling is this process's own value for other providers not moved yet.
/// Why:
///     Each UTM listing reads its records,
///settings,
///hosts and notes from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the answer type shared with the command line dispatcher.
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the shared provider-record read a listing needs for who asked.
use crate::files_and_records_of_this_computer::reading_provider_records_for_a_listing::worktrees_for_listing_for;
/// Import the verbose hand-over check and shared row printer.
use crate::reading_words_and_printing::command_argument_flags::names_verbose;
/// Import the row printer's machine type and prefix.
use crate::reading_words_and_printing::machine_listing_record::{
    Machine,
    VM_PREFIX,
};
/// Import the shared row printer for who asked.
use crate::reading_words_and_printing::printing_machine_listing_rows::show_rows_for;

/// Import the host selection and its outcomes.
use crate::files_and_records_of_this_computer::hosts_file_reading::{
    HostsSelection,
    select_hosts_for,
};

/// Import the shared host alias and refusal helpers.
use crate::answering_host_commands::host_list_answering::{
    host_alias_of,
    refusal,
};
/// Import the shared host file and note helpers.
use crate::starting_programs_and_ssh::notes_on_a_host::{
    HostNote,
    HostOs,
    NoteState,
    StateAnswer,
    read_host_notes,
};
/// Import the shared Mac UTM helpers.
use crate::utm::utm_on_a_mac::{
    UtmSettings,
    clear_orphan_machine_key_folders,
    end_utm_machine,
    is_mac_starter_note,
    remove_note_file,
    utm_list,
};

/// Import the SSH host caller and its settings.
use crate::starting_programs_and_ssh::ssh_to_a_host::{
    HostSsh,
    SocketFolder,
    SshSettings,
    socket_folder_for,
};

/// Import the Mac state question and gone-note clearing.
use mac_states::{
    ask_utm_and_mac_machine_states,
    clear_gone_mac_notes,
};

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
            template_name: Option::None,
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
    who: &WhoAsked,
) -> SizesAnswer {
    let prefix: Option<String> = matches.get_one::<String>("prefix").cloned();
    if names_verbose(raw_words) {
        return SizesAnswer::HandOver;
    }
    let host_name: Option<String> = host_alias_of(raw_words);
    let Some(worktrees) = worktrees_for_listing_for(who, UTM_PROVIDER) else {
        return SizesAnswer::HandOver;
    };
    let hosts = match select_hosts_for(who, UTM_PROVIDER, host_name.as_deref()) {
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
    let Some(settings) = SshSettings::load_for(who) else {
        return SizesAnswer::HandOver;
    };
    let Some(utm_settings) = UtmSettings::load(who) else {
        return SizesAnswer::HandOver;
    };
    match socket_folder_for(who) {
        SocketFolder::Ready {
            folder: _folder,
        } => {}
        SocketFolder::Refusal {
            message,
        } => return refusal("", message.as_str()),
        SocketFolder::HandOver => return SizesAnswer::HandOver,
    }
    let mut host_ssh: HostSsh = HostSsh::new_for(who, settings);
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
    return match show_rows_for(
        who,
        listing.rows.as_slice(),
        prefix.as_deref(),
        true,
        &worktrees,
    ) {
        Ok((stdout, side_stderr)) => SizesAnswer::Answered {
            stdout,
            stderr: format!("{warnings}{side_stderr}"),
            status: 0,
        },
        Err(message) => refusal(warnings.as_str(), message.as_str()),
    };
}
