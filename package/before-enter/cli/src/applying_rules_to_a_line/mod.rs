//! What:
//! Applies the rules to one typed line.
//! Why:
//! It only works out what should happen;
//! nothing in here prints,
//! waits or runs a command.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `variables_a_command_sees.rs`
//! - `what_a_rule_looks_at_and_changes.rs`
//! - `writing_changes_into_a_line.rs`
//! - `taking_a_line_apart.rs`
//! - `testing_a_condition.rs`
//! - `applying_one_rule.rs`
//! - `merging_parallel_changes.rs`
//! - `applying_every_rule.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './variables_a_command_sees.ts';
//! export * from './what_a_rule_looks_at_and_changes.ts';
//! export * from './writing_changes_into_a_line.ts';
//! export * from './taking_a_line_apart.ts';
//! export * from './testing_a_condition.ts';
//! export * from './applying_one_rule.ts';
//! export * from './merging_parallel_changes.ts';
//! export * from './applying_every_rule.ts';
//! ```

/// Works out the variables of a command and writes new ones in front of it.
pub mod variables_a_command_sees;

/// The shapes that pass between rules,
/// groups and the caller.
pub mod what_a_rule_looks_at_and_changes;

/// Orders the changes to a line and writes them at once.
pub mod writing_changes_into_a_line;

/// Finds the texts in a line that rules look at.
pub mod taking_a_line_apart;

/// Decides whether a condition is true for a text.
pub mod testing_a_condition;

/// Gives one rule its turn at a line.
pub mod applying_one_rule;

/// Compares what parallel rules changed and puts it together.
pub mod merging_parallel_changes;

/// Goes through all rules and groups in their order.
pub mod applying_every_rule;
