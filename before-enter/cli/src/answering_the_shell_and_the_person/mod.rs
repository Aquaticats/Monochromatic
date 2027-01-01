//! What:
//! Talks to the shell and to the person:
//! the command line,
//! the hooks,
//! the answer and the notifications.
//! Why:
//! This is the only part that prints or remembers anything,
//! so the rest can be tested without a shell.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `answer_for_the_hook.rs`
//! - `folder_for_remembered_things.rs`
//! - `recording_a_stopped_command.rs`
//! - `desktop_notification.rs`
//! - `mistakes_already_shown.rs`
//! - `fitting_text_into_rows.rs`
//! - `laying_out_the_question.rs`
//! - `keys_in_the_newer_encodings.rs`
//! - `the_terminal_while_the_question_is_on_it.rs`
//! - `reading_a_key_from_the_terminal.rs`
//! - `asking_the_terminal_where_the_cursor_is.rs`
//! - `drawing_the_question_on_the_terminal.rs`
//! - `asking_on_the_terminal.rs`
//! - `asking_about_a_held_line.rs`
//! - `hook_text_for_each_shell.rs`
//! - `telling_where_the_rules_are.rs`
//! - `telling_how_a_rule_acted.rs`
//! - `where_the_hook_and_the_setting_live.rs`
//! - `the_lines_put_into_start_files.rs`
//! - `reading_and_writing_files_on_disk.rs`
//! - `checking_commands_without_a_prompt.rs`
//! - `offering_the_start_line.rs`
//! - `checking_and_explaining_a_line.rs`
//! - `running_the_command_line.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './answer_for_the_hook';
//! export * from './folder_for_remembered_things';
//! export * from './recording_a_stopped_command';
//! export * from './desktop_notification';
//! export * from './mistakes_already_shown';
//! export * from './fitting_text_into_rows';
//! export * from './laying_out_the_question';
//! export * from './keys_in_the_newer_encodings';
//! export * from './the_terminal_while_the_question_is_on_it';
//! export * from './reading_a_key_from_the_terminal';
//! export * from './asking_the_terminal_where_the_cursor_is';
//! export * from './drawing_the_question_on_the_terminal';
//! export * from './asking_on_the_terminal';
//! export * from './asking_about_a_held_line';
//! export * from './hook_text_for_each_shell';
//! export * from './telling_where_the_rules_are';
//! export * from './telling_how_a_rule_acted';
//! export * from './where_the_hook_and_the_setting_live';
//! export * from './the_lines_put_into_start_files';
//! export * from './reading_and_writing_files_on_disk';
//! export * from './checking_commands_without_a_prompt';
//! export * from './offering_the_start_line';
//! export * from './checking_and_explaining_a_line';
//! export * from './running_the_command_line';
//! ```

/// Writes the answer in the layout the hook reads.
pub mod answer_for_the_hook;

/// Gives the folder for what has to be remembered between two runs.
pub mod folder_for_remembered_things;

/// Writes down when a command of a program was stopped.
pub mod recording_a_stopped_command;

/// Shows a warning on the desktop.
pub mod desktop_notification;

/// Remembers which mistakes a shell session was told.
pub mod mistakes_already_shown;

/// Cuts texts into rows that a terminal can show.
pub mod fitting_text_into_rows;

/// Writes the question about a held line as rows of text.
pub mod laying_out_the_question;

/// Translates keys from the newer encodings of terminals into the classic one.
pub mod keys_in_the_newer_encodings;

/// Holds the terminal while a question is on it.
pub mod the_terminal_while_the_question_is_on_it;

/// Waits for a key on the terminal and reads its bytes.
pub mod reading_a_key_from_the_terminal;

/// Asks the terminal in which column the cursor stands.
pub mod asking_the_terminal_where_the_cursor_is;

/// Draws the question and the typed line on the terminal.
pub mod drawing_the_question_on_the_terminal;

/// Shows the question and waits for the answer.
pub mod asking_on_the_terminal;

/// Asks about a held line and words the decision for the hook.
pub mod asking_about_a_held_line;

/// Holds the code that each shell runs at startup.
pub mod hook_text_for_each_shell;

/// Writes where the rule folder is and what is in its files.
pub mod telling_where_the_rules_are;

/// Words what one rule looked at and did,
/// for `explain`.
pub mod telling_how_a_rule_acted;

/// Finds where the hook and the setting stand for each shell.
pub mod where_the_hook_and_the_setting_live;

/// Writes the lines that switch the check on and off in a start file.
pub mod the_lines_put_into_start_files;

/// Reads,
/// writes and removes the files that hold those lines.
pub mod reading_and_writing_files_on_disk;

/// Switches the check on and off for commands that run without a prompt.
pub mod checking_commands_without_a_prompt;

/// Offers the start line and changes the start files of the shells.
pub mod offering_the_start_line;

/// Checks one typed line and explains what the rules did with it.
pub mod checking_and_explaining_a_line;

/// Runs `init`,
/// `check`,
/// `explain`,
/// `info` and `post-notification`.
pub mod running_the_command_line;
