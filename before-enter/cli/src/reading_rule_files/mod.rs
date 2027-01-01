//! What:
//! Reads the rule files a person wrote,
//! and knows which rule everything in them belongs to.
//! Why:
//! A mistake has to be reported with its file and the rule it is in while all other rules go on working.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `mistakes_and_the_part_they_are_in.rs`
//! - `rules_as_written.rs`
//! - `reading_the_rule_folder.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './mistakes_and_the_part_they_are_in';
//! export * from './rules_as_written';
//! export * from './reading_the_rule_folder';
//! ```

/// Says what is wrong and in which rule or string.
pub mod mistakes_and_the_part_they_are_in;

/// What a rule file may hold,
/// before any name in it is looked up.
pub mod rules_as_written;

/// Finds the rule files and reads them into one list of strings and one of rules.
pub mod reading_the_rule_folder;
