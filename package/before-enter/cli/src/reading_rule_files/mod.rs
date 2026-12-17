//! What:
//! Reads the rule files a person wrote,
//! and keeps the line of everything in them.
//! Why:
//! A mistake has to be reported with its file and the rule it is in while all other rules go on working.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `json_values_with_their_places.rs`
//! - `rules_as_written.rs`
//! - `reading_texts_rewrites_and_variables.rs`
//! - `reading_a_condition.rs`
//! - `reading_one_rule.rs`
//! - `reading_the_rule_folder.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './json_values_with_their_places';
//! export * from './rules_as_written';
//! export * from './reading_texts_rewrites_and_variables';
//! export * from './reading_a_condition';
//! export * from './reading_one_rule';
//! export * from './reading_the_rule_folder';
//! ```

/// Reads `.jsonc` text and keeps the line of every value.
pub mod json_values_with_their_places;

/// The shapes a rule file is made of,
/// before any name in it is looked up.
pub mod rules_as_written;

/// Reads the parts of a rule that hold text:
/// strings,
/// `rewrite` and `env`.
pub mod reading_texts_rewrites_and_variables;

/// Reads `when`,
/// with everything nested in it.
pub mod reading_a_condition;

/// Reads one rule with all its keys.
pub mod reading_one_rule;

/// Finds the rule files and reads them into one list of strings and one of rules.
pub mod reading_the_rule_folder;
