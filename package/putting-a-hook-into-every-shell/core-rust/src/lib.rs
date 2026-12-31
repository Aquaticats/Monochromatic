//! What:
//! Puts a tool's hook into the start file of every shell this computer has.
//! Why:
//! A person should not find a start file and paste a line into it,
//! and every tool of ours should do this the same way.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `lines_for_a_person.rs`
//! - `setting_the_terminal_for_keys.rs`
//! - `a_files_access_list_on_windows.rs`
//! - `writing_a_file_in_one_step.rs`
//! - `reading_a_hidden_value.rs`
//! - `choosing_from_a_list.rs`
//! - `the_shells.rs`
//! - `a_tool_with_a_hook.rs`
//! - `the_line_of_a_shell.rs`
//! - `changing_a_start_file.rs`
//! - `settings_files_of_shells.rs`
//! - `installed_shells_and_their_offers.rs`
//! - `offering_the_list_of_shells.rs`
//! - `offering_to_a_tool_without_a_hooked_shell.rs`
//! - `modes_without_a_question.rs`
//! - `offering_to_every_shell.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './lines_for_a_person';
//! export * from './setting_the_terminal_for_keys';
//! export * from './a_files_access_list_on_windows';
//! export * from './writing_a_file_in_one_step';
//! export * from './reading_a_hidden_value';
//! export * from './choosing_from_a_list';
//! export * from './the_shells';
//! export * from './a_tool_with_a_hook';
//! export * from './the_line_of_a_shell';
//! export * from './changing_a_start_file';
//! export * from './settings_files_of_shells';
//! export * from './installed_shells_and_their_offers';
//! export * from './offering_the_list_of_shells';
//! export * from './offering_to_a_tool_without_a_hooked_shell';
//! export * from './modes_without_a_question';
//! export * from './offering_to_every_shell';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Writes lines for the person or for the log of the system.
pub mod lines_for_a_person;

/// Sets the terminal to read single keys without showing them,
/// and answers how wide the terminal is.
mod setting_the_terminal_for_keys;

/// Copies the access list of a file onto another file on Windows.
#[cfg(windows)]
mod a_files_access_list_on_windows;

/// Replaces a start file in one step.
pub mod writing_a_file_in_one_step;

/// Reads a value from the terminal without showing it on Unix.
#[cfg(unix)]
pub mod reading_a_hidden_value;

/// A list in the terminal in which a person ticks what they want.
pub mod choosing_from_a_list;

/// The shells that a tool can put a hook into.
pub mod the_shells;

/// What one tool says about its hook.
pub mod a_tool_with_a_hook;

/// The line of one shell and the checks that recognize it.
pub mod the_line_of_a_shell;

/// Adds a line to the text of a start file and takes it out again.
pub mod changing_a_start_file;

/// The start file of one shell and the line of one tool in it.
pub mod settings_files_of_shells;

/// The installed shells,
/// what was offered,
/// and the changes of a list.
pub mod installed_shells_and_their_offers;

/// The list of shells and whether a person is there to tick it.
pub mod offering_the_list_of_shells;

/// The shells without the line and the offer when none has it.
pub mod offering_to_a_tool_without_a_hooked_shell;

/// The modes that write or remove the hook without a question.
pub mod modes_without_a_question;

/// The modes without a question,
/// the list and the offer for callers.
pub mod offering_to_every_shell;

/// A folder for one test,
/// which is built only for testing.
/// Why:
/// Every test has a folder of its own,
/// and it is removed when the test ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
#[cfg(test)]
mod a_folder_for_one_test;
