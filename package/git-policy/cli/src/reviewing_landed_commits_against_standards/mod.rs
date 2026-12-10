//! What:
//!  The standards-review shadow run:
//!  its request,
//!  the patch it covers,
//!  its one HTTPS call and the result it appends.
//! Why:
//!  The review is optional and self-contained,
//!  so its modules sit together.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `changed_line_spans_of_a_file.rs`:
//!   Reading one file's changed new-side line spans out of a `git show --patch` text,
//!   so the review.
//! - `standards_review_client_failure_words.rs`
//! - `standards_review_client_name_lookup_on_the_blocking_pool.rs`:
//!   The name lookup of the standards-review call,
//!   run on the blocking pool through `run_blocking_job`.
//! - `standards_review_run_containment.rs`
//! - `text_rules_of_the_review_log.rs`:
//!   The few text behaviors of the standards-review log that JavaScript defines and Rust does not share.
//! - `request_body_of_a_review.rs`:
//!   The Decisions API request body the standards-review shadow run sends,
//!   and the reading of the.
//! - `which_commits_get_a_review.rs`:
//!   The pure part of the standards-review shadow run:
//!   which landed commits get an entry,
//!   and the capped.
//! - `git_reads_of_a_review.rs`:
//!   The Git reads of the standards-review shadow run,
//!   in as few real-Git starts as the data allows:
//!   one.
//! - `review_log_entries.rs`:
//!   The log entries of the standards-review shadow run,
//!   rendered as the root `mise.toml` task.
//! - `standards_review_append.rs`
//! - `the_one_https_call_of_a_review.rs`:
//!   The one HTTPS call of the standards-review shadow run,
//!   made in-process on `hyper` and the process's.
//! - `standards_review_run_options.rs`
//! - `standards_review_run_gateway_step.rs`
//! - `running_a_review_end_to_end.rs`:
//!   The standards-review shadow run,
//!   end to end and in-process:
//!   classify the landed commit's names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // standards_review/index.ts: one `export * from './file'` per module below.
//! ```

/// The standards-review shadow run:
/// JavaScript text behaviors the log depends on (UTF-16 lengths,
/// number text).
pub mod text_rules_of_the_review_log;

/// The standards-review shadow run:
/// a file's changed old-side ranges read from the patch.
pub mod changed_line_spans_of_a_file;

/// The standards-review shadow run:
/// which commits get an entry,
/// and the capped model input.
pub mod which_commits_get_a_review;

/// The standards-review shadow run:
/// the Decisions API request body and the answer reading.
pub mod request_body_of_a_review;

/// The standards-review shadow run:
/// log entry rendering and appending.
pub mod review_log_entries;

/// The standards-review shadow run:
/// the words a failed call is named with,
/// with every cause below it.
pub mod standards_review_client_failure_words;

/// The standards-review shadow run:
/// the in-process HTTPS call to the decisions gateway,
/// with a total deadline.
pub mod the_one_https_call_of_a_review;

/// The standards-review shadow run:
/// the name lookup of the call,
/// on the blocking pool.
pub mod standards_review_client_name_lookup_on_the_blocking_pool;

/// The standards-review shadow run:
/// the two real-Git reads (patch and file texts) of a landed commit.
pub mod git_reads_of_a_review;

/// The standards-review shadow run,
/// end to end,
/// and its bounded runner.
/// Nothing calls it yet.
pub mod running_a_review_end_to_end;

/// The standards-review shadow run:
/// the variables a person sets,
/// the options they give,
/// and the two shapes a caller supplies.
pub mod standards_review_run_options;

/// The standards-review shadow run:
/// the one gateway call of a review,
/// its verdict and its failure sentence.
pub mod standards_review_run_gateway_step;

/// The standards-review shadow run:
/// the runner that contains one review,
/// what it answers,
/// and the two ways of waiting for it.
pub mod standards_review_run_containment;

/// A loopback HTTP server for the standards-review tests;
/// never in the release build.
#[cfg(test)]
pub(crate) mod standards_review_mock;

/// The standards-review shadow run:
/// appending an entry to the shared log without a lock,
/// once per commit,
/// with repair.
pub mod standards_review_append;
