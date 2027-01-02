//! What:
//!     Formatting the one summary line after a run and the optional size-advice line.
//! Why:
//!     The person reads what the run used and what size the next run should try.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! buildRunSummaryLine({ cost, created, provider, usage }); buildRunSizeAdviceLine({ size, usage }); formatCost(cost);
//! ```

/// Import JavaScript's plain number spelling.
/// What:
///     `javascript_number_text` writes a number as `String(value)` does.
///     Its sibling `format!` writes large numbers without JavaScript's exponent.
/// Why:
///     The summary names virtual CPU counts with `String`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(value);
/// ```
use crate::numbers_as_javascript_writes_them::javascript_number_text;
/// Import JavaScript's fixed-decimal number formatting.
/// What:
///     `javascript_to_fixed` writes a number as `toFixed` does.
///     Its sibling `format!` rounds exact ties to even,
/// where JavaScript rounds them away from zero.
/// Why:
///     Every time,
/// processor count,
/// memory amount and cost in the summary prints with fixed decimals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.toFixed(decimals);
/// ```
use crate::numbers_as_javascript_writes_them::javascript_to_fixed;
/// Import the machine facts the create answered.
/// What:
///     `CreatedMachineFacts` and `HourlyPrice` hold the kind,
/// rental,
/// size and price.
///     Their sibling is the whole `CreatedMachine`,
/// which carries fields the report never reads.
/// Why:
///     The summary names the kind,
/// rental,
/// size and cost from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CreatedMachine, RunMachineHourlyPrice } from '../types.ts';
/// ```
use crate::what_a_run_used_and_cost::machine_facts::{
    CreatedMachineFacts,
    HourlyPrice,
    RunMachineSize,
};
/// Import the measured usage.
/// What:
///     `RunUsage` holds the spans,
/// processors,
/// memory and kills the report prints.
///     Its sibling is the raw guest reading,
/// which lacks the host create time and averages.
/// Why:
///     The summary line and the advice line both read the combined usage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunUsage } from './run-usage.ts';
/// ```
use crate::what_a_run_used_and_cost::run_usage::RunUsage;

/// What:
///     Share of rented processors the average must reach for a larger size to be offered.
/// Why:
///     The owner's "kept nearly all processors busy for most of its time".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pub(crate) const LARGER_SIZE_AVERAGE_SHARE = 0.8;
/// ```
const LARGER_SIZE_AVERAGE_SHARE: f64 = 0.8;

/// What:
///     Share of rented processors the highest use must stay at or below for a smaller size to be offered.
/// Why:
///     The owner's "at most half were ever busy".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pub(crate) const SMALLER_SIZE_HIGHEST_SHARE = 0.5;
/// ```
const SMALLER_SIZE_HIGHEST_SHARE: f64 = 0.5;

/// What:
///     Seconds after the command is named when its wrapper spent long enough finishing to name it.
/// Why:
///     Measured sync and wrapper spans after a command were 0.02 to 0.63 seconds in prepared-template runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AFTER_COMMAND_NOTABLE_SECONDS = 1;
/// ```
const AFTER_COMMAND_NOTABLE_SECONDS: f64 = 1.0;

/// What:
///     Decimals the summary prints seconds with.
/// Why:
///     Times are readable to hundredths of a second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECOND_DECIMALS = 2;
/// ```
const SECOND_DECIMALS: usize = 2;

/// What:
///     Decimals the summary prints processor counts with.
/// Why:
///     Processor counts are readable to hundredths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROCESSOR_DECIMALS = 2;
/// ```
const PROCESSOR_DECIMALS: usize = 2;

/// What:
///     Decimals the summary prints memory in gibibytes with.
/// Why:
///     Memory is readable to hundredths of a gibibyte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEMORY_DECIMALS = 2;
/// ```
const MEMORY_DECIMALS: usize = 2;

/// What:
///     Bytes in one gibibyte,
///     for the summary's memory clause.
/// Why:
///     The usage measures peak memory in bytes and the summary prints gibibytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BYTES_PER_GIBIBYTE = 1_073_741_824;
/// ```
const BYTES_PER_GIBIBYTE: f64 = 1_073_741_824.0;

/// What:
///     Dollars the summary prints costs with when they are small.
/// Why:
///     A cost under one cent keeps six decimals so a tiny run does not print as zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COST_DECIMALS = 6;
/// ```
const COST_DECIMALS: usize = 6;

/// What:
///     Dollars the summary prints costs with when they are at least one cent.
/// Why:
///     A larger cost needs only four decimals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LARGE_COST_DECIMALS = 4;
/// ```
const LARGE_COST_DECIMALS: usize = 4;

/// What:
///     Cost amount below which the summary prints more decimals.
/// Why:
///     One cent is the threshold between the two cost widths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SMALL_COST_USD = 0.01;
/// ```
const SMALL_COST_USD: f64 = 0.01;

/// What:
///     Format a cost amount in the currency it was priced in.
/// Why:
///     The summary and the record print the cost the create priced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// formatCost({ amount, currency });
/// ```
fn format_cost(
    amount: f64,
    currency: &str,
) -> String {
    // Decimals kept for this amount.
    let decimals = if amount > 0.0 && amount < SMALL_COST_USD {
        COST_DECIMALS
    } else {
        LARGE_COST_DECIMALS
    };
    return format!("{} {currency}", javascript_to_fixed(amount, decimals));
}

/// What:
///     Name the kind of machine a provider makes when the created machine named none.
/// Why:
///     A created machine that did not name its kind is a container for the container provider words the caller hands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// kindOfProvider(provider);
/// ```
pub(crate) fn kind_of_provider(
    provider: &str,
    container_providers: &[&str],
) -> String {
    if container_providers.contains(&provider) {
        return String::from("container");
    }
    return String::from("virtual-machine");
}

/// What:
///     The label and seconds of the longest measured setup part.
/// Why:
///     A setup slower than the command names its longest part so the person knows where time went.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// longestSetupPartOf(usage);
/// ```
fn longest_setup_part_of(usage: &RunUsage) -> Option<(&'static str, f64)> {
    if usage.setup_seconds <= usage.command_seconds {
        return None;
    }
    // Measured parts, omitting those the guest did not mark.
    let mut parts: Vec<(&'static str, f64)> = vec![(
        "asking, booting and first connection",
        usage.machine_create_seconds,
    )];
    if let Some(seconds) = usage.checkout_seconds {
        parts.push(("checkout", seconds));
    }
    if let Some(seconds) = usage.tools_seconds {
        parts.push(("tools", seconds));
    }
    // Part with the largest measured duration, starting from the setup row itself.
    let mut best: (&'static str, f64) = ("setup", 0.0);
    for part in parts {
        if part.1 > best.1 {
            best = part;
        }
    }
    return Some(best);
}

/// What:
///     Build the one summary line after a run.
/// Why:
///     The person reads one line naming the machine,
///     times,
///     cost,
///     processors and peak memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// buildRunSummaryLine({ cost, created, provider, usage });
/// ```
pub(crate) fn build_run_summary_line(
    cost: Option<&HourlyPrice>,
    created: &CreatedMachineFacts,
    provider: &str,
    usage: &RunUsage,
    container_providers: &[&str],
) -> String {
    // Kind of machine the run used.
    let kind = created
        .machine_kind
        .clone()
        .unwrap_or_else(|| return kind_of_provider(provider, container_providers));
    // Size facts the create knew.
    let empty_size = RunMachineSize {
        vcpus: None,
        memory_gib: None,
        name: None,
        hourly_price: None,
    };
    let size = created.size.as_ref().unwrap_or(&empty_size);
    // Size words, naming every number the create knew.
    let mut size_parts: Vec<String> = Vec::new();
    if let Some(vcpus) = size.vcpus {
        size_parts.push(format!("{} vCPUs", javascript_number_text(vcpus)));
    }
    if let Some(memory) = size.memory_gib {
        size_parts.push(format!(
            "{} GiB",
            javascript_to_fixed(memory, MEMORY_DECIMALS)
        ));
    }
    if let Some(name) = &size.name {
        size_parts.push(name.clone());
    }
    // Joined size words.
    let size_words = size_parts.join(", ");
    // Processors clause, naming the rented count when known.
    let rented_words = match size.vcpus {
        Some(vcpus) => format!(" of {}", javascript_number_text(vcpus)),
        None => String::new(),
    };
    // Memory peak in gibibytes.
    let peak_gib = usage.peak_memory_bytes / BYTES_PER_GIBIBYTE;
    // Clause naming the longest setup part, empty when there is none.
    let longest_setup_clause = match longest_setup_part_of(usage) {
        Some((label, seconds)) => format!(
            "; longest setup part: {label} {} s",
            javascript_to_fixed(seconds, SECOND_DECIMALS)
        ),
        None => String::new(),
    };
    // Clause naming a notable span after the command ended, such as a slow sync.
    let after_command_clause = match (usage.sync_seconds, usage.after_command_seconds) {
        (Some(sync), _other) if sync >= AFTER_COMMAND_NOTABLE_SECONDS => format!(
            "; sync before template save {} s",
            javascript_to_fixed(sync, SECOND_DECIMALS)
        ),
        (None, Some(after)) if after >= AFTER_COMMAND_NOTABLE_SECONDS => format!(
            "; after command {} s",
            javascript_to_fixed(after, SECOND_DECIMALS)
        ),
        (Some(_sync), Some(after)) if after >= AFTER_COMMAND_NOTABLE_SECONDS => format!(
            "; after command {} s",
            javascript_to_fixed(after, SECOND_DECIMALS)
        ),
        _other => String::new(),
    };
    // Rental clause, empty when the machine was not rented through a provider word.
    let rental_clause = match &created.rental {
        Some(rental) => format!(", rented as {rental}"),
        None => String::new(),
    };
    // Size clause, empty when the create knew no size number.
    let size_clause = if size_words.is_empty() {
        String::new()
    } else {
        format!(", {size_words}")
    };
    // Cost clause.
    let cost_clause = match cost {
        Some(price) => format_cost(price.amount, price.currency.as_str()),
        None => String::from("unknown"),
    };
    return format!(
        "mvm: ran on {provider}: {kind}{rental_clause}{size_clause}; setup {} s, command {} s{after_command_clause}; cost {cost_clause}; processors average {}{rented_words}, highest over a minute {}{rented_words}; peak memory {} GiB{longest_setup_clause}",
        javascript_to_fixed(usage.setup_seconds, SECOND_DECIMALS),
        javascript_to_fixed(usage.command_seconds, SECOND_DECIMALS),
        javascript_to_fixed(usage.average_processors, PROCESSOR_DECIMALS),
        javascript_to_fixed(usage.highest_processors, PROCESSOR_DECIMALS),
        javascript_to_fixed(peak_gib, MEMORY_DECIMALS),
    );
}

/// What:
///     Build the optional second line naming the size to try next time.
/// Why:
///     The numbers measured justify a larger or smaller size only at the fixed thresholds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// buildRunSizeAdviceLine({ size, usage });
/// ```
pub(crate) fn build_run_size_advice_line(
    size: Option<&RunMachineSize>,
    usage: &RunUsage,
) -> Option<String> {
    // Rented processor count, absent when unknown.
    let vcpus = size.and_then(|size_facts| return size_facts.vcpus)?;
    if vcpus < 1.0 {
        return None;
    }
    if usage.average_processors >= vcpus * LARGER_SIZE_AVERAGE_SHARE {
        // Next larger virtual CPU count to try.
        let larger = vcpus * 2.0;
        return Some(format!(
            "mvm: try a larger size next time (about {} vCPUs): the command kept nearly all {} rented vCPUs busy for most of its time, so a larger size would likely cost no more; one run at one size is no proof",
            javascript_number_text(larger),
            javascript_number_text(vcpus),
        ));
    }
    if usage.highest_processors <= vcpus * SMALLER_SIZE_HIGHEST_SHARE && vcpus > 1.0 {
        // Next smaller virtual CPU count to try.
        let smaller = 1.0_f64.max((vcpus / 2.0).floor());
        return Some(format!(
            "mvm: try a smaller size next time (about {} vCPUs): at most half of the {} rented vCPUs were ever busy, so a smaller size would cost less; one run at one size is no proof",
            javascript_number_text(smaller),
            javascript_number_text(vcpus),
        ));
    }
    return None;
}
