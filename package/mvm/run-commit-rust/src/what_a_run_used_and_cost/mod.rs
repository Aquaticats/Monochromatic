//! What a run used of its machine and what it cost:
//! the numbers the machine measured,
//! the line that sums them up,
//! and the record kept for the next choice of a size.
//!
//! It replaces `package/mvm/cli/src/backend/run-report/run-report.ts` and the files beside it that the plan lists.
//! Piece 9b of the plan.
//! Nothing here reads a file,
//! starts a program,
//! asks a clock or reads an environment variable;
//! every outside fact comes in as an argument.
//! File reading,
//! printing and saving stay with the caller.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `numbers.rs`:
//!   JavaScript number spelling and fixed decimals for the lines and the record text.
//! - `machine_facts.rs`:
//!   the price,
//!   size and machine facts a create already knows.
//! - `command_spans.rs`:
//!   splitting one guest reading into command,
//!   after-command and flush spans.
//! - `guest_processor_ticks.rs`:
//!   converting `/proc/stat` ticks into processor seconds.
//! - `memory_kill_counts.rs`:
//!   reading the guest's memory-kill counts and their growth.
//! - `memory_kill_line.rs`:
//!   the one plain line printed when a process died for memory.
//! - `guest_metrics_parsing.rs`:
//!   reading the guest metrics file into the fields it states.
//! - `run_usage.rs`:
//!   combining one guest reading with the host's create time into the run's usage.
//! - `run_summary_lines.rs`:
//!   the summary line,
//!   the cost clause,
//!   the size advice and the provider kind.
//! - `command_normalising.rs`:
//!   removing commit hashes and temporary machine names from a command line.
//! - `job.rs`:
//!   naming the job and a run's record file key,
//!   and anonymizing a remote URL.
//! - `run_record_shape.rs`:
//!   the record shape,
//!   its version and the kept count.
//! - `record_as_json.rs`:
//!   writing a record as the JSON object a record file stores.
//! - `run_record_store.rs`:
//!   the record shape,
//!   its file name,
//!   filtering a file's text to one job's records,
//!   and the whole updated file text.
//! - `run_report.rs`:
//!   building the report lines and record from measured text or usage.

/// Removing commit hashes and temporary machine names from a command line.
pub mod command_normalising;
/// The command,
/// after-command and flush spans of one guest reading.
pub mod command_spans;
/// Reading the guest metrics file into the fields it states.
pub mod guest_metrics_parsing;
/// Converting `/proc/stat` ticks into processor seconds.
pub mod guest_processor_ticks;
/// The job a run belongs to and its record file key.
pub mod job;
/// The price,
/// size and machine facts a create already knows.
pub mod machine_facts;
/// Reading the guest's memory-kill counts and their growth.
pub mod memory_kill_counts;
/// The plain line printed when a process died for memory.
pub mod memory_kill_line;
/// JavaScript number spelling for the lines and the record text.
pub mod numbers;
/// Writing a record as the JSON object a record file stores.
pub mod record_as_json;
/// The record shape and the version and kept count beside it.
pub mod run_record_shape;
/// The record shape,
/// its file name and its whole file text.
pub mod run_record_store;
/// Building the report lines and record of one finished run.
pub mod run_report;
/// The summary line,
/// cost clause and size advice.
pub mod run_summary_lines;
/// Combining one guest reading with the host create time into the run's usage.
pub mod run_usage;

/// Placeholder a normalized command carries where a commit hash stood.
pub use command_normalising::COMMIT_PLACEHOLDER;
/// Placeholder a normalized command carries where a temporary machine name stood.
pub use command_normalising::MACHINE_PLACEHOLDER;
/// Remove commit hashes and temporary machine names from a command line.
pub use command_normalising::normalised_command;
/// Splitting one guest reading into command,
/// after-command and flush spans.
pub use command_spans::{
    CommandSpans,
    command_spans_of,
    seconds_from_milliseconds,
};
/// Format version the guest writes on the first line of its metrics file.
pub use guest_metrics_parsing::GUEST_METRICS_VERSION;
/// What one guest metrics file states,
/// after parsing.
pub use guest_metrics_parsing::GuestMetricsReading;
/// Parse the metrics file a guest script wrote.
pub use guest_metrics_parsing::parse_guest_metrics;
/// Processor seconds from `/proc/stat` ticks.
pub use guest_processor_ticks::busy_tick_seconds_of;
/// Identity of one job a run belongs to.
pub use job::RunJob;
/// The anonymous URL of a configured remote,
/// without credentials,
/// query or fragment.
pub use job::anonymous_remote_url_of;
/// Stable file key of one job.
pub use job::job_key_of;
/// The job identity of one run from folder,
/// command and Git answers.
pub use job::job_of_run;
/// Machine facts the create answered that a report reads.
pub use machine_facts::CreatedMachineFacts;
/// One hourly price in the currency its provider stated.
pub use machine_facts::HourlyPrice;
/// Size facts a saved record keeps.
pub use machine_facts::RecordSize;
/// The size and price facts of one created machine.
pub use machine_facts::RunMachineSize;
/// The two memory-kill counts a metrics file carried.
pub use memory_kill_counts::MemoryKillCounts;
/// Read the two memory-kill counts from metrics text.
pub use memory_kill_counts::memory_kill_counts_from_metrics;
/// How many memory kills the command added.
pub use memory_kill_counts::memory_kills_of;
/// Build the plain line printed when a process died for memory.
pub use memory_kill_line::memory_kill_line_if_any;
/// Write a number as JavaScript's `String(value)` does.
pub use numbers::javascript_to_string;
/// Record format version written into each file.
pub use run_record_shape::RUN_RECORD_VERSION;
/// Newest records kept per job.
pub use run_record_shape::RUN_RECORDS_KEPT_PER_JOB;
/// One run's saved record.
pub use run_record_shape::RunRecord;
/// The records of one job in a record file's text.
pub use run_record_store::records_from_text;
/// The file name one job's records are stored in.
pub use run_record_store::run_record_file_name;
/// The whole record file text after adding one record.
pub use run_record_store::updated_record_file_text;
/// One finished run's built lines and saved record.
pub use run_report::BuiltRunReport;
/// Build the report lines and record from the guest metrics text.
pub use run_report::build_run_report;
/// Build the report lines and record from usage already combined.
pub use run_report::build_run_report_from_usage;
/// Build the optional line naming the size to try next time.
pub use run_summary_lines::build_run_size_advice_line;
/// Build the one summary line after a run.
pub use run_summary_lines::build_run_summary_line;
/// Format a cost amount in the currency it was priced in.
pub use run_summary_lines::format_cost;
/// Seconds in the window whose highest average processor count the guest reports.
pub use run_usage::PROCESSOR_PEAK_WINDOW_SECONDS;
/// One run's measured usage.
pub use run_usage::RunUsage;
/// Combine one guest reading with the host's machine-create duration.
pub use run_usage::run_usage_from_guest_metrics;
