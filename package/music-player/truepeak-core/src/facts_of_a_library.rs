//! The facts of one music library held in memory and the records they say to write (behind `service`).
//!
//! The module opens no file and no folder:
//!  the app reads its own facts file,
//!  looks at a folder,
//!  and reads another device's facts file,
//!  and hands those observations here.
//!  The module recognizes files by path,
//!  size,
//!  and time,
//!  with the private cache's whole-second and name rules where the time does not fit,
//!  takes levels,
//!  lengths,
//!  and content IDs over from another device,
//!  marks files gone after a complete look,
//!  and says when writing anew is due.
//!  Every lookup is keyed in proportion to the number of files.

//! Its files in dependency order:
//! `types`,
//! `places_by_hash`,
//! `store`,
//! `recognition`,
//! `library`,
//! `look`,
//! `takeover`.

/// Public data shapes of the library facts.
mod types;
/// The table that finds a place by its key's hash.
mod places_by_hash;
/// One fact for each path,
/// in little memory.
mod store;
/// Path,
/// name,
/// level,
/// and candidate matching shared by looks and take-overs.
mod recognition;
/// The library facts map,
/// its loading,
/// launch list,
/// measurement record,
/// rewrite rule,
/// and write list.
mod library;
/// Applying one look at the opened folder.
mod look;
/// Taking over another device's records.
mod takeover;

/// Re-exports the public data shapes.
/// What:
///     `Level`,
/// `LaunchEntry`,
/// `ObservedFile`,
/// `FolderLook`,
/// `LookReport`,
/// and `TakeOverReport` are the module's public data shapes.
/// Why:
///     Apps and tests name these values when calling the module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { Level, LaunchEntry, ObservedFile, FolderLook, LookReport, TakeOverReport } from "./facts_of_a_library/types";
/// ```
pub use self::types::{
    FolderLook,
    LaunchEntry,
    Level,
    LookReport,
    ObservedFile,
    TakeOverReport,
};
/// Re-exports the library facts holder.
/// What:
///     `LibraryFacts` holds one library's facts in memory and says what to write.
/// Why:
///     One name is the entry point for loading,
///     looking,
///     taking over,
///     and rewriting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { LibraryFacts } from "./facts_of_a_library/library";
/// ```
pub use self::library::LibraryFacts;

/// The unit tests of the library facts module.
#[cfg(test)]
#[path = "facts_of_a_library_tests.rs"]
mod tests;
