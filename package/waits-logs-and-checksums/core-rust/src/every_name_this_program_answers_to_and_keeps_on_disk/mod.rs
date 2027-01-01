//! Holds every name the program answers to or keeps on disk as a pair,
//! the spelling this release writes and the spelling an earlier release wrote,
//! so a place that reads or writes one of them never spells either half itself.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `wrapper_names_old_and_new.rs`:
//!   the names this program answers to and keeps on disk,
//!   each as the current spelling and the one an earlier release used.
//! - `leaving_folder_name.rs`:
//!   the shape of the name a removal gives a folder it renames aside for the service.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // every_name_this_program_answers_to_and_keeps_on_disk/index.ts: one `export * from './file'` per module below.
//! ```
/// The names this program answers to and keeps on disk,
///  each as the current spelling and the one an earlier release used.
pub mod wrapper_names_old_and_new;

/// The shape of the name a removal gives a folder it renames aside for the service.
pub(crate) mod leaving_folder_name;
