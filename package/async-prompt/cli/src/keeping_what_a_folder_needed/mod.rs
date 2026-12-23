//! What:
//! Keeps what each folder needed between prompts:
//! the rows a prompt at each window width needed and each slow segment's last shown value,
//! in one private file for each folder.
//! Why:
//! A new prompt can reserve the rows the last prompt in the same folder needed,
//! and show the last value of a slow segment until its fresh value arrives.
//! This folder uses only `knowing_the_operating_system` and `naming_the_program`,
//! and the links in its `uses` folder say so.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `kept_for_a_folder.rs`:
//!   what one folder kept:
//!   its row counts by width and its last shown slow values.
//! - `where_the_state_of_a_folder_lives.rs`:
//!   the state folder,
//!   and the private file named from a folder's canonical path.
//! - `reading_and_writing_a_folders_state.rs`:
//!   reads a folder's file and replaces it whole by renaming a new file into place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // keeping_what_a_folder_needed/index.ts
//! export * from './kept_for_a_folder';
//! export * from './where_the_state_of_a_folder_lives';
//! export * from './reading_and_writing_a_folders_state';
//! ```

/// What:
/// The data one folder keeps between prompts:
/// the rows a prompt at each width needed and each slow segment's last shown value.
/// Why:
/// The layout and the worker both read and change these maps,
/// so they share one type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './kept_for_a_folder.ts';
/// ```
pub mod kept_for_a_folder;

/// What:
/// Where the state folder lives and how one folder's file is named from its canonical path.
/// Why:
/// Two paths to the same folder,
/// one of them through a link,
/// must find the same file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './where_the_state_of_a_folder_lives.ts';
/// ```
pub mod where_the_state_of_a_folder_lives;

/// What:
/// Reads a folder's kept state and writes it whole by renaming a new file into place.
/// Why:
/// Two shells in one folder must never leave a file that holds half of each write,
/// and a file that cannot be read must act as if the folder had none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './reading_and_writing_a_folders_state.ts';
/// ```
pub mod reading_and_writing_a_folders_state;
