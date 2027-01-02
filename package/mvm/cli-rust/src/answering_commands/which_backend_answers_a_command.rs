//! What:
//!     Names,
//!     for each command and each backend,
//!     the module of this program that answers it,
//!     or nothing when no module here does.
//!     A new answer is one `use` and one line in this file.
//! Why:
//!     `command_line_answer.rs` reads the command line and decides what is refused;
//!     which backend answers which command changes with every command that moves here,
//!     and grows with them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const answers = { list: { beam: beamList, podman: podmanList }, exec: { beam: beamExec } };
//! ```

/// Import clap's parsed options of one command.
/// What:
///     `ArgMatches` holds the options and words clap read behind the command word.
///     Its sibling `Command` is the declaration they were read with.
/// Why:
///     Every answer reads its own options from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MvmArgs } from './index-parsers.ts';
/// ```
use clap::ArgMatches;

/// Import the beam sizes answer.
/// What:
///     `answer` answers `mvm --backend beam sizes` from the kept price list.
///     Its sibling is the TypeScript listing that stays for a missing or old file.
/// Why:
///     The command answers without Node while its kept price list is young.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamSizes } from './backend/beam/sizes.ts';
/// ```
use crate::beam::beam_sizes_answer::answer as beam_sizes_answer;

/// Import the beam create answer.
/// What:
///     `answer` answers the plain `mvm --backend beam create <name>` from Beam,
///     its kept price list and stored templates.
///     Its sibling is the TypeScript command that stays for every other form.
/// Why:
///     The plain create makes the same machine and lines without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamCreate } from './backend/beam/create.ts';
/// ```
use crate::beam::beam_create_answer::answer as beam_create_answer;

/// Import the gcloud sizes answer and its hand-over marker.
/// What:
///     `answer` answers `mvm --backend gcloud sizes` from the kept files,
///     and `SizesAnswer` says whether it answered or asks for a hand-over.
///     Their sibling is the TypeScript listing that stays for a missing or old file.
/// Why:
///     The command answers without Node while both kept lists are young.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gcloudSizes } from './backend/gcloud/sizes.ts';
/// ```
use crate::gcloud::gcloud_sizes_answer::{
    SizesAnswer,
    answer as gcloud_sizes_answer,
};

/// Import the beam list answer.
/// What:
///     `answer` answers `mvm --backend beam list` from one Beam listing call.
///     Its sibling is the TypeScript report that stays for provider-record reads and failures it cannot print.
/// Why:
///     The command answers without Node while no provider record or other read stands in its way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
use crate::beam::beam_list_answer::answer as beam_list_answer;

/// Import the beam leftovers answer.
/// What:
///     `answer` answers `mvm --backend beam leftovers` from Beam's listings and this host's folders.
///     Its sibling is the TypeScript `beamLeftovers` that stays for hand-overs.
/// Why:
///     The command answers without Node while no provider record or other read stands in its way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamLeftovers } from './backend/beam/destroy-and-list.ts';
/// ```
use crate::beam::beam_leftovers_answer::answer as beam_leftovers_answer;
/// Import the beam remove-template answer.
/// What:
///     `answer` answers `mvm --backend beam remove-template <name>` from Beam's template and machine listings,
///     removal call and confirming listing.
///     Its sibling is the TypeScript command that refuses other forms in its own words.
/// Why:
///     The plain removal answers without Node while other forms are refused or handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamRemoveCommitTemplate } from './backend/beam/remove-template.ts';
/// ```
use crate::beam::beam_remove_template_answer::answer as beam_remove_template_answer;

/// Import the beam destroy answer.
/// What:
///     `answer` answers `mvm --backend beam destroy <name>` from Beam's listing,
///     delete and record-removal order.
///     Its sibling is the TypeScript command that stays for every other form.
/// Why:
///     The plain destroy answers without Node while every other form is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamDestroy } from './backend/beam/destroy-and-list.ts';
/// ```
use crate::beam::beam_destroy_answer::answer as beam_destroy_answer;
/// Import the plain Podman create answer.
/// What:
///     `answer` answers `mvm --backend podman create <name>` for the plain image and sizes.
///     Its sibling is the Podman destroy answer below.
/// Why:
///     The dispatcher sends a Podman create that fits to this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { podmanCreate } from './backend/podman/create.ts';
/// ```
use crate::podman::podman_create_answer::answer as podman_create_answer;
/// Import the podman destroy answer.
/// What:
///     `answer` answers `mvm --backend podman destroy <name>` from Podman's delete,
///     confirmation reads and provider-record removal.
///     Its sibling is the listing answer that shares the Podman command runner.
/// Why:
///     The plain destroy answers without Node while every other form is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { podmanDestroy } from './backend/podman/lifecycle.ts';
/// ```
use crate::podman::podman_destroy_answer::answer as podman_destroy_answer;

/// Import the auto exec answer.
/// What:
///     `answer` answers `mvm --backend auto exec` from this computer's provider record.
///     Its sibling is today's `execOverChain`.
/// Why:
///     A ready record names the provider whose exec answer this program answers itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { execOverChain } from './backend/asks-each-place-in-turn/operations-followup.ts';
/// ```
use crate::answering_commands::auto_exec_answer::answer as auto_exec_answer;

/// Import the beam exec answer.
/// What:
///     `answer` answers `mvm --backend beam exec <name> -- <command…>` by streaming one Beam call,
///     and its sibling is the TypeScript `beamExec` and `runExecCommand` pair.
/// Why:
///     The ordinary exec runs its command without starting Node,
///     and every other form is handed over before Beam is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamExec } from './backend/beam/exec.ts';
/// ```
use crate::beam::beam_exec_answer::answer as beam_exec_answer;
/// Import the gcloud exec answer.
/// What:
///     `answer` answers `mvm --backend gcloud exec <name> -- <command…>` over the connection mvm keeps to the machine.
///     Its sibling is the TypeScript `gcloudExec`,
/// which opens that connection and answers every call that finds none.
/// Why:
///     A command over a connection that stands needs neither Node nor a question to Google.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gcloudExec } from './backend/gcloud/ssh.ts';
/// ```
use crate::gcloud::gcloud_exec_answer::answer as gcloud_exec_answer;

/// Import the podman exec answer.
/// What:
///     `answer` answers `mvm --backend podman exec <name> -- <command…>` by streaming one Podman call,
///     and its sibling is the TypeScript `podmanExec`.
/// Why:
///     The ordinary exec runs its command without starting Node,
///     and every other form is handed over before Podman is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { podmanExec } from './backend/podman/exec.ts';
/// ```
use crate::podman::podman_exec_answer::answer as podman_exec_answer;
/// Import the podman list answer.
/// What:
///     `answer` answers `mvm --backend podman list` from one Podman listing call.
///     Its sibling is the TypeScript report that stays for provider-record reads and failures it cannot print.
/// Why:
///     The command answers without Node while no provider record or other read stands in its way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
use crate::podman::podman_list_answer::answer as podman_list_answer;

/// Import the gcloud list answer.
/// What:
///     `answer` answers `mvm --backend gcloud list` from Compute Engine's HTTPS reads.
///     Its sibling is the TypeScript listing that stays for hand-overs.
/// Why:
///     The command answers without Node while provider records show no ended owner,
/// no sweep starts and the sign-in and configuration are plain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
use crate::gcloud::gcloud_list_answer::answer as gcloud_list_answer;

/// Import the aws destroy answer.
/// What:
///     `answer` answers `mvm --backend aws destroy <name>` from Amazon's signed requests
///     and today's local record and folder removals.
///     Its sibling is the TypeScript command that stays for every other form.
/// Why:
///     The plain destroy answers without Node while every other form is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { awsDestroy } from './backend/aws/destroy.ts';
/// ```
use crate::aws::aws_destroy_answer::answer as aws_destroy_answer;

/// Import the gcloud destroy answer.
/// What:
///     `answer` answers `mvm --backend gcloud destroy <name>` over Compute Engine's HTTPS reads and writes.
///     Its sibling is the TypeScript destroy that stays for hand-overs.
/// Why:
///     The plain destroy answers without Node and keeps today's lines,
/// status and record removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gcloudDestroy } from './backend/gcloud/destroy-and-list.ts';
/// ```
use crate::gcloud::gcloud_destroy_answer::answer as gcloud_destroy_answer;

/// Import the gcloud remove-template answer.
/// What:
///     `answer` answers `mvm --backend gcloud remove-template <name>` over Compute Engine's HTTPS reads and writes.
///     Its sibling is the TypeScript removal that stays for hand-overs.
/// Why:
///     A kept template disk is removed without Node with today's lines and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gcloudRemoveCommitTemplate } from './backend/gcloud/remove-template.ts';
/// ```
use crate::gcloud::gcloud_remove_template_answer::answer as gcloud_remove_template_answer;

/// Import the aws list answer.
use crate::aws::aws_list_answer::answer as aws_list_answer;

/// Import the libvirt destroy answer.
/// What:
///     `answer` answers `mvm --backend libvirt destroy <name>` and `rm` without Node.
///     Its sibling is the libvirt listing answer.
/// Why:
///     The plain destroy prints today's lines and status while every other form is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { destroy } from './destroy.ts';
/// ```
use crate::libvirt::libvirt_destroy_answer::answer as libvirt_destroy_answer;
/// Import the libvirt list answer.
/// What:
///     `answer` answers `mvm --backend libvirt list` from one libvirt listing call.
///     Its sibling is the TypeScript report that stays for provider-record reads,
/// daemon starts and failures it cannot print.
/// Why:
///     The command answers without Node while no provider record,
/// daemon start or other read stands in its way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
use crate::libvirt::libvirt_list_answer::answer as libvirt_list_answer;

/// Import the libvirt exec answer.
/// What:
///     `answer` answers `mvm --backend libvirt exec` for a Linux machine through the guest agent.
///     Its sibling is today's TypeScript exec that stays for Windows and ReactOS machines.
/// Why:
///     The command runs its guest command without Node while other families and the daemon start stay handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { exec } from './exec.ts';
/// ```
use crate::libvirt::libvirt_exec_answer::answer as libvirt_exec_answer;

/// Import the Hyper-V destroy answer.
/// What:
///     `answer` answers `mvm --backend hyper-v destroy <name>` from notes read over SSH and today's host script.
///     Its sibling is the TypeScript destroy that stays for every case this program hands over.
/// Why:
///     The command ends one named machine without Node while the note and host script are the plain cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { destroyHyperVMachine } from './backend/hyper-v/destroy.ts';
/// ```
use crate::hyper_v::hyper_v_destroy_answer::answer as hyper_v_destroy_answer;
/// Import the Hyper-V list answer.
/// What:
///     `answer` answers `mvm --backend hyper-v list` from the notes and states read over SSH.
///     Its sibling is the TypeScript listing that stays for every case this program hands over.
/// Why:
///     The command answers without Node while the hosts file,
/// socket folder and SSH call are the plain cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
use crate::hyper_v::hyper_v_list_answer::answer as hyper_v_list_answer;

/// Import the Hyper-V exec answer.
/// What:
///     `answer` answers `mvm --backend hyper-v exec` for a Linux or Windows machine.
///     Its sibling is the TypeScript exec that stays for every case this program hands over.
/// Why:
///     The command runs its guest command without Node while other forms hand over before a host is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hyperVExec } from './backend/hyper-v/machine-command.ts';
/// ```
use crate::hyper_v::hyper_v_exec_answer::answer as hyper_v_exec_answer;

/// Import the UTM listing answer.
/// What:
///     `answer` answers `mvm --backend utm list` from the Mac's notes and UTM's list.
///     Its sibling is the Hyper-V listing answer.
/// Why:
///     The dispatcher hands the parsed call to the backend's own module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
use crate::utm::utm_list_answer::answer as utm_list_answer;

/// Import the UTM destroy answer.
/// What:
///     `answer` answers `mvm --backend utm destroy <name>` from the Mac's notes and today's ending calls.
///     Its sibling is the TypeScript destroy that stays for every case this program hands over.
/// Why:
///     The dispatcher hands the parsed call to the backend's own module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { destroy } from './backend/utm/utm-destroy-operations.ts';
/// ```
use crate::utm::utm_destroy_answer::answer as utm_destroy_answer;
/// Import the UTM exec answer.
/// What:
///     `answer` answers `mvm --backend utm exec` for a Linux guest over SSH.
///     Its sibling is today's TypeScript exec that stays for `--stdin` and starter machines.
/// Why:
///     The dispatcher hands the parsed call to the backend's own module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { exec } from './backend/utm/utm-guest-operations.ts';
/// ```
use crate::utm::utm_exec_answer::answer as utm_exec_answer;

/// Import the Windows Sandbox list answer.
/// What:
///     `answer` answers `mvm --backend windows-sandbox list` from the notes and open sandboxes read over SSH.
///     Its sibling is the TypeScript listing that stays for every case this program hands over.
/// Why:
///     The command answers without Node while the hosts file,
/// socket folder and SSH call are the plain cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
use crate::windows_sandbox::windows_sandbox_list_answer::answer as windows_sandbox_list_answer;

/// Import the Windows Sandbox destroy answer.
/// What:
///     `answer` answers `mvm --backend windows-sandbox destroy <name>` from the host's note and today's sandbox tasks.
///     Its sibling is the TypeScript destroy that stays for every case this program hands over.
/// Why:
///     The command ends one named sandbox without Node while note,
/// computer and hosts are the plain cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { destroyWindowsSandbox } from './backend/windows-sandbox/destroy-sandbox.ts';
/// ```
use crate::windows_sandbox::windows_sandbox_destroy_answer::answer as windows_sandbox_destroy_answer;

/// Answer one command from the module of the backend it names.
/// What:
///     `fn answer_of_the_backend(command, backend_word, matches, raw_words) -> Option<SizesAnswer>`
///     gives that module's answer or its wish to hand the call over,
///     and nothing when no module here answers this command for this backend.
///     Its sibling is the TypeScript program that answers every other call.
/// Why:
///     Each backend reads its own files or asks its own provider,
///     and hands over by its own rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function answerOfTheBackend(command: string, backend: string, matches: Matches, rawWords: readonly string[]) {
///   if (command === 'list' || command === 'ls') return backend === 'beam' ? beamList(matches, rawWords) : undefined;
///   return undefined;
/// }
/// ```
pub(crate) fn answer_of_the_backend(
    command: &str,
    backend_word: &str,
    matches: &ArgMatches,
    raw_words: &[String],
) -> Option<SizesAnswer> {
    // What: the answer of the one module this command and this backend name, or an early return of nothing.
    // Why:  a command no module here answers goes to today's program unchanged.
    let found: SizesAnswer = if command == "sizes" {
        if backend_word == "gcloud" {
            gcloud_sizes_answer(matches)
        } else if backend_word == "beam" {
            beam_sizes_answer(matches)
        } else {
            return None;
        }
    } else if command == "leftovers" {
        if backend_word == "beam" {
            beam_leftovers_answer(raw_words)
        } else {
            return None;
        }
    } else if command == "list" || command == "ls" {
        if backend_word == "beam" {
            beam_list_answer(matches, raw_words)
        } else if backend_word == "podman" {
            podman_list_answer(matches, raw_words)
        } else if backend_word == "gcloud" {
            gcloud_list_answer(matches, raw_words)
        } else if backend_word == "aws" {
            aws_list_answer(matches, raw_words)
        } else if backend_word == "libvirt" {
            libvirt_list_answer(matches, raw_words)
        } else if backend_word == "hyper-v" {
            hyper_v_list_answer(matches, raw_words)
        } else if backend_word == "utm" {
            utm_list_answer(matches, raw_words)
        } else if backend_word == "windows-sandbox" {
            windows_sandbox_list_answer(matches, raw_words)
        } else {
            return None;
        }
    } else if command == "destroy" || command == "rm" {
        if backend_word == "beam" {
            beam_destroy_answer(matches, raw_words)
        } else if backend_word == "podman" {
            podman_destroy_answer(matches, raw_words)
        } else if backend_word == "gcloud" {
            gcloud_destroy_answer(matches, raw_words)
        } else if backend_word == "libvirt" {
            libvirt_destroy_answer(matches, raw_words)
        } else if backend_word == "aws" {
            aws_destroy_answer(matches, raw_words)
        } else if backend_word == "hyper-v" {
            hyper_v_destroy_answer(matches, raw_words)
        } else if backend_word == "utm" {
            utm_destroy_answer(matches, raw_words)
        } else if backend_word == "windows-sandbox" {
            windows_sandbox_destroy_answer(matches, raw_words)
        } else {
            return None;
        }
    } else if command == "create" {
        if backend_word == "podman" {
            podman_create_answer(matches, raw_words)
        } else if backend_word == "beam" {
            beam_create_answer(matches, raw_words)
        } else {
            return None;
        }
    } else if command == "remove-template" {
        if backend_word == "beam" {
            beam_remove_template_answer(matches, raw_words)
        } else if backend_word == "gcloud" {
            gcloud_remove_template_answer(matches, raw_words)
        } else {
            return None;
        }
    } else if command == "exec" {
        if backend_word == "beam" {
            beam_exec_answer(matches, raw_words)
        } else if backend_word == "gcloud" {
            gcloud_exec_answer(matches, raw_words)
        } else if backend_word == "podman" {
            podman_exec_answer(matches, raw_words)
        } else if backend_word == "libvirt" {
            libvirt_exec_answer(matches, raw_words)
        } else if backend_word == "utm" {
            utm_exec_answer(matches, raw_words)
        } else if backend_word == "hyper-v" {
            hyper_v_exec_answer(matches, raw_words)
        } else if backend_word == "auto" {
            auto_exec_answer(matches, raw_words)
        } else {
            return None;
        }
    } else {
        return None;
    };
    return Some(found);
}
