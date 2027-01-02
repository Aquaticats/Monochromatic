//! What:
//!     Answers `mvm --backend gcloud destroy <name>` over Compute Engine's HTTPS API
//!     from the machine listing,
//!     one instance delete per zone and two gone reads,
//!     printing today's lines and removing today's provider record without starting Node.
//! Why:
//!     The plain case is a valid name whose machine is labelled mvm's and not a run-commit machine,
//!     with no host folder and no kept connection.
//!     Every other case is handed over before any request that changes anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/{destroy-and-list,machine-presence,run-commit-templates}.ts
//! ```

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

/// Import clap's parsed option values of the `destroy` command.
use clap::ArgMatches;

/// Import the answer type shared with the command line dispatcher.
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the hand-over check for verbose and host calls.
use crate::reading_words_and_printing::command_argument_flags::{
    names_host,
    names_verbose,
};

/// Import the shared destroy checks.
/// What:
///     `gcloud_name_error` words today's refusal of an invalid name,
///     `logging_differs_from_plain` spots another logger level or destination,
///     `home_folder` reads HOME,
///     `machine_folder` builds the host folder path,
///     and `folder_stands` probes the folder.
///     Their sibling is the provider-record removal after the destroy.
/// Why:
///     An invalid name or a host folder outside the plain case is refused or handed over before any request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { validateGcloudName } from './backend/machine-name-rules.ts';
/// ```
use crate::checking_and_wording_a_destroy::destroy_checks::{
    folder_stands,
    gcloud_name_error,
    home_folder_for,
    logging_differs_from_plain_for,
    machine_folder,
};

/// Import the provider-record reader and remover today's wrapper runs after a destroy.
/// What:
///     `record_wants_removal` reads a valid gcloud record and `remove_record` unlinks it.
///     Its sibling is the record writer that stays in TypeScript.
/// Why:
///     The wrapper removes a standing gcloud record only after the machine is gone.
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
use crate::files_and_records_of_this_computer::reading_provider_records::provider_records_dir_for;

/// Import the gcloud configuration readers.
/// What:
///     `gcloud_command_is_stand_in`,
/// `gcloud_project_override`,
/// `looks_like_project_id`,
///     `project_id` and `read_gcloud_core_configuration` read the project and auth setting.
///     Their sibling is today's `resolveGcloudProject`.
/// Why:
///     A configured stand-in,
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

/// Import the listing requests and zone reader.
/// What:
///     `listing_context` builds the authenticated HTTPS context,
///     `read_instances` lists machines,
///     `read_zones` lists Google Cloud's zones,
///     and `GcloudReadContext` carries the sign-in.
///     Their sibling is the disk listing this module reads only for the template check.
/// Why:
///     Every read of the destroy goes through these same HTTPS helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listGcloudMachines } from './backend/gcloud/machine-presence.ts';
/// ```
use crate::gcloud::gcloud_https_token::GcloudReadContext;

/// Import the listing request readers and the zone reader.
/// What:
///     `listing_context` builds the read context,
///     `read_instances` lists machines,
///     and `read_zones` lists Google Cloud's zones.
///     Their sibling is today's `listGcloudMachines`.
/// Why:
///     Every destroy listing goes through these same HTTPS helpers.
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

/// Import the disk listing for the template check.
use crate::gcloud::gcloud_disk_reading::read_disks;

/// Import the machine record type and its listing wrapper.
use crate::gcloud::gcloud_list_reading::{
    GcloudMachine,
    MachinesRead,
};

/// Import the zone selection helpers.
/// What:
///     `parse_zone_list` parses the environment's zone entries and `selected_zones` orders and expands them,
///     and `is_zone_name` tells a zone from a region.
///     Their sibling is today's `resolveGcloudZones`.
/// Why:
///     A destroy searches the same ordered zones today's program selects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveGcloudZones } from './backend/gcloud/zones.ts';
/// ```
use crate::gcloud::gcloud_sizes_folders::parse_zone_list;

/// Import the ordered zone selector.
/// What:
///     `selected_zones` orders and expands the selected zone entries against Google Cloud's zones.
///     Its sibling is today's `selectedZones`.
/// Why:
///     A destroy searches the ordered zones today's program selects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { selectedZones } from './backend/gcloud/zones.ts';
/// ```
use crate::gcloud::gcloud_zone_selection::selected_zones;

/// Import the zone environment variable name.
use crate::gcloud::gcloud_sizes_settings::GCLOUD_ZONES_ENV;

/// Import the HTTPS delete that waits for its operation and retries only where today's program retries.
use crate::gcloud::gcloud_https_writes::delete_instance;

/// Import the gone wait,
/// the kept-connection check and the two run-commit label names.
use crate::gcloud::gcloud_destroy_waiting_and_kept_connections::{
    RUN_COMMIT_RUN_LABEL,
    RUN_COMMIT_TEMPLATE_LABEL,
    no_kept_connection_for,
    wait_until_gone,
};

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
use crate::checking_and_wording_a_destroy::destroy_text::{
    refused,
    say_info_line_for,
};

/// Import the gcloud destroy failure sentences.
use crate::gcloud::gcloud_destroy_text::{
    delete_failure_of,
    destroy_not_confirmed,
};

/// Import the warning formatter for unreadable records beside readable ones.
use crate::reading_words_and_printing::warning_line_of_logger::warning_line_for;

/// Safe words naming an incomplete machine listing without any machine name,
/// copied from `INCOMPLETE_GCLOUD_MACHINE_LISTING_UNAVAILABLE` in `package/mvm/cli/src/backend/gcloud/machine-presence.ts:63`.
const INCOMPLETE_UNAVAILABLE: &str = "every instance record in the selected zones";

/// The backend word whose provider record a Google Cloud destroy removes,
/// matching `processOwnedBackend({ kind: 'gcloud' })` in `package/mvm/cli/src/registry.ts:436`.
const GCLOUD_PROVIDER: &str = "gcloud";

/// Build today's refusal answer for a message after preceding warning lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusedWithWarnings(warnings: string[], message: string) { return { stdout: '', stderr: `${warnings.join('')}mvm: ${message}\n`, status: 1 }; }
/// ```
pub(crate) fn refused_with_warnings(
    warnings: &[String],
    message: String,
) -> SizesAnswer {
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: format!("{}mvm: {message}\n", warnings.concat()),
        status: 1,
    };
}

/// Require every readable record of an instances listing.
/// What:
///     `fn require_whole(read, warnings) -> Result<Vec<GcloudMachine>, String>` answers the readable machines,
///     the first failure when none is readable,
///     and otherwise prints every problem as a warning and answers the incomplete-listing summary.
///     Its sibling is today's `requireWholeGcloudListing`.
/// Why:
///     A lookup or cleanup stops on an incomplete listing because a missing row can change the decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requireWholeGcloudListing({ machines, problems }): readonly GcloudMachine[] { if (problems.length === 0) return machines; if (machines.length === 0) throw problems[0]; for (const p of problems) sayGcloudZoneFailure({ failure: p, rl: l }); throw new IncompleteListingError({ machines, unavailable: INCOMPLETE_GCLOUD_MACHINE_LISTING_UNAVAILABLE }); }
/// ```
pub(crate) fn require_whole(
    who: &WhoAsked,
    read: &MachinesRead,
    warnings: &mut Vec<String>,
) -> Result<Vec<GcloudMachine>, String> {
    if read.problems.is_empty() {
        return Ok(read.machines.clone());
    }
    if read.machines.is_empty() {
        return Err(read.problems[0].clone());
    }
    for problem in &read.problems {
        if let Some(line) = warning_line_for(who, "[mvm]", problem.as_str()) {
            warnings.push(line);
        }
    }
    return Err(format!(
        "VM listing incomplete. Could not read {INCOMPLETE_UNAVAILABLE}. Additional machines may exist. Retry the listing before relying on a name being free."
    ));
}

/// Whether one disk is a kept `run-commit` worktree template as today's list keeps them.
/// What:
///     `fn is_kept_template(disk) -> bool` requires a status not DELETING,
///     mvm's ownership label and a non-empty template label.
///     Its sibling is today's `listRunCommitTemplateDisks` filter.
/// Why:
///     A kept template disk makes the destroy hand the whole call over before anything changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isKeptTemplate(disk): boolean { return disk.status.toUpperCase() !== 'DELETING' && disk.labels.mvm === 'true' && (disk.labels['mvm-template'] ?? '') !== ''; }
/// ```
pub(crate) fn is_kept_template(disk: &crate::gcloud::gcloud_disk_reading::GcloudDisk) -> bool {
    if disk.status.to_uppercase() == "DELETING" {
        return false;
    }
    if disk.labels.get("mvm").map(String::as_str) != Some("true") {
        return false;
    }
    return !disk
        .labels
        .get(RUN_COMMIT_TEMPLATE_LABEL)
        .map(String::as_str)
        .unwrap_or("")
        .is_empty();
}

/// Answer a `destroy` or hidden `rm` call on the Google Cloud backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer(matches, raw_words) -> SizesAnswer` refuses the identifier reading and an invalid name,
///     hands over every unusual form before any changing request,
///     lists the instances,
///     hands over for a kept template disk or a run-commit machine,
///     deletes every mvm-labelled machine of the full name by its zone,
///     waits for two gone reads,
///     removes the gcloud provider record and prints today's lines.
///     Its sibling is today's `runDestroy` with `gcloudDestroy` and `processOwnedBackend`.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerGcloudDestroy(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
    who: &WhoAsked,
) -> SizesAnswer {
    // What: whether the sweep over every machine was asked.
    // Why:  today's destroyAll sweeps folders and names every failure differently.
    if matches.get_flag("all") {
        return SizesAnswer::HandOver;
    }
    let Some(name) = matches.get_one::<String>("name") else {
        return SizesAnswer::HandOver;
    };
    if names_verbose(raw_words) || names_host(raw_words) {
        return SizesAnswer::HandOver;
    }
    if logging_differs_from_plain_for(who) {
        return SizesAnswer::HandOver;
    }
    // What: the `--by` reading, when one was written.
    // Why:  only the identifier reading is refused here and the name reading runs as before.
    let by: Option<String> = matches.get_one::<String>("by").cloned();
    if let Some(reading) = by.as_deref() {
        if reading == "id" {
            return refused(String::from(
                "the Google Cloud backend looks no machine up by an identifier: mvm ends a Google Cloud machine by the name this tool gave it, and only the OVHcloud backend reads an identifier, so --by id ends nothing here. Name the machine instead, as mvm --backend gcloud destroy <name>, and list the names with mvm --backend gcloud list.",
            ));
        }
        if reading != "name" {
            return SizesAnswer::HandOver;
        }
    }
    if let Some(message) = gcloud_name_error(name.as_str()) {
        return refused(message);
    }
    // What: whether the configured gcloud command is a stand-in.
    // Why:  today's program sends every call through that command instead of HTTPS.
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
    // What: the host folder this machine's name has under the vms directory.
    // Why:  a folder that stands there is today's folder-removal or local-machine case.
    let folder = machine_folder(home.as_path(), name.as_str());
    if folder_stands(folder.as_path()) != Some(false) {
        return SizesAnswer::HandOver;
    }
    if no_kept_connection_for(who, name.as_str()) != Some(true) {
        return SizesAnswer::HandOver;
    }
    let Some(records_dir) = provider_records_dir_for(who) else {
        return SizesAnswer::HandOver;
    };
    // What: the zone entries the environment names, in order.
    // Why:  zone-only entries need no zone list request; a region or none reads the zone list.
    let entries: Vec<String> =
        parse_zone_list(who.environment_text(GCLOUD_ZONES_ENV).unwrap_or_default());
    let needs_zone_list: bool = entries.is_empty()
        || entries.iter().any(|entry| {
            return !crate::gcloud::kept_zones_file::is_zone_name(entry.as_str());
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
    let full_name: String = format!("mvm-{name}");
    let mut warnings: Vec<String> = Vec::new();
    let read: MachinesRead = match read_instances(who, project.as_str(), zones.as_slice(), &base) {
        Ok(found) => found,
        Err(message) => return refused(message),
    };
    let machines: Vec<GcloudMachine> = match require_whole(who, &read, &mut warnings) {
        Ok(found) => found,
        Err(message) => return refused_with_warnings(&warnings, message),
    };
    // What: the machines of the full name that carry mvm's ownership label.
    // Why:  a machine of the same name without the label is not ours and gets no changing request.
    let owned: Vec<&GcloudMachine> = machines
        .iter()
        .filter(|machine| {
            return machine.full_name == full_name
                && machine.labels.get("mvm").map(String::as_str) == Some("true");
        })
        .collect();
    if owned.is_empty() {
        // What: every disk in the selected zones, for today's kept-template refusal.
        // Why:  a template disk named by the word must not be mistaken for a machine.
        let disks = match read_disks(who, project.as_str(), zones.as_slice(), &base) {
            Ok(found) => found,
            Err(message) => return refused_with_warnings(&warnings, message),
        };
        // What: whether any kept template disk stands in the selected zones.
        // Why:  today's template check can start a background delete of expired kept disks, so hand over whole.
        if disks.iter().any(|disk| {
            return is_kept_template(disk);
        }) {
            return SizesAnswer::HandOver;
        }
        say_info_line_for(
            who,
            "gcloudDestroy",
            format!("no Google Cloud machine is named {full_name} any more"),
        );
        return refused_with_warnings(
            &warnings,
            format!(
                "no mvm-managed Google Cloud machine named {name}, and this host keeps no folder for it either: {} does not exist",
                folder.display()
            ),
        );
    }
    // What: whether any matching machine carries the run-commit label.
    // Why:  such a machine's delete removes attached disks and its own record, which this module hands over whole.
    if owned.iter().any(|machine| {
        return machine.labels.contains_key(RUN_COMMIT_RUN_LABEL);
    }) {
        return SizesAnswer::HandOver;
    }
    for machine in &owned {
        say_info_line_for(
            who,
            "gcloudDestroy",
            format!("destroying {full_name} in {}", machine.zone),
        );
        let answer = delete_instance(
            who,
            &base,
            project.as_str(),
            machine.zone.as_str(),
            full_name.as_str(),
        );
        if answer.timed_out || answer.status != Some(0) {
            let reason: String = delete_failure_of(&answer, project.as_str());
            return refused_with_warnings(
                &warnings,
                destroy_not_confirmed(name.as_str(), reason.as_str()),
            );
        }
    }
    if let Err(message) = wait_until_gone(
        who,
        name.as_str(),
        project.as_str(),
        zones.as_slice(),
        &base,
        &mut warnings,
    ) {
        return refused_with_warnings(&warnings, message);
    }
    say_info_line_for(
        who,
        "gcloudDestroy",
        format!(
            "ended {} Google Cloud instance{} named {full_name}",
            owned.len(),
            if owned.len() == 1 { "" } else { "s" }
        ),
    );
    say_info_line_for(
        who,
        "gcloudDestroy",
        format!("VM {name} destroyed: Google Cloud's listing no longer names {full_name}"),
    );
    if record_wants_removal(records_dir.as_path(), name.as_str(), GCLOUD_PROVIDER) {
        match remove_record(records_dir.as_path(), name.as_str()) {
            Ok(()) => {}
            Err(error) => return refused_with_warnings(&warnings, format!("{error}")),
        }
    }
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: warnings.concat(),
        status: 0,
    };
}
