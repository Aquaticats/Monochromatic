//! What:
//!     Answers `mvm --backend beam sizes` from the dated Beam price list the program keeps on disk,
//!     printing today's lines without starting Node.
//! Why:
//!     The listing reads one kept file and asks Beam nothing while the file is young,
//!     and hands the whole call over whenever the file is missing,
//!     unreadable or older than today's program accepts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/sizes.ts
//! ```

/// Import `ArgMatches`,
/// clap's parsed option values of the `sizes` command.
/// What:
///     `ArgMatches` holds each option's value by the option's id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The options were validated by clap and are read here by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed `args` object returned by runSync(parser, ...).
/// ```
use clap::ArgMatches;

/// Import the owned path type.
/// What:
///     `PathBuf` owns one filesystem path.
///     Its sibling `&Path` borrows one and `String` cannot join path segments.
/// Why:
///     The kept price-list path is built from the configured folder and file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import `serde_json::Value`,
/// the parsed JSON tree the kept price list is read from.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
///which would refuse every unknown shape with its own error.
/// Why:
///     Today's `isBeamTierRatesMap` checks each tier's rate record by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and home folder.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The kept Beam price list stands under the caller's cache folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the folder and clock readers shared with the Google Cloud listing.
/// What:
///     `system_clock_ms` answers the current moment,
///     `cache_dir_for` names the caller's mvm cache folder and `price_lists_dir_for` the dated price copies under it.
///     Their sibling is the gcloud command runner that asks a provider for data.
/// Why:
///     Beam's dated copy lives in the same folder as Google's and both age rules read the same clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { priceListsDir } from '../price-lists/dated-price-copy.ts';
/// ```
use crate::files_and_records_of_this_computer::clock_and_cache_folders::{
    cache_dir_for,
    price_lists_dir_for,
    system_clock_ms,
};

/// Import the floor helpers shared with the Google Cloud listing.
/// What:
///     `floors_in_effect` fills the default or caller's floors and `describe_floors` prints them in today's words.
///     Their sibling is the machine-type filter that applies them to a catalogue.
/// Why:
///     Beam has no catalogue but describes the floors in the same words a create uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { describeFloors, floorsInEffect } from '../size-request.ts';
/// ```
use crate::prices_and_sizes::size_floors::{
    describe_floors,
    floors_in_effect,
};

/// Import the fixed numbers and words the listing reads.
/// What:
///     `Floors` holds the floors in effect,
///     `DEFAULT_FLOOR_VCPUS` and `MEMORY_GIB_PER_VCPU` fill a missing number,
///     and `TAKEN_MARK`/`NOT_TAKEN_MARK` mark the taken tier row.
///     Their sibling is the gcloud backend's own configuration module.
/// Why:
///     The floors,
/// ratio and marks are written once for every backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NOT_TAKEN_MARK, TAKEN_MARK } from '../sizes-listing.ts';
/// ```
use crate::prices_and_sizes::sizes_settings::{
    DEFAULT_FLOOR_VCPUS,
    Floors,
    MEMORY_GIB_PER_VCPU,
    NOT_TAKEN_MARK,
    TAKEN_MARK,
};

/// Import the shared dated price-list reader.
/// What:
///     `read_dated_price_list` reads one provider's dated copy and `dated_price_list_is_fresh` judges its age.
///     Their siblings are the backend's own entry parser and the fetcher that stays in TypeScript.
/// Why:
///     Beam's prices are read from the same kept copy format Google's use,
///     without asking Beam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readBeamPriceList } from '../price-lists/beam-price-list.ts';
/// ```
use crate::files_and_records_of_this_computer::price_list_file::{
    dated_price_list_is_fresh,
    read_dated_price_list,
};

/// Re-export the answer type for the command line dispatcher.
/// What:
///     `SizesAnswer` says whether the sizes call was answered or is handed over.
///     Its sibling is the general answer type of every command,
///which this one becomes when the listing answers.
/// Why:
///     The dispatcher matches on these two variants without loading the settings module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
pub(crate) use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

//region Constants

/// File name stem of Beam's dated price copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_PRICE_LIST_NAME = 'beam';
/// ```
const BEAM_PRICE_LIST_NAME: &str = "beam";

/// Region word Beam's published prices cover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_PRICE_REGION = 'global';
/// ```
const BEAM_PRICE_REGION: &str = "global";

/// Mebibytes in one gibibyte,
/// the factor between a machine's GiB and Beam's MiB.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEBIBYTES_PER_GIBIBYTE = 1_024;
/// ```
const MEBIBYTES_PER_GIBIBYTE: f64 = 1_024.0;

/// Option the `sizes` command parses to name a size outright.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_TYPE_FLAG = '--server-type';
/// ```
const SERVER_TYPE_FLAG: &str = "--server-type";

//endregion Constants

//region Value types

/// One tier's published rates.
/// What:
///     `BeamRates` holds the USD per vCPU-hour and the USD per GiB-hour of one tier.
///     Its sibling is the tier's name the map keys it by.
/// Why:
///     Every tier's hourly price multiplies the machine's numbers by these two rates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BeamTierRates = { cpuPerHour: number; memoryGiBHour: number };
/// ```
pub(crate) struct BeamRates {
    /// USD per vCPU-hour,
    /// excluding tax.
    pub(crate) cpu_per_hour: f64,
    /// USD per GiB-hour,
    /// excluding tax.
    pub(crate) memory_gib_hour: f64,
}

/// Published rates for every Beam tier.
/// What:
///     `BeamPrices` holds each of the three published tiers' rates.
///     Its sibling is a map whose missing tier would need a fallback at every lookup.
/// Why:
///     The parser refuses a list missing any tier,
///     so every lookup below finds its rates without a fallback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BeamTierRatesMap = Readonly<Record<BeamTier, BeamTierRates>>;
/// ```
pub(crate) struct BeamPrices {
    /// Rates of the spot tier,
    /// which a create asks for first.
    pub(crate) spot: BeamRates,
    /// Rates of the shared tier.
    pub(crate) shared: BeamRates,
    /// Rates of the performance tier.
    pub(crate) performance: BeamRates,
}

//endregion Value types

//region Price list

/// Read one tier's rates out of a parsed price-list entries value.
/// What:
///     `fn beam_rates_of_tier(entries_value: &Value, tier: &str) -> Option<BeamRates>`
///     requires the entries to be an object holding the named tier's object
///     with finite numeric `cpuPerHour` and `memoryGiBHour`.
///     Its sibling is today's `isBeamTierRatesMap` check of all tiers at once.
/// Why:
///     A copy holding a malformed tier reads as no copy at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isBeamTierRatesMap(value) { ... }
/// ```
fn beam_rates_of_tier(
    entries_value: &Value,
    tier: &str,
) -> Option<BeamRates> {
    // What: the tier map JSON object, or nothing for any other shape.
    // Why:  each tier's rates are read by their key.
    let entries = entries_value.as_object()?;
    // What: this tier's rate record, or nothing when the tier is missing.
    // Why:  today's validator requires every published tier to be present.
    let rates = entries.get(tier)?.as_object()?;
    // What: the hourly vCPU rate, or nothing when the field is not a number.
    // Why:  a missing or non-numeric rate makes the list unreadable.
    let cpu_per_hour: f64 = rates.get("cpuPerHour")?.as_f64()?;
    // What: the hourly memory rate, or nothing when the field is not a number.
    // Why:  both rates are required by today's validator.
    let memory_gib_hour: f64 = rates.get("memoryGiBHour")?.as_f64()?;
    // What: a non-finite number fails just as a non-number does.
    // Why:  today's validator requires Number.isFinite on both rates.
    if !cpu_per_hour.is_finite() || !memory_gib_hour.is_finite() {
        return None;
    }
    // What: `Some(BeamRates { ... })` wraps the two rates as a present value.
    // Why:  the caller needs both rates or nothing.
    return Some(BeamRates {
        cpu_per_hour,
        memory_gib_hour,
    });
}

/// Read every tier's rates out of a dated price list's JSON value.
/// What:
///     `fn beam_prices_of(value: &Value) -> Option<BeamPrices>` reads spot,
///     shared and performance in turn and answers none when any one fails.
///     Its sibling is today's `isBeamTierRatesMap`.
/// Why:
///     A copy missing one tier reads as no copy and makes the call hand over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isBeamTierRatesMap(value: unknown): value is BeamTierRatesMap { ... }
/// ```
pub(crate) fn beam_prices_of(value: &Value) -> Option<BeamPrices> {
    // What: the spot tier's rates, or nothing when they cannot be read.
    // Why:  a create asks for spot first and every listing prints its row.
    let spot: BeamRates = beam_rates_of_tier(value, "spot")?;
    // What: the shared tier's rates, or nothing when they cannot be read.
    // Why:  every listing prices the shared tier too.
    let shared: BeamRates = beam_rates_of_tier(value, "shared")?;
    // What: the performance tier's rates, or nothing when they cannot be read.
    // Why:  every listing prices the performance tier too.
    let performance: BeamRates = beam_rates_of_tier(value, "performance")?;
    // What: `Some(BeamPrices { ... })` wraps all three tiers.
    // Why:  the completeness check above lets every later lookup trust all
    // three.
    return Some(BeamPrices {
        spot,
        shared,
        performance,
    });
}

/// Borrow one tier's rates from a complete price map.
/// What:
///     `fn rates_for<'a>(prices: &'a BeamPrices, tier: &str) -> &'a BeamRates` answers the named tier's rates.
///     Its sibling is a lookup that could fail,
///which the complete map makes unnecessary.
/// Why:
///     Every printed row prices one of the three published tiers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ratesFor(prices: BeamPrices, tier: BeamTier) { return prices[tier]; }
/// ```
pub(crate) fn rates_for<'a>(
    prices: &'a BeamPrices,
    tier: &str,
) -> &'a BeamRates {
    if tier == "spot" {
        return &prices.spot;
    }
    if tier == "shared" {
        return &prices.shared;
    }
    return &prices.performance;
}

//endregion Price list

//region Words

/// Describe the memory of a Beam machine in MiB and GiB.
/// What:
///     `fn describe_beam_memory(memory_gib: f64) -> String` prints the MiB
///     Beam is asked for and the gibibytes they come to with two decimals.
///     Its sibling is today's `describeBeamMemory`.
/// Why:
///     The header and the describe line name both units the other cloud backends print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describeBeamMemory(memoryGiB: number): string {
///   const memoryMiB = memoryGiB * 1_024;
///   return `${String(memoryMiB)} MiB (${memoryGiB.toFixed(2)} GiB)`;
/// }
/// ```
fn describe_beam_memory(memory_gib: f64) -> String {
    // What: memory in mebibytes, the unit Beam's `--memory` takes.
    // Why:  the printed clause names both this number and its gibibytes.
    let memory_mib: f64 = memory_gib * MEBIBYTES_PER_GIBIBYTE;
    // What: the two-unit memory clause.
    // Why:  every line that names the machine's memory reads it here.
    return format!("{memory_mib} MiB ({memory_gib:.2} GiB)");
}

/// Build the price clause of one tier at one allocation.
/// What:
///     `fn beam_price_clause(...) -> String` computes the tier's hourly USD price and prints it with the region,
///     its published rates and the price list's read day.
///     Its sibling is today's `beamPriceClause`.
/// Why:
///     Every tier row prices the machine through this one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamPriceClause({ allocation, prices, tier }): string { ... }
/// ```
fn beam_price_clause(
    allocation_vcpus: f64,
    allocation_memory_gib: f64,
    prices: &BeamPrices,
    read_on: &str,
    tier: &str,
) -> String {
    // What: the published rates of this tier.
    // Why:  both the price and its two rate clauses read them.
    let rates: &BeamRates = rates_for(prices, tier);
    // What: the machine's hourly price at those rates.
    // Why:  the clause opens with this figure rounded to four decimals.
    let hour: f64 =
        (allocation_vcpus * rates.cpu_per_hour) + (allocation_memory_gib * rates.memory_gib_hour);
    // What: the complete price clause with region, tier rates and read day.
    // Why:  today's line prints every one of these pieces in this order.
    return format!(
        "{hour:.4} USD per hour in region {BEAM_PRICE_REGION} at the published {tier} rates of Beam price list read on {read_on} ({} USD per vCPU-hour and {} USD per GiB-hour), excluding tax",
        rates.cpu_per_hour, rates.memory_gib_hour,
    );
}

/// List the tiers a create of one rental kind may take.
/// What:
///     `fn beam_tiers_for_rental(rental: Option<&str>) -> &'static [&'static str]`
///     answers every tier in Beam's order when no rental is named,
///     spot alone for `spot`,
/// and shared then performance for `on-demand`.
///     Its sibling is today's `beamTiersForRental`.
/// Why:
///     The header and rows list only the tiers the chosen rental kind may take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamTiersForRental({ rental }) {
///   if (rental === undefined) return ['spot', 'shared', 'performance'];
///   return beamTiersToTry().filter((tier) => rentalOfBeamTier(tier) === rental);
/// }
/// ```
pub(crate) fn beam_tiers_for_rental(rental: Option<&str>) -> &'static [&'static str] {
    if rental == Some("spot") {
        return &["spot"];
    }
    if rental == Some("on-demand") {
        return &["shared", "performance"];
    }
    return &["spot", "shared", "performance"];
}

/// Say why one tier row is printed in the listing.
/// What:
///     `fn beam_tier_role(tier: &str, preferred: bool) -> &'static str`
///     answers the words naming the tier a create asks for first,
///     the shared fallback,
/// or the performance fallback.
///     Its sibling is today's `role` inside `beamTierRow`.
/// Why:
///     Each row explains where its tier stands among the fallback tiers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const role = preferred ? 'the tier a create asks for first' : (tier === 'shared') ? 'taken when spot is unavailable and Beam accepts the size on shared' : 'taken when spot is unavailable and shared refuses the size or is unavailable';
/// ```
fn beam_tier_role(
    tier: &str,
    preferred: bool,
) -> &'static str {
    if preferred {
        return "the tier a create asks for first";
    }
    if tier == "shared" {
        return "taken when spot is unavailable and Beam accepts the size on shared";
    }
    return "taken when spot is unavailable and shared refuses the size or is unavailable";
}

/// Build today's refusal answer for a message.
/// What:
///     `fn refusal(message: String) -> SizesAnswer` answers exit status one
///     with `mvm: ` and the message on standard error and nothing on standard output.
///     Its sibling is the answered listing with status zero.
/// Why:
///     Today's command line prints a thrown failure exactly this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusal(message: string) {
///   return { kind: 'answered', stdout: '', stderr: `mvm: ${message}\n`, status: 1 };
/// }
/// ```
fn refusal(message: String) -> SizesAnswer {
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: format!("mvm: {message}\n"),
        status: 1,
    };
}

//endregion Words

//region Answering

/// Answer `mvm --backend beam sizes` from the kept Beam price list,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer(matches: &ArgMatches, who: &WhoAsked) -> SizesAnswer` reads the command's options,
///     refuses a disk size,
///     named server type or location as today's program does,
///     reads the kept price list and answers the listing or hands over whenever the list is missing,
///     damaged or old.
///     Its sibling is the TypeScript `beamSizes`.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function beamSizes(request: SizesRequest): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    who: &WhoAsked,
) -> SizesAnswer {
    // What: the option values clap validated, each absent when the caller did
    // not write it.
    // Why:  the refusals, floors and rental come from these.
    let location: Option<String> = matches.get_one::<String>("location").cloned();
    let server_type: Option<String> = matches.get_one::<String>("server-type").cloned();
    let rental: Option<String> =
        crate::reading_words_and_printing::rental_options::rental_of_options(matches);
    let vcpus_option: Option<u64> = matches.get_one::<u64>("vcpus").copied();
    let memory_option: Option<u64> = matches.get_one::<u64>("memory").copied();
    let disk_option: Option<u64> = matches.get_one::<u64>("disk-gib").copied();
    // What: whether the caller asked for a disk size Beam cannot choose.
    // Why:  today's program refuses it before reading any price list.
    if disk_option.is_some() {
        return refusal(String::from(
            "Beam cannot choose a disk size, so --disk-gib cannot be honoured there",
        ));
    }
    // What: the server type named outright, when it is not empty.
    // Why:  Beam has no server types to name and refuses one before any file
    // read.
    if let Some(server_type_word) = server_type.as_deref()
        && !server_type_word.is_empty()
    {
        return refusal(format!(
            "Beam has no server types to name: a Beam machine is made at the virtual CPUs and memory asked for by --vcpus and --memory, so drop {SERVER_TYPE_FLAG} \"{server_type_word}\" and give those floors instead"
        ));
    }
    // What: the location named, when it is not empty.
    // Why:  Beam places every machine itself and refuses a chosen location
    // before any file read.
    if let Some(location_word) = location.as_deref()
        && !location_word.is_empty()
    {
        return refusal(format!(
            "Beam has no locations for mvm to choose from: every machine is made where Beam's own scheduling places it, so drop --location \"{location_word}\""
        ));
    }
    // What: the floors in effect, the caller's own or the default's.
    // Why:  the header and allocation read these numbers.
    let floors: Floors = floors_in_effect(vcpus_option, memory_option, None);
    // What: virtual CPUs the machine is asked for, defaulting to four.
    // Why:  Beam has no fixed size and fills a missing processor count from the
    // default floor.
    let allocation_vcpus: f64 = match floors.vcpus {
        // The caller or the default named the processors.
        Some(value) => value,
        // Memory alone was named, so the default processor count applies.
        None => DEFAULT_FLOOR_VCPUS,
    };
    // What: memory the machine is asked for in gibibytes.
    // Why:  a caller who named only processors gets two gibibytes per
    // processor.
    let allocation_memory_gib: f64 = match floors.memory_gib {
        // The floors already carry the caller's or default's memory.
        Some(value) => value,
        // A missing memory is filled by the same ratio a create uses.
        None => allocation_vcpus * MEMORY_GIB_PER_VCPU,
    };
    // What: the current moment the kept copy is judged against.
    // Why:  a copy older than a day is handed over.
    let now_ms: i64 = system_clock_ms();
    // What: the account's mvm cache folder, or nothing when HOME is unset.
    // Why:  the dated price copies stand under it.
    let Some(cache) = cache_dir_for(who) else {
        return SizesAnswer::HandOver;
    };
    // What: the dated Beam price list file under its configured folder.
    // Why:  every row's rate and read day come from it.
    let price_path: PathBuf =
        price_lists_dir_for(who, cache.as_path()).join(format!("{BEAM_PRICE_LIST_NAME}.json"));
    // What: the price list read from disk, or nothing when it is damaged.
    // Why:  a damaged copy is refreshed by today's program, which this cannot
    // do.
    let Some(prices_read) = read_dated_price_list(price_path.as_path(), beam_prices_of) else {
        return SizesAnswer::HandOver;
    };
    // What: whether the kept copy is at most a day old and not from the future.
    // Why:  an old copy is refreshed live by today's program, so it is handed
    // over.
    if !dated_price_list_is_fresh(prices_read.saved_at_ms, now_ms) {
        return SizesAnswer::HandOver;
    }
    // What: the calendar day the price list was read.
    // Why:  every price clause prints it in its own words.
    let read_on: String = prices_read.read_on;
    // What: the parsed rates of every tier.
    // Why:  every row and its price clause read these.
    let prices: BeamPrices = prices_read.entries;
    // What: the tiers a create of this rental kind may take, in order.
    // Why:  the listing prints one row per tier and marks the first taken.
    let tiers: &[&str] = beam_tiers_for_rental(rental.as_deref());
    // What: the first tier a create asks for among those of the rental kind.
    // Why:  that row carries the star and the taken mark.
    let first: &str = match tiers.first() {
        // The list always holds at least one tier, so its first is the taken
        // one.
        Some(word) => *word,
        // Without a tier the preferred tier is the fallback.
        None => "spot",
    };
    // What: words naming the order of the tiers printed.
    // Why:  the header's closing clause differs by rental kind.
    let order: &str = match rental.as_deref() {
        // Without a rental kind a create tries every tier in order.
        None => {
            "it asks for spot first, then shared, then performance, which is taken when spot or shared is unavailable or shared refuses the machine's size"
        }
        // A spot rental asks for the spot tier alone.
        Some("spot") => "it asks for the spot tier alone",
        // An on-demand rental asks for shared then performance.
        Some(_) => {
            "it asks for shared first, then performance, which is taken when shared is unavailable or shared refuses the machine's size"
        }
    };
    // What: the listing's header line, newline terminated.
    // Why:  the command prints it before every tier row.
    let mut stdout: String = format!(
        "Beam has no fixed server types: a create asks for {allocation_vcpus} vCPUs and {} of memory to satisfy {} in region {BEAM_PRICE_REGION}; Beam price list read on {read_on}; {order}:\n",
        describe_beam_memory(allocation_memory_gib),
        describe_floors(&floors),
    );
    for tier in tiers {
        // What: the tier word of this row, borrowed from the fixed list.
        // Why:  every clause below names this tier.
        let tier_word: &str = *tier;
        // What: whether this tier is the one a create asks for first.
        // Why:  the first tier carries both the star and the taken mark.
        let taken: bool = tier_word == first;
        // What: the words naming where this tier stands.
        // Why:  today's row prints the role of a preferred or fallback tier.
        let role: &str = beam_tier_role(tier_word, taken);
        // What: the mark before the row, `* ` on the taken row and two spaces
        // otherwise.
        // Why:  the taken row stands out in its first column.
        let mark: &str = if taken { "* " } else { NOT_TAKEN_MARK };
        // What: the price clause of this tier.
        // Why:  each row prices its own tier at the machine's allocation.
        let price_clause: String = beam_price_clause(
            allocation_vcpus,
            allocation_memory_gib,
            &prices,
            read_on.as_str(),
            tier_word,
        );
        // What: the words after the taken row, empty on every other row.
        // Why:  the label says in words what the star means.
        let taken_mark: &str = if taken { TAKEN_MARK } else { "" };
        stdout.push_str(
            format!("{mark}on Beam's {tier_word} tier, {role}: {price_clause}{taken_mark}\n")
                .as_str(),
        );
    }
    return SizesAnswer::Answered {
        stdout,
        stderr: String::new(),
        status: 0,
    };
}

//endregion Answering
