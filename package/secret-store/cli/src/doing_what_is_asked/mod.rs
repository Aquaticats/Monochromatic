//! What:
//! Does what a person asks for on the command line.
//! Why:
//! Each command is short,
//! because the work is done elsewhere.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `giving_up_the_group.rs`
//! - `a_place_for_a_moment.rs`
//! - `becoming_the_administrator.rs`
//! - `asking_the_service.rs`
//! - `starting_a_shell.rs`
//! - `settling_into_a_terminal.rs`
//! - `running_a_program.rs`
//! - `looking_at_the_store.rs`
//! - `asking_a_question.rs`
//! - `whether_another_secret_comes_first.rs`
//! - `checking_the_store.rs`
//! - `reading_a_hidden_value.rs`
//! - `opening_the_folder_and_reading_a_name.rs`
//! - `choosing_a_master_key.rs`
//! - `changing_a_secret.rs`
//! - `changing_master_keys.rs`
//! - `changing_the_rules.rs`
//! - `choosing_from_a_list.rs`
//! - `settings_files_of_shells.rs`
//! - `offering_to_every_shell.rs`
//! - `asking_how_tightly.rs`
//! - `who_started_this.rs`
//! - `secrets_for_apps.rs`
//! - `preparing_a_container.rs`
//! - `commands_that_need_the_administrator.rs`
//! - `commands_that_need_no_administrator.rs`
//! - `what_can_be_typed_on_the_command_line.rs`
//! - `command_line.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './giving_up_the_group';
//! export * from './a_place_for_a_moment';
//! export * from './becoming_the_administrator';
//! export * from './asking_the_service';
//! export * from './starting_a_shell';
//! export * from './settling_into_a_terminal';
//! export * from './running_a_program';
//! export * from './looking_at_the_store';
//! export * from './asking_a_question';
//! export * from './whether_another_secret_comes_first';
//! export * from './checking_the_store';
//! export * from './reading_a_hidden_value';
//! export * from './opening_the_folder_and_reading_a_name';
//! export * from './choosing_a_master_key';
//! export * from './changing_a_secret';
//! export * from './changing_master_keys';
//! export * from './changing_the_rules';
//! export * from './choosing_from_a_list';
//! export * from './settings_files_of_shells';
//! export * from './offering_to_every_shell';
//! export * from './asking_how_tightly';
//! export * from './who_started_this';
//! export * from './secrets_for_apps';
//! export * from './preparing_a_container';
//! export * from './commands_that_need_the_administrator';
//! export * from './commands_that_need_no_administrator';
//! export * from './what_can_be_typed_on_the_command_line';
//! export * from './command_line';
//! ```

/// Gives up what makes this command special,
/// before anything else is started.
pub mod giving_up_the_group;

/// A folder for files that are needed only for a moment.
pub mod a_place_for_a_moment;

/// Starts this command again as the administrator,
/// which asks for the password.
pub mod becoming_the_administrator;

/// Asks the service and explains when that does not work.
pub mod asking_the_service;

/// `secret shell`.
pub mod starting_a_shell;

/// `secret init fish`,
/// and the same for other shells.
pub mod settling_into_a_terminal;

/// `secret run`.
pub mod running_a_program;

/// `secret list` and `secret status`.
pub mod looking_at_the_store;

/// Asks a person something short on the terminal.
pub mod asking_a_question;

/// Whether something else could start when a person types `secret`.
pub mod whether_another_secret_comes_first;

/// `secret doctor`.
pub mod checking_the_store;

/// Reads a value from the terminal without showing it.
pub mod reading_a_hidden_value;

/// Opens the folder of the person and reads the name of a secret.
pub mod opening_the_folder_and_reading_a_name;

/// Chooses which master key a new secret gets.
pub mod choosing_a_master_key;

/// `secret set`,
/// `secret show` and `secret remove`.
pub mod changing_a_secret;

/// `secret key`,
/// and what to do around a BIOS update.
pub mod changing_master_keys;

/// `secret rules`.
pub mod changing_the_rules;

/// A list in which a person ticks what they want.
pub mod choosing_from_a_list;

/// The files that shells read when a terminal opens.
pub mod settings_files_of_shells;

/// `secret init`.
pub mod offering_to_every_shell;

/// Asks how tightly master keys are tied to this computer.
pub mod asking_how_tightly;

/// Which program started this command.
pub mod who_started_this;

/// `secret get` and `secret app-password`.
pub mod secrets_for_apps;

/// The hidden command that Podman runs before it creates a container.
pub mod preparing_a_container;

/// Does what was typed when the command needs the administrator.
pub mod commands_that_need_the_administrator;

/// Does what was typed when the command needs no administrator.
pub mod commands_that_need_no_administrator;

/// What can be typed on the command line.
pub mod what_can_be_typed_on_the_command_line;

/// Reads what was typed and starts the right part.
pub mod command_line;
