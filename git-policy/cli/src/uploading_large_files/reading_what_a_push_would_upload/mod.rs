//! Reads what a push would upload:
//! which blobs are pointers,
//! which objects the commits introduce,
//! the refs and destination refs behind them,
//! and the settings an upload is planned from.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `is_a_blob_a_large_file_pointer.rs`:
//!   whether a blob is a Git LFS pointer,
//!   decided as `git-lfs` decides it.
//! - `lfs_pointer_scan_object_reads.rs`:
//!   one scan's reads of the objects a push introduces:
//!   the commits it has parsed,
//!   their committer times,
//!   and the comparisons it has made.
//! - `large_files_found_in_the_commits_to_push.rs`:
//!   the LFS objects a push introduces,
//!   found in process from the commits to be pushed.
//! - `settings_the_upload_plan_reads.rs`:
//!   the configuration the Git LFS upload plan reads,
//!   and the default remote derived from it.
//! - `lfs_destination_confirms_tracking_refs_reading.rs`:
//!   one tracking ref this clone holds,
//!   and whether a listing field holds text.
//! - `lfs_destination_confirms_tracking_refs.rs`:
//!   whether this clone's tracking refs for a remote describe the server a push goes to,
//!   asked of the destination itself.
//! - `lfs_upload_refspecs.rs`:
//!   the refs one refspec names,
//!   which both faces of the plan expand,
//!   beside the plan itself so that neither file passes the package's length limit.
//! - `lfs_upload_plan_destination.rs`:
//!   what the destination of an upload is,
//!   and the server it is connected to,
//!   beside the plan itself so that each file passes the package's length limit.
//! - `lfs_upload_plan_itself.rs`:
//!   what an upload sends,
//!   and the argument lists one run of it takes,
//!   beside the arguments that decide it and the two faces that build it.
//! - `exact_large_files_a_push_introduces_unix_readers.rs`:
//!   the readers' side of narrowing an upload plan to the LFS objects a push introduces,
//!   on Unix.
//! - `exact_large_files_a_push_introduces.rs`:
//!   the upload plan narrowed to the objects the push introduces,
//!   or to nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_what_a_push_would_upload/index.ts: one `export * from './file'` per module below.
//! ```
/// What an upload sends,
/// and the argument lists one run of it takes.
pub mod lfs_upload_plan_itself;

/// The refs one refspec names,
/// which both faces of the plan expand,
/// beside the plan itself so that neither file passes the package's length limit.
pub mod lfs_upload_refspecs;

/// What the destination of an upload is,
/// and the server it is connected to,
/// beside the plan itself so that each file passes the package's length limit.
pub mod lfs_upload_plan_destination;

/// The configuration the Git LFS upload plan reads,
/// and the default remote derived from it.
pub mod settings_the_upload_plan_reads;

/// One tracking ref this clone holds,
/// and whether a listing field holds text.
pub mod lfs_destination_confirms_tracking_refs_reading;

/// Whether this clone's tracking refs for a remote describe the server a push goes to,
/// asked of the destination itself.
pub mod lfs_destination_confirms_tracking_refs;

/// Whether a blob is a Git LFS pointer,
/// decided as `git-lfs` decides it.
pub mod is_a_blob_a_large_file_pointer;

/// One scan's reads of the objects a push introduces:
/// the commits it has parsed,
/// their committer times,
/// and the comparisons it has made.
#[cfg(unix)]
pub mod lfs_pointer_scan_object_reads;

/// The LFS objects a push introduces,
/// found in process from the commits to be pushed.
#[cfg(unix)]
pub mod large_files_found_in_the_commits_to_push;

/// The readers' side of narrowing an upload plan to the LFS objects a push introduces,
/// on Unix.
#[cfg(unix)]
pub mod exact_large_files_a_push_introduces_unix_readers;

/// The upload plan narrowed to the objects the push introduces,
/// or to nothing.
pub mod exact_large_files_a_push_introduces;
