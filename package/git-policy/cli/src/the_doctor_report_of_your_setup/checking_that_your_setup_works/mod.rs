//! Prints the doctor report on hooks,
//! settings,
//! the disk and file watching.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `checkout_layout.rs`:
//!   how the checkout the report describes is laid out,
//!   and the command that converts each layout.
//! - `doctor_filesystem_the_host_facts.rs`:
//!   the facts the filesystem section is written from:
//!   what the checkout sits on,
//!   the mount that holds it,
//!   and the kernel command line's `rootflags=` words.
//! - `doctor_filesystem_the_lines_it_prints.rs`:
//!   the lines the section prints case by case,
//!   with the exact commands that change what can be changed.
//! - `doctor_filesystem.rs`:
//!   the section the command appends to standard error,
//!   read within one ceiling,
//!   and whether the checkout stands on a ZFS dataset.
//! - `doctor_fsmonitor.rs`:
//!   what the report says about Git's own fsmonitor.
//! - `doctor_hook_entries.rs`:
//!   the entries of one hooks directory,
//!   and the bytes the report spells them as.
//! - `lfs_shims.rs`:
//!   the Git LFS shims a repository may hold,
//!   recognized byte for byte.
//! - `doctor_config.rs`:
//!   what the report reads from the configuration:
//!   configured hooks and the retired `hooks` key.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // checking_that_your_setup_works/index.ts: one `export * from './file'` per module below.
//! ```
/// What `git monochromatic-git-policy-cli doctor` reports from the configuration:
/// configured hooks and the retired `hooks` key.
pub mod doctor_config;

/// What `git monochromatic-git-policy-cli doctor` says about Git's own fsmonitor:
/// off by the owner's decision,
/// or the setting that turns it on.
pub mod doctor_fsmonitor;

/// How the checkout the filesystem section reports on is laid out,
/// and the command that converts each layout.
pub mod checkout_layout;

/// The Git LFS shims a repository may hold,
/// recognized byte for byte,
/// and the explanation the report gives for them.
pub mod lfs_shims;

/// The entries of one hooks directory:
/// which of them Git would run as a traditional hook,
/// how the directory is listed,
/// and the bytes the report spells them as.
pub mod doctor_hook_entries;

/// The facts the filesystem section of `git monochromatic-git-policy-cli doctor` is written from.
#[cfg(target_os = "linux")]
pub mod doctor_filesystem_the_host_facts;

/// The lines the filesystem section prints,
/// and the commands it prints with them.
#[cfg(target_os = "linux")]
pub mod doctor_filesystem_the_lines_it_prints;

/// The filesystem section of `git monochromatic-git-policy-cli doctor`:
/// btrfs subvolume,
/// overlayfs,
/// the removal mount option and its commands.
#[cfg(target_os = "linux")]
pub mod doctor_filesystem;
