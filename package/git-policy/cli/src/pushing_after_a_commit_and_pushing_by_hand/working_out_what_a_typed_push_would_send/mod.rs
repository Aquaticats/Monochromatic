//! Works out what a typed `git push` would send and merges in a race that was lost.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `reading_dry_run_push_output.rs`:
//!   authoritative manual-push updates discovered by a private dry-run push and confirmed with ls-remote.
//! - `manual_push_probe_arguments.rs`:
//!   the probe's Git arguments and the destination locations it confirms,
//!   beside the discovery so that each file passes the package's length limit.
//! - `manual_push_probe_error.rs`:
//!   why the probe of a manual push could not establish the updates Git would push,
//!   and what Git said when it refused.
//! - `one_pushed_ref_and_query_limits.rs`:
//!   what a push would update:
//!   the public update of one pushed reference,
//!   the limits on the probe's side-by-side queries,
//!   and the batch query whose answer a range and its published tips are read with.
//! - `manual_push_range_published_tips.rs`:
//!   what a remote has already published:
//!   the commits a prior destination value names,
//!   and the tracking refs Git keeps.
//! - `commits_a_push_newly_publishes.rs`:
//!   the range computation for manual-push scans:
//!   which pushed commits a remote does not have.
//! - `query_retried_after_a_lost_connection.rs`:
//!   a wrapper query of a remote tried again when Git lost its connection before any data moved.
//! - `manual_push_probe_confirmation.rs`:
//!   one destination's confirmation:
//!   the updates it confirmed,
//!   and everything its one `ls-remote` reported.
//! - `manual_push_probe_destination_blocks.rs`:
//!   one destination's block of Git's own dry-run report,
//!   confirmed:
//!   the local objects a new ref needs,
//!   the updates Git printed for that destination,
//!   and the pieces that confirm every destination side by side.
//! - `what_a_dry_run_push_would_send.rs`:
//!   the updates a manual `git push` would send,
//!   learned from Git's own dry-run report and confirmed against the remote.
//! - `typed_push_that_lost_a_race.rs`:
//!   the marker a push carries when it is the push of an integrated merge.
//! - `push_of_a_merge_that_integrated_a_lost_race.rs`:
//!   the command that pushes a merge an integration made,
//!   built for the top level to plan and run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // working_out_what_a_typed_push_would_send/index.ts: one `export * from './file'` per module below.
//! ```
/// The command that pushes a merge an integration made,
/// built for the top level to plan and run.
pub mod push_of_a_merge_that_integrated_a_lost_race;

/// The public update of one pushed reference and the limits on the probe's side-by-side queries.
pub mod one_pushed_ref_and_query_limits;

/// Authoritative manual-push updates discovered by a private dry-run push and confirmed with ls-remote.
pub mod reading_dry_run_push_output;

/// Why the probe of a manual push could not establish the updates Git would push,
/// and what Git said when it refused.
pub mod manual_push_probe_error;

/// One destination's confirmation:
/// the updates it confirmed,
/// and everything its one `ls-remote` reported.
pub mod manual_push_probe_confirmation;

/// One destination's block of Git's own dry-run report,
/// confirmed:
/// the local objects a new ref needs,
/// the updates Git printed for that destination,
/// and the pieces that confirm every destination side by side.
pub mod manual_push_probe_destination_blocks;

/// A wrapper query of a remote tried again when Git lost its connection before any data moved.
pub mod query_retried_after_a_lost_connection;
/// The updates a manual `git push` would send,
/// learned from Git's own dry-run report and confirmed against the remote.
pub mod what_a_dry_run_push_would_send;

/// The probe's Git arguments and the destination locations it confirms,
/// beside the discovery so that each file passes the package's length limit.
pub mod manual_push_probe_arguments;

/// Published-set and range computation for manual-push scans:
/// which pushed commits a remote does not have.
pub mod commits_a_push_newly_publishes;

/// What a remote has already published:
/// the commits a prior destination value names,
/// and the tracking refs Git keeps.
pub mod manual_push_range_published_tips;

/// The marker a push carries when it is the push of an integrated merge.
pub mod typed_push_that_lost_a_race;
