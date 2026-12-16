//! Loads each file a commit would save,
//! from the index,
//! the commit before it or a prepared copy.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `blob_batch.rs`:
//!   loading many blobs through one `git cat-file --batch`.
//! - `failures_of_reading_candidates.rs`:
//!   the one failure type of the candidate layer and its closed list of causes.
//! - `object_names_and_modes.rs`:
//!   validated Git object names and the file modes a candidate can carry.
//! - `reading_a_cat_file_batch_reply.rs`:
//!   pure framing of one `git cat-file --batch` reply.
//! - `paths_per_git_command.rs`:
//!   how many paths one Git command of the candidate layer names at a time.
//! - `files_marked_not_text.rs`:
//!   which candidate paths have their `text` Git attribute unset,
//!   read from the state the candidates were listed from.
//! - `git_runs_of_a_prediction.rs`:
//!   the Git runs of a prediction:
//!   one captured command with its failures,
//!   and the path of the real index.
//! - `private_copy_of_the_index.rs`:
//!   a private,
//!   timestamp-preserving copy of the real index,
//!   removed when dropped.
//! - `one_long_lived_cat_file_process.rs`:
//!   the long-lived object reader that answers every blob read of an invocation.
//! - `candidate_reader_the_read_ahead.rs`:
//!   the reader's read-ahead:
//!   request lines sent in windows,
//!   and one reply read for each of them.
//! - `candidate_reader_what_one_reply_leaves.rs`:
//!   what one reply leaves behind,
//!   its bytes or the failure its header and content carry.
//! - `reading_diff_records.rs`:
//!   pure parsing of raw NUL-delimited changed-path records.
//! - `reading_stage_records.rs`:
//!   pure parsing of `git ls-files --stage` records and the delta between two index states.
//! - `reading_tree_listings.rs`:
//!   the files of a commit's tree with their modes and objects.
//! - `one_candidate_version.rs`:
//!   immutable candidate versions:
//!   identity,
//!   pathname,
//!   mode,
//!   change and object per path.
//! - `owner_of_candidate_versions.rs`:
//!   per-invocation listing,
//!   lazy bytes and invalidation of candidate versions.
//! - `candidate_store_listings.rs`:
//!   the listings a caller asks the store for and the Git commands behind them.
//! - `candidate_prediction_listings.rs`:
//!   the listings one prediction makes:
//!   the changed paths `git add` would stage,
//!   the selected worktree files and the staged index entries.
//! - `candidates_that_need_a_private_index.rs`:
//!   what `git add` would stage,
//!   and the worktree files a direct command selects.
//! - `listings_of_one_commits_tree.rs`:
//!   the listings of one commit's tree,
//!   of the parents of a set of commits and of a tree's blobs,
//!   as a second block of operations of the candidate store.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_the_bytes_a_commit_would_save/index.ts: one `export * from './file'` per module below.
//! ```
/// The one failure type of the candidate layer and its closed list of causes.
pub mod failures_of_reading_candidates;

/// Validated Git object names and the file modes a candidate can carry.
pub mod object_names_and_modes;

/// Pure framing of one `git cat-file --batch` reply.
pub mod reading_a_cat_file_batch_reply;

/// Pure parsing of raw NUL-delimited changed-path records.
pub mod reading_diff_records;

/// The long-lived object reader that answers every blob read of an invocation.
pub mod one_long_lived_cat_file_process;

/// The reader's read-ahead:
///  request lines sent in windows,
///  and one reply read for each of them.
pub mod candidate_reader_the_read_ahead;

/// What one reply leaves behind:
///  its bytes remembered under the object's name,
///  or the failure its header and content carry.
pub mod candidate_reader_what_one_reply_leaves;

/// Immutable candidate versions:
///  identity,
///  pathname,
///  mode,
///  change and object per path.
pub mod one_candidate_version;

/// Per-invocation listing,
///  lazy bytes and invalidation of candidate versions.
pub mod owner_of_candidate_versions;

/// The listings a caller asks the store for and the Git commands behind them.
pub mod candidate_store_listings;

/// The listings of one commit's tree,
///  of the parents of a set of commits and of a tree's blobs,
///  as a second block of operations of the candidate store.
pub mod listings_of_one_commits_tree;

/// Pure parsing of `git ls-files --stage` records and the delta between two index states.
pub mod reading_stage_records;

/// The files of a commit's tree with their modes and objects.
pub mod reading_tree_listings;

/// A private,
///  timestamp-preserving copy of the real index,
///  removed when dropped.
pub mod private_copy_of_the_index;

/// Which candidate paths have their `text` Git attribute unset,
///  read from the state the candidates were listed from.
pub mod files_marked_not_text;

/// How many paths one Git command of the candidate layer names at a time.
pub mod paths_per_git_command;

/// The Git runs of a prediction:
///  one captured command with its failures,
///  and the path of the real index.
pub mod git_runs_of_a_prediction;

/// What `git add` would stage,
///  and the worktree files a direct command selects.
pub mod candidates_that_need_a_private_index;

/// The listings one prediction makes:
///  the changed paths,
///  the selected worktree files and the staged index entries.
pub mod candidate_prediction_listings;

/// Loading many blobs through one `git cat-file --batch`.
pub mod blob_batch;
