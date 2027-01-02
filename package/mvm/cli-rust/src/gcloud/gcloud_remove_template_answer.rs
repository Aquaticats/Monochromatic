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

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// home folder and streams.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The zone list,
/// project,
/// home and printed lines come from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the thread sleep the disk-gone wait pauses with.
use std::thread;

/// Import the logger switch,
/// host and verbose flag checks.
use crate::reading_words_and_printing::command_argument_flags::{
    names_host,
    names_verbose,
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
use crate::gcloud::gcloud_configuration::{
    gcloud_command_is_stand_in,
    gcloud_project_override,
    looks_like_project_id,
    project_id,
    read_gcloud_core_configuration,
};

/// Import the disk record type and reader.
use crate::gcloud::gcloud_disk_reading::{
    GcloudDisk,
    read_disks,
};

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
use crate::gcloud::gcloud_destroy_waiting_and_kept_connections::{
    RUN_COMMIT_RUN_LABEL,
    RUN_COMMIT_TEMPLATE_LABEL,
};

/// Import the read context type.
use crate::gcloud::gcloud_https_token::GcloudReadContext;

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
use crate::gcloud::gcloud_list_requests::{
    listing_context,
    read_instances,
    read_zones,
};

/// Import `MachinesRead` of `gcloud_list_reading`.
use crate::gcloud::gcloud_list_reading::MachinesRead;

/// Import the kept-template check.
use crate::gcloud::gcloud_destroy_answer::is_kept_template;

/// Import the finding of the disks that belong to the name.
/// What:
///     `candidates_of` builds the label values a caller may mean,
///     `matched_disks` finds the template and leftover disks in one listing,
///     and `is_expired_unused_template_disk` spots a disk today's background sweep would end.
///     Their sibling is today's filters in `gcloudRemoveCommitTemplate`.
/// Why:
///     One listing read whole cannot split a disk a saving run labels between two listings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listGcloudDisks } from './machine-presence.ts';
/// ```
use crate::gcloud::gcloud_remove_template_finding::{
    candidates_of,
    includes,
    is_expired_unused_template_disk,
    matched_disks,
};

/// Import the refusals of the removal.
/// What:
///     `nothing_to_remove_answer` words the missing cases,
///     and `machines_joined` reads the machines listing asked beside the disks.
///     Their sibling is today's `if (disks.length === 0)` branch.
/// Why:
///     Each missing case prints today's sentence naming what stands instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The refusal sentences of remove-template.ts.
/// ```
use crate::gcloud::gcloud_remove_template_refusals::{
    machines_joined,
    nothing_to_remove_answer,
};

/// Import the removal of the matched disks.
/// What:
///     `remove_matched_disks` refuses a held disk,
/// deletes each matched disk,
///     waits until its listing omits it and prints today's line.
///     Its sibling is today's loop over `disks` in `gcloudRemoveCommitTemplate`.
/// Why:
///     Today's order deletes and confirms one disk before the next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { deleteGcloudRunCommitDisk } from './run-commit-templates.ts';
/// ```
use crate::gcloud::gcloud_remove_template_removing::remove_matched_disks;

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
use crate::gcloud::gcloud_sizes_folders::parse_zone_list;

/// Import the wall clock the expiry check reads.
use crate::files_and_records_of_this_computer::clock_and_cache_folders::system_clock_ms;

/// Import the ordered zone selector.
use crate::gcloud::gcloud_zone_selection::selected_zones;

/// Import the zone environment variable name.
use crate::gcloud::gcloud_sizes_settings::GCLOUD_ZONES_ENV;

/// Import the answer type shared with the command line dispatcher.
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the zone-name test.
use crate::gcloud::kept_zones_file::is_zone_name;

/// Import `refused` of `destroy_text`.
use crate::checking_and_wording_a_destroy::destroy_text::refused;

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
use crate::checking_and_wording_a_destroy::destroy_checks::{
    gcloud_name_error,
    home_folder_for,
    logging_differs_from_plain_for,
};

/// Import `AcquireLock` and `acquire` and `release` of `run_commit_lock`.
use crate::gcloud::run_commit_lock::{
    AcquireLock,
    acquire,
    release,
};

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
    who: &WhoAsked,
) -> SizesAnswer {
    let Some(name) = matches.get_one::<String>("name") else {
        return SizesAnswer::HandOver;
    };
    if names_verbose(raw_words) || names_host(raw_words) || logging_differs_from_plain_for(who) {
        return SizesAnswer::HandOver;
    }
    if let Some(message) = gcloud_name_error(name.as_str()) {
        return refused(message);
    }
    if gcloud_command_is_stand_in(who) {
        return SizesAnswer::HandOver;
    }
    let Some(configuration) = read_gcloud_core_configuration(who) else {
        return SizesAnswer::HandOver;
    };
    if !configuration.auth_setting.is_empty() {
        return SizesAnswer::HandOver;
    }
    let override_text: String = gcloud_project_override(who);
    let project: String = if !override_text.is_empty() {
        if !looks_like_project_id(override_text.as_str()) {
            return SizesAnswer::HandOver;
        }
        override_text
    } else {
        let Some(configured) = project_id(who) else {
            return SizesAnswer::HandOver;
        };
        configured
    };
    let Some(base): Option<GcloudReadContext> = listing_context(who) else {
        return SizesAnswer::HandOver;
    };
    let Some(home) = home_folder_for(who) else {
        return SizesAnswer::HandOver;
    };
    let entries: Vec<String> =
        parse_zone_list(who.environment_text(GCLOUD_ZONES_ENV).unwrap_or_default());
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
        let who_for_machines: WhoAsked = who.clone();
        thread::spawn(move || {
            return read_instances(
                &who_for_machines,
                project_for_machines.as_str(),
                zones_for_machines.as_slice(),
                &base_for_machines,
            );
        })
    };
    let disks_listed: Result<Vec<GcloudDisk>, String> =
        read_disks(who, project.as_str(), zones.as_slice(), &base);
    // What: the machines listing's answer, waited for before anything is decided.
    // Why:  today's program settles both questions first, so a refusal never leaves one half asked.
    let machines_listed: Result<MachinesRead, String> = machines_joined(machines_handle);
    let all_disks: Vec<GcloudDisk> = match disks_listed {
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
        if is_expired_unused_template_disk(who, disk, now_ms, home.as_path()) {
            return SizesAnswer::HandOver;
        }
    }
    let disks: Vec<(&GcloudDisk, bool)> =
        matched_disks(all_disks.as_slice(), candidates.as_slice());
    let mut warnings: Vec<String> = Vec::new();
    if disks.is_empty() {
        // What: the finished machines listing.
        // Why:  the missing-disk checks read it here, as today's program reads its listing here.
        return nothing_to_remove_answer(
            who,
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
    let result: SizesAnswer = remove_matched_disks(
        who,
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
