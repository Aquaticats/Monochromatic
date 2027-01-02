//! What:
//!     Answers `mvm --backend libvirt destroy <name>` and its hidden `rm` alias without starting Node,
//!     printing today's info lines,
//!     refusal sentences and exit status,
//!     and removing the same definition,
//!     storage,
//!     folder,
//!     backing links and provider record as today's program.
//! Why:
//!     The destroy of one named libvirt machine is today's fixed order:
//!     check the word and `--by`,
//!     refuse a kept run-commit template name unless a machine or folder stands,
//!     ask once whether the session daemon answers
//!     (`package/mvm/cli/src/destroy.ts:394-423` and `virsh.ts:238-272`),
//!     force-stop the domain with `virsh destroy mvm-<name>` (`destroy.ts:173`),
//!     read `virsh domstate mvm-<name>` only if that failed (`:182-189`),
//!     run `virsh undefine mvm-<name> --remove-all-storage` (`:203-207`),
//!     read `virsh list --all --name` only if the undefine failed (`:64-79, 221-226`),
//!     remove the folder under `~/.local/share/mvm/vms/<name>` (`vm-folder.ts:283-315`),
//!     remove hidden `.template.<name>.backing.qcow2` links (`run-commit-templates.ts:486-522`),
//!     and remove a valid libvirt provider record after the destroy returns
//!     (`package/mvm/cli/src/backend/end-with-process.ts:295-305`).
//!     Base images and visible templates are never removed.
//!     A rerun of a stopped destroy finishes the remaining steps because each step is idempotent:
//!     a shut-off domain's failed stop leads to domstate `shut off`,
//!     a missing definition's failed undefine leads to the listing omitting it,
//!     and a missing folder is ignored.
//!     `--all`,
//!     `--prefix`,
//!     `--verbose`,
//!     a host alias and a malformed virsh command variable are handed over before libvirt is asked to change anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/destroy-command.ts, destroy.ts, destroy-errors.ts and vm-folder.ts
//! ```

/// Import clap's parsed option values of the `destroy` command.
/// What:
///     `ArgMatches` holds each option's value by its id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The name word and the `--all` and `--by` options were validated by clap and are read here by name.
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
/// which this one becomes when destroy answers.
/// Why:
///     The dispatcher matches on these two variants without loading this module's details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the two hand-over checks shared with every backend's listing and destroy.
/// What:
///     `names_verbose` and `names_host` tell whether today's program would print a verbose failure or refuse a host alias.
///     Their sibling is the libvirt destroy caller that hands over.
/// Why:
///     Those calls hand over before anything starts or prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostAliasForKind } from './backend/host-backend-kind.ts';
/// ```
use crate::reading_words_and_printing::command_argument_flags::{
    names_host,
    names_verbose,
};

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's words,
///environment,
///working folder,
///home and output streams.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     Each destroy reads its home,
///record folder,
///tool variables and info output from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the destroy checks for who asked.
/// What:
///     `folder_stands`,
///     `home_folder_for`,
///     `logging_differs_from_plain_for` and `machine_folder`
///     decide the plain case and build the folder named in failure sentences.
///     Their sibling is today's logger and `machineFolder`.
/// Why:
///     Each destroy reads the logger setting and home of its own caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { machineFolder } from './vm-folder.ts';
/// ```
use crate::checking_and_wording_a_destroy::destroy_checks::{
    folder_stands,
    home_folder_for,
    logging_differs_from_plain_for,
    machine_folder,
};

/// Import the today's info line writer and refusal builder.
/// What:
///     `say_info_line` writes one timed line tagged with the destroy scope,
///     and `refused` answers exit status one with one `mvm: ` line on standard error.
///     Their sibling is the answered destroy with status zero.
/// Why:
///     Every printed byte outside the clock reading matches today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refused(message) { return { stdout: '', stderr: `mvm: ${message}\n`, status: 1 }; }
/// ```
use crate::checking_and_wording_a_destroy::destroy_text::{
    refused,
    say_info_line_for,
};

/// Import more names from the shared module.
use crate::checking_and_wording_a_destroy::machine_name_validation::invalid_name_message;
/// Import the failure sentences and refusal words of a libvirt destroy.
/// What:
///     `invalid_name_message`,
/// `by_id_refusal`,
/// `template_refusal` and `no_vm_message` word refusals before or after libvirt calls,
///     and the five step-failure builders word a destroy that stopped part-way.
///     Their sibling is the destroy flow below.
/// Why:
///     Every refusal and stopped step keeps today's exact words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StopFailedError, UndefineFailedError, DestructionUnknownError, StorageLeftError, FolderLeftError } from './destroy-errors.ts';
/// ```
use crate::libvirt::libvirt_destroy_texts::{
    by_id_refusal,
    destruction_unknown_message,
    folder_left_message,
    no_vm_message,
    stop_failed_message,
    storage_left_message,
    template_refusal,
    undefine_failed_message,
};

/// Import the local-file readers and removers a destroy uses.
/// What:
///     `templates_folder` and `template_named` find the kept templates folder and a template of this name,
///     `list_vm_names` runs the listing after a failed undefine,
///     and `count_shared_files`,
/// `remove_folder_tree` and `remove_backing_links` read and remove the machine's files.
///     Their sibling is today's `vm-folder.ts` and `run-commit-templates.ts`.
/// Why:
///     These filesystem steps are the same as today's program and stay in their own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { machineFolderNames, removeMachineFolder } from './vm-folder.ts';
/// ```
use crate::libvirt::libvirt_destroy_files::{
    ListingFailure,
    count_shared_files,
    list_vm_names,
    remove_backing_links,
    remove_folder_tree,
    template_named,
    templates_folder,
};

/// Import one destroy virsh call's runner and answer kinds.
/// What:
///     `run_virsh` runs one call with today's words and deadline,
///     `probe_daemon` asks whether the session daemon answers,
///     `tool_command` chooses virsh,
///     and `CallOutcome`,
/// `ProbeOutcome` and `FailedStep` carry their answers.
///     Their sibling is today's `virshAnswer` and `libvirtTools`.
/// Why:
///     The destroy's calls,
/// deadlines and failures all share this one runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { virshAnswer, destroyVmAnswer } from './virsh.ts';
/// ```
use crate::libvirt::running_virsh_for_libvirt::{
    CallOutcome,
    DaemonAnswer,
    FailedStep,
    ask_daemon,
    output_or,
    run_virsh,
};

/// Import the resolver of the virsh command.
/// What:
///     `tool_command` resolves the command from the environment or the host,
///     or nothing when a configured variable is malformed.
///     Its sibling is today's `libvirtTools`.
/// Why:
///     A malformed variable is handed over before any program asks libvirt or changes a machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { libvirtTools } from './libvirt-tools.ts';
/// ```
use crate::libvirt::libvirt_tool::tool_command;

/// Import the record-folder finder and the provider-record removal.
/// What:
///     `provider_records_dir_for` answers the trimmed override or the folder under HOME,
///     `record_wants_removal` decides whether the valid record is this backend's,
///     and `remove_record` unlinks it and its temporary files.
///     Their sibling is today's provider-record store.
/// Why:
///     The wrapper removes a valid libvirt record only after the destroy returns successfully.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createProviderRecordStore } from './backend/provider-records.ts';
/// ```
use crate::files_and_records_of_this_computer::provider_record_removal::{
    record_wants_removal,
    remove_record,
};
/// Import the provider-record folder finder.
/// What:
///     `provider_records_dir_for` answers the trimmed `MVM_PROVIDER_RECORDS_DIR` override or the folder under HOME.
///     Its sibling is the record reader that uses the folder.
/// Why:
///     An unresolvable folder is handed over before libvirt changes anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { providerRecordsDir } from './backend/provider-record-types.ts';
/// ```
use crate::files_and_records_of_this_computer::reading_provider_records::provider_records_dir_for;

/// Import the prefix mvm gives every libvirt domain name.
/// What:
///     `VM_PREFIX` is `mvm-`,
/// put before the caller's word in the domain name.
///     Its sibling is the unprefixed word the messages use.
/// Why:
///     The virsh calls name the prefixed domain while the sentences name the typed word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VM_PREFIX } from './config.ts';
/// ```
use crate::reading_words_and_printing::machine_listing_record::VM_PREFIX;

/// Import the owned path type.
/// What:
///     `PathBuf` owns a filesystem path that can be joined and passed to the files reader.
///     Its sibling `Path` only borrows one and `String` cannot join path parts.
/// Why:
///     The answer builds the machine folder,
/// disk and templates folder paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Provider word this backend's provider record carries,
/// the backend kind word `libvirt` in `package/mvm/cli/src/backend/registry.ts:151`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIBVIRT_PROVIDER = 'libvirt';
/// ```
const LIBVIRT_PROVIDER: &str = "libvirt";

/// State text today's `domainState` returns when libvirt cannot report a state,
/// copied from `STATE_UNKNOWN_TO_LIBVIRT` in `package/mvm/cli/src/guest-exec-status.ts:263`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATE_UNKNOWN_TO_LIBVIRT = 'unknown to libvirt';
/// ```
const STATE_UNKNOWN_TO_LIBVIRT: &str = "unknown to libvirt";

/// Domain states in which nothing of the machine still runs,
/// copied from `DOMAIN_STOPPED_STATES` in `package/mvm/cli/src/virsh.ts:488`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DOMAIN_STOPPED_STATES = new Set(['crashed', 'shut off']);
/// ```
const DOMAIN_STOPPED_STATES: [&str; 2] = ["crashed", "shut off"];

/// Answer a `destroy` or `rm` call on the libvirt backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer(matches, raw_words)` reads the one name word,
///     refuses `--by id` and an invalid name before libvirt starts,
///     hands over `--all`,
///     `--prefix`,
///     host alias,
///     verbose or other logger and malformed command variables,
///     refuses a kept template name unless a machine or folder stands,
///     runs the stop,
///     definition removal,
///     failed listing,
///     folder removal,
///     backing-link removal,
///     storage-left refusal and record removal in today's order,
///     and answers today's streams and status.
///     Its sibling is today's `runDestroy` with `libvirtBackend.destroy` and `processOwnedBackend`.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerLibvirtDestroy(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
    who: &WhoAsked,
) -> SizesAnswer {
    // What: the one name word, or nothing for the `--all` form.
    // Why:  a sweep over every machine is handed over before libvirt starts.
    let Some(name) = matches.get_one::<String>("name") else {
        return SizesAnswer::HandOver;
    };
    // What: whether `--all` was written beside no name word.
    // Why:  today's destroyAll lists and removes every domain with its own messages.
    if matches.get_flag("all") {
        return SizesAnswer::HandOver;
    }
    // What: whether the raw call names `--verbose` or `--host` before `--`.
    // Why:  today's verbose report and host-alias refusal are handed over before libvirt starts.
    if names_verbose(raw_words) || names_host(raw_words) {
        return SizesAnswer::HandOver;
    }
    // What: whether today's logger would print debug lines or route lines elsewhere.
    // Why:  this module prints only the plain stdout info lines.
    if logging_differs_from_plain_for(who) {
        return SizesAnswer::HandOver;
    }
    // What: the `--by` reading, when one was written.
    // Why:  `--by id` refuses and `--by name` runs the plain name reading.
    if let Some(reading) = matches.get_one::<String>("by") {
        if reading == "id" {
            return refused(by_id_refusal());
        }
        if reading != "name" {
            return SizesAnswer::HandOver;
        }
    }
    // What: today's refusal sentence for an invalid name, or nothing when it is valid.
    // Why:  an invalid name changes nothing and is refused before any template or libvirt read.
    if let Some(message) = invalid_name_message(name.as_str()) {
        return refused(message);
    }
    // What: the home folder holding the machine's files and templates.
    // Why:  an unknown home cannot name the folder in a failure sentence, so the call is handed over.
    let Some(home) = home_folder_for(who) else {
        return SizesAnswer::HandOver;
    };
    // What: the provider-record folder today's wrapper reads after the destroy.
    // Why:  an unresolvable folder is handed over before anything changes.
    let Some(records_dir) = provider_records_dir_for(who) else {
        return SizesAnswer::HandOver;
    };
    // What: the virsh command this destroy runs.
    // Why:  a malformed configured command variable is handed over before any libvirt call.
    let Some(tool) = tool_command(who) else {
        return SizesAnswer::HandOver;
    };
    // What: the folder holding this account's kept run-commit templates.
    // Why:  the template check reads it and the backing-link removal removes only this machine's links there.
    let templates_dir: PathBuf = templates_folder(home.as_path());
    // What: whether a visible template file carries this machine's name,
    // or nothing when the folder cannot be read.
    // Why:  an unreadable folder is handed over before anything changes.
    let Some(is_template) = template_named(templates_dir.as_path(), name.as_str()) else {
        return SizesAnswer::HandOver;
    };
    // What: the machine's own folder under the vms directory.
    // Why:  it is probed for presence and named in every failure sentence.
    let folder: PathBuf = machine_folder(home.as_path(), name.as_str());
    let folder_text: String = folder.display().to_string();
    // What: the disk path inside that folder.
    // Why:  the failure sentences name the disk libvirt may still point at.
    let disk_text: String = folder.join("disk.qcow2").display().to_string();
    // What: whether the daemon question has already run for this call.
    // Why:  the template check asks it before printing and must not ask a second time.
    let mut probed: bool = false;
    if is_template {
        match ask_daemon(who, &tool) {
            DaemonAnswer::Answered => {}
            DaemonAnswer::HandOver => return SizesAnswer::HandOver,
            DaemonAnswer::Failed {
                message,
            } => return refused(message),
        }
        probed = true;
        let names = match list_vm_names(who, &tool) {
            Ok(found) => found,
            Err(ListingFailure::HandOver) => return SizesAnswer::HandOver,
            Err(ListingFailure::Message {
                message,
            }) => return refused(message),
        };
        // What: whether the machine's folder is present, or nothing when the probe cannot decide.
        // Why:  today's template refusal needs both the listing omitting the name and no folder.
        let Some(folder_present) = folder_stands(folder.as_path()) else {
            return SizesAnswer::HandOver;
        };
        if !names.contains(name) && !folder_present {
            return refused(template_refusal(name.as_str()));
        }
    }
    // What: whether anything this host kept for the machine stands on disk.
    // Why:  a name neither defined nor on disk is refused,
    // while a folder left by an interrupted create still gets removed.
    let Some(held_on_disk) = folder_stands(folder.as_path()) else {
        return SizesAnswer::HandOver;
    };
    if !probed {
        match ask_daemon(who, &tool) {
            DaemonAnswer::Answered => {}
            DaemonAnswer::HandOver => return SizesAnswer::HandOver,
            DaemonAnswer::Failed {
                message,
            } => {
                say_info_line_for(who, "destroy", format!("destroying VM {name}"));
                return refused(message);
            }
        }
    }
    // What: the full libvirt domain name every virsh call names.
    // Why:  libvirt knows the domain as `mvm-` plus the caller's word.
    let full_name: String = format!("{VM_PREFIX}{name}");
    // What: what forcing the domain off answered.
    // Why:  a failure while libvirt still reports the domain up stops the destroy before its definition is touched.
    let stop_outcome: CallOutcome = run_virsh(who, &tool, &["destroy", full_name.as_str()]);
    // What: the failed force-stop, when it failed; nothing means it succeeded.
    // Why:  every later message quotes this step when it exists.
    if matches!(
        stop_outcome,
        CallOutcome::SessionUnavailable { .. } | CallOutcome::CannotStart
    ) {
        return SizesAnswer::HandOver;
    }
    say_info_line_for(who, "destroy", format!("destroying VM {name}"));
    let stop_failed_step: Option<FailedStep> = match stop_outcome {
        CallOutcome::Unresponsive {
            message,
        } => return refused(message),
        CallOutcome::Failed {
            command_line,
            failure,
        } => Some(FailedStep {
            command_line,
            failure,
        }),
        _other => None,
    };
    // What: whether libvirt had a definition of this machine to remove.
    // Why:  a machine never defined but left with a folder is still removed without a "nothing to remove" error.
    let mut defined: bool = stop_failed_step.is_none();
    if let Some(step) = stop_failed_step.as_ref() {
        // What: what libvirt reports for the domain's state now.
        // Why:  a domain reported as stopped lets the destroy carry on to the undefine.
        let state: String = output_or(
            run_virsh(who, &tool, &["domstate", full_name.as_str()]),
            STATE_UNKNOWN_TO_LIBVIRT,
        );
        let known: bool = state != STATE_UNKNOWN_TO_LIBVIRT;
        if known && !DOMAIN_STOPPED_STATES.contains(&state.as_str()) {
            return refused(stop_failed_message(
                disk_text.as_str(),
                folder_text.as_str(),
                name.as_str(),
                state.as_str(),
                step,
            ));
        }
        defined = known;
    }
    // What: the storage-left failure the undefine may have left, when the definition went anyway.
    // Why:  the folder is still removed first, then this failure is reported.
    let mut storage_left: Option<FailedStep> = None;
    // What: what removing the definition and its storage answered.
    // Why:  a failure is judged by the listing that follows it.
    let undefine_args: [&str; 3] = ["undefine", full_name.as_str(), "--remove-all-storage"];
    let undefine_outcome: CallOutcome = run_virsh(who, &tool, undefine_args.as_slice());
    match undefine_outcome {
        CallOutcome::SessionUnavailable {
            ..
        }
        | CallOutcome::CannotStart => {
            return SizesAnswer::HandOver;
        }
        CallOutcome::Unresponsive {
            message,
        } => return refused(message),
        CallOutcome::Success {
            ..
        } => {
            defined = true;
        }
        CallOutcome::Failed {
            command_line,
            failure,
        } => {
            // What: the failed undefine step quoted in whichever failure ends this destroy.
            // Why:  both the still-defined and unknown failures name it.
            let step: FailedStep = FailedStep {
                command_line,
                failure,
            };
            match list_vm_names(who, &tool) {
                Err(ListingFailure::HandOver) => return SizesAnswer::HandOver,
                Err(ListingFailure::Message {
                    message: listing_failure,
                }) => {
                    return refused(destruction_unknown_message(
                        disk_text.as_str(),
                        folder_text.as_str(),
                        listing_failure.as_str(),
                        name.as_str(),
                        &step,
                    ));
                }
                Ok(still_defined) => {
                    if still_defined.contains(name) {
                        return refused(undefine_failed_message(
                            disk_text.as_str(),
                            folder_text.as_str(),
                            name.as_str(),
                            &step,
                            stop_failed_step.as_ref(),
                        ));
                    }
                    if defined {
                        storage_left = Some(step);
                    }
                }
            }
        }
    }
    if !defined {
        say_info_line_for(
            who,
            "destroy",
            format!("libvirt defines no machine named {name}"),
        );
    }
    if !defined && !held_on_disk {
        return refused(no_vm_message(name.as_str(), folder_text.as_str()));
    }
    // What: how many regular files the machine's shared folder held before removal.
    // Why:  the destroy reports them before taking the folder.
    let shared_files: u64 = match count_shared_files(folder.join("shared").as_path()) {
        Ok(found) => found,
        Err(cause_text) => {
            return refused(folder_left_message(
                cause_text.as_str(),
                folder_text.as_str(),
                name.as_str(),
                storage_left.as_ref(),
            ));
        }
    };
    if shared_files > 0 {
        let word: &str = if shared_files == 1 { "file" } else { "files" };
        say_info_line_for(
            who,
            "destroy",
            format!(
                "the shared folder of {name} held {shared_files} {word}, which a destroy takes with the machine; pull a file you want to keep before destroying"
            ),
        );
    }
    if let Err(cause_text) = remove_folder_tree(folder.as_path()) {
        return refused(folder_left_message(
            cause_text.as_str(),
            folder_text.as_str(),
            name.as_str(),
            storage_left.as_ref(),
        ));
    }
    if let Err(error_text) = remove_backing_links(templates_dir.as_path(), name.as_str()) {
        return refused(error_text);
    }
    if let Some(step) = storage_left.as_ref() {
        return refused(storage_left_message(
            disk_text.as_str(),
            folder_text.as_str(),
            name.as_str(),
            step,
        ));
    }
    say_info_line_for(who, "destroy", format!("VM {name} destroyed"));
    if record_wants_removal(records_dir.as_path(), name.as_str(), LIBVIRT_PROVIDER)
        && let Err(error) = remove_record(records_dir.as_path(), name.as_str())
    {
        return refused(format!("{error}"));
    }
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: String::new(),
        status: 0,
    };
}
