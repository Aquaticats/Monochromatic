//! What:
//!     Answers `mvm --backend hyper-v destroy <name>` and its hidden `rm` alias without starting Node,
//!     reading the hosts' notes over SSH,
//!     running today's destroy script on the host,
//!     removing the note only after the host proved the machine and folder gone,
//!     and printing today's info line and failure sentences.
//! Why:
//!     A named Hyper-V machine is ended by the note's identifier and attempt folder,
//!     never by its name on the host,
//!     and a call naming another form,
//!     or a note of another computer or backend,
//!     is handed over before any changing command goes out.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hyper-v/destroy.ts: destroyHyperVMachine and endOneNotedMachine
//! ```

/// Declare the host destroy script and its answer parser.
#[path = "destroy_script.rs"]
mod destroy_script;

/// Import clap's parsed option values of the `destroy` command.
/// What:
///     `ArgMatches` holds each option's value by its id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The name word and the `--by` option were validated by clap and are read here by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed `args` object returned by runSync(parser, ...).
/// ```
use clap::ArgMatches;

/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether the call was answered or is handed over.
///     Its sibling is the general answer type of every command,
/// which this one becomes when the destroy answers.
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
///     Each Hyper-V destroy reads its hosts,
///settings,
///sockets and info output from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether the call was answered or is handed over.
///     Its sibling is the general answer type of every command,
///which this one becomes when the destroy answers.
/// Why:
///     The dispatcher matches on these two variants without loading this module's details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the shared destroy info line builder.
/// What:
///     `say_info_line` prints one timed info line when it becomes true.
///     Its sibling is the answered destroy with status zero.
/// Why:
///     Every printed byte outside the clock reading matches today's logger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayInfoLine(tag, message) { process.stdout.write(`[info] [${new Date().toISOString()}] [mvm] [${tag}] ${message}\n`); }
/// ```
use crate::checking_and_wording_a_destroy::destroy_text::say_info_line_for;

/// Import the shared refusal builder.
/// What:
///     `refusal` answers status one with any warnings before one `mvm: ` line.
///     Its sibling is the answered destroy with status zero.
/// Why:
///     The host listing and the destroy print a thrown failure the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusal(warnings, message) { return { stdout: '', stderr: `${warnings}mvm: ${message}\n`, status: 1 }; }
/// ```
use crate::answering_host_commands::host_list_answering::refusal;

/// Import the shared host destroy preflight.
/// What:
///     `DestroyBeginning` carries either the settled start or the answer to return,
///     and `begin_destroy` runs every shared guard before one host is asked.
///     Its sibling is today's option checks and `hostsForBackend` in each destroy.
/// Why:
///     Hyper-V and Windows Sandbox destroy refuse and hand over the same cases in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the opening of destroyHyperVMachine before it reads the hosts' notes
/// ```
use crate::answering_host_commands::host_destroy_preflight::{
    DestroyBeginning,
    begin_destroy_for,
};

/// Import the shared host notes and helpers.
/// What:
///     `HostNote` and `NoteState` hold a note's fields and state,
///     `read_host_notes` reads and migrates a host's notes,
///     `note_file_path` names the note file to remove,
///     and `remove_host_file` removes it when it stands.
///     Their sibling is today's host note module and Hyper-V destroy.
/// Why:
///     The listing and the destroy read the same notes and remove notes the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readHostNotes, removeHostNote } from './backend/hosts/host-note.ts';
/// ```
use crate::starting_programs_and_ssh::notes_on_a_host::{
    HostNote,
    HostOs,
    NoteState,
    note_file_path_for,
    read_host_notes,
    remove_host_file,
};

/// Import the SSH host caller,
/// its settings and PowerShell call.
/// What:
///     `HostSsh` holds settings and warnings,
///     `run_on_host_power_shell` sends one script over standard input,
///     and `HostCommandAnswer` holds its streams and status.
///     Their sibling is today's host SSH layer.
/// Why:
///     Reading the notes,
/// running the destroy script and removing the note are host calls with today's words and limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runHostPowerShell } from './backend/hosts/host-powershell.ts';
/// ```
use crate::starting_programs_and_ssh::ssh_to_a_host::{
    HostCommandAnswer,
    HostSsh,
    run_on_host_power_shell,
};

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's failure sentence quotes the destroy script's masked-less standard error with JavaScript's trim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stderr = answer.stderr.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the destroy script builder and answer parser.
/// What:
///     `destroy_machine_script` builds the host PowerShell that ends the noted machine,
///     and `parse_destroy_outcome` reads its `GONE` or `LEFT` answer.
///     Their sibling is today's `destroyMachineScript` and `parseDestroyOutcome`.
/// Why:
///     The host ends machines only by the note's identifier and attempt folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { destroyMachineScript, parseDestroyOutcome } from './destroy.ts';
/// ```
use destroy_script::{
    destroy_machine_script,
    parse_destroy_outcome,
};

/// Provider word this backend's sweep belongs to,
/// the backend kind word `hyper-v` in `package/mvm/cli/src/backend/background-sweeps-for-a-command.ts:117`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HYPER_V_PROVIDER = 'hyper-v';
/// ```
const HYPER_V_PROVIDER: &str = "hyper-v";

/// Milliseconds the host's destroy script may take,
/// from `deadlineMs: 120_000` in `package/mvm/cli/src/backend/hyper-v/destroy.ts:180`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineMs = 120_000;
/// ```
const DESTROY_DEADLINE_MS: u64 = 120_000;

/// End one noted machine on a host and remove its note once the host proved it gone.
/// What:
///     `fn end_one_noted_machine` runs today's destroy script with its two-minute deadline,
///     refuses a failed status or a `LEFT` answer in today's words,
///     removes the note and prints today's info line.
///     Its sibling is today's `endOneNotedMachine` in `package/mvm/cli/src/backend/hyper-v/destroy.ts:160`.
/// Why:
///     The note stays whenever the host did not prove the machine and its folder gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function endOneNotedMachine({ alias, note }) { ... }
/// ```
fn end_one_noted_machine(
    host: &mut HostSsh,
    alias: &str,
    note: &HostNote,
) -> Result<(), String> {
    let machine_id: Option<&str> = if note.state == NoteState::Ready {
        note.machine_id.as_deref()
    } else {
        Option::None
    };
    let script: String = destroy_machine_script(note.folder.as_str(), machine_id);
    let answer: HostCommandAnswer = match run_on_host_power_shell(
        host,
        alias,
        script.as_str(),
        Option::None,
        DESTROY_DEADLINE_MS,
    ) {
        Ok(found) => found,
        Err(error) => return Err(error.message),
    };
    if answer.status != 0 {
        let stderr_trimmed: &str = trim_javascript(answer.stderr.as_str());
        return Err(format!(
            "ending machine {} on host {alias} failed with status {}: {stderr_trimmed}",
            note.name, answer.status
        ));
    }
    if let Some(left) = parse_destroy_outcome(answer.stdout.as_str()) {
        return Err(format!(
            "ending machine {} on host {alias} left {left}; its note stays, and run mvm --backend hyper-v destroy {} again",
            note.name, note.name
        ));
    }
    let path: String = note_file_path_for(&host.who, HostOs::Windows, note.attempt.as_str());
    remove_host_file(host, alias, HostOs::Windows, path.as_str())?;
    say_info_line_for(
        &host.who,
        "endOneNotedMachine",
        format!("ended machine {} on host {alias}", note.name),
    );
    return Ok(());
}

/// Answer a `destroy` or `rm` call on the Hyper-V backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer` reads the one name word,
///     hands over `--all`,
///     `--verbose`,
///     `--by id`,
///     another logger and a malformed ssh setting before any host is asked,
///     reads every offering host's notes,
///     refuses a word with no matching note in today's sentence,
///     hands over a matched note that does not name this backend and this computer,
///     ends each matched machine in order and prints today's info lines,
///     and answers today's streams and status.
///     Its sibling is today's `destroyHyperVMachine` in `package/mvm/cli/src/backend/hyper-v/destroy.ts:225`.
/// Why:
///     The dispatcher prints this answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerHyperVDestroy(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
    who: &WhoAsked,
) -> SizesAnswer {
    // What: the settled name word, hosts, settings and computer mark,
    // or the answer a shared guard already decided.
    // Why:  today's destroy asks every offering host and ignores `--host`.
    let start = match begin_destroy_for(who, matches, raw_words, HYPER_V_PROVIDER, false) {
        DestroyBeginning::Ready {
            start,
        } => start,
        DestroyBeginning::Answered {
            answer,
        } => return answer,
    };
    // What: the one name word the call named.
    // Why:  every note is matched against it.
    let word: String = start.word;
    // What: every host offering this backend.
    // Why:  today's destroy asks every offering host.
    let hosts = start.hosts;
    // What: the loaded SSH settings for this call.
    // Why:  notes and the destroy script share them.
    let settings = start.settings;
    // What: this computer's mark.
    // Why:  a note ends a machine only when it names this computer.
    let mark: String = start.mark;
    // What: the host caller with this call's caches and warnings.
    // Why:  notes and the destroy script share one alias plan and reach.
    let mut host_ssh: HostSsh = HostSsh::new_for(who, settings);
    // What: the notes matching the word, each with its host alias.
    // Why:  every host is read before any machine is ended.
    let mut found: Vec<(String, HostNote)> = Vec::new();
    for entry in hosts.iter() {
        // What: the notes standing on this host, or today's wrapped failure.
        // Why:  the word is matched against every note before any machine is ended.
        let notes: Vec<HostNote> =
            match read_host_notes(&mut host_ssh, entry.alias.as_str(), HostOs::Windows) {
                Ok(found_notes) => found_notes,
                Err(why) => {
                    let warnings: String = host_ssh.take_warnings();
                    let message: String =
                        format!("reading the notes on host {} failed: {why}", entry.alias);
                    return refusal(warnings.as_str(), message.as_str());
                }
            };
        for note in notes {
            if note.name.as_str() == word.as_str() {
                found.push((entry.alias.clone(), note));
            }
        }
    }
    // What: whether no note on any host matched the word.
    // Why:  today's program refuses that call with its own sentence and list command.
    if found.is_empty() {
        let warnings: String = host_ssh.take_warnings();
        let message: String = format!(
            "no Hyper-V machine named {word} is recorded on any host: run mvm --backend hyper-v list"
        );
        return refusal(warnings.as_str(), message.as_str());
    }
    // What: whether every matched note names this backend and this computer.
    // Why:  no command that changes anything goes out for a machine whose note does not say it is ours.
    for (_alias, note) in found.iter() {
        if note.backend != HYPER_V_PROVIDER || note.computer != mark {
            return SizesAnswer::HandOver;
        }
    }
    // What: end each matched machine on its host in order.
    // Why:  today's program ends each match and stops at the first failure.
    for (alias, note) in found.iter() {
        if let Err(message) = end_one_noted_machine(&mut host_ssh, alias.as_str(), note) {
            let warnings: String = host_ssh.take_warnings();
            return refusal(warnings.as_str(), message.as_str());
        }
    }
    let warnings: String = host_ssh.take_warnings();
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: warnings,
        status: 0,
    };
}
