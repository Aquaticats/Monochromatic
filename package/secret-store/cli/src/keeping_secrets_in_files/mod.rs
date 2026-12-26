//! What:
//! Keeps each secret in an encrypted file of its own.
//! Why:
//! With one file for all of them,
//! changing one secret means opening every other.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `names_of_secrets.rs`
//! - `names_of_master_keys.rs`
//! - `the_key.rs`
//! - `master_keys.rs`
//! - `the_folder_of_master_keys.rs`
//! - `writing_a_file_in_one_step.rs`
//! - `what_went_wrong_with_a_secret.rs`
//! - `one_file_for_each_secret.rs`
//! - `app_passwords.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './names_of_secrets';
//! export * from './names_of_master_keys';
//! export * from './the_key';
//! export * from './master_keys';
//! export * from './the_folder_of_master_keys';
//! export * from './writing_a_file_in_one_step';
//! export * from './what_went_wrong_with_a_secret';
//! export * from './one_file_for_each_secret';
//! export * from './app_passwords';
//! ```

/// Says which texts can be the name of a secret.
pub mod names_of_secrets;

/// Says what a master key can be called,
/// and names the two that every installation has.
pub mod names_of_master_keys;

/// The key that opens the files,
/// and its public half that can only write them.
pub mod the_key;

/// The master keys that somebody has at hand,
/// each found by its name.
pub mod master_keys;

/// The folder with one file for each master key.
pub mod the_folder_of_master_keys;

/// Replaces a file so that a reader sees the old one or the new one and never a half.
pub mod writing_a_file_in_one_step;

/// What can go wrong with a secret and the words that tell it.
pub mod what_went_wrong_with_a_secret;

/// The folder with the encrypted files.
pub mod one_file_for_each_secret;

/// App passwords,
/// of which only a hash is kept.
pub mod app_passwords;
