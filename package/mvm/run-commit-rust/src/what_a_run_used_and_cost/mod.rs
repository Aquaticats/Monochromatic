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
//!   lenient readers of stored JSON numbers and texts.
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
//!   naming the job and a run's record file key.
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
//!
//! The JavaScript number writers come from the crate's `numbers_as_javascript_writes_them` folder,
//! and the SHA-256 hexadecimal text from the crate's `sha256_text` folder.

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
/// Lenient readers of stored JSON numbers and texts.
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

/// What one guest metrics file states,
/// after parsing.
pub use guest_metrics_parsing::GuestMetricsReading;
/// Parse the metrics file a guest script wrote.
pub use guest_metrics_parsing::parse_guest_metrics;
/// Identity of one job a run belongs to.
pub use job::RunJob;
/// The job identity of one run from folder,
/// command and the finished repository word.
pub use job::job_of_run;
/// Machine facts the create answered that a report reads.
pub use machine_facts::CreatedMachineFacts;
/// One hourly price in the currency its provider stated.
pub use machine_facts::HourlyPrice;
/// Size facts a saved record keeps.
pub use machine_facts::RecordSize;
/// The size and price facts of one created machine.
pub use machine_facts::RunMachineSize;
/// Build the plain line printed when a process died for memory.
pub use memory_kill_line::memory_kill_line_if_any;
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
/// Build the report lines and record from usage already combined.
pub use run_report::build_run_report_from_usage;
/// One run's measured usage.
pub use run_usage::RunUsage;
/// Combine one guest reading with the host's machine-create duration.
pub use run_usage::run_usage_from_guest_metrics;
