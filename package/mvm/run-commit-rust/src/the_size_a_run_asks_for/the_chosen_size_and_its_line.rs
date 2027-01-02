//! What:
//!     The size a run asks for,
//!     from what earlier runs of the same job used,
//!     and the one plain line that says it.
//! Why:
//!     A caller that named neither processor count nor memory asks here
//!     instead of keeping a rule of its own in every provider's folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! chooseSizeFromRunRecords({ currency, providerSizes, records });
//! ```

/// Import the medians,
/// the constants and the observation shape.
/// What:
///     `BYTES_PER_GIBIBYTE` converts bytes to gibibytes,
///     `MINIMUM_CHOSEN_VCPUS` is the fewest processors asked for,
///     `observations_of` groups records by size,
///     `cheapest_observation` picks the base observation,
///     and `SizeObservation` holds one size's medians.
/// Why:
///     The choice needs the whole list of observations to test neighbours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BYTES_PER_GIBIBYTE, MINIMUM_CHOSEN_VCPUS, observationsOf, cheapestObservation, type SizeObservation } from './medians-and-observations.ts';
/// ```
use crate::the_size_a_run_asks_for::medians_and_observations::{
    BYTES_PER_GIBIBYTE,
    MINIMUM_CHOSEN_VCPUS,
    SizeObservation,
    cheapest_observation,
    observations_of,
};
/// Import the memory floor helpers.
/// What:
///     `javascript_maximum` is `Math.max` on two numbers,
///     `median_memory_gib` is the median of recorded memory,
///     `memory_floor_of` computes the memory floor,
///     and `stated_peak_bytes` reads a record's peak.
/// Why:
///     The chosen size's memory is raised above measured and remembered peaks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { javascriptMaximum, medianMemoryGib, memoryFloorOf, statedPeakBytes } from './memory-the-chosen-size-needs.ts';
/// ```
use crate::the_size_a_run_asks_for::memory_the_chosen_size_needs::{
    javascript_maximum,
    median_memory_gib,
    memory_floor_of,
    stated_peak_bytes,
};
/// Import the JavaScript number writers.
/// What:
///     `javascript_number_text` spells `String(value)`,
///     and `javascript_to_fixed` spells `value.toFixed(decimals)`.
/// Why:
///     The line must match today's TypeScript program exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { javascriptNumberText, javascriptToFixed } from './numbers-as-javascript-writes-them.ts';
/// ```
use crate::the_size_a_run_asks_for::numbers_as_javascript_writes_them::{
    javascript_number_text,
    javascript_to_fixed,
};
/// Import the neighbour rule helpers.
/// What:
///     `offered_vcpus_of` lists the offered counts,
///     `offered_target` maps a wanted count onto them,
///     and `neighbour_was_no_better` checks a tried neighbour.
/// Why:
///     The choice may ask only for offered sizes and skips a dearer neighbour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { offeredVcpusOf, offeredTarget, neighbourWasNoBetter } from './offered-processor-counts.ts';
/// ```
use crate::the_size_a_run_asks_for::offered_processor_counts::{
    neighbour_was_no_better,
    offered_target,
    offered_vcpus_of,
};
/// Import the shapes,
/// the counts,
/// the observations and the memory floor.
/// What:
///     `ProviderSize` is one offered size,
///     `RecordForSizeChoice` one record,
///     and `SizeChoice` the answer with its reason and line.
/// Why:
///     The choice reads records and offered sizes
///     and answers one plain choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProviderSize, RunSizeChoice } from './run-size-choice-types.ts';
/// ```
use crate::the_size_a_run_asks_for::record_and_choice_shapes::{
    ProviderSize,
    RecordForSizeChoice,
    SizeChoice,
    SizeChoiceReason,
};
/// Import the two record checks.
/// What:
///     `is_run_that_ran_out_of_memory` names a run that lost a process,
///     and `is_usable_record` names a successful measured priced run.
/// Why:
///     The choice filters records by both before choosing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isRunThatRanOutOfMemory, isUsableRunRecord } from './records-that-count.ts';
/// ```
use crate::the_size_a_run_asks_for::records_that_count::{
    is_run_that_ran_out_of_memory,
    is_usable_record,
};

/// What:
///     Fewest virtual CPUs a create is given
///     when the caller wrote no number at all.
/// Why:
///     A run without history asks for the same floors
///     every other create without numbers asks for;
///     today's program states them once in its size request file,
///     beside which this folder stands until that file moves too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_FLOOR_VCPUS = 4;
/// ```
const DEFAULT_FLOOR_VCPUS: f64 = 4.0;

/// What:
///     Least memory,
///     in gibibytes,
///     a create is given
///     when the caller wrote no number.
/// Why:
///     It stands beside the processor floor above,
///     for the same reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_FLOOR_MEMORY_GIB = 8;
/// ```
const DEFAULT_FLOOR_MEMORY_GIB: f64 = 8.0;

/// What:
///     Share of the rented processors the highest use must stay
///     at or below for a smaller size to be tried.
/// Why:
///     At most half the processors were ever busy,
///     so half the size may cost less.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SMALLER_SIZE_HIGHEST_SHARE = 0.5;
/// ```
const SMALLER_SIZE_HIGHEST_SHARE: f64 = 0.5;

/// What:
///     Share of the rented processors the average use must reach
///     for a larger size to be tried.
/// Why:
///     Nearly all processors kept busy on average
///     means the work may be waiting on them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LARGER_SIZE_AVERAGE_SHARE = 0.8;
/// ```
const LARGER_SIZE_AVERAGE_SHARE: f64 = 0.8;

/// What:
///     Format a cost amount for the line,
///     keeping small amounts readable.
/// Why:
///     A thousandth of a currency unit needs more decimals
///     than a whole one to show at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// amount > 0 && amount < 0.01 ? amount.toFixed(6) : amount.toFixed(4);
/// ```
fn format_amount(amount: f64) -> String {
    return if amount > 0.0 && amount < 0.01 {
        javascript_to_fixed(amount, 6)
    } else {
        javascript_to_fixed(amount, 4)
    };
}

/// What:
///     Clause saying why the processor count moved or stayed.
/// Why:
///     The line must say which recorded use drove the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// processorReasonOf({ choice, chosen });
/// ```
fn processor_reason_of(
    reason: SizeChoiceReason,
    chosen: &SizeObservation,
) -> String {
    // Half was tried because the highest median stayed at most half busy.
    if reason == SizeChoiceReason::SmallerNeighbour {
        return format!(
            "the cheapest recorded size had at most half its processors busy at the highest (highest median {} of {}), so trying half",
            javascript_to_fixed(chosen.median_highest_processors, 2),
            javascript_number_text(chosen.vcpus)
        );
    }
    // Double was tried because the average median kept nearly all busy.
    if reason == SizeChoiceReason::LargerNeighbour {
        return format!(
            "the cheapest recorded size kept nearly all its processors busy on average (median {} of {}), so trying double",
            javascript_to_fixed(chosen.median_average_processors, 2),
            javascript_number_text(chosen.vcpus)
        );
    }
    // The cheapest recorded size stands as it ran.
    return String::from("the cheapest recorded size");
}

/// What:
///     Build the one plain line saying which size was taken,
///     why,
///     and how to name another.
/// Why:
///     The caller prints this line on standard error
///     before renting the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// choiceLineOf({ chosen, choice, currency, memoryReason });
/// ```
fn choice_line_of(
    choice: &SizeChoice,
    chosen: Option<&SizeObservation>,
    currency: &str,
    memory_reason: &str,
) -> String {
    // Clause saying how the caller names another size.
    let name_another = "pass --vcpus and --memory to name another size";
    // No history, or no cheapest observation to rest a cost clause on.
    if choice.reason == SizeChoiceReason::NoHistory || chosen.is_none() {
        return format!(
            "mvm: no successful measured run of this job with a cost is recorded, so taking the default {} vCPUs and {} GiB{}; {}",
            javascript_number_text(choice.vcpus),
            javascript_number_text(choice.memory_gib),
            memory_reason,
            name_another
        );
    }
    // The cheapest observation whose cost clause the line carries.
    let cheapest = chosen.expect("the no-history case returned above");
    // Cost clause with the median and the run count it rests on.
    let run_count = cheapest.record_indices.len();
    let cost_clause = format!(
        "median cost {} {} over {} run{} (setup included), median whole-run time {} s",
        format_amount(cheapest.median_cost),
        currency,
        run_count,
        if run_count == 1 { "" } else { "s" },
        javascript_to_fixed(cheapest.median_duration_seconds, 2)
    );
    return format!(
        "mvm: taking {} vCPUs and {} GiB because {}: {}{}; {}",
        javascript_number_text(choice.vcpus),
        javascript_number_text(choice.memory_gib),
        processor_reason_of(choice.reason, cheapest),
        cost_clause,
        memory_reason,
        name_another
    );
}

/// What:
///     The observation at one processor count,
///     when one was observed there.
/// Why:
///     A neighbour is checked only when it was already tried,
///     and the chosen count's own records back its memory floor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// byVcpus.get(vcpus);
/// ```
fn observation_at(
    observations: &[SizeObservation],
    vcpus: f64,
) -> Option<&SizeObservation> {
    return observations.iter().find(|item| return item.vcpus == vcpus);
}

/// What:
///     Reason and processor count the neighbour rule selects.
/// Why:
///     Half is tried when the highest median stayed at most half busy,
///     double when the average median kept nearly all busy,
///     and a neighbour already tried at no better cost is not tried again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// selectedSizeOf();
/// ```
fn selected_size_of(
    chosen: &SizeObservation,
    observations: &[SizeObservation],
    offered: &[f64],
    maximum_offered: Option<f64>,
) -> (SizeChoiceReason, f64) {
    // Whether at most half of the cheapest size's processors were ever busy.
    let underused = chosen.median_highest_processors <= chosen.vcpus * SMALLER_SIZE_HIGHEST_SHARE
        && chosen.vcpus > MINIMUM_CHOSEN_VCPUS;
    if underused {
        // Half the cheapest count, never below the chosen minimum.
        let wanted = javascript_maximum(MINIMUM_CHOSEN_VCPUS, (chosen.vcpus / 2.0).floor());
        // Half mapped onto the provider's own offered counts.
        let target = offered_target(offered, wanted);
        // Neighbour already tried at the target size, when any.
        let neighbour = observation_at(observations, target);
        if target < chosen.vcpus && !neighbour_was_no_better(chosen, neighbour) {
            return (SizeChoiceReason::SmallerNeighbour, target);
        }
    }
    // Whether the cheapest size kept nearly all its processors busy on average.
    let saturated = chosen.median_average_processors >= chosen.vcpus * LARGER_SIZE_AVERAGE_SHARE;
    if saturated {
        // Double the cheapest count, never above the provider's largest offered.
        let wanted = chosen.vcpus * 2.0;
        // Wanted count clamped to the provider's maximum before mapping to its list.
        let capped = match maximum_offered {
            Some(maximum) => wanted.min(maximum),
            None => wanted,
        };
        // Wanted count mapped onto the provider's offered counts.
        let target_candidate = if offered.is_empty() {
            capped
        } else {
            offered
                .iter()
                .copied()
                .find(|count| return *count >= capped)
                .or(maximum_offered)
                .unwrap_or(capped)
        };
        // Target, never below the cheapest size.
        let target = javascript_maximum(chosen.vcpus, target_candidate);
        // Neighbour already tried at the target size, when any.
        let neighbour = observation_at(observations, target);
        if target > chosen.vcpus && !neighbour_was_no_better(chosen, neighbour) {
            return (SizeChoiceReason::LargerNeighbour, target);
        }
    }
    // No move earned: the cheapest recorded size stands.
    return (SizeChoiceReason::CheapestRecord, chosen.vcpus);
}

/// What:
///     Choose one size from a job's run records and the provider's
///     offered sizes,
///     with its reason and its plain line.
/// Why:
///     The same records and catalogue must always answer the same size,
///     whoever rents the machine.
///
/// `records` are the job's records the caller already kept:
/// who read the record file's text and kept only this job's records
/// in it stands in this folder's top comment.
/// `provider_sizes` are the sizes the provider offers,
/// fetched by the caller,
/// empty when it has no fixed list.
/// `currency` is the currency to compare costs in,
/// or `None` for the newest usable record's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chooseSizeFromRunRecords({ currency, providerSizes, records });
/// ```
pub fn choose_size_from_records(
    records: &[RecordForSizeChoice],
    provider_sizes: &[ProviderSize],
    currency: Option<&str>,
) -> SizeChoice {
    // Runs that lost a process to the memory killer, whether they succeeded or not.
    let out_of_memory: Vec<&RecordForSizeChoice> = records
        .iter()
        .filter(|record| return is_run_that_ran_out_of_memory(record))
        .collect();
    // Records that succeeded, were measured and stated a cost.
    let usable: Vec<&RecordForSizeChoice> = records
        .iter()
        .filter(|record| return is_usable_record(record))
        .collect();
    // Currency compared in: the caller's, else the newest usable record's.
    let used_currency = currency
        .map(String::from)
        .or_else(|| {
            return usable
                .first()
                .and_then(|record| return record.cost.as_ref())
                .and_then(|cost| return cost.currency.clone());
        })
        .unwrap_or_default();
    // Usable records stated in that currency.
    let in_currency: Vec<&RecordForSizeChoice> = if used_currency.is_empty() {
        Vec::new()
    } else {
        usable
            .iter()
            .copied()
            .filter(|record| {
                return record
                    .cost
                    .as_ref()
                    .and_then(|cost| return cost.currency.as_deref())
                    == Some(used_currency.as_str());
            })
            .collect()
    };
    // No usable record in the compared currency: the default floors,
    // raised above any machine that lost a process to the memory killer.
    if in_currency.is_empty() {
        let memory_gib = javascript_maximum(
            DEFAULT_FLOOR_MEMORY_GIB,
            memory_floor_of(&[], out_of_memory.as_slice()),
        );
        let mut fallback = SizeChoice {
            vcpus: DEFAULT_FLOOR_VCPUS,
            memory_gib,
            reason: SizeChoiceReason::NoHistory,
            line: String::new(),
        };
        // Clause saying memory stands above the run that ran out of it.
        let memory_reason = if out_of_memory.is_empty() {
            ""
        } else {
            ", with more memory than the run that lost a process to the memory killer"
        };
        fallback.line = choice_line_of(&fallback, None, "", memory_reason);
        return fallback;
    }
    // One observation per observed processor count.
    let observations = observations_of(in_currency.as_slice());
    // Cheapest observation, the base of the next choice.
    let chosen = cheapest_observation(observations.as_slice());
    // Offered processor counts the provider's list states.
    let offered = offered_vcpus_of(provider_sizes);
    // Largest processor count the provider list offers, when it states any.
    let maximum_offered = offered.last().copied();
    // Selected reason and processor count.
    let (selected_reason, selected_vcpus) = selected_size_of(
        &chosen,
        observations.as_slice(),
        offered.as_slice(),
        maximum_offered,
    );
    // Records the chosen processor count was observed at,
    // else the cheapest observation's own.
    let chosen_indices: Vec<usize> = observation_at(observations.as_slice(), selected_vcpus)
        .map_or_else(
            || return chosen.record_indices.clone(),
            |item| return item.record_indices.clone(),
        );
    // Records of the chosen count.
    let chosen_records: Vec<&RecordForSizeChoice> = chosen_indices
        .iter()
        .map(|index| return in_currency[*index])
        .collect();
    // Records that say something about the memory the job needs:
    // the ones the choice rests on, and every run that ran out of it.
    let mut memory_records: Vec<&RecordForSizeChoice> = in_currency.clone();
    memory_records.extend(out_of_memory.iter().copied());
    // Memory floor the selected size asks for.
    let memory_gib = memory_floor_of(chosen_records.as_slice(), memory_records.as_slice());
    // Memory the chosen size's machines were made with,
    // median when several differed.
    let recorded_memory = median_memory_gib(chosen_records.as_slice());
    // Highest measured peak in gibibytes, for the line.
    let peak_gib = memory_records.iter().fold(0.0, |best, record| {
        return javascript_maximum(best, stated_peak_bytes(record));
    }) / BYTES_PER_GIBIBYTE;
    // Whether any run lost a process to the memory killer.
    let lost_to_memory = !out_of_memory.is_empty();
    // Memory explanation clause,
    // empty when the chosen size's own memory was enough.
    let memory_reason = if memory_gib <= recorded_memory {
        String::new()
    } else {
        let above = if lost_to_memory {
            " and above the run that lost a process to the memory killer"
        } else {
            ""
        };
        format!(
            ", memory raised to {} GiB to clear the highest measured peak {} GiB with headroom{}",
            javascript_number_text(memory_gib),
            javascript_to_fixed(peak_gib, 2),
            above
        )
    };
    // Choice before its line is built.
    let mut choice = SizeChoice {
        vcpus: selected_vcpus,
        memory_gib,
        reason: selected_reason,
        line: String::new(),
    };
    choice.line = choice_line_of(
        &choice,
        Some(&chosen),
        used_currency.as_str(),
        memory_reason.as_str(),
    );
    return choice;
}

/// What:
///     The recorded choice for one run-commit call,
///     when it applies.
/// Why:
///     A caller's own number always wins,
///     and a provider that rents no virtual machine
///     never takes a size from records.
///
/// The caller prints the choice line on standard error itself
/// and reads the record file's text itself,
/// keeping only the records of the job it named
/// (see this folder's top comment);
/// where it could not name the job it hands over no records.
/// It fetches the provider's offered sizes itself,
/// only when a usable record makes them matter
/// (`is_usable_record` over `records` answers that),
/// and hands an empty list when the fetch was refused
/// or no catalogue exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runCommitArgsWithRecordedSize({ args, job, recordedSize });
/// ```
pub fn recorded_size_for_call(
    named_vcpus: Option<f64>,
    named_memory_gib: Option<f64>,
    provider_rents_a_virtual_machine: bool,
    records: &[RecordForSizeChoice],
    provider_sizes: &[ProviderSize],
    currency: Option<&str>,
) -> Option<SizeChoice> {
    // The caller's own numbers, or a provider that rents no machine:
    // no recorded size applies and no line is printed.
    if !provider_rents_a_virtual_machine || named_vcpus.is_some() || named_memory_gib.is_some() {
        return None;
    }
    // Neither number named on a renting provider: the records choose.
    return Some(choose_size_from_records(records, provider_sizes, currency));
}
