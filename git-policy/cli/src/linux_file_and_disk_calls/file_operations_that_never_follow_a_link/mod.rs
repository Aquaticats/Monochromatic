//! File operations relative to an open folder that never follow a link.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `idle_io_priority.rs`:
//!   running one stretch of storage work at the lowest I/O priority Linux offers.
//! - `file_operations_that_never_follow_a_link.rs`:
//!   directory-relative file operations that never follow a link:
//!   the held-handle primitives of the clone rung and of the snapshot's stub removal,
//!   re-exported from the six files above.
//! - `fs_beneath_names.rs`:
//!   the plain names and descriptor paths a held-handle call is written with.
//! - `fs_beneath_identity.rs`:
//!   the device,
//!   inode and birth time that prove which object a name or a descriptor holds.
//! - `fs_beneath_mount_facts.rs`:
//!   what a held descriptor says about the mount it is on and the path the kernel finds at it now.
//! - `fs_beneath_open.rs`:
//!   `openat2` below a held directory,
//!   with the resolution bits that refuse every link and mount.
//! - `fs_beneath_entries.rs`:
//!   creating,
//!   reading,
//!   timing,
//!   renaming and removing one entry of a held directory.
//! - `fs_beneath_owned_removal.rs`:
//!   the lock file's removal,
//!   which compares the identity recorded when it was made,
//!   and the publishing of an open file under a new name.
//! - `fs_beneath_permissions.rs`:
//!   giving the owner write and search permission through the descriptor that was judged.
//! - `fs_beneath_walk_chain.rs`:
//!   the walk down a chain of one-name hops,
//!   and the last hop that may end on a mount.
//! - `fs_beneath_directory_chain.rs`:
//!   the directories a path walk has already opened,
//!   kept as one chain from the root,
//!   so a walk over paths in order opens each directory once.
//! - `subvolume_remove_walk_boundary_and_refusal.rs`:
//!   the boundary a removal may not cross,
//!   and the words of the refusal it gives.
//! - `emptying_a_held_folder_step_by_step.rs`:
//!   empty a directory that is held open,
//!   one descriptor-relative step at a time,
//!   refusing every nested subvolume and mount point before anything is deleted.
//! - `removing_a_folder_tree_after_making_folders_writable.rs`:
//!   removal of a directory tree whose directories may lack owner write permission.
//! - `naming_a_place_in_a_removal.rs`:
//!   how a message of a tree removal names an entry.
//! - `removing_a_folder_tree_below_a_held_parent_folder_entering.rs`:
//!   one directory of that walk,
//!   opened,
//!   listed and refused.
//! - `removing_a_folder_tree_below_a_held_parent_folder.rs`:
//!   removal of a directory tree beneath a held parent handle,
//!   never following a link.
//! - `subvolume_remove_around_look.rs`:
//!   the look that finds every volume below a tree without changing it.
//! - `subvolume_remove_around.rs`:
//!   the look that finds every volume below a tree without changing it,
//!   and the pass that empties a tree around each one it did not make.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // file_operations_that_never_follow_a_link/index.ts: one `export * from './file'` per module below.
//! ```
/// Running one stretch of storage work at the lowest I/O priority Linux offers.
#[cfg(target_os = "linux")]
pub mod idle_io_priority;

/// The plain names and the descriptor paths a held-handle call is written with.
#[cfg(target_os = "linux")]
pub mod fs_beneath_names;

/// The device,
/// inode and birth time that prove which object a name or a descriptor holds.
#[cfg(target_os = "linux")]
pub mod fs_beneath_identity;

/// `openat2` below a held directory,
/// with the resolution bits that refuse every link and mount.
#[cfg(target_os = "linux")]
pub mod fs_beneath_open;

/// Creating,
/// reading,
/// timing,
/// renaming and removing one entry of a held directory.
#[cfg(target_os = "linux")]
pub mod fs_beneath_entries;

/// The lock file's removal,
/// which compares the identity recorded when it was made,
/// and the publishing of an open file under a new name.
#[cfg(target_os = "linux")]
pub mod fs_beneath_owned_removal;

/// Giving the owner write and search permission through the descriptor that was judged.
#[cfg(target_os = "linux")]
pub mod fs_beneath_permissions;

/// Directory-relative file operations that never follow a link:
/// the held-handle primitives of the clone rung and of the snapshot's stub removal.
#[cfg(target_os = "linux")]
// The folder and its one file carry the same name, which the placement data decided
// (`doc/the-folder-and-its-file-carry-the-same-name-and-clippys-module-inception-rule-2026-12-10.md`).
#[allow(clippy::module_inception)]
pub mod file_operations_that_never_follow_a_link;

/// What a held descriptor says about the mount it is on and the path the kernel finds at it now.
#[cfg(target_os = "linux")]
pub mod fs_beneath_mount_facts;

/// The walk down a chain of one-name hops,
/// and the last hop that may end on a mount.
#[cfg(target_os = "linux")]
pub mod fs_beneath_walk_chain;

/// The directories a path walk has already opened,
/// kept as one chain from the root,
/// so a walk over paths in order opens each directory once.
#[cfg(target_os = "linux")]
pub mod fs_beneath_directory_chain;

/// The btrfs fixture root of the primitive and migration controls,
/// and the loud report where there is none.
#[cfg(all(test, target_os = "linux"))]
pub(crate) mod fs_btrfs_test_support;

/// Removal of a directory tree whose directories may lack owner write permission.
#[cfg(target_os = "linux")]
pub mod removing_a_folder_tree_after_making_folders_writable;

/// The look that finds every volume below a tree without changing it.
pub mod subvolume_remove_around_look;

/// The look that finds every volume below a tree without changing it,
/// and the pass that empties a tree around each one it did not make.
pub mod subvolume_remove_around;

/// The boundary a removal may not cross,
/// and the words of the refusal it gives.
pub mod subvolume_remove_walk_boundary_and_refusal;

pub mod emptying_a_held_folder_step_by_step;

/// The moment a removal has read a directory's entries and not yet removed them,
/// for a control that acts there.
#[cfg(all(test, target_os = "linux"))]
pub(crate) mod subvolume_remove_listing_test_support;

/// Removal of a directory tree beneath a held parent handle,
/// never following a link.
#[cfg(target_os = "linux")]
pub mod removing_a_folder_tree_below_a_held_parent_folder;

/// One directory of that walk:
/// how it is opened,
/// listed and,
/// where it may not be,
/// refused.
#[cfg(target_os = "linux")]
pub(crate) mod removing_a_folder_tree_below_a_held_parent_folder_entering;

/// How a message of a tree removal names an entry,
/// and a failed step worded with that name.
pub(crate) mod naming_a_place_in_a_removal;
