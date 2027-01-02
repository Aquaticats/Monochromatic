//! What:
//!     Building the report lines and the record of one finished run,
//!     and exposing the printed lines and the record to the caller.
//! Why:
//!     The caller prints the lines and saves the record,
//!     while this folder only calculates both from the measured text and facts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! buildRunReport({ ... }); buildRunReportFromUsage({ ... });
//! ```

/// Import the guest metrics text parser.
/// What:
///     `parse_guest_metrics` reads the metrics file's key=value text.
///     Its sibling is a reading already parsed,
/// which the caller has only after parsing.
/// Why:
///     The report from metrics text is built only when the text is a readable version-one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseGuestMetrics(metricsText);
/// ```
use crate::what_a_run_used_and_cost::guest_metrics_parsing::parse_guest_metrics;
/// Import the job identity the record stores.
/// What:
///     `RunJob` holds the repository,
/// package folder and normalized command.
///     Its sibling is the job key,
/// which names the record file.
/// Why:
///     The built record carries the job of the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunJob } from './job.ts';
/// ```
use crate::what_a_run_used_and_cost::job::RunJob;
/// Import the machine facts the create answered.
/// What:
///     `CreatedMachineFacts` holds the kind,
/// rental and size facts.
///     Its sibling is the whole `CreatedMachine`,
/// which carries fields the report never reads.
/// Why:
///     The report reads the machine's kind,
/// rental,
/// size and hourly price from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CreatedMachine } from '../types.ts';
/// ```
use crate::what_a_run_used_and_cost::machine_facts::{
    CreatedMachineFacts,
    HourlyPrice,
    RecordSize,
};
/// Import the record store's record and version.
/// What:
///     `RunRecord`,
/// `RUN_RECORD_VERSION` and `run_record_file_name` name the record shape and file.
///     Their sibling is the file text,
/// which the caller writes around this record.
/// Why:
///     The built report returns the record today's program saves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RUN_RECORD_VERSION, type RunRecord } from './run-record-store.ts';
/// ```
use crate::what_a_run_used_and_cost::run_record_shape::{
    RUN_RECORD_VERSION,
    RunRecord,
};
/// Import the summary,
/// advice and provider-kind formatting.
/// What:
///     `build_run_summary_line`,
/// `build_run_size_advice_line` and `kind_of_provider` format the report.
///     Their sibling is the raw usage,
/// which carries none of the printed words.
/// Why:
///     The report returns the one summary line and the optional advice line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildRunSizeAdviceLine, buildRunSummaryLine } from './run-summary-lines.ts';
/// ```
use crate::what_a_run_used_and_cost::run_summary_lines::{
    build_run_size_advice_line,
    build_run_summary_line,
    kind_of_provider,
};
/// Import the usage arithmetic.
/// What:
///     `RunUsage` holds the combined measured usage and `run_usage_from_guest_metrics` builds it.
///     Its siblings are the guest reading and the host create time,
/// its two inputs.
/// Why:
///     The report reads the usage from the metrics text and the host create time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runUsageFromGuestMetrics, type RunUsage } from './run-usage.ts';
/// ```
use crate::what_a_run_used_and_cost::run_usage::{
    RunUsage,
    run_usage_from_guest_metrics,
};

/// What:
///     Seconds in an hour,
///     the unit hourly prices are stated in.
/// Why:
///     The run's cost is the hourly price times its billable seconds over an hour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECONDS_PER_HOUR = 3600;
/// ```
const SECONDS_PER_HOUR: f64 = 3600.0;

/// What:
///     One finished run's built lines and saved record.
/// Why:
///     The caller prints the lines and saves the record without rebuilding either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BuiltRunReport = { adviceLine?: string; record: RunRecord; summaryLine: string };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct BuiltRunReport {
    /// Optional second line suggesting another size.
    pub advice_line: Option<String>,
    /// Record the run saves.
    pub record: RunRecord,
    /// One summary line the run prints.
    pub summary_line: String,
}

/// What:
///     Build the report lines and record from usage already combined.
/// Why:
///     Both callers that parse metrics and callers that already have usage share this one builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// buildRunReportFromUsage({ created, date, job, provider, status, usage });
/// ```
pub fn build_run_report_from_usage(
    created: &CreatedMachineFacts,
    job: &RunJob,
    provider: &str,
    status: f64,
    usage: &RunUsage,
    date: &str,
    container_providers: &[&str],
) -> BuiltRunReport {
    // Size facts the create knew.
    let size = created.size.as_ref();
    // Seconds billed: setup, command and the span after the command.
    let billable_seconds =
        usage.setup_seconds + usage.command_seconds + usage.after_command_seconds.unwrap_or(0.0);
    // Cost at the create's hourly price for the billable seconds.
    let cost = size.and_then(|size_facts| {
        return size_facts.hourly_price.as_ref().map(|hourly| {
            return HourlyPrice {
                amount: hourly.amount * (billable_seconds / SECONDS_PER_HOUR),
                currency: hourly.currency.clone(),
            };
        });
    });
    // One summary line the run prints.
    let summary_line =
        build_run_summary_line(cost.as_ref(), created, provider, usage, container_providers);
    // Optional size advice line.
    let advice_line = build_run_size_advice_line(size, usage);
    // The record's kind, from the create else from the provider word.
    let kind = match &created.machine_kind {
        Some(machine_kind) => machine_kind.clone(),
        None => kind_of_provider(provider, container_providers),
    };
    return BuiltRunReport {
        advice_line,
        summary_line,
        record: RunRecord {
            command_seconds: usage.command_seconds,
            cost,
            date: String::from(date),
            job: job.clone(),
            kind,
            provider: String::from(provider),
            rental: created.rental.clone(),
            size: size.map(|size_facts| {
                return RecordSize {
                    vcpus: size_facts.vcpus,
                    memory_gib: size_facts.memory_gib,
                    name: size_facts.name.clone(),
                };
            }),
            setup_seconds: usage.setup_seconds,
            status,
            usage: usage.clone(),
            version: RUN_RECORD_VERSION as u64,
        },
    };
}

/// What:
///     Build the report lines and record from the guest metrics text and host facts.
/// Why:
///     The caller holds the metrics file's text and the machine's create time,
///     and needs the report or nothing when the text is unreadable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// buildRunReport({ created, date, job, machineCreateMilliseconds, metricsText, provider, status });
/// ```
pub fn build_run_report(
    created: &CreatedMachineFacts,
    job: &RunJob,
    provider: &str,
    status: f64,
    machine_create_milliseconds: f64,
    metrics_text: &str,
    date: &str,
    container_providers: &[&str],
) -> Option<BuiltRunReport> {
    let reading = parse_guest_metrics(metrics_text)?;
    let usage = run_usage_from_guest_metrics(&reading, machine_create_milliseconds / 1000.0);
    return Some(build_run_report_from_usage(
        created,
        job,
        provider,
        status,
        &usage,
        date,
        container_providers,
    ));
}
