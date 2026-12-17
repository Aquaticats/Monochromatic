//! Holds what a commit is built from:
//! the private index and object store the commit is read and written in,
//! the question whether that index's stat data is still the worktree's and the refresh that answers it,
//! the figures each stretch of the work is kept as for the commit's timing record,
//! and the text of the commit message a command line asks for.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `commit_build_part_durations.rs`:
//!   how long each stretch of a commit's build phase held no Git child,
//!   by name,
//!   for the timing record.
//! - `commit_facts_private_entries.rs`:
//!   the two child variables that select a private index and its object store.
//! - `commit_facts.rs`:
//!   rule facts from the real repository with candidates read from the private index.
//! - `commit_facts_borrowed_provider.rs`:
//!   a borrowed repository-facts provider that answers like the provider it borrows.
//! - `commit_index_builds.rs`:
//!   how each build of the private commit index was made,
//!   and whether it kept the real index's stat data,
//!   for the timing record.
//! - `commit_index_stat_staleness_staging.rs`:
//!   what a commit stages from the worktree,
//!   as the stat-data question reads it.
//! - `commit_index_stat_staleness_worktree_file.rs`:
//!   one worktree file's stat data as an index entry records it,
//!   and whether an entry's recorded data is still that file's.
//! - `commit_index_stat_staleness_left_to_git.rs`:
//!   the entries and the paths the stat-data question leaves to Git.
//! - `commit_index_stat_staleness_walk.rs`:
//!   the walk of an index's entries,
//!   one slice at a time on several threads,
//!   and the answer it gives.
//! - `commit_index_stat_staleness_reading.rs`:
//!   the one reading of an index file the stat-data question is answered from.
//! - `commit_timing_json_words.rs`:
//!   the small JSON words one timing record is written with:
//!   a duration in whole milliseconds,
//!   the word for a field with no value,
//!   and the landing's own figures as one object.
//! - `commit_timing_place.rs`:
//!   where one timing record goes:
//!   the worktree's Git directory,
//!   the common Git directory that holds the file,
//!   and the service instance it names.
//! - `commit_timing_submit.rs`:
//!   what the client did to hand one request to the service and get its answer,
//!   as the timing record states it.
//! - `prepare_work_spans.rs`:
//!   what the preparation's own work did,
//!   by name,
//!   for the timing record:
//!   reading and copying the index,
//!   writing its entries,
//!   and each policy.
//! - `commit_index_stat_staleness.rs`:
//!   the question whether an index still records the stat data its worktree has,
//!   so the refresh runs only when it would change something.
//! - `private_index_request.rs`:
//!   the private index and object store a commit's preparation selects,
//!   and the Git request that carries them.
//! - `commit_index_private_git.rs`:
//!   the one Git start every private-index step makes,
//!   and the empty index a repository with no index file starts from.
//! - `commit_index_stat_refresh.rs`:
//!   the refresh of an index's stat data before the scratch commit,
//!   so its ceiling does not end a commit over a moved worktree.
//! - `service_commit_args.rs`:
//!   which commit command lines the commit service covers,
//!   and the message they stand for.
//! - `service_commit_args_message.rs`:
//!   the commit message Git makes of the `-m` texts when no editor opens.
//! - `service_message_the_text_steps.rs`:
//!   the text steps of a commit's message in the order Git applies them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // building_the_private_index_keeping_the_timing_figures_and_making_the_message/index.ts: one `export * from './file'` per module below.
//! ```
/// The two child variables that select a private index and its object store.
pub mod commit_facts_private_entries;

/// Rule facts from the real repository with candidates read from the private index.
pub mod commit_facts;

/// A borrowed repository-facts provider that answers like the provider it borrows.
pub mod commit_facts_borrowed_provider;

/// What the client did to hand one request to the service and get its answer,
/// as the timing record states it.
pub mod commit_timing_submit;

/// Where one timing record goes:
/// the worktree's Git directory,
/// the common Git directory that holds the file,
/// and the service instance it names.
pub mod commit_timing_place;

/// The small JSON words one timing record is written with:
/// a duration in whole milliseconds,
/// the word for a field with no value,
/// and the landing's own figures as one object.
pub mod commit_timing_json_words;

/// How long each stretch of a commit's build phase held no Git child,
/// by name,
/// for the timing record.
pub mod commit_build_part_durations;

/// The private index and object store a commit's preparation selects,
/// and the Git request that carries them.
pub mod private_index_request;

/// The one Git start every private-index step makes,
/// and the empty index a repository with no index file starts from.
pub mod commit_index_private_git;

/// How each build of the private commit index was made,
/// and whether it kept the real index's stat data,
/// for the timing record.
pub mod commit_index_builds;

/// What the preparation's own work did,
/// by name,
/// for the timing record:
/// reading and copying the index,
/// writing its entries,
/// and each policy.
pub mod prepare_work_spans;

/// The refresh of an index's stat data before the scratch commit,
/// so its ceiling does not end a commit over a moved worktree.
pub mod commit_index_stat_refresh;

/// Whether an index still records the stat data its worktree has,
/// so the refresh runs only when it would change something.
pub mod commit_index_stat_staleness;

/// What a commit stages from the worktree,
/// as the stat-data question reads it.
pub mod commit_index_stat_staleness_staging;

/// One worktree file's stat data as an index entry records it,
/// and whether an entry's recorded data is still that file's.
pub mod commit_index_stat_staleness_worktree_file;

/// The entries and the paths the stat-data question leaves to Git.
pub mod commit_index_stat_staleness_left_to_git;

/// The walk of an index's entries,
/// one slice at a time on several threads,
/// and the answer it gives.
pub mod commit_index_stat_staleness_walk;

/// The one reading of an index file the stat-data question is answered from.
pub mod commit_index_stat_staleness_reading;

/// The commit message Git makes of the `-m` texts when no editor opens.
pub mod service_commit_args_message;

/// Which commit command lines the commit service covers,
/// and the message they stand for.
pub mod service_commit_args;

/// The text steps of a commit's message in the order Git applies them.
pub mod service_message_the_text_steps;
