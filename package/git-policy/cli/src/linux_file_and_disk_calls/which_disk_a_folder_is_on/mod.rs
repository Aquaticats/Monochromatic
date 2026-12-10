//! Mount tables,
//! the kind of disk,
//! and why a disk call failed.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `mounted_disks_and_their_options.rs`:
//!   the mount of a path read from `/proc/self/mountinfo`,
//!   with its options (`user_subvol_rm_allowed`).
//! - `which_kind_of_disk_a_folder_is_on.rs`:
//!   which filesystem holds a path (btrfs,
//!   overlayfs,
//!   other) and whether a directory is a btrfs subvolume root.
//! - `fs_uuid_of_source.rs`:
//!   the UUID of the filesystem on a mount's source device,
//!   from udev's `/dev/disk/by-uuid` links.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // which_disk_a_folder_is_on/index.ts: one `export * from './file'` per module below.
//! ```
/// Which filesystem holds a path (btrfs,
/// overlayfs,
/// other) and whether a directory is a btrfs subvolume root.
#[cfg(target_os = "linux")]
pub mod which_kind_of_disk_a_folder_is_on;

/// The mount of a path read from `/proc/self/mountinfo`,
/// with its options (`user_subvol_rm_allowed`).
#[cfg(target_os = "linux")]
pub mod mounted_disks_and_their_options;

/// The UUID of the filesystem on a mount's source device,
/// from udev's `/dev/disk/by-uuid` links.
#[cfg(target_os = "linux")]
pub mod fs_uuid_of_source;
