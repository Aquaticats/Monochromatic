//! What:
//!     Says which volumes are mounted on this computer.
//!     A "crate" is one Rust library or program,
//!     and this file is the front door of this one,
//!     like an `index.ts`.
//! Why:
//!     Several programs of this repository read the mount table,
//!     each in its own way.
//!
//! The files of this folder,
//! each using only files listed before it:
//! `a_mounted_volume`,
//! `text_of_the_operating_system`,
//! `answering_within_a_deadline`,
//! `linux_mount_table`,
//! `macos_mounts`,
//! `windows_volumes`,
//! `asking_macos`,
//! `asking_windows`,
//! `reading_this_computer`,
//! `the_volume_holding_a_path`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './a_mounted_volume.ts';
//! export { mountedVolumes } from './reading_this_computer.ts';
//! export { volumeHolding } from './the_volume_holding_a_path.ts';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

// `mod name;` pulls the file `name.rs` into the crate; without it the file is not compiled.
// `pub mod` also lets users of the crate reach into it.
/// The record of one mounted volume.
pub mod a_mounted_volume;
/// Questions and programs that may never answer.
pub mod answering_within_a_deadline;
/// The reader of Linux's mount table.
pub mod linux_mount_table;
/// The records of macOS.
pub mod macos_mounts;
/// Which mounted volume holds a path.
pub mod the_volume_holding_a_path;
/// The order of the questions to Windows.
pub mod windows_volumes;

/// Bytes into the operating system's text.
mod text_of_the_operating_system;

// `#[cfg(...)]` compiles the next item only for that operating system.
/// The call of macOS.
#[cfg(target_os = "macos")]
mod asking_macos;
/// The calls of Windows.
#[cfg(windows)]
mod asking_windows;

/// The one call for this computer.
mod reading_this_computer;

/// The call,
/// handed on under the crate's own name.
pub use crate::reading_this_computer::{
    mounted_volumes,
    what_is_mounted,
};
/// Which of them holds a path,
/// likewise.
pub use crate::the_volume_holding_a_path::volume_holding;
