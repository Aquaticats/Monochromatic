//! What:
//! Gives one prompt a folder of its own under the runtime folder for its results,
//! writes each result whole and reads the results present,
//! and removes the folder when its owner ends.
//! Why:
//! The design says the worker writes each result to a folder of its own for that prompt,
//! under `$XDG_RUNTIME_DIR`,
//! readable by the owner alone,
//! and removed when the worker ends.
//! A result is the text after its rewrites,
//! and each segment name is encoded so no name can leave the folder.
//! This folder uses only `naming_the_program`,
//! and the link in its `uses` folder says so.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `where_the_results_folder_of_a_prompt_lives.rs`:
//!   the runtime folder from the environment and one private folder for one prompt.
//! - `encoding_a_segment_name_as_a_file_name.rs`:
//!   turns a segment name into safe path parts and back.
//! - `reading_writing_and_removing_results.rs`:
//!   writes one result whole by rename,
//!   reads every result present and removes the folder.
//! - `results_folder_removed_when_its_owner_ends.rs`:
//!   the owner value that removes the folder on drop,
//!   also during a panic,
//!   and offers the reading and writing functions on its path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // keeping_results_for_a_prompt/index.ts
//! export * from './where_the_results_folder_of_a_prompt_lives';
//! export * from './encoding_a_segment_name_as_a_file_name';
//! export * from './reading_writing_and_removing_results';
//! export * from './results_folder_removed_when_its_owner_ends';
//! ```

/// What:
/// Finds the runtime folder and makes one private folder for one prompt inside it.
/// Why:
/// Each prompt needs a folder of its own,
/// readable only by its owner,
/// and no guess is made when the runtime folder variable is unusable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './where_the_results_folder_of_a_prompt_lives.ts';
/// ```
pub mod where_the_results_folder_of_a_prompt_lives;

/// What:
/// Encodes a segment name into safe relative path parts and decodes them back.
/// Why:
/// A configured segment name may hold `..`,
/// a slash,
/// control characters or too many bytes for one file name,
/// so this keeps every result file inside the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './encoding_a_segment_name_as_a_file_name.ts';
/// ```
pub mod encoding_a_segment_name_as_a_file_name;

/// What:
/// Writes one result whole by atomic rename,
/// reads every result present,
/// and removes the results folder.
/// Why:
/// A reader must see either no result or the whole of it,
/// and the folder must be removable when its owner ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './reading_writing_and_removing_results.ts';
/// ```
pub mod reading_writing_and_removing_results;

/// What:
/// Owns one prompt's results folder and removes it when its owner ends,
/// including during a panic.
/// Why:
/// The worker holds one value for the prompt's whole life,
/// and the folder's lifetime follows that value without a separate cleanup call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './results_folder_removed_when_its_owner_ends.ts';
/// ```
pub mod results_folder_removed_when_its_owner_ends;
