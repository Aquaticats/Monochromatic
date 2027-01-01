//! Reads the two files Git writes to link a worktree to its registration,
//! the place a registration's gitdir file names and the registration a worktree's .git pointer names,
//! refusing a path that climbs out of the file system root or reaches the registration through a link,
//! and answers which object a path names now.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_add_binding_registration_path.rs`:
//!   the places a registration's `gitdir` and a destination's `.git` pointer name,
//!   resolved by their text.
//!
//! - `worktree_registration_record.rs`:
//!   the bounded record reader and the creation evidence an add leaves beside the registration.
//!
//! - `the_worktree_a_registration_names.rs`:
//!   the worktree one registration's `gitdir` names,
//!   and the registration that names one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_where_a_worktree_and_its_registration_point/index.ts: one `export * from './file'` per module below.
//! ```
/// The places a registration's `gitdir` and a destination's `.git` pointer name,
/// resolved by their text.
#[cfg(target_os = "linux")]
pub mod worktree_add_binding_registration_path;

/// The bytes a registration can prove and the reason an unreadable record was refused.
pub(crate) mod worktree_registration_record;

/// The worktree one registration names,
/// and the registration that names one place.
pub(crate) mod the_worktree_a_registration_names;
