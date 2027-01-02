//! What:
//!     Answers `mvm --backend gcloud list` and its `ls` alias from Compute Engine's HTTPS reads,
//!     printing today's rows,
//!     errors and exit status without starting Node.
//! Why:
//!     The listing reads the project and sign-in,
//!     the zones,
//!     the instances and the offered machine types,
//!     and hands the call over before any request when today's program would start a cleanup or read what this program does not know.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/list-command.ts and backend/gcloud/{list-gcloud-machines,machine-presence,list-machine-types,kept-machine-types}.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// home folder and output width.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The records folder,
/// project,
/// zones,
/// warnings and printed rows come from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import clap's parsed option values of the `list` command.
use clap::ArgMatches;

/// Import the answer type shared with the command line dispatcher.
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the two hand-over checks shared with the other listings.
use crate::reading_words_and_printing::command_argument_flags::{
    names_host,
    names_verbose,
};

/// Import the shared provider-record read a listing needs.
use crate::files_and_records_of_this_computer::reading_provider_records::provider_records_dir_for;
/// Import the shared record check every listing runs.
/// What:
///     `worktrees_for_listing` reads the records,
/// waits for sweep lines and answers worktree names by machine.
///     Its sibling is today's provider-record read.
/// Why:
///     A waiting sweep line or ended owner hands the listing over before any request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createProviderRecordStore } from './backend/provider-records.ts';
/// ```
use crate::files_and_records_of_this_computer::reading_provider_records_for_a_listing::worktrees_for_listing_for;

/// Import the project,
/// account and auth-setting readers.
use crate::gcloud::gcloud_configuration::{
    gcloud_command_is_stand_in,
    gcloud_project_override,
    looks_like_project_id,
    project_id,
    read_gcloud_core_configuration,
};

/// Import more names from the shared module.
use crate::files_and_records_of_this_computer::clock_and_cache_folders::system_clock_ms;
/// Import the zone-list text parser and clock.
use crate::gcloud::gcloud_sizes_folders::parse_zone_list;

/// Import the machine shape the shared row printer reads.
use crate::reading_words_and_printing::machine_listing_record::Machine;

/// Import the shared row printer.
use crate::reading_words_and_printing::printing_machine_listing_rows::show_rows_for;

/// Import the warning formatter.
use crate::reading_words_and_printing::warning_line_of_logger::warning_line_for;

/// Import the local provider address variable.
use crate::gcloud::gcloud_https_token::GCLOUD_COMPUTE_API_URL_ENV;

/// Import the shared in-flight listing map and the key its callers share.
use crate::gcloud::gcloud_shared_listings::{
    SharedListingKey,
    SharedListingRead,
    SharedReadings,
    shared_listing,
};

/// Import the sign-in identity builder the listing key holds.
use crate::gcloud::gcloud_shared_sign_ins::sign_in_identity_of;

/// Import the maps that look sizes up and count duplicate type records.
use std::collections::HashMap;

/// Import the filesystem stat of the gone-run sweep stamp.
use std::fs;

/// Import the monotonic arrival clock and the clock types of the sweep stamp.
use std::time::{
    Instant,
    UNIX_EPOCH,
};

/// Provider word this listing's sweep belongs to,
/// the backend kind word `gcloud` in `package/mvm/cli/src/background-sweeps-for-a-command.ts:117`.
const GCLOUD_PROVIDER: &str = "gcloud";

/// File whose modification time keeps the Google Cloud gone-run sweep to once in ten minutes.
const GONE_RUN_SWEEP_STAMP_FILE: &str = "gcloud-gone-run-sweep-at";

/// Milliseconds between two Google Cloud gone-run sweeps.
const GONE_RUN_SWEEP_INTERVAL_MS: i64 = 10 * 60 * 1_000;

/// Safe words naming an incomplete machine listing without any machine name.
const INCOMPLETE_UNAVAILABLE: &str = "every instance record in the selected zones";

/// Build today's refusal answer for a message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusal(message) { return { stdout: '', stderr: `mvm: ${message}\n`, status: 1 }; }
/// ```
fn refusal(message: String) -> SizesAnswer {
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: format!("mvm: {message}\n"),
        status: 1,
    };
}

/// Format one warning when the caller has not suppressed warnings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pushWarning = (warnings, prefix, message) => { const line = warningLine(prefix, message); if (line !== undefined) warnings.push(line); };
/// ```
fn push_warning(
    who: &WhoAsked,
    warnings: &mut Vec<String>,
    prefix: &str,
    message: &str,
) {
    if let Some(line) = warning_line_for(who, prefix, message) {
        warnings.push(line);
    }
}

/// Whether today's gone-run sweep stamp is young enough to keep the sweep from starting.
/// What:
///     `fn gone_run_sweep_is_fresh() -> bool` stats the stamp under the provider-record folder
///     and answers whether its age is under ten minutes.
///     Its sibling is today's `gcloudGoneRunSweepIsDue`.
/// Why:
///     When today's program would start that detached cleanup,
/// this program hands the call over first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stampIsFresh(nowMs) { try { const stamp = stat(path); return nowMs - stamp.mtimeMs < 600_000; } catch { return false; } }
/// ```
fn gone_run_sweep_is_fresh(who: &WhoAsked) -> bool {
    let Some(directory) = provider_records_dir_for(who) else {
        return false;
    };
    let path = directory.join(GONE_RUN_SWEEP_STAMP_FILE);
    let Ok(metadata) = fs::metadata(path.as_path()) else {
        return false;
    };
    let Ok(modified) = metadata.modified() else {
        return false;
    };
    let mtime_ms: i64 = match modified.duration_since(UNIX_EPOCH) {
        Ok(span) => i64::try_from(span.as_millis()).unwrap_or(i64::MAX),
        Err(_) => return false,
    };
    return (system_clock_ms() - mtime_ms) < GONE_RUN_SWEEP_INTERVAL_MS;
}

/// Build the incomplete-listing summary today's program prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const summary = `VM listing incomplete. Could not read ${unavailable}. Additional machines may exist. Retry the listing before relying on a name being free.`;
/// ```
fn incomplete_summary() -> String {
    return format!(
        "VM listing incomplete. Could not read {INCOMPLETE_UNAVAILABLE}. Additional machines may exist. Retry the listing before relying on a name being free."
    );
}

/// Build the displayed rows from the machines and their offered types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rowsOf(machines, types) { const map = new Map(types.map(t => [`${t.zone}\0${t.name}`, t])); return machines.map(m => ({ name, region: m.region, state: m.status, ...(m.terminatesAt ? { terminatesAt: m.terminatesAt } : {}), ...(map.get(...) ?? {}) })); }
/// ```
fn rows_of(
    machines: &[crate::gcloud::gcloud_list_reading::GcloudMachine],
    types: &[crate::gcloud::gcloud_list_reading::GcloudMachineType],
) -> Vec<Machine> {
    // What: the offered type per zone and name, last record winning.
    // Why:  each row prints the size its zone offers for its machine type.
    let mut by_zone_and_name: HashMap<String, (f64, f64)> = HashMap::new();
    for offered in types {
        // What: the key naming one type in one zone.
        // Why:  the same type name can hold another size in another zone.
        let key: String = format!("{}\u{0}{}", offered.zone, offered.name);
        by_zone_and_name.insert(key, (offered.vcpus, offered.memory_gib));
    }
    // What: the displayed rows collected in machine order.
    // Why:  today's listing prints rows in the provider's order.
    let mut rows: Vec<Machine> = Vec::with_capacity(machines.len());
    for machine in machines {
        let key: String = format!("{}\u{0}{}", machine.zone, machine.machine_type);
        let sizes: Option<(f64, f64)> = by_zone_and_name.get(key.as_str()).copied();
        rows.push(Machine {
            full_name: machine.full_name.clone(),
            status: machine.status.clone(),
            region: Some(machine.region.clone()),
            terminates_at: machine.terminates_at.clone(),
            vcpus: sizes.map(|pair| {
                return pair.0;
            }),
            memory_gib: sizes.map(|pair| {
                return pair.1;
            }),
            reason: None,
            provider: None,
            owner: None,
            identifier: None,
            template_name: None,
        });
    }
    return rows;
}

/// Answer a `list` or `ls` call on the Google Cloud backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer(matches: &ArgMatches, raw_words: &[String]) -> SizesAnswer` reads the optional prefix,
///     hands over for a verbose or host call,
///     a configured stand-in gcloud command,
///     a sweep waiting or due,
///     and a sign-in or auth setting this program cannot read,
///     then reads the zones,
///     instances and offered machine types over HTTPS and prints today's rows or failure.
///     Its sibling is today's `printListing` with `gcloudList`.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerGcloudList(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
    who: &WhoAsked,
) -> SizesAnswer {
    // What: the moment this caller came for its listing, before its checks.
    // Why:  it joins only a reading that has not begun to ask or began after this moment.
    let came_at: Instant = Instant::now();
    let prefix: Option<String> = matches.get_one::<String>("prefix").cloned();
    if names_verbose(raw_words) || names_host(raw_words) {
        return SizesAnswer::HandOver;
    }
    if gcloud_command_is_stand_in(who) {
        return SizesAnswer::HandOver;
    }
    let Some(worktrees) = worktrees_for_listing_for(who, GCLOUD_PROVIDER) else {
        return SizesAnswer::HandOver;
    };
    if !gone_run_sweep_is_fresh(who) {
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
    // What: the zone entries the environment names, in order.
    // Why:  the key shares only callers wishing for the same zones.
    let entries: Vec<String> = parse_zone_list(
        who.environment_text(crate::gcloud::gcloud_sizes_settings::GCLOUD_ZONES_ENV)
            .unwrap_or_default(),
    );
    // What: the local provider address this caller sets, or nothing when unset or blank.
    // Why:  callers asking another provider server never share one reading.
    let address_text: String = who
        .environment_text(GCLOUD_COMPUTE_API_URL_ENV)
        .unwrap_or_default()
        .trim()
        .to_owned();
    let provider_addresses: Option<String> = if address_text.is_empty() {
        Option::None
    } else {
        Some(address_text)
    };
    // What: the key naming the sign-in, project, wished zones and provider address of this listing.
    // Why:  callers with the same key share what was read from Google and no others do.
    let key: SharedListingKey = SharedListingKey {
        sign_in: sign_in_identity_of(who, Some(&configuration)),
        project: project.clone(),
        wished_zones: entries.clone(),
        provider_addresses,
    };
    // What: what was read from Google, shared with every caller asking for the same key.
    // Why:  each caller chooses its prefix, records, warnings and printed rows itself.
    let shared = shared_listing(key, came_at, who, project.as_str(), entries.as_slice());
    let readings: &SharedReadings = match shared.as_ref() {
        SharedListingRead::HandOver => return SizesAnswer::HandOver,
        SharedListingRead::Refused(message) => return refusal(message.clone()),
        SharedListingRead::Ready(readings) => readings,
    };
    // What: warnings today's logger would print for zone or record failures.
    // Why:  they belong on standard error before any listing error line.
    let mut warnings: Vec<String> = Vec::new();
    for problem in readings.problems.as_slice() {
        push_warning(who, &mut warnings, "[mvm] [gcloudList]", problem.as_str());
    }
    if let Some(message) = readings.types_retry_message.as_ref() {
        push_warning(who, &mut warnings, "[mvm]", message.as_str());
    }
    if let Some(message) = readings.types_error.as_ref() {
        push_warning(who, &mut warnings, "[mvm] [gcloudList]", message.as_str());
    }
    let rows: Vec<Machine> = rows_of(readings.machines.as_slice(), readings.types.as_slice());
    let complete: bool = readings.problems.is_empty();
    let (stdout, rows_stderr) = match show_rows_for(
        who,
        rows.as_slice(),
        prefix.as_deref(),
        complete,
        &worktrees,
    ) {
        Ok(printed) => printed,
        Err(message) => return refusal(message),
    };
    if !complete {
        let stderr: String = format!(
            "{}{}mvm: {}\n",
            warnings.concat(),
            rows_stderr,
            incomplete_summary()
        );
        return SizesAnswer::Answered {
            stdout,
            stderr,
            status: 1,
        };
    }
    return SizesAnswer::Answered {
        stdout,
        stderr: format!("{}{}", warnings.concat(), rows_stderr),
        status: 0,
    };
}
