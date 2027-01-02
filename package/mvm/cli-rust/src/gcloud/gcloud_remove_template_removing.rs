//! What:
//!     Removes every matched disk of a template removal:
//!     refuses a disk a machine attaches,
//!     deletes each disk,
//!     waits until its listing omits it,
//!     and prints today's line for it.
//! Why:
//!     Today's order deletes and confirms one disk before the next,
//!     and a removed disk is answered removed only after Google's listing lets it go.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/{remove-template,run-commit-machine-state}.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and standard output.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The poll wait,
/// disk listing and printed line belong to who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the span type and thread sleep of the disk-gone wait.
/// What:
///     `Duration` is a length of time and `thread::sleep` stops this thread.
///     Their sibling is today's `wait(pollMs)`.
/// Why:
///     Two gone reads an interval apart confirm a deleted disk gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await wait(pollMs);
/// ```
use std::thread;
/// Import `Duration` of `std::time`.
use std::time::Duration;

/// Import the disk delete failure sentence builder.
/// What:
///     `delete_disk_failure_of` words a failed disk delete.
///     Its sibling is today's `deleteGcloudRunCommitDisk` failure sentence.
/// Why:
///     A refused delete prints today's sentence and removes nothing more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { deleteGcloudRunCommitDisk } from './run-commit-templates.ts';
/// ```
use crate::gcloud::gcloud_destroy_text::delete_disk_failure_of;

/// Import the kept-disk wait constants and label names.
/// What:
///     `DESTROY_TIMEOUT_MS`,
/// `SETTLED_GONE_READS` and `destroy_poll_ms` bound the wait,
///     and the two run-commit labels name the disks' labels.
///     Their sibling is today's `waitUntilGcloudDiskGone` and `run-commit-disk-owner.ts`.
/// Why:
///     A removal confirms a deleted disk gone with today's wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DESTROY_TIMEOUT_MS, DESTROY_POLL_MS, SETTLED_GONE_READS } from './config.ts';
/// ```
use crate::gcloud::gcloud_destroy_waiting_and_kept_connections::{
    DESTROY_TIMEOUT_MS,
    RUN_COMMIT_RUN_LABEL,
    RUN_COMMIT_TEMPLATE_LABEL,
    SETTLED_GONE_READS,
    destroy_poll_ms,
};

/// Import the HTTPS client answer type and read context type.
/// What:
///     `GcloudAnswer` holds one call's streams and status,
///     and `GcloudReadContext` holds the shared token and deadline.
///     Their sibling is today's `GcloudAnswer` and `ReadContext`.
/// Why:
///     A delete and the wait's listings share the call's sign-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GcloudAnswer } from './runner.ts';
/// ```
use crate::gcloud::gcloud_answer::GcloudAnswer;
/// Import `GcloudReadContext` of `gcloud_https_token`.
use crate::gcloud::gcloud_https_token::GcloudReadContext;

/// Import the disk delete HTTPS call and disk listing reader.
/// What:
///     `delete_disk` deletes one disk,
///     and `read_disks` lists every disk in the selected zones.
///     Their sibling is today's `deleteGcloudRunCommitDisk` and `listGcloudDisks`.
/// Why:
///     The removal deletes each matched disk and polls its zone's listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listGcloudDisks } from './machine-presence.ts';
/// ```
use crate::gcloud::gcloud_disk_reading::read_disks;
/// Import `delete_disk` of `gcloud_https_writes`.
use crate::gcloud::gcloud_https_writes::delete_disk;

/// Import the disk and machine record types.
/// What:
///     `GcloudDisk` and `GcloudMachine` hold the listed records.
///     Their sibling is today's record types.
/// Why:
///     The removal reads each matched disk's name and zone from its record.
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

/// Import the clock that reads the current moment.
use crate::files_and_records_of_this_computer::clock_and_cache_folders::system_clock_ms;

/// Import the printer helpers.
/// What:
///     `say_info_line` writes one command-tagged info line,
///     and `refused` builds a failure answer.
///     Their sibling is today's logger line and thrown `Error`.
/// Why:
///     Every printed line and failure keeps today's exact bytes and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tagged } from '@monochromatic-dev/logger-core/ts';
/// ```
use crate::checking_and_wording_a_destroy::destroy_text::{
    refused,
    say_info_line_for,
};

/// Import the answer type.
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the refusal builders of the refusals part.
/// What:
///     `attached_refusal`,
/// `machines_from_listing` and `template_name_of` word the refusals.
///     Their sibling is today's checks in `gcloudRemoveCommitTemplate`.
/// Why:
///     A held disk is refused before any delete leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The refusal sentences of remove-template.ts.
/// ```
use crate::gcloud::gcloud_remove_template_refusals::{
    attached_refusal,
    machines_from_listing,
    template_name_of,
};

/// Tag today's logger puts on every line this command prints,
/// matching the tag of `gcloudRemoveCommitTemplate` in `package/mvm/cli/src/backend/gcloud/remove-template.ts:94`.
pub(crate) const LOGGER_TAG: &str = "gcloudRemoveCommitTemplate";

/// Build today's info line for one removed disk.
/// What:
///     `fn removed_line(disk, is_left, template_name) -> String` words a leftover disk's line apart
///     from a kept template disk's line.
///     Its sibling is today's `rl.info` template inside `gcloudRemoveCommitTemplate`.
/// Why:
///     Each removed disk prints one line naming its name,
/// zone and label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removedLine(disk, isLeft, templateName): string { return isLeft ? `removed the Google Cloud disk ${disk.name} in ${disk.zone}, which a run-commit left before saving it (mvm-run-commit=${templateName})` : `removed the Google Cloud run-commit template disk ${disk.name} in ${disk.zone} (mvm-template=${templateName})`; }
/// ```
pub(crate) fn removed_line(
    disk: &GcloudDisk,
    is_left: bool,
    template_name: &str,
) -> String {
    if is_left {
        return format!(
            "removed the Google Cloud disk {} in {}, which a run-commit left before saving it ({RUN_COMMIT_RUN_LABEL}={template_name})",
            disk.name, disk.zone
        );
    }
    return format!(
        "removed the Google Cloud run-commit template disk {} in {} ({RUN_COMMIT_TEMPLATE_LABEL}={template_name})",
        disk.name, disk.zone
    );
}

/// Wait until two reads in a row find one disk gone.
/// What:
///     `fn wait_until_disk_gone(disk_name, project, zone, base) -> Result<(), String>` polls the zone's disks listing
///     an interval apart until two reads omit the disk or today's five-minute bound passes.
///     Its sibling is today's `waitUntilGcloudDiskGone`.
/// Why:
///     A removed disk is answered removed only after Google's listing lets it go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function waitUntilGcloudDiskGone({ diskName, project, zone, zones }): Promise<void> { ... }
/// ```
pub(crate) fn wait_until_disk_gone(
    who: &WhoAsked,
    disk_name: &str,
    project: &str,
    zone: &str,
    base: &GcloudReadContext,
) -> Result<(), String> {
    let deadline: i64 = system_clock_ms() + i64::try_from(DESTROY_TIMEOUT_MS).unwrap_or(i64::MAX);
    let poll_ms: u64 = destroy_poll_ms(who);
    let mut gone_reads: u32 = 0;
    let zones: [String; 1] = [zone.to_owned()];
    while system_clock_ms() < deadline {
        let disks: Vec<GcloudDisk> = read_disks(who, project, zones.as_slice(), base)?;
        if disks.iter().any(|disk| return disk.name == disk_name) {
            gone_reads = 0;
        } else {
            gone_reads += 1;
            if gone_reads >= SETTLED_GONE_READS {
                return Ok(());
            }
        }
        thread::sleep(Duration::from_millis(poll_ms));
    }
    return Err(format!(
        "the disk {disk_name} in {zone} was still listed after {DESTROY_TIMEOUT_MS}ms"
    ));
}

/// Delete every matched disk,
/// confirm each gone and print its line.
/// What:
///     `fn remove_matched_disks` refuses a disk a machine attaches,
///     deletes each matched disk one at a time,
///     waits until the zone's listing omits it,
///     and prints today's line for it.
///     Its sibling is today's loop over `disks` in `gcloudRemoveCommitTemplate`.
/// Why:
///     Today's order deletes and confirms one disk before the next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function removeMatchedDisks(disks, name, project, zones, base): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn remove_matched_disks(
    who: &WhoAsked,
    disks: Vec<(&GcloudDisk, bool)>,
    name: &str,
    project: &str,
    machines_listed: Result<MachinesRead, String>,
    base: &GcloudReadContext,
    warnings: &mut Vec<String>,
) -> SizesAnswer {
    let Some((first, _is_left)) = disks.first() else {
        return refused(format!(
            "no kept run-commit template named {name} exists in Google Cloud; nothing was removed"
        ));
    };
    let template_name: String = template_name_of(first, name);
    let machines: Vec<GcloudMachine> = match machines_from_listing(who, machines_listed, warnings) {
        Ok(found) => found,
        Err(answer) => return answer,
    };
    let mut disk_names: Vec<String> = Vec::with_capacity(disks.len());
    for (disk, _) in disks.iter() {
        disk_names.push(disk.name.clone());
    }
    if let Some(message) = attached_refusal(
        machines.as_slice(),
        disk_names.as_slice(),
        template_name.as_str(),
    ) {
        return refused(message);
    }
    for (disk, is_left) in disks {
        let answer: GcloudAnswer =
            delete_disk(who, base, project, disk.zone.as_str(), disk.name.as_str());
        if answer.timed_out || answer.status != Some(0) {
            return refused(delete_disk_failure_of(
                &answer,
                project,
                disk.name.as_str(),
                disk.zone.as_str(),
            ));
        }
        if let Err(message) =
            wait_until_disk_gone(who, disk.name.as_str(), project, disk.zone.as_str(), base)
        {
            return refused(message);
        }
        say_info_line_for(
            who,
            LOGGER_TAG,
            removed_line(disk, is_left, template_name.as_str()),
        );
    }
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: warnings.concat(),
        status: 0,
    };
}
