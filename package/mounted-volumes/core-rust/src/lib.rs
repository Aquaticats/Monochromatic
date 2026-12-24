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
//! `reading_this_computer`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './a_mounted_volume.ts';
//! export { mountedVolumes } from './reading_this_computer.ts';
//! ```

// `mod name;` pulls the file `name.rs` into the crate; without it the file is not compiled.
// `pub mod` also lets users of the crate reach into it.
pub mod a_mounted_volume;
pub mod answering_within_a_deadline;
pub mod linux_mount_table;
pub mod macos_mounts;
pub mod windows_volumes;

mod text_of_the_operating_system;

// `#[cfg(...)]` compiles the next item only for that operating system.
#[cfg(target_os = "macos")]
mod asking_macos;
#[cfg(windows)]
mod asking_windows;

mod reading_this_computer;

// `pub use` hands the name on, like `export { x } from`.
pub use crate::reading_this_computer::mounted_volumes;
