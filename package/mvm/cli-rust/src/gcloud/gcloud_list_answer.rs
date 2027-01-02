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

/// Import the Google Cloud listing requests.
use crate::gcloud::gcloud_list_requests::{
    listing_context,
    read_instances,
    read_machine_types,
    read_zones,
};

/// Import the kept-type choice shared with the sizes path.
/// What:
///     `kept_types_for_wanted` answers the wanted machine types from the young kept file.
///     Its sibling is the machine-types request over HTTPS.
/// Why:
///     The listing reads sizes from the kept file when it covers every pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keptTypesForWanted } from './kept-machine-types.ts';
/// ```
use crate::gcloud::gcloud_kept_types_choice::kept_types_for_wanted;

/// Import the zone selector.
/// What:
///     `selected_zones` orders and expands the zone entries against known zones.
///     Its sibling is today's `selectedZones`.
/// Why:
///     The listing searches the ordered zones this selects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { selectedZones } from './zones.ts';
/// ```
use crate::gcloud::gcloud_zone_selection::selected_zones;

/// Import the machine shape the shared row printer reads.
use crate::reading_words_and_printing::machine_listing_record::Machine;

/// Import the shared row printer.
use crate::reading_words_and_printing::printing_machine_listing_rows::show_rows_for;

/// Import the warning formatter.
use crate::reading_words_and_printing::warning_line_of_logger::warning_line_for;

/// Import the read context type.
use crate::gcloud::gcloud_https_token::GcloudReadContext;

/// Import the shared in-flight listing map.
use crate::gcloud::gcloud_shared_listings::{
    listing_key,
    shared_listing,
};

/// Import the maps that look sizes up and count duplicate type records.
use std::collections::HashMap;

/// Import the shared slot that builds the listing map on first use.
/// What:
///     `OnceLock` holds one value and lets the first caller fill it.
///     Its sibling `Mutex` guards a value many threads change.
/// Why:
///     The server builds one listing map and every connection thread uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let listings: Map<string, ListingSlot> | undefined;
/// ```

/// Import the lock,
/// reference count and wait signal of shared listings.
/// What:
///     `Arc` shares one listing record between connection threads,
///     `Mutex` guards its state and `Condvar` lets waiting callers wake when the listing ends.
///     Their sibling `Rc` is single-threaded and cannot cross connection threads.
/// Why:
///     Many commands in one server can wait on one listing another command runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mutex } from 'node:async_hooks';
/// ```

/// Import the filesystem stat of the gone-run sweep stamp.
use std::fs;

/// Import the clock types of the stamp's modification time.
use std::time::UNIX_EPOCH;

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
    // What: the key naming every input of this listing answer.
    // Why:  only callers with the same key and sign-in share one listing.
    let key: Vec<u8> = listing_key(who, &configuration, project.as_str());
    // What: one listing still under way is shared by every caller asking for it;
    // a finished listing is never kept, because the provider can change at any moment
    // and this cut keeps no record of changes.
    // Why:  a later caller must ask the provider again rather than get an old answer.
    return shared_listing(key, || {
        let Some(base): Option<GcloudReadContext> = listing_context(who) else {
            return SizesAnswer::HandOver;
        };
        // What: the zone entries the environment names, in order.
        // Why:  zone-only entries need no zone list request; a region or none reads the zone list.
        let entries: Vec<String> = parse_zone_list(
            who.environment_text(crate::gcloud::gcloud_sizes_settings::GCLOUD_ZONES_ENV)
                .unwrap_or_default(),
        );
        let needs_zone_list: bool = entries.is_empty()
            || entries.iter().any(|entry| {
                return !crate::gcloud::kept_zones_file::is_zone_name(entry.as_str());
            });
        let known_zones = if needs_zone_list {
            match read_zones(project.as_str(), &base) {
                Ok(zones) => zones,
                Err(message) => return refusal(message),
            }
        } else {
            Vec::new()
        };
        let zones: Vec<String> = match selected_zones(entries.as_slice(), known_zones.as_slice()) {
            Ok(zones) => zones,
            Err(message) => return refusal(message),
        };
        let read = match read_instances(who, project.as_str(), zones.as_slice(), &base) {
            Ok(read) => read,
            Err(message) => return refusal(message),
        };
        // What: warnings today's logger would print for zone or record failures.
        // Why:  they belong on standard error before any listing error line.
        let mut warnings: Vec<String> = Vec::new();
        if !read.problems.is_empty() && read.machines.is_empty() {
            return refusal(read.problems[0].clone());
        }
        for problem in read.problems.as_slice() {
            push_warning(who, &mut warnings, "[mvm] [gcloudList]", problem.as_str());
        }
        // What: the offered machine types used for the size columns.
        // Why:  no machine asks no type, and an unreadable type list leaves sizes unstated.
        let mut types: Vec<crate::gcloud::gcloud_list_reading::GcloudMachineType> = Vec::new();
        if !read.machines.is_empty() {
            // What: the ordered zones the listed machines stand in, each once.
            // Why:  the type listing asks only those zones.
            let mut machine_zones: Vec<String> = Vec::new();
            // What: the machine type and zone pairs the rows need.
            // Why:  kept records cover the question only when every pair stands there.
            let mut wanted: Vec<(String, String)> = Vec::with_capacity(read.machines.len());
            for machine in read.machines.as_slice() {
                wanted.push((machine.machine_type.clone(), machine.zone.clone()));
                if !machine_zones.iter().any(|zone| {
                    return zone == &machine.zone;
                }) {
                    machine_zones.push(machine.zone.clone());
                }
            }
            let kept = kept_types_for_wanted(
                who,
                project.as_str(),
                wanted.as_slice(),
                machine_zones.as_slice(),
            );
            match kept {
                Some(kept_types) => types = kept_types,
                None => {
                    // What: the distinct machine type names, in the order first seen.
                    // Why:  today's filter asks Google Cloud for only these names.
                    let mut names: Vec<String> = Vec::new();
                    for machine in read.machines.as_slice() {
                        if !names.iter().any(|name| {
                            return name == &machine.machine_type;
                        }) {
                            names.push(machine.machine_type.clone());
                        }
                    }
                    match read_machine_types(
                        who,
                        project.as_str(),
                        machine_zones.as_slice(),
                        names.as_slice(),
                        &base,
                        &mut warnings,
                    ) {
                        Ok(offered) => types = offered,
                        Err(error) => push_warning(
                            who,
                            &mut warnings,
                            "[mvm] [gcloudList]",
                            format!(
                                "the sizes of the listed machines could not be read: {}",
                                error.message
                            )
                            .as_str(),
                        ),
                    }
                }
            }
        }
        let rows: Vec<Machine> = rows_of(read.machines.as_slice(), types.as_slice());
        let complete: bool = read.problems.is_empty();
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
    });
}
