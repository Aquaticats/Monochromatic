//! Answers the wrapper's own read-only Git queries from files.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `query_request_answer_and_context.rs`:
//!   what the in-process Git queries share:
//!   the request,
//!   the answer,
//!   the parsed command line and the query context.
//! - `the_configuration_listing_and_a_remote_address.rs`:
//!   the two answers that read only the configuration:
//!   the merged listing and the address of a remote.
//! - `reference_and_configuration_answers.rs`:
//!   in-process repository reads:
//!   answers for the reference command lines.
//! - `quiet_diff_index_answer.rs`:
//!   in-process repository reads:
//!   the exit status of `diff-index --cached --quiet`.
//! - `the_environment_and_config_a_content_answer_needs.rs`:
//!   the environment and the configuration a content answer needs to be plain,
//!   and the proof that no configuration file Git reads moves the answer.
//! - `the_answers_about_the_index_and_the_working_tree.rs`:
//!   in-process repository reads:
//!   the staged and unmerged listings and the two cached differences.
//! - `the_answers_about_commits_trees_and_objects.rs`:
//!   in-process repository reads:
//!   the tree and commit listings and the batch of object contents.
//! - `answers_to_the_wrappers_own_git_queries.rs`:
//!   in-process repository reads:
//!   the one entry point that gives each exact read-only command line its answer.
//! - `trying_in_process_answers_first.rs`:
//!   in-process repository reads:
//!   the two runner entry points that try the answers before starting Git.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // answering_questions_without_starting_git/index.ts: one `export * from './file'` per module below.
//! ```
/// The Git starts of the layout questions for a user whose own file holds `core.fsmonitor = true`;
///  never part of the release executable.
#[cfg(test)]
#[cfg(unix)]
mod reader_fsmonitor_tests;

/// In-process repository reads:
/// the one entry point that gives each exact read-only command line its answer.
#[cfg(unix)]
pub mod answers_to_the_wrappers_own_git_queries;

/// The environment and the configuration a content answer needs to be plain,
/// and the proof that no configuration file Git reads moves the answer.
#[cfg(unix)]
pub mod the_environment_and_config_a_content_answer_needs;

/// In-process repository reads:
/// the staged and unmerged listings and the two cached differences.
#[cfg(unix)]
pub mod the_answers_about_the_index_and_the_working_tree;

/// In-process repository reads:
/// the tree and commit listings and the batch of object contents.
#[cfg(unix)]
pub mod the_answers_about_commits_trees_and_objects;

/// What the in-process Git queries share:
/// the request,
/// the answer,
/// the parsed command line and the query context.
pub mod query_request_answer_and_context;

/// The two answers that read only the configuration:
/// the merged listing and the address of a remote.
#[cfg(unix)]
pub mod the_configuration_listing_and_a_remote_address;

/// In-process repository reads:
/// answers for the reference command lines.
#[cfg(unix)]
pub mod reference_and_configuration_answers;

/// In-process repository reads:
/// the exit status of `diff-index --cached --quiet`.
#[cfg(unix)]
pub mod quiet_diff_index_answer;

/// In-process repository reads:
/// the two runner entry points that try the answers before starting Git.
pub mod trying_in_process_answers_first;
