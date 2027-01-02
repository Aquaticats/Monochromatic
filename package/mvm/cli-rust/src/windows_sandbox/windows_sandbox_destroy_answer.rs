//! What:
//!     Answers `mvm --backend windows-sandbox destroy <name>` and its hidden `rm` alias without starting Node,
//!     reading the host's notes over SSH,
//!     ending the note's sandbox through the listing's task code,
//!     removing the note only after the host proved the sandbox and its folder gone.
//! Why:
//!     The one offering host's sandbox is ended by the note's identity and attempt folder,
//!     and a call naming another form or a note of another computer is handed over before anything changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/windows-sandbox/destroy-sandbox.ts: destroyWindowsSandbox and destroyOnHost
//! ```

/// Declare the module that ends one noted sandbox.
#[path = "end_sandbox.rs"]
mod end_sandbox;

/// Import clap's parsed option values of the `destroy` command.
/// What:
///     `ArgMatches` holds each option's value by its id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The name word was validated by clap and is read through the shared preflight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed `args` object returned by runSync(parser, ...).
/// ```
use clap::ArgMatches;

/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether the call was answered or is handed over.
///     Its sibling is the general answer type of every command.
/// Why:
///     The dispatcher matches on these two variants without loading this module's details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the shared refusal builder.
/// What:
///     `refusal` answers status one with any warnings before one `mvm: ` line.
///     Its sibling is the answered destroy with status zero.
/// Why:
///     Today's destroy prints a thrown failure the same way.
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
///     Its sibling is today's option checks and host selection in each destroy.
/// Why:
///     Hyper-V and Windows Sandbox destroy refuse and hand over the same cases in one place,
///     and this destroy refuses several hosts instead of asking them all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the opening of destroyWindowsSandbox and sandboxHostOf
/// ```
use crate::answering_host_commands::host_destroy_preflight::{
    DestroyBeginning,
    begin_destroy_for,
};

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// home and working folder.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     The shared preflight and every host call read this caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the shared host notes and helpers.
/// What:
///     `HostNote` holds a note's fields,
///     `read_host_notes` reads and migrates a host's notes,
///     `note_file_path` names the note file to remove,
///     `host_root_folder` names mvm's folder on the host and then `remove_host_file` removes it when it stands.
///     Their sibling is today's host note module and Windows Sandbox destroy.
/// Why:
///     The listing,
/// the destroy and the note removal share these paths and helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readHostNotes, removeHostNote } from './backend/hosts/host-note.ts';
/// ```
use crate::starting_programs_and_ssh::notes_on_a_host::{
    HostNote,
    HostOs,
    host_root_folder_for,
    note_file_path_for,
    read_host_notes,
    remove_host_file,
};

/// Import the SSH host caller.
/// What:
///     `HostSsh` holds settings and warnings for this call.
///     Its sibling is today's module-level SSH settings.
/// Why:
///     Notes,
/// the sandbox tasks and the note removal share one caller and its warnings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOnHost } from './backend/hosts/ssh-command-run.ts';
/// ```
use crate::starting_programs_and_ssh::ssh_to_a_host::HostSsh;

/// Import the winapp path helper the listing's task code holds.
/// What:
///     `winapp_path` joins `winapp.exe` under `winapp` under the host root.
///     Its sibling is today's `winappPath`.
/// Why:
///     The stop and list tasks name winapp's path in the host request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { winappPath } from './power-shell.ts';
/// ```
use crate::windows_sandbox::windows_sandbox_list_answer::sandbox_task::winapp_path;

/// Import the module that ends one noted sandbox.
/// What:
///     `end_sandbox` ends the note's sandbox and folder and answers what was left.
///     Its sibling is today's `endSandbox`.
/// Why:
///     The destroy removes the note only when it answers nothing left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endSandbox } from './end-sandbox.ts';
/// ```
use end_sandbox::end_sandbox;

/// Provider word this backend's sweep and rows belong to,
/// the backend kind word `windows-sandbox` in `package/mvm/cli/src/backend/windows-sandbox/index.ts:39`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOWS_SANDBOX_PROVIDER = 'windows-sandbox';
/// ```
const WINDOWS_SANDBOX_PROVIDER: &str = "windows-sandbox";

/// Answer a `destroy` or `rm` call on the Windows Sandbox backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer` runs the shared preflight refusing several offering hosts,
///     reads the one host's notes,
///     refuses a word with no matching note of this backend in today's sentence,
///     hands over a matched note that does not name this computer,
///     ends the sandbox through the listing's task code,
///     removes the note only when nothing was left,
///     and answers today's streams and status with no words of its own on success.
///     Its sibling is today's `destroyWindowsSandbox` in `package/mvm/cli/src/backend/windows-sandbox/destroy-sandbox.ts:102`.
/// Why:
///     The dispatcher prints this answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerWindowsSandboxDestroy(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
    who: &WhoAsked,
) -> SizesAnswer {
    // What: the settled name word, the one host, its settings and this computer's mark,
    // or the answer a shared guard already decided.
    // Why:  an identifier reading and a verbose call are handed over whole and several hosts are refused,
    // before any host is asked.
    let start = match begin_destroy_for(who, matches, raw_words, WINDOWS_SANDBOX_PROVIDER, true) {
        DestroyBeginning::Ready {
            start,
        } => start,
        DestroyBeginning::Answered {
            answer,
        } => return answer,
    };
    // What: the one host offering this backend.
    // Why:  today's destroy reaches only that host and ignores `--host`.
    let Some(entry) = start.hosts.first() else {
        return SizesAnswer::HandOver;
    };
    let alias: String = entry.alias.clone();
    // What: the host caller with this call's caches and warnings.
    // Why:  notes, sandbox tasks and the note removal share one alias plan and reach.
    let mut host_ssh: HostSsh = HostSsh::new_for(who, start.settings);
    // What: the note this backend and word name on the host.
    // Why:  only that exact note's sandbox is ended.
    let notes: Vec<HostNote> = match read_host_notes(&mut host_ssh, alias.as_str(), HostOs::Windows)
    {
        Ok(found) => found,
        Err(why) => {
            let warnings: String = host_ssh.take_warnings();
            return refusal(warnings.as_str(), why.as_str());
        }
    };
    let mut matched: Option<HostNote> = Option::None;
    for held in notes {
        if held.backend == WINDOWS_SANDBOX_PROVIDER && held.name == start.word {
            matched = Some(held);
            break;
        }
    }
    let note: HostNote = match matched {
        Some(held) => held,
        None => {
            let warnings: String = host_ssh.take_warnings();
            let message: String = format!(
                "no Windows Sandbox named {} stands on host {}",
                start.word, alias
            );
            return refusal(warnings.as_str(), message.as_str());
        }
    };
    // What: whether the note says the machine was made on this computer.
    // Why:  no command that changes anything goes out for a machine whose note does not say it is ours.
    if note.computer != start.mark {
        return SizesAnswer::HandOver;
    }
    let root: String = host_root_folder_for(who, HostOs::Windows);
    let winapp: String = winapp_path(root.as_str());
    // What: what ending the sandbox left, or nothing when it is gone.
    // Why:  the note goes only when nothing is left.
    let left: Option<String> =
        match end_sandbox(&mut host_ssh, alias.as_str(), &note, winapp.as_str()) {
            Ok(found) => found,
            Err(message) => {
                let warnings: String = host_ssh.take_warnings();
                return refusal(warnings.as_str(), message.as_str());
            }
        };
    if let Some(remains) = left.as_deref() {
        let warnings: String = host_ssh.take_warnings();
        let message: String = format!(
            "ending Windows Sandbox {} on host {} left something: {}; the note stays",
            note.name, alias, remains
        );
        return refusal(warnings.as_str(), message.as_str());
    }
    let path: String = note_file_path_for(who, HostOs::Windows, note.attempt.as_str());
    if let Err(message) = remove_host_file(
        &mut host_ssh,
        alias.as_str(),
        HostOs::Windows,
        path.as_str(),
    ) {
        let warnings: String = host_ssh.take_warnings();
        return refusal(warnings.as_str(), message.as_str());
    }
    let warnings: String = host_ssh.take_warnings();
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: warnings,
        status: 0,
    };
}
