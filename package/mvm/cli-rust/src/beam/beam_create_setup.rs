//! What:
//!     Reads a Beam create's kept price list,
//!     idle limit and recipe lock,
//!     and builds its create arguments and size and ready lines.
//! Why:
//!     The same files,
//!     numbers and lines decide today's machine and cost.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/create-setup.ts, beam-size.ts, beam-configuration.ts and dated-price-copy.ts
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` trims as `String.prototype.trim` trims.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     The TTL variable is trimmed as JavaScript trims it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const raw = (process.env.MVM_BEAM_TTL_SECONDS ?? '').trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The kept price list and the recipe-lock search both join folder parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and working folder.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The recipe lock root,
/// TTL and kept price list come from the caller's environment and home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the filesystem probe for the recipe lock file.
/// What:
///     `std::fs::metadata` follows links and answers whether a path exists.
///     Its sibling `symlink_metadata` reads the link itself.
/// Why:
///     A folder holding `chromapm.lock.json` is the recipe-lock case this program hands over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { access } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the dated price-list reader and its freshness check.
/// What:
///     `read_dated_price_list` reads `beam.json` and `dated_price_list_is_fresh` judges its age.
///     Their sibling is the parser that validates Beam's tier rates.
/// Why:
///     A create prints the price list's read day and rates,
///     and hands over when the kept copy is missing or old.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readBeamPriceList } from './backend/price-lists/beam-price-list.ts';
/// ```
use crate::files_and_records_of_this_computer::price_list_file::{
    dated_price_list_is_fresh,
    read_dated_price_list,
};

/// Import the Beam cache folder finders and wall clock.
/// What:
///     `cache_dir` names the account's cache folder,
///     `price_lists_dir` the dated price copies under it,
///     and `system_clock_ms` reads the current moment.
///     Their sibling is the fetched price-list path the TypeScript program writes.
/// Why:
///     The create reads the same kept copy and judges template ages from the same clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { priceListsDir } from './backend/price-lists/dated-price-copy.ts';
/// ```
use crate::files_and_records_of_this_computer::clock_and_cache_folders::{
    cache_dir_for,
    price_lists_dir_for,
    system_clock_ms,
};

/// Import the Beam price parser and tier rates shared with the sizes answer.
/// What:
///     `BeamPrices` holds each tier's rates and `beam_prices_of` validates the kept entries.
///     Their sibling is the price line builder this module adds.
/// Why:
///     The sizes listing and the create read and price the same kept file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readBeamPriceList } from './backend/price-lists/beam-price-list.ts';
/// ```
use crate::beam::beam_sizes_answer::{
    BeamPrices,
    beam_prices_of,
    rates_for,
};

/// Import names this module uses below.
/// What:
///     The line below brings the named items of one module into this file.
/// Why:
///     The code below calls them under their own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: import { name } from './module.ts';
/// ```
use crate::beam::beam_create_text::js_number;
/// Import the floors record and its describing words.
/// What:
///     `Floors` holds the vCPU and memory floors in effect,
///     and `describe_floors` prints them in today's words.
///     Their sibling is the allocation numbers a create asks for.
/// Why:
///     The size line opens with the same floors sentence the `sizes` listing prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { describeFloors } from './backend/size-request.ts';
/// ```
use crate::prices_and_sizes::size_floors::describe_floors;
/// Import names this module uses below.
/// What:
///     The line below brings the named items of one module into this file.
/// Why:
///     The code below calls them under their own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: import { name } from './module.ts';
/// ```
use crate::prices_and_sizes::sizes_settings::Floors;

/// Import the provider masking.
/// What:
///     `mask_beam_text` replaces address-shaped and identifier-shaped tokens.
///     Its sibling is the unmasked text whose amount is masked here.
/// Why:
///     A Beam failure sentence quotes its words masked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maskBeamText } from './backend/beam-command-runner.ts';
/// ```
/// Import one Beam command answer.
/// What:
///     `ProgramAnswer` holds a call's exit status,
/// both streams and deadline flag.
///     Its sibling is the create run outcome that also names an interruption.
/// Why:
///     Failure sentences are worded from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BeamAnswer } from './backend/beam-command-runner.ts';
/// ```
/// Import the shared frontend trim helper for failure sentences.
/// What:
///     `crate::beam_create_text::beam_failure_text` masks and words one answer.
///     Its sibling is the size line this module builds.
/// Why:
///     Both modules word Beam's failures the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamFailureText } from './backend/beam/failure.ts';
/// ```
/// File name stem of Beam's dated price copy,
/// copied from `BEAM_PRICE_LIST_NAME` in `package/mvm/cli/src/backend/price-lists/beam-price-list.ts:31`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_PRICE_LIST_NAME = 'beam';
/// ```
const BEAM_PRICE_LIST_NAME: &str = "beam";

/// Mebibytes in one gibibyte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEBIBYTES_PER_GIBIBYTE = 1024;
/// ```
const MEBIBYTES_PER_GIBIBYTE: f64 = 1_024.0;

/// Environment variable overriding how many idle seconds Beam waits before pausing a machine,
/// copied from `TTL_ENV` in `package/mvm/cli/src/backend/beam-configuration.ts:173`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TTL_ENV = 'MVM_BEAM_TTL_SECONDS';
/// ```
const TTL_ENV: &str = "MVM_BEAM_TTL_SECONDS";

/// Idle seconds Beam waits before pausing a machine when the variable names none,
/// copied from `DEFAULT_TTL_SECONDS` in `package/mvm/cli/src/backend/beam-configuration.ts:199`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_TTL_SECONDS = 900;
/// ```
const DEFAULT_TTL_SECONDS: u64 = 900;

/// Environment variable naming the folder holding the recipe lock,
/// copied from `DEV_TOOLS_LOCK_ROOT_ENV` in `package/mvm/cli/src/dev-tools-image.ts:35`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOOLS_LOCK_ROOT_ENV = 'MVM_DEV_TOOLS_LOCK_ROOT';
/// ```
const DEV_TOOLS_LOCK_ROOT_ENV: &str = "MVM_DEV_TOOLS_LOCK_ROOT";

/// File whose folder the dev-tools recipe reads,
/// copied from `TOOLCHAIN_LOCK_FILE_NAME` in `package/mvm/cli/src/backend/run-commit/run-commit-work-needs.ts:32`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOLCHAIN_LOCK_FILE_NAME = 'chromapm.lock.json';
/// ```
const TOOLCHAIN_LOCK_FILE_NAME: &str = "chromapm.lock.json";

/// The kept price list and the calendar day it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Prices = { entries: BeamTierRatesMap; readOn: string };
/// ```
pub(crate) struct FreshBeamPrices {
    /// Validated rates of the three published tiers.
    pub(crate) prices: BeamPrices,
    /// Calendar day the copy was read.
    pub(crate) read_on: String,
}

/// Read Beam's published rates from the kept dated copy when it is fresh.
/// What:
///     `pub(crate) fn read_fresh_beam_prices(who: &WhoAsked)` finds the caller's cache folder,
///     reads `beam.json`,
/// validates its rates and checks its age.
///     Its sibling is today's `readBeamPriceList`,
/// which fetches a missing or stale copy over the network.
/// Why:
///     A missing or stale copy needs a network refresh this program hands over whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readFreshPrices() { ... }
/// ```
pub(crate) fn read_fresh_beam_prices(who: &WhoAsked) -> Option<FreshBeamPrices> {
    // What: the caller's cache folder, or nothing when it names no home.
    // Why:  dated copies stand under it.
    let cache: PathBuf = cache_dir_for(who)?;
    // What: the kept Beam price list file under the caller's configured folder.
    // Why:  every price line reads its rates and read day from it.
    let price_path: PathBuf =
        price_lists_dir_for(who, cache.as_path()).join(format!("{BEAM_PRICE_LIST_NAME}.json"));
    // What: the parsed copy, or nothing when absent, unreadable or damaged.
    // Why:  any such copy is refreshed live by today's program.
    let prices_read = read_dated_price_list(price_path.as_path(), beam_prices_of)?;
    // What: the current moment the copy's age is judged at.
    // Why:  a copy older than a day or from the future is handed over.
    let now_ms: i64 = system_clock_ms();
    if !dated_price_list_is_fresh(prices_read.saved_at_ms, now_ms) {
        return None;
    }
    return Some(FreshBeamPrices {
        prices: prices_read.entries,
        read_on: prices_read.read_on,
    });
}

/// Read how many idle seconds Beam may wait before pausing a machine.
/// What:
///     `pub(crate) fn beam_ttl_seconds` reads `MVM_BEAM_TTL_SECONDS`,
///     defaults to 900 when empty,
///     and refuses anything but a positive whole number in today's sentence.
///     Its sibling is today's `beamTtlSeconds`.
/// Why:
///     Every create asks Beam for this idle pause so a killed maker leaves no machine billing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamTtlSeconds() { ... }
/// ```
pub(crate) fn beam_ttl_seconds(who: &WhoAsked) -> Result<u64, String> {
    // What: the variable's value in the caller's environment, empty when unset.
    // Why:  an empty value means today's default.
    let raw_value: String = who.environment_text(TTL_ENV).unwrap_or_default().to_owned();
    // What: the value with JavaScript's whitespace trimmed.
    // Why:  today's program trims before reading and before quoting it in a refusal.
    let raw: &str = trim_javascript(raw_value.as_str());
    if raw.is_empty() {
        return Ok(DEFAULT_TTL_SECONDS);
    }
    // What: the parsed number, or NaN when the text is not one.
    // Why:  only a positive whole number is accepted.
    let parsed: f64 = raw.parse::<f64>().unwrap_or(f64::NAN);
    if !parsed.is_finite() || parsed.fract() != 0.0 || parsed <= 0.0 {
        return Err(format!(
            "{TTL_ENV} must be a positive whole number of idle seconds, and \"{raw}\" is not"
        ));
    }
    return Ok(parsed as u64);
}

/// Build the words after `beam vm new` for one tier request.
/// What:
///     `pub(crate) fn beam_new_args` puts the size,
///     tier,
///     desktop and ssh switches,
///     idle pause and auto-resume,
///     optional template,
///     and the full machine name in today's order.
///     Its sibling is today's `beamNewArgs`.
/// Why:
///     Both programs must ask Beam for the same machine in the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamNewArgs({ allocation, fullName, template, tier }) { ... }
/// ```
pub(crate) fn beam_new_args(
    vcpus: f64,
    memory_gib: f64,
    full_name: &str,
    tier: &str,
    template: Option<&str>,
    ttl_seconds: u64,
) -> Vec<String> {
    // What: the arguments in today's order, starting with `vm new`.
    // Why:  the command runner places today's fixed options before these.
    let mut args: Vec<String> = vec![
        String::from("vm"),
        String::from("new"),
        String::from("--cpu"),
        js_number(vcpus),
        String::from("--memory"),
        js_number(memory_gib * MEBIBYTES_PER_GIBIBYTE),
        String::from("--cpu-tier"),
        tier.to_owned(),
        String::from("--no-desktop"),
        String::from("--no-ssh"),
        String::from("--ttl"),
        format!("{ttl_seconds}"),
        String::from("--idle-action"),
        String::from("pause"),
        String::from("--auto-resume"),
    ];
    if let Some(template_text) = template
        && !template_text.is_empty()
    {
        args.push(String::from("--template"));
        args.push(template_text.to_owned());
    }
    args.push(full_name.to_owned());
    return args;
}

/// Build the one line that names a create's size,
/// tier and hourly cost.
/// What:
///     `pub(crate) fn beam_size_line` prints the floors,
///     the machine's allocation,
///     the tier price clause and the fallback clause when another tier was taken.
///     Its sibling is today's `describeBeamMachine` with `beamSizeLineOf`.
/// Why:
///     The line is today's first logged sentence after a machine is made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamSizeLine({ allocation, floors, prices, requestedTier, tier }) { ... }
/// ```
pub(crate) fn beam_size_line(
    vcpus: f64,
    memory_gib: f64,
    floors: &Floors,
    fresh: &FreshBeamPrices,
    requested_tier: &str,
    tier: &str,
) -> String {
    // What: why a tier other than the one asked for was taken, in today's words.
    // Why:  the line explains the fallback after the price.
    let fallback: String = if tier == requested_tier {
        String::new()
    } else if tier == "shared" {
        format!(
            " ({requested_tier} was unavailable, so shared, which cannot be interrupted, was taken)"
        )
    } else {
        format!(
            " ({requested_tier} was unavailable, so performance, which cannot be interrupted, was taken)"
        )
    };
    // What: the published rates of the tier the machine got.
    // Why:  both the hourly figure and its two rate clauses read them.
    let rates = rates_for(&fresh.prices, tier);
    // What: the machine's hourly price at those rates, in USD.
    // Why:  the price clause prints it to four decimals.
    let hour: f64 = (vcpus * rates.cpu_per_hour) + (memory_gib * rates.memory_gib_hour);
    // What: the price clause naming the tier, region, read day, rates and tax note.
    // Why:  every create line and tier row prints these pieces in this order.
    let price_clause: String = format!(
        "{hour:.4} USD per hour in region global at the published {tier} rates of Beam price list read on {} ({} USD per vCPU-hour and {} USD per GiB-hour), excluding tax",
        fresh.read_on, rates.cpu_per_hour, rates.memory_gib_hour,
    );
    return format!(
        "size {} fits {} vCPUs and {} MiB ({} GiB) of memory on Beam's {tier} tier: {price_clause}{fallback}",
        describe_floors(floors),
        js_number(vcpus),
        js_number(memory_gib * MEBIBYTES_PER_GIBIBYTE),
        format_args!("{memory_gib:.2}"),
    );
}

/// Build today's ready line for a Beam machine.
/// What:
///     `pub(crate) fn beam_ready_line` names the machine,
///     cloud,
///     tier,
///     rental kind and the `exec` command that reaches it.
///     Its sibling is today's `readyLine` with the Beam fields.
/// Why:
///     The last logged line of a create tells a person how to run a command in the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readyLine = ({ backend: 'beam', cloud: 'Beam', name, rental, tier }) => `VM ${name} is ready on Beam's ${tier} tier rented as ${rental}. Run a command with: mvm --backend beam exec ${name} -- uname -a`;
/// ```
pub(crate) fn beam_ready_line(
    name: &str,
    tier: &str,
) -> String {
    // What: the rental kind Beam's tier is billed as.
    // Why:  spot is the preemptible tier and both other tiers are on-demand.
    let rental: &str = if tier == "spot" { "spot" } else { "on-demand" };
    return format!(
        "VM {name} is ready on Beam's {tier} tier rented as {rental}. Run a command with: mvm --backend beam exec {name} -- uname -a"
    );
}

/// Whether a `chromapm.lock.json` stands at or above the folder today's create would search.
/// What:
///     `pub(crate) fn recipe_lock_is_found(who: &WhoAsked)` starts at the caller's `MVM_DEV_TOOLS_LOCK_ROOT` when it is not empty
///     and otherwise at the caller's working folder,
///     and walks parents until it finds the lock file or reaches the root.
///     Its sibling is today's `devToolsLockRoot` with `lockRootOf`.
/// Why:
///     A found lock makes the create compare a computed recipe digest and maybe boot or bake a kept template,
///     so that call is handed over before Beam is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function recipeLockIsFound() { ... }
/// ```
pub(crate) fn recipe_lock_is_found(who: &WhoAsked) -> bool {
    // What: the override value in the caller's environment, empty when unset.
    // Why:  a non-empty override names the starting folder.
    let override_value: String = who
        .environment_text(DEV_TOOLS_LOCK_ROOT_ENV)
        .unwrap_or_default()
        .to_owned();
    // What: the folder the search starts at.
    // Why:  a relative override is resolved against the caller's working folder as Node's resolve does.
    let start: PathBuf = if override_value.is_empty() {
        match who.working_folder() {
            Some(found) => found.to_path_buf(),
            None => return false,
        }
    } else {
        let given: PathBuf = PathBuf::from(override_value.as_str());
        if given.is_absolute() {
            given
        } else {
            match who.working_folder() {
                Some(cwd) => cwd.join(given),
                None => return false,
            }
        }
    };
    // What: the folder being checked now.
    // Why:  the walk moves one parent at a time.
    let mut current: PathBuf = start;
    loop {
        if fs::metadata(current.join(TOOLCHAIN_LOCK_FILE_NAME).as_path()).is_ok() {
            return true;
        }
        // What: the folder above this one, absent at the filesystem root.
        // Why:  reaching it ends the search with no lock found.
        let Some(parent) = current.parent() else {
            return false;
        };
        if parent == current.as_path() {
            return false;
        }
        current = parent.to_path_buf();
    }
}
