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
//! - `the_key.rs`
//! - `writing_a_file_in_one_step.rs`
//! - `one_file_for_each_secret.rs`
//! - `app_passwords.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './names_of_secrets';
//! export * from './the_key';
//! export * from './writing_a_file_in_one_step';
//! export * from './one_file_for_each_secret';
//! export * from './app_passwords';
//! ```

/// Says which texts can be the name of a secret.
pub mod names_of_secrets;

/// The key that opens the files,
/// and its public half that can only write them.
pub mod the_key;

/// Replaces a file so that a reader sees the old one or the new one and never a half.
pub mod writing_a_file_in_one_step;

/// The folder with the encrypted files.
pub mod one_file_for_each_secret;

/// App passwords,
/// of which only a hash is kept.
pub mod app_passwords;
