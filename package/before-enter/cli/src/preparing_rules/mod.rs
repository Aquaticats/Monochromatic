//! What:
//! Makes the rules ready to run:
//! looks up names,
//! joins strings and compiles patterns.
//! Why:
//! Everything that can be wrong in a rule is found here,
//! so applying rules to a line cannot fail.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `filling_matched_text_into_a_rewrite.rs`
//! - `rules_ready_to_run.rs`
//! - `listing_mistakes_once.rs`
//! - `joining_named_strings.rs`
//! - `finding_names_that_lead_back_to_themselves.rs`
//! - `preparing_a_condition.rs`
//! - `giving_each_name_to_one_rule.rs`
//! - `preparing_one_rule.rs`
//! - `preparing_groups_of_rules.rs`
//! - `preparing_every_rule.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './filling_matched_text_into_a_rewrite.ts';
//! export * from './rules_ready_to_run.ts';
//! export * from './listing_mistakes_once.ts';
//! export * from './joining_named_strings.ts';
//! export * from './finding_names_that_lead_back_to_themselves.ts';
//! export * from './preparing_a_condition.ts';
//! export * from './giving_each_name_to_one_rule.ts';
//! export * from './preparing_one_rule.ts';
//! export * from './preparing_groups_of_rules.ts';
//! export * from './preparing_every_rule.ts';
//! ```

/// Puts what a pattern caught where `$1` or `${name}` stands,
/// or how long it is where `${len:name}` stands.
pub mod filling_matched_text_into_a_rewrite;

/// The shapes of rules once every name is looked up and every pattern compiled.
pub mod rules_ready_to_run;

/// Keeps lists of mistakes free of repeats and words a mistake for printing.
pub mod listing_mistakes_once;

/// Works out the finished text of every string a rule uses.
pub mod joining_named_strings;

/// Turns off strings and rules whose names lead in a circle.
pub mod finding_names_that_lead_back_to_themselves;

/// Looks up the names in a condition and compiles its patterns.
pub mod preparing_a_condition;

/// Settles which rule has a name when several want it,
/// and stands in for one that is off.
pub mod giving_each_name_to_one_rule;

/// Makes one rule ready,
/// or off when something in it is wrong.
pub mod preparing_one_rule;

/// Leaves out the rules that are off.
pub mod preparing_groups_of_rules;

/// Runs all these steps in their order.
pub mod preparing_every_rule;
