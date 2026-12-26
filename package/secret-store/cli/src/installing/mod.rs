//! What:
//! Installs and removes everything that needs the administrator.
//! Why:
//! A person types one command for each,
//! and nothing is left behind afterwards.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `texts_for_other_programs.rs`
//! - `telling_other_programs.rs`
//! - `whether_sudo_asks.rs`
//! - `certificates_on_disk.rs`
//! - `files_of_a_person.rs`
//! - `master_keys_on_this_computer.rs`
//! - `install.rs`
//! - `uninstall.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './texts_for_other_programs';
//! export * from './telling_other_programs';
//! export * from './whether_sudo_asks';
//! export * from './certificates_on_disk';
//! export * from './files_of_a_person';
//! export * from './master_keys_on_this_computer';
//! export * from './install';
//! export * from './uninstall';
//! ```

/// The settings for systemd,
/// `sudo` and AppArmor.
pub mod texts_for_other_programs;

/// Starts programs such as `systemctl` and says what went wrong.
pub mod telling_other_programs;

/// Whether `sudo` asks a person for their password.
pub mod whether_sudo_asks;

/// The files with certificates that programs read.
pub mod certificates_on_disk;

/// The folder of a person and what the administrator keeps about it.
pub mod files_of_a_person;

/// Makes master keys and locks some of them to this computer.
pub mod master_keys_on_this_computer;

/// `secret install`.
pub mod install;

/// `secret uninstall`.
pub mod uninstall;
