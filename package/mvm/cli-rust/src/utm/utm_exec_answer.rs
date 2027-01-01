//! What:
//!     Answers `mvm --backend utm exec <name> -- <command…>` for a Linux guest of a Mac,
//!     reaching the guest through the Mac's SSH alias with the machine's own key and printing today's streams and status without starting Node.
//! Why:
//!     The ordinary exec reads the hosts file and the Mac's note,
//!     asks UTM for the machine's address,
//!     runs one guest SSH call,
//!     and every other form is handed over whole before the guest is reached.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/run-exec-command.ts and backend/utm/utm-guest-operations.ts
//! ```

/// Declare the guest SSH call and its arguments.
#[path = "guest_call.rs"]
mod guest_call;

/// Import clap's parsed option values of the `exec` command.
/// What:
///     `ArgMatches` holds each option's value by its id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The name word,
///     `--stdin` and the guest's words were validated by clap and are read here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed `args` object returned by runSync(parser, ...).
/// ```
use clap::ArgMatches;

/// Import the answer type shared with the command line dispatcher.
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the logger destination check.
use crate::checking_and_wording_a_destroy::destroy_checks::logging_differs_from_plain;
/// Import the verbose and logger hand-over checks.
use crate::reading_words_and_printing::command_argument_flags::names_verbose;

/// Import the host selection and its outcomes.
use crate::files_and_records_of_this_computer::hosts_file_reading::{
    HostsSelection,
    select_hosts,
};

/// Import the refusal builder.
use crate::answering_host_commands::host_list_answering::refusal;
/// Import the host caller's socket folder check.
use crate::starting_programs_and_ssh::ssh_to_a_host::socket_folder;
/// Import the loaded SSH settings and host caller.
use crate::starting_programs_and_ssh::ssh_to_a_host::{
    HostSsh,
    SocketFolder,
    SshSettings,
    guest_ssh_command,
};

/// Import the shared note read and name lookup.
use crate::starting_programs_and_ssh::notes_on_a_host::{
    HostNote,
    HostOs,
    noted_machine_by_name,
    read_host_notes,
};

/// Import the shared UTM settings,
/// address question and starter-note check.
use crate::utm::utm_on_a_mac::{
    UtmSettings,
    is_mac_starter_note,
    utm_ip_address,
};

/// Import the guest SSH command runner and its answer.
use guest_call::{
    GuestAnswer,
    run_guest_command,
};

/// Provider word this answer's host selection belongs to,
/// the backend kind word `utm` in `package/mvm/cli/src/backend/background-sweeps-for-a-command.ts:117`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UTM_PROVIDER = 'utm';
/// ```
const UTM_PROVIDER: &str = "utm";

/// Build the key path a machine's note identifier keeps on this computer.
/// What:
///     `fn guest_key_path` joins the UTM data folder's `keys` folder,
///     the machine's identifier and the private key file name.
///     Its sibling is today's `machineKeyDir` with `GUEST_KEY_FILE`.
/// Why:
///     The guest SSH call checks the private key this computer made for that machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keyPath = join(machineKeyDir({ uuid: note.machineId }), 'id_ed25519');
/// ```
fn guest_key_path(
    settings: &UtmSettings,
    uuid: &str,
) -> String {
    return settings
        .data_dir
        .join("keys")
        .join(uuid)
        .join("id_ed25519")
        .to_string_lossy()
        .into_owned();
}

/// Answer an `exec` call on the UTM backend for a Linux guest,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer` reads the name,
///     `--stdin` and the guest's words,
///     hands over every form today's program handles another way before the Mac is asked,
///     selects the one Mac,
///     reads its notes and asks UTM for the machine's address,
///     runs the guest SSH command,
///     and answers the command's own streams and status or today's failure.
///     Its sibling is today's `runExecCommand` with the UTM backend.
/// Why:
///     `command_line_answer` prints its status and exits with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerUtmExec(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
) -> SizesAnswer {
    let Some(name) = matches.get_one::<String>("name") else {
        return SizesAnswer::HandOver;
    };
    if matches.get_flag("stdin") {
        return SizesAnswer::HandOver;
    }
    if names_verbose(raw_words) || logging_differs_from_plain() {
        return SizesAnswer::HandOver;
    }
    let words: Vec<String> = match matches.get_many::<String>("command") {
        Some(values) => values.cloned().collect(),
        None => Vec::new(),
    };
    if words.is_empty() {
        return SizesAnswer::HandOver;
    }
    let Some((guest_executable, guest_leading)) = guest_ssh_command() else {
        return SizesAnswer::HandOver;
    };
    // Today's exec reaches the backend without the global host alias, so its host choice sees no named host.
    let hosts = match select_hosts(UTM_PROVIDER, Option::None) {
        HostsSelection::Ready {
            hosts,
        } => hosts,
        HostsSelection::Refusal {
            message,
        } => return refusal("", message.as_str()),
        HostsSelection::HandOver => return SizesAnswer::HandOver,
    };
    if hosts.len() != 1 {
        return SizesAnswer::HandOver;
    }
    let Some(entry) = hosts.first() else {
        return SizesAnswer::HandOver;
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
    let alias: String = entry.alias.clone();
    let mut host: HostSsh = HostSsh::new(settings);
    let notes: Vec<HostNote> = match read_host_notes(&mut host, alias.as_str(), HostOs::Macos) {
        Ok(found) => found,
        Err(why) => {
            let warnings: String = host.take_warnings();
            return refusal(warnings.as_str(), why.as_str());
        }
    };
    let note: &HostNote = match noted_machine_by_name(notes.as_slice(), name.as_str()) {
        Ok(found) => found,
        Err(why) => {
            let warnings: String = host.take_warnings();
            return refusal(warnings.as_str(), why.as_str());
        }
    };
    if is_mac_starter_note(note.folder.as_str()) {
        return SizesAnswer::HandOver;
    }
    let Some(uuid) = note.machine_id.as_deref() else {
        let warnings: String = host.take_warnings();
        return refusal(
            warnings.as_str(),
            format!("machine {name} has no UTM identifier in its note, so nothing is run in it")
                .as_str(),
        );
    };
    let address: String = match utm_ip_address(&mut host, alias.as_str(), &utm_settings, uuid) {
        Ok(found) => found,
        Err(why) => {
            let warnings: String = host.take_warnings();
            return refusal(warnings.as_str(), why.as_str());
        }
    };
    if address.is_empty() {
        return SizesAnswer::HandOver;
    }
    let key_path: String = guest_key_path(&utm_settings, uuid);
    let deadline_ms: u64 = host.settings.command_timeout_ms;
    let guest: GuestAnswer = match run_guest_command(
        guest_executable.as_str(),
        guest_leading.as_slice(),
        alias.as_str(),
        address.as_str(),
        key_path.as_str(),
        words.as_slice(),
        deadline_ms,
    ) {
        Ok(found) => found,
        Err(_error) => return SizesAnswer::HandOver,
    };
    let warnings: String = host.take_warnings();
    return SizesAnswer::Answered {
        stdout: guest.stdout,
        stderr: format!("{warnings}{}", guest.stderr),
        status: guest.exit_code,
    };
}
