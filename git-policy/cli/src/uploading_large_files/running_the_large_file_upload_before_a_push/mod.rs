//! Runs the Git LFS upload a push needs before the push itself starts:
//! checks that git-lfs can start,
//! works out what it sends,
//! runs it as one child it owns,
//! says why an upload failed or was refused,
//! and pushes once the upload is done.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `lfs_program_search.rs`:
//!   the folders a push's children find their programs in,
//!   where that list came from,
//!   and the refusal that names both when `git-lfs` is not in it.
//! - `lfs_push_precheck.rs`:
//!   the check that `git-lfs` can start,
//!   made before a push that is preceded by the upload.
//! - `lfs_upload_explanations.rs`:
//!   the words a person reads about an upload,
//!   beside the run of it so that each file passes the package's length limit.
//! - `lfs_upload_plan_arguments.rs`:
//!   what the arguments of a push and the configuration decide about an upload,
//!   before either face of the plan asks Git anything.
//! - `lfs_upload_plan.rs`:
//!   what the Git LFS upload sends:
//!   the remote and the refs,
//!   read from the push and the configuration Git would read.
//! - `lfs_upload_child_run.rs`:
//!   one child run of the upload:
//!   the commands it runs,
//!   the standard error captured from one of them,
//!   and the wait that ends it.
//! - `lfs_upload.rs`:
//!   the parent's bounded or interactive run of the Git LFS upload.
//! - `lfs_upload_plan_awaiting.rs`:
//!   the same plan worked out with every wait on the runtime,
//!   beside the plan itself so that neither file passes the package's length limit.
//! - `where_a_service_transfer_starts.rs`:
//!   preserve worktree settings while a service push waits outside a removable checkout.
//! - `which_settings_a_linked_lfs_upload_uses.rs`:
//!   keep the original LFS settings across a change to the main checkout.
//! - `lfs_bounded_push.rs`:
//!   the auto-push's bounded `git push`,
//!   preceded by the upload,
//!   its pre-check and its explanation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // running_the_large_file_upload_before_a_push/index.ts: one `export * from './file'` per module below.
//! ```
/// The folders a push's children find their programs in,
/// where that list came from,
/// and the refusal that names both when `git-lfs` is not in it.
pub mod lfs_program_search;

/// What the arguments of a push and the configuration decide about an upload,
/// before either face of the plan asks Git anything.
pub mod lfs_upload_plan_arguments;

/// What the Git LFS upload sends:
/// the remote and the refs,
/// read from the push and the configuration Git would read.
pub mod lfs_upload_plan;

/// The same plan worked out with every wait on the runtime,
/// beside the plan itself so that neither file passes the package's length limit.
pub mod lfs_upload_plan_awaiting;

/// One child run of the upload:
/// the commands it runs,
/// the standard error captured from one of them,
/// and the wait that ends it.
pub mod lfs_upload_child_run;

/// The parent's bounded or interactive run of the Git LFS upload.
pub mod lfs_upload;

/// The words a person reads about an upload,
/// beside the run of it so that each file passes the package's length limit.
pub mod lfs_upload_explanations;

/// The check that `git-lfs` can start,
/// made before a push that is preceded by the upload.
pub mod lfs_push_precheck;

/// The service transfer directory and explicit repository paths.
mod where_a_service_transfer_starts;

/// A stable LFS settings file for the duration of the upload.
mod which_settings_a_linked_lfs_upload_uses;

/// The auto-push's bounded `git push`,
/// preceded by the upload,
/// its pre-check and its explanation.
pub mod lfs_bounded_push;
