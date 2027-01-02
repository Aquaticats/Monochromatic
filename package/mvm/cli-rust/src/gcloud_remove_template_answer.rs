//! What:
//!     Answers `mvm --backend gcloud remove-template <name>` over Compute Engine's HTTPS API
//!     from the disk and machine listings,
//!     the local run-commit lock and one disk delete per matching disk,
//!     printing today's lines without starting Node or gcloud.
//! Why:
//!     Today's program removes a labelled template disk or a disk a run left,
//!     refuses a disk a machine holds,
//!     and hands every other case over before anything changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/{remove-template,run-commit-templates,run-commit-machine-state}.ts
//! ```

/// Import clap's parsed option values of the `remove-template` command.
use clap::ArgMatches;

/// Import the environment reader for the zone list variable.
/// What:
///     `std::env::var` reads one variable's text value.
///     Its sibling `var_os` reads a value that need not be UTF-8 text.
/// Why:
///     The ordered zones come from `MVM_GCLOUD_ZONES`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.
/// ```
use std::env;

/// Import the span type the waits between listing reads sleep for.
/// What:
///     `Duration` is a length of time.
///     Its sibling `Instant` is a moment on the clock.
/// Why:
///     Today's disk-gone wait pauses an interval between two listing reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await wait(pollMs);
/// ```
use std::time::Duration;

/// Import the thread sleep the disk-gone wait pauses with.
use std::thread;

/// Import the borrowed path type of the lock folder.
/// What:
///     `Path` borrows a filesystem path.
///     Its sibling `PathBuf` owns one.
/// Why:
///     The lock helpers take the home folder by reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::Path;

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's kept-disk lifetime variable is read after JavaScript trimmed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(process.env.MVM_GCLOUD_KEPT_DISK_LIFETIME_MS.trim());
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the logger switch,
/// host and verbose flag checks.
use crate::beam_list_command::{
    names_host,
    names_verbose,
};

/// Import the machine-name prefix and the shared destroy answer pieces.
/// What:
///     `VM_PREFIX` is the text `mvm-`,
///     `is_kept_template` filters template disks,
///     `require_whole` requires a whole machines listing,
///     and `refused_with_warnings` prints warning lines before one refusal.
///     Their sibling is today's `VM_PREFIX` and listing checks.
/// Why:
///     Template candidates strip mvm's prefix and listings fail in today's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VM_PREFIX } from '../../config.ts';
/// ```
use crate::beam_list_reading::VM_PREFIX;

/// Import the shared destroy answer pieces.
use crate::gcloud_destroy_answer::{
    is_kept_template,
    refused_with_warnings,
    require_whole,
};

/// Import the gcloud configuration readers.
/// What:
///     `gcloud_command_is_stand_in`,
///     `gcloud_project_override`,
///     `looks_like_project_id`,
///     `project_id` and `read_gcloud_core_configuration` read the project and auth setting.
///     Their sibling is today's `resolveGcloudProject`.
/// Why:
///     A stand-in command,
/// auth setting or unreadable project belongs to today's program and is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveGcloudProject } from './backend/gcloud/runner.ts';
/// ```
use crate::gcloud_configuration::{
    gcloud_command_is_stand_in,
    gcloud_project_override,
    looks_like_project_id,
    project_id,
    read_gcloud_core_configuration,
};

/// Import the disk record type and reader.
use crate::gcloud_disk_reading::{
    GcloudDisk,
    read_disks,
};

/// Import the disk delete failure sentence builder.
use crate::gcloud_destroy_text::delete_disk_failure_of;

/// Import the kept-disk wait constants and label names.
/// What:
///     `DESTROY_TIMEOUT_MS`,
/// `SETTLED_GONE_READS` and `destroy_poll_ms` are today's disk-gone wait bounds,
///     and `RUN_COMMIT_RUN_LABEL` and `RUN_COMMIT_TEMPLATE_LABEL` name the two disk labels.
///     Their sibling is today's `waitUntilGcloudDiskGone` and `run-commit-disk-owner.ts`.
/// Why:
///     A template removal confirms a deleted disk gone with today's wait and reads its labels by today's names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DESTROY_TIMEOUT_MS, DESTROY_POLL_MS, SETTLED_GONE_READS } from './config.ts';
/// ```
use crate::gcloud_destroy_waiting_and_kept_connections::{
    DESTROY_TIMEOUT_MS,
    RUN_COMMIT_RUN_LABEL,
    RUN_COMMIT_TEMPLATE_LABEL,
    SETTLED_GONE_READS,
    destroy_poll_ms,
};

/// Import the HTTPS client answer type.
use crate::gcloud_https_client::GcloudAnswer;

/// Import the read context type.
use crate::gcloud_https_token::GcloudReadContext;

/// Import the disk delete HTTPS call.
use crate::gcloud_https_writes::delete_disk;

/// Import the listing readers and zone reader.
/// What:
///     `listing_context` builds the read context,
///     `read_instances` lists machines,
///     and `read_zones` lists Google Cloud's zones.
///     Their sibling is today's `listGcloudMachines` and `listGcloudZones`.
/// Why:
///     Every read of the removal goes through these same HTTPS helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listGcloudMachines } from './backend/gcloud/machine-presence.ts';
/// ```
use crate::gcloud_list_requests::{
    listing_context,
    read_instances,
    read_zones,
};

/// Import the machine record type and listing wrapper.
use crate::gcloud_list_reading::{
    GcloudMachine,
    MachinesRead,
};

/// Import the zone entries parser and the zone selector.
/// What:
///     `parse_zone_list` parses the environment's zone entries and `selected_zones` orders and expands them.
///     Their sibling is today's `resolveGcloudZones`.
/// Why:
///     The removal searches the same ordered zones today's program selects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveGcloudZones } from './backend/gcloud/zones.ts';
/// ```
use crate::gcloud_sizes_folders::{
    parse_zone_list,
    system_clock_ms,
};

/// Import the ordered zone selector.
use crate::gcloud_zone_selection::selected_zones;

/// Import the zone environment variable name and the answer type.
use crate::gcloud_sizes_settings::{
    GCLOUD_ZONES_ENV,
    SizesAnswer,
};

/// Import the zone-name test.
use crate::kept_zones_file::is_zone_name;

/// Import the printer helpers and refusal builder.
/// What:
///     `say_info_line` writes one command-tagged info line and `refused` builds a failure answer.
///     Their sibling is the gcloud destroy failure sentence builder.
/// Why:
///     Every printed line and failure keeps today's exact bytes and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tagged } from '@monochromatic-dev/logger-core/ts';
/// ```
use crate::destroy_text::{
    refused,
    say_info_line,
};

/// Import the name check,
/// HOME reader and logger switch check.
/// What:
///     `gcloud_name_error` words today's refusal of an invalid name,
///     `home_folder` reads HOME,
///     and `logging_differs_from_plain` spots another logger level or destination.
///     Their sibling is today's `validateGcloudName` and logger console sink.
/// Why:
///     An invalid name or unusual logger is refused or handed over before any request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { validateGcloudName } from './backend/machine-name-rules.ts';
/// ```
use crate::destroy_checks::{
    gcloud_name_error,
    home_folder,
    logging_differs_from_plain,
};

/// Import the local run-commit lock helpers.
/// What:
///     `acquire`,
/// `release` and `lock_is_held` hold and read the run name's lock link.
///     Their sibling is today's `acquireRunCommitLock` and `isRunCommitLockHeld`.
/// Why:
///     A live local run's leftover disk is refused and an unlocked leftover disk is removed under the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { acquireRunCommitLock, isRunCommitLockHeld } from '../run-commit/run-commit-lock.ts';
/// ```
use crate::run_commit_lock::{
    AcquireLock,
    acquire,
    lock_is_held,
    release,
};

/// Milliseconds in one day,
/// copied from `MS_PER_DAY` in `package/mvm/cli/src/backend/gcloud/run-commit-kept-disk-expiry.ts:51`.
const MS_PER_DAY: f64 = 86_400_000.0;

/// Environment variable overriding the kept disk's day lifetime,
/// copied from `RUN_COMMIT_KEPT_DISK_LIFETIME_ENV` in
/// `package/mvm/cli/src/backend/gcloud/run-commit-kept-disk-expiry.ts:67`.
const KEPT_DISK_LIFETIME_ENV: &str = "MVM_GCLOUD_KEPT_DISK_LIFETIME_MS";

/// Tag today's logger puts on every line this command prints,
/// matching the tag of `gcloudRemoveCommitTemplate` in
/// `package/mvm/cli/src/backend/gcloud/remove-template.ts:94`.
const LOGGER_TAG: &str = "gcloudRemoveCommitTemplate";

/// Build the candidate template label values today's command accepts.
/// What:
///     `fn candidates_of(name) -> Vec<String>` answers the typed name,
///     followed by the name without mvm's prefix when it begins with that prefix.
///     Its sibling is today's `candidateTemplateNames`.
/// Why:
///     A caller may type either `wt-a` or `mvm-wt-a`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function candidateTemplateNames(name: string): string[] { if (!name.startsWith(VM_PREFIX)) return [name]; return [name, name.slice(VM_PREFIX.length)]; }
/// ```
fn candidates_of(name: &str) -> Vec<String> {
    let mut candidates: Vec<String> = vec![name.to_owned()];
    if let Some(stripped) = name.strip_prefix(VM_PREFIX) {
        candidates.push(stripped.to_owned());
    }
    return candidates;
}

/// Say whether one list of names holds a text.
/// What:
///     `fn includes(names: &[String], value: &str) -> bool` compares `value` with each entry.
///     Its sibling is today's `Array.prototype.includes`.
/// Why:
///     Today's filters and except lists test membership this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const includes = (names: readonly string[], value: string) => names.includes(value);
/// ```
fn includes(
    names: &[String],
    value: &str,
) -> bool {
    return names.iter().any(|entry| return entry == value);
}

/// Read the kept template disk's lifetime in milliseconds.
/// What:
///     `fn kept_disk_lifetime_ms() -> f64` reads `MVM_GCLOUD_KEPT_DISK_LIFETIME_MS`,
///     JavaScript-trimmed and parsed as a number,
///     and answers it when finite and positive,
///     else one day.
///     Its sibling is today's `keptDiskLifetimeMs`.
/// Why:
///     A kept template disk older than this is swept by today's background worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keptDiskLifetimeMs(): number { const raw = (process.env.MVM_GCLOUD_KEPT_DISK_LIFETIME_MS ?? '').trim(); const parsed = Number(raw); if (raw !== '' && Number.isFinite(parsed) && parsed > 0) return parsed; return MS_PER_DAY; }
/// ```
fn kept_disk_lifetime_ms() -> f64 {
    let raw: String = env::var(KEPT_DISK_LIFETIME_ENV).unwrap_or_default();
    let trimmed: &str = trim_javascript(raw.as_str());
    if trimmed.is_empty() {
        return MS_PER_DAY;
    }
    let Ok(parsed) = trimmed.parse::<f64>() else {
        return MS_PER_DAY;
    };
    if parsed.is_finite() && parsed > 0.0 {
        return parsed;
    }
    return MS_PER_DAY;
}

/// Say whether one template disk would be swept by today's background worker.
/// What:
///     `fn is_expired_unused_template_disk(disk, now_ms, home) -> bool` requires mvm's ownership label,
///     a readable creation time at least one lifetime ago,
///     no machine using the disk,
///     and no live local lock on its template name.
///     Its sibling is today's `isExpiredUnusedKeptRunCommitDisk`.
/// Why:
///     Today's remove-template starts a detached background sweep for such a disk,
/// which this program hands over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function isExpiredUnusedKeptTemplateDisk(disk, nowMs): Promise<boolean> { ... }
/// ```
fn is_expired_unused_template_disk(
    disk: &GcloudDisk,
    now_ms: i64,
    home: &Path,
) -> bool {
    if !disk.used_by.is_empty() {
        return false;
    }
    let Some(created_at) = disk.created_at_ms else {
        return false;
    };
    if ((now_ms - created_at) as f64) < kept_disk_lifetime_ms() {
        return false;
    }
    let template_name: &str = disk
        .labels
        .get(RUN_COMMIT_TEMPLATE_LABEL)
        .map(String::as_str)
        .unwrap_or("");
    return !lock_is_held(home, template_name);
}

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
fn removed_line(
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
fn template_name_of(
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
fn unprefixed_name(full_name: &str) -> String {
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
fn machines_from_listing(
    listed: Result<MachinesRead, String>,
    warnings: &mut Vec<String>,
) -> Result<Vec<GcloudMachine>, SizesAnswer> {
    let read: MachinesRead = match listed {
        Ok(found) => found,
        Err(message) => return Err(refused(message)),
    };
    return match require_whole(&read, warnings) {
        Ok(machines) => Ok(machines),
        Err(message) => Err(refused_with_warnings(warnings.as_slice(), message)),
    };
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
fn wait_until_disk_gone(
    disk_name: &str,
    project: &str,
    zone: &str,
    base: &GcloudReadContext,
) -> Result<(), String> {
    let deadline: i64 = system_clock_ms() + i64::try_from(DESTROY_TIMEOUT_MS).unwrap_or(i64::MAX);
    let poll_ms: u64 = destroy_poll_ms();
    let mut gone_reads: u32 = 0;
    let zones: [String; 1] = [zone.to_owned()];
    while system_clock_ms() < deadline {
        let disks: Vec<GcloudDisk> = read_disks(project, zones.as_slice(), base)?;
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
fn attached_refusal(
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
fn nothing_to_remove_answer(
    name: &str,
    all_disks: &[GcloudDisk],
    machines_listed: Result<MachinesRead, String>,
    warnings: &mut Vec<String>,
) -> SizesAnswer {
    let machines: Vec<GcloudMachine> = match machines_from_listing(machines_listed, warnings) {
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
fn remove_matched_disks(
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
    let machines: Vec<GcloudMachine> = match machines_from_listing(machines_listed, warnings) {
        Ok(found) => found,
        Err(answer) => return answer,
    };
    let mut disk_names: Vec<String> = Vec::with_capacity(disks.len());
    for (disk, _is_left) in disks.iter() {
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
            delete_disk(base, project, disk.zone.as_str(), disk.name.as_str());
        if answer.timed_out || answer.status != Some(0) {
            return refused(delete_disk_failure_of(
                &answer,
                project,
                disk.name.as_str(),
                disk.zone.as_str(),
            ));
        }
        if let Err(message) =
            wait_until_disk_gone(disk.name.as_str(), project, disk.zone.as_str(), base)
        {
            return refused(message);
        }
        say_info_line(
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

/// Answer a `remove-template` call on the Google Cloud backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer(matches, raw_words) -> SizesAnswer` refuses an invalid name,
///     hands over every unusual form before any changing request,
///     lists the template and leftover disks,
///     hands over when today's background expiry sweep would start,
///     holds the run-commit lock of a leftover disk's run,
///     refuses a disk a machine holds,
///     deletes and confirms every matched disk,
///     and prints today's lines.
///     Its sibling is today's `gcloudRemoveCommitTemplate`.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerGcloudRemoveTemplate(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
) -> SizesAnswer {
    let Some(name) = matches.get_one::<String>("name") else {
        return SizesAnswer::HandOver;
    };
    if names_verbose(raw_words) || names_host(raw_words) || logging_differs_from_plain() {
        return SizesAnswer::HandOver;
    }
    if let Some(message) = gcloud_name_error(name.as_str()) {
        return refused(message);
    }
    if gcloud_command_is_stand_in() {
        return SizesAnswer::HandOver;
    }
    let Some(configuration) = read_gcloud_core_configuration() else {
        return SizesAnswer::HandOver;
    };
    if !configuration.auth_setting.is_empty() {
        return SizesAnswer::HandOver;
    }
    let override_text: String = gcloud_project_override();
    let project: String = if !override_text.is_empty() {
        if !looks_like_project_id(override_text.as_str()) {
            return SizesAnswer::HandOver;
        }
        override_text
    } else {
        let Some(configured) = project_id() else {
            return SizesAnswer::HandOver;
        };
        configured
    };
    let Some(base): Option<GcloudReadContext> = listing_context() else {
        return SizesAnswer::HandOver;
    };
    let Some(home) = home_folder() else {
        return SizesAnswer::HandOver;
    };
    let entries: Vec<String> =
        parse_zone_list(env::var(GCLOUD_ZONES_ENV).unwrap_or_default().as_str());
    let needs_zone_list: bool = entries.is_empty()
        || entries.iter().any(|entry| {
            return !is_zone_name(entry.as_str());
        });
    let known_zones = if needs_zone_list {
        match read_zones(project.as_str(), &base) {
            Ok(zones) => zones,
            Err(message) => return refused(message),
        }
    } else {
        Vec::new()
    };
    let zones: Vec<String> = match selected_zones(entries.as_slice(), known_zones.as_slice()) {
        Ok(zones) => zones,
        Err(message) => return refused(message),
    };
    let candidates: Vec<String> = candidates_of(name.as_str());
    let machines_handle: thread::JoinHandle<Result<MachinesRead, String>> = {
        // What: the project, zones and read context the machines thread owns.
        // Why:  `thread::spawn` requires owned `'static` data only,
        // so the machines listing runs beside the disks listing on its own thread.
        let project_for_machines: String = project.clone();
        let zones_for_machines: Vec<String> = zones.clone();
        let base_for_machines: GcloudReadContext = base.clone();
        thread::spawn(move || {
            return read_instances(
                project_for_machines.as_str(),
                zones_for_machines.as_slice(),
                &base_for_machines,
            );
        })
    };
    let all_disks: Vec<GcloudDisk> = match read_disks(project.as_str(), zones.as_slice(), &base) {
        Ok(found) => found,
        Err(message) => return refused(message),
    };
    let now_ms: i64 = system_clock_ms();
    for disk in all_disks
        .iter()
        .filter(|disk| return is_kept_template(disk))
    {
        let template_name: &str = disk
            .labels
            .get(RUN_COMMIT_TEMPLATE_LABEL)
            .map(String::as_str)
            .unwrap_or("");
        if includes(candidates.as_slice(), template_name) {
            continue;
        }
        if is_expired_unused_template_disk(disk, now_ms, home.as_path()) {
            return SizesAnswer::HandOver;
        }
    }
    let mut template_disks: Vec<(&GcloudDisk, bool)> = Vec::new();
    let mut left_disks: Vec<(&GcloudDisk, bool)> = Vec::new();
    for disk in all_disks.iter() {
        let template_label: &str = disk
            .labels
            .get(RUN_COMMIT_TEMPLATE_LABEL)
            .map(String::as_str)
            .unwrap_or("");
        if is_kept_template(disk) && includes(candidates.as_slice(), template_label) {
            template_disks.push((disk, false));
            continue;
        }
        if disk.labels.get("mvm").map(String::as_str) != Some("true") {
            continue;
        }
        if !template_label.is_empty() {
            continue;
        }
        let run_label: &str = disk
            .labels
            .get(RUN_COMMIT_RUN_LABEL)
            .map(String::as_str)
            .unwrap_or("");
        if includes(candidates.as_slice(), run_label) {
            left_disks.push((disk, true));
        }
    }
    let mut disks: Vec<(&GcloudDisk, bool)> = Vec::new();
    for disk in template_disks {
        disks.push(disk);
    }
    for disk in left_disks {
        disks.push(disk);
    }
    let mut warnings: Vec<String> = Vec::new();
    if disks.is_empty() {
        // What: the finished machines listing.
        // Why:  the missing-disk checks read it here, as today's program reads its listing here.
        let machines_listed: Result<MachinesRead, String> =
            machines_handle.join().unwrap_or_else(|_| {
                return Err(String::from(
                    "the machines listing thread ended without an answer",
                ));
            });
        return nothing_to_remove_answer(
            name.as_str(),
            all_disks.as_slice(),
            machines_listed,
            &mut warnings,
        );
    }
    let mut lock = None;
    if let Some(first_left) = disks.iter().find(|(_disk, is_left)| return *is_left) {
        let lock_name: String = first_left
            .0
            .labels
            .get(RUN_COMMIT_RUN_LABEL)
            .cloned()
            .unwrap_or_else(|| return name.clone());
        match acquire(home.as_path(), lock_name.as_str()) {
            AcquireLock::Held {
                lock: held,
            } => {
                lock = Some(held);
            }
            AcquireLock::Busy => {
                return refused(format!(
                    "mvm run-commit: machine {lock_name} is already running another command in this account; wait for that command to finish, or run this command with another `--name` (or another worktree); a caller that was killed leaves no lock that blocks the next call"
                ));
            }
            AcquireLock::Uncertain => return SizesAnswer::HandOver,
        }
    }
    // What: the finished machines listing.
    // Why:  the attached-disk check reads it here, after the lock, as today's program reads it there.
    let machines_listed: Result<MachinesRead, String> =
        machines_handle.join().unwrap_or_else(|_| {
            return Err(String::from(
                "the machines listing thread ended without an answer",
            ));
        });
    let result: SizesAnswer = remove_matched_disks(
        disks,
        name.as_str(),
        project.as_str(),
        machines_listed,
        &base,
        &mut warnings,
    );
    if let Some(held) = lock.as_ref() {
        release(held);
    }
    return result;
}
