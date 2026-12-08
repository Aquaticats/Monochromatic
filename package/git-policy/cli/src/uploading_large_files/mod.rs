//! Uploads Git LFS files (large pictures and videos) before a push.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `lfs_command_line_configuration.rs`:
//!   the configuration a push carries on its command line,
//!   read by the upload child and by the switch that turns the upload off.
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
//! - `lfs_pre_push_host_key_refusal.rs`:
//!   what a transcript says about an SSH host key this machine does not know,
//!   and the lines of it the started program wrote itself.
//! - `when_a_push_needs_the_large_file_upload.rs`:
//!   when a push needs the Git LFS upload,
//!   and the texts the parent prints around it.
//! - `lfs_program_search.rs`:
//!   the folders a push's children find their programs in,
//!   where that list came from,
//!   and the refusal that names both when `git-lfs` is not in it.
//! - `can_the_large_file_upload_start.rs`:
//!   the check that `git-lfs` can start,
//!   made before a push that is preceded by the upload.
//! - `lfs_upload_explanations.rs`:
//!   the words a person reads about an upload,
//!   beside the run of it so that each file passes the package's length limit.
//! - `settings_the_upload_plan_reads.rs`:
//!   the configuration the Git LFS upload plan reads,
//!   and the default remote derived from it.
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
//! - `lfs_upload_plan_arguments.rs`:
//!   what the arguments of a push and the configuration decide about an upload,
//!   before either face of the plan asks Git anything.
//! - `what_the_large_file_upload_sends.rs`:
//!   what the Git LFS upload sends:
//!   the remote and the refs,
//!   read from the push and the configuration Git would read.
//! - `exact_large_files_a_push_introduces.rs`:
//!   the upload plan narrowed to the objects the push introduces,
//!   or to nothing.
//! - `lfs_upload_child_run.rs`:
//!   one child run of the upload:
//!   the commands it runs,
//!   the standard error captured from one of them,
//!   and the wait that ends it.
//! - `running_the_large_file_upload.rs`:
//!   the parent's bounded or interactive run of the Git LFS upload.
//! - `large_file_step_before_a_typed_push.rs`:
//!   the Git LFS step before a push the caller typed:
//!   pre-check,
//!   plan and upload with the caller's streams.
//! - `lfs_upload_plan_awaiting.rs`:
//!   the same plan worked out with every wait on the runtime,
//!   beside the plan itself so that neither file passes the package's length limit.
//! - `push_preceded_by_large_file_upload.rs`:
//!   the auto-push's bounded `git push`,
//!   preceded by the upload,
//!   its pre-check and its explanation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // uploading_large_files/index.ts: one `export * from './file'` per module below.
//! ```
/// The configuration a push carries on its command line,
/// read by the upload child and by the switch that turns the upload off.
pub mod lfs_command_line_configuration;

/// What a transcript says about an SSH host key this machine does not know,
/// and the lines of it the started program wrote itself.
pub mod lfs_pre_push_host_key_refusal;

/// When a push needs the Git LFS upload,
/// and the texts the parent prints around it.
pub mod when_a_push_needs_the_large_file_upload;

/// The folders a push's children find their programs in,
/// where that list came from,
/// and the refusal that names both when `git-lfs` is not in it.
pub mod lfs_program_search;

/// What the arguments of a push and the configuration decide about an upload,
/// before either face of the plan asks Git anything.
pub mod lfs_upload_plan_arguments;

/// What an upload sends,
/// and the argument lists one run of it takes.
pub mod lfs_upload_plan_itself;

/// What the Git LFS upload sends:
/// the remote and the refs,
/// read from the push and the configuration Git would read.
pub mod what_the_large_file_upload_sends;

/// The same plan worked out with every wait on the runtime,
/// beside the plan itself so that neither file passes the package's length limit.
pub mod lfs_upload_plan_awaiting;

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

/// The upload plan narrowed to the objects the push introduces,
/// or to nothing.
pub mod exact_large_files_a_push_introduces;

/// One child run of the upload:
/// the commands it runs,
/// the standard error captured from one of them,
/// and the wait that ends it.
pub mod lfs_upload_child_run;

/// The parent's bounded or interactive run of the Git LFS upload.
pub mod running_the_large_file_upload;

/// The words a person reads about an upload,
/// beside the run of it so that each file passes the package's length limit.
pub mod lfs_upload_explanations;

/// The Git LFS step before a push the caller typed:
/// pre-check,
/// plan and upload with the caller's streams.
pub mod large_file_step_before_a_typed_push;

/// The check that `git-lfs` can start,
/// made before a push that is preceded by the upload.
pub mod can_the_large_file_upload_start;

/// The auto-push's bounded `git push`,
/// preceded by the upload,
/// its pre-check and its explanation.
pub mod push_preceded_by_large_file_upload;
