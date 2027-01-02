//! What:
//!     Builds today's refusals of a template removal:
//!     no disk of the name,
//!     a machine or an unlabelled disk standing instead,
//!     and a disk a machine still attaches.
//! Why:
//!     Each case prints a different sentence naming what stands under the name,
//!     and a held disk is never deleted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/remove-template.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     A warning about an incomplete listing uses the caller's logger settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the thread handle type of the machines listing.
/// What:
///     `JoinHandle` is the handle of a spawned thread;
///     `join` waits for its answer.
///     Its sibling is today's promise of the machines listing.
/// Why:
///     The machines listing was asked beside the disks listing and is read here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a promise holding the machines listing's answer.
/// ```
use std::thread::JoinHandle;

/// Import the machine-name prefix.
/// What:
///     `VM_PREFIX` is the text `mvm-`.
///     Its sibling is today's `VM_PREFIX`.
/// Why:
///     The refusal names a machine or disk standing under the typed name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VM_PREFIX } from '../../config.ts';
/// ```
use crate::reading_words_and_printing::machine_listing_record::VM_PREFIX;

/// Import the shared destroy answer pieces.
/// What:
///     `require_whole` requires a whole machines listing,
///     and `refused_with_warnings` prints warning lines before one refusal.
///     Their sibling is today's listing checks.
/// Why:
///     Listings fail in today's words whichever check reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { requireWholeGcloudListing } from './machine-presence.ts';
/// ```
use crate::gcloud::gcloud_destroy_answer::{
    refused_with_warnings,
    require_whole,
};

/// Import the kept-disk label name.
/// What:
///     `RUN_COMMIT_TEMPLATE_LABEL` names the template label.
///     Its sibling is today's `run-commit-disk-owner.ts`.
/// Why:
///     The unlabelled-disk sentence names the label a template disk carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RUN_COMMIT_TEMPLATE_LABEL } from './run-commit-disk-owner.ts';
/// ```
use crate::gcloud::gcloud_destroy_waiting_and_kept_connections::{
    RUN_COMMIT_RUN_LABEL,
    RUN_COMMIT_TEMPLATE_LABEL,
};

/// Import the disk and machine record types and the machines listing wrapper.
/// What:
///     `GcloudDisk` and `GcloudMachine` hold the listed records,
///     and `MachinesRead` wraps one machines listing with its problems.
///     Their sibling is today's record types.
/// Why:
///     The refusals read names,
/// zones and attached disks from these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GcloudDisk, GcloudMachine } from './types.ts';
/// ```
use crate::gcloud::gcloud_disk_reading::GcloudDisk;
/// Import `GcloudMachine` and `MachinesRead` of `gcloud_list_reading`.
use crate::gcloud::gcloud_list_reading::{
    GcloudMachine,
    MachinesRead,
};

/// Import the answer type and refusal builder.
/// What:
///     `SizesAnswer` is the command's answer or a hand-over,
///     and `refused` builds a failure answer.
///     Their sibling is today's thrown `Error`.
/// Why:
///     Every refusal keeps today's exact bytes and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tagged } from '@monochromatic-dev/logger-core/ts';
/// ```
use crate::checking_and_wording_a_destroy::destroy_text::refused;
/// Import `SizesAnswer` of `gcloud_sizes_settings`.
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the name-membership check of the finding part.
/// What:
///     `includes` compares a text with each entry of a name list.
///     Its sibling is today's `Array.prototype.includes`.
/// Why:
///     The attached-disk check tests disk names this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const includes = (names: readonly string[], value: string) => names.includes(value);
/// ```
use crate::gcloud::gcloud_remove_template_finding::includes;

/// Read the template label value a disk is known by.
/// What:
///     `fn template_name_of(disk, name) -> String` answers the template label,
///     else the run label,
///     else the caller's name.
///     Its sibling is today's `firstDisk.labels[...] ?? ... ?? name`.
/// Why:
///     The refusal and removal lines name the template by its first disk's labels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function templateNameOf(disk, name): string { return disk.labels['mvm-template'] ?? disk.labels['mvm-run-commit'] ?? name; }
/// ```
pub(crate) fn template_name_of(
    disk: &GcloudDisk,
    name: &str,
) -> String {
    if let Some(template_label) = disk.labels.get(RUN_COMMIT_TEMPLATE_LABEL) {
        return template_label.clone();
    }
    if let Some(run_label) = disk.labels.get(RUN_COMMIT_RUN_LABEL) {
        return run_label.clone();
    }
    return name.to_owned();
}

/// Drop the mvm prefix from a full resource name when it carries one.
/// What:
///     `fn unprefixed_name(full_name) -> String` answers the text after `mvm-`,
///     or the whole name when it does not start with that prefix.
///     Its sibling is today's `unprefixedMachineName`.
/// Why:
///     The refusal names the destroy command with the unprefixed machine name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unprefixedMachineName(fullName: string): string { return fullName.startsWith(VM_PREFIX) ? fullName.slice(VM_PREFIX.length) : fullName; }
/// ```
pub(crate) fn unprefixed_name(full_name: &str) -> String {
    return match full_name.strip_prefix(VM_PREFIX) {
        Some(stripped) => stripped.to_owned(),
        None => full_name.to_owned(),
    };
}

/// Answer the machines of one finished listing only when every record was read.
/// What:
///     `fn machines_from_listing(listed, warnings) -> Result<Vec<GcloudMachine>, SizesAnswer>`
///     takes the listing result and requires a whole listing,
///     answering today's refusal answer on failure.
///     Its sibling is today's `listGcloudMachines`.
/// Why:
///     Both the missing-disk and attached-disk checks need every machine row or today's refusal,
///     while the request was made beside the disks request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machinesFromListing(listed, warnings): GcloudMachine[] { if ('error' in listed) throw listed.error; return requireWholeGcloudListing(listed.machines); }
/// ```
pub(crate) fn machines_from_listing(
    who: &WhoAsked,
    listed: Result<MachinesRead, String>,
    warnings: &mut Vec<String>,
) -> Result<Vec<GcloudMachine>, SizesAnswer> {
    let read: MachinesRead = match listed {
        Ok(found) => found,
        Err(message) => return Err(refused(message)),
    };
    return match require_whole(who, &read, warnings) {
        Ok(machines) => Ok(machines),
        Err(message) => Err(refused_with_warnings(warnings.as_slice(), message)),
    };
}

/// Refuse one disk that a machine still attaches.
/// What:
///     `fn attached_refusal(machines, disk_names, template_name) -> Option<String>` answers today's sentence
///     for the first machine attaching any of the disk names.
///     Its sibling is today's loop over `listGcloudMachines` in `gcloudRemoveCommitTemplate`.
/// Why:
///     A template disk a living machine still holds is never deleted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function attachedRefusal(machines, diskNames, templateName): string | undefined { for (const machine of machines) { const attached = machine.attachedDiskNames.filter((name) => diskNames.has(name)); if (attached.length > 0) return `the run-commit template ${templateName} is still used by Google Cloud machine ${machine.fullName}: disk ${attached.join(', ')} is attached to it, so nothing was removed; end that machine with \`mvm --backend gcloud destroy ${unprefixedMachineName(machine.fullName)}\` first`; } return undefined; }
/// ```
pub(crate) fn attached_refusal(
    machines: &[GcloudMachine],
    disk_names: &[String],
    template_name: &str,
) -> Option<String> {
    for machine in machines {
        let mut attached: Vec<String> = Vec::new();
        for disk_name in machine.attached_disk_names.iter() {
            if includes(disk_names, disk_name.as_str()) {
                attached.push(disk_name.clone());
            }
        }
        if attached.is_empty() {
            continue;
        }
        return Some(format!(
            "the run-commit template {template_name} is still used by Google Cloud machine {}: disk {} is attached to it, so nothing was removed; end that machine with `mvm --backend gcloud destroy {}` first",
            machine.full_name,
            attached.join(", "),
            unprefixed_name(machine.full_name.as_str())
        ));
    }
    return None;
}

/// Build today's refusal when no disk of the name exists.
/// What:
///     `fn nothing_to_remove_answer` checks the machines listing and a second disks listing
///     to name today's machine or unlabelled-disk sentence,
///     and answers the plain missing-template sentence otherwise.
///     Its sibling is today's `if (disks.length === 0)` branch of `gcloudRemoveCommitTemplate`.
/// Why:
///     Each missing case prints a different sentence naming what stands under the name instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function nothingToRemoveAnswer({ name, project, zones, warnings }): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn nothing_to_remove_answer(
    who: &WhoAsked,
    name: &str,
    all_disks: &[GcloudDisk],
    machines_listed: Result<MachinesRead, String>,
    warnings: &mut Vec<String>,
) -> SizesAnswer {
    let machines: Vec<GcloudMachine> = match machines_from_listing(who, machines_listed, warnings) {
        Ok(found) => found,
        Err(answer) => return answer,
    };
    let prefixed: String = format!("{VM_PREFIX}{name}");
    if let Some(machine) = machines.iter().find(|machine| {
        return machine.full_name == prefixed || machine.full_name == name;
    }) {
        return refused(format!(
            "no kept run-commit template named {name} exists in Google Cloud: a machine named {} stands instead, not a run-commit template, so nothing was removed; end that machine with `mvm --backend gcloud destroy {}`",
            machine.full_name,
            unprefixed_name(machine.full_name.as_str())
        ));
    }
    if let Some(plain_disk) = all_disks.iter().find(|disk| {
        return disk.name == prefixed || disk.name == name;
    }) {
        return refused(format!(
            "no kept run-commit template named {name} exists in Google Cloud: a disk named {} in {} is not labelled both mvm=true and {RUN_COMMIT_TEMPLATE_LABEL}={name}, so it is not a run-commit template mvm made; nothing was removed",
            plain_disk.name, plain_disk.zone
        ));
    }
    return refused(format!(
        "no kept run-commit template named {name} exists in Google Cloud; nothing was removed"
    ));
}

/// Join the machines listing thread to its listing result.
/// What:
///     `fn machines_joined(handle) -> Result<MachinesRead, String>` waits for the thread
///     and answers its listing,
/// or a refusal sentence when the thread ended without one.
///     Its sibling is today's awaited machines listing.
/// Why:
///     The listing was asked beside the disks listing and is read only where today's checks read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listed = await machinesPromise;
/// ```
pub(crate) fn machines_joined(
    handle: JoinHandle<Result<MachinesRead, String>>
) -> Result<MachinesRead, String> {
    return handle.join().unwrap_or_else(|_| {
        return Err(String::from(
            "the machines listing thread ended without an answer",
        ));
    });
}
