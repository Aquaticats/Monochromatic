//! What:
//! Reads the configuration files a person wrote and the shipped default,
//! and turns them into the settings the prompt uses.
//! Why:
//! Every segment's rewrite,
//! switches,
//! command and output pattern,
//! and the Google Cloud account's mask are declared here once.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `configuration_mistakes.rs`:
//!   what is wrong and in which file and segment.
//! - `filling_matched_text_into_a_rewrite.rs`:
//!   the `$1`,
//!   `${name}`,
//!   `${len:name}` and `$$` of a rewrite's `with` text.
//! - `configuration_as_written.rs`:
//!   the shape of a configuration file before anything is merged.
//! - `merging_configuration_files.rs`:
//!   merges the default and every file while keeping each field's file.
//! - `configuration_ready_to_use.rs`:
//!   the compiled settings the rest of the program reads.
//! - `shipped_default.rs`:
//!   the shipped default configuration.
//! - `compiling_a_rewrite.rs`:
//!   compiles one segment's rewrite and says whether it changes anything.
//! - `preparing_the_configuration.rs`:
//!   compiles patterns and settles the account masking.
//! - `reading_the_configuration_folder.rs`:
//!   finds the folder and reads every `.jsonc` file in it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_the_configuration/index.ts
//! export * from './configuration_mistakes';
//! export * from './filling_matched_text_into_a_rewrite';
//! export * from './configuration_as_written';
//! export * from './merging_configuration_files';
//! export * from './configuration_ready_to_use';
//! export * from './shipped_default';
//! export * from './compiling_a_rewrite';
//! export * from './preparing_the_configuration';
//! export * from './reading_the_configuration_folder';
//! ```

/// Says what is wrong in a configuration file and which segment it is in.
pub mod configuration_mistakes;

/// Parses and expands the `with` text of a rewrite.
pub mod filling_matched_text_into_a_rewrite;

/// What a configuration file may hold.
pub mod configuration_as_written;

/// Merges the shipped default with every configuration file.
pub mod merging_configuration_files;

/// The configuration once every pattern is compiled and every entry checked.
pub mod configuration_ready_to_use;

/// The configuration the program ships with.
pub mod shipped_default;

/// Compiles one segment's rewrite and says whether it changes anything.
pub mod compiling_a_rewrite;

/// Turns the merged configuration into settings that are ready to use.
pub mod preparing_the_configuration;

/// Finds the configuration folder and reads every `.jsonc` file in it.
pub mod reading_the_configuration_folder;
