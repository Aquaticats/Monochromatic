//! Cloning a file's data and exchanging two paths.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `fs_btrfs_ioctl_request_numbers.rs`:
//!   the request numbers the btrfs ioctls are called by,
//!   and the kernel encodings they are computed from.
//! - `fs_btrfs_ioctl_argument_structures.rs`:
//!   the kernel structures the btrfs ioctls read and write,
//!   each at the size its request number states.
//! - `btrfs_folder_copy_calls.rs`:
//!   the calls that create,
//!   snapshot,
//!   destroy and read a subvolume,
//!   and the whole paths their callers hold.
//! - `cloning_file_data_and_swapping_paths.rs`:
//!   `FICLONE` of one file into another and the atomic `RENAME_EXCHANGE` of two paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fast_copies_and_swaps_on_linux/index.ts: one `export * from './file'` per module below.
//! ```
/// The request numbers the btrfs ioctls are called by,
/// and the kernel encodings they are computed from.
#[cfg(target_os = "linux")]
pub mod fs_btrfs_ioctl_request_numbers;

/// The kernel structures the btrfs ioctls read and write,
/// each at the size its request number states.
#[cfg(target_os = "linux")]
pub mod fs_btrfs_ioctl_argument_structures;

/// The calls that create,
/// snapshot,
/// destroy and read a subvolume,
/// and the whole paths their callers hold.
#[cfg(target_os = "linux")]
pub mod btrfs_folder_copy_calls;

/// `FICLONE` of one file into another and the atomic `RENAME_EXCHANGE` of two paths.
#[cfg(target_os = "linux")]
pub mod cloning_file_data_and_swapping_paths;

/// The migration controls that need the real btrfs ioctls,
/// `FICLONE` and exchange.
#[cfg(all(test, target_os = "linux"))]
mod subvolume_btrfs_tests;
