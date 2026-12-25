//! What:
//! Reads the rules file and checks it.
//! Why:
//! The rules say where each secret may go.
//! With a mistake in them nothing is given out,
//! because a guess could send a secret to the wrong place.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `sites_that_anyone_could_own.rs`
//! - `patterns_for_the_whole_text.rs`
//! - `rules_as_written.rs`
//! - `rules_for_one_thing.rs`
//! - `rules_that_were_checked.rs`
//! - `rules_on_disk.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './sites_that_anyone_could_own';
//! export * from './patterns_for_the_whole_text';
//! export * from './rules_as_written';
//! export * from './rules_for_one_thing';
//! export * from './rules_that_were_checked';
//! export * from './rules_on_disk';
//! ```

/// Finds patterns for sites that would also fit a stranger's site.
pub mod sites_that_anyone_could_own;

/// Patterns that have to fit a text from start to end.
pub mod patterns_for_the_whole_text;

/// What the rules file may hold,
/// before anything in it is checked.
pub mod rules_as_written;

/// The rules for one secret and for one app password.
pub mod rules_for_one_thing;

/// The rules after every check,
/// and the questions the rest of the program asks them.
pub mod rules_that_were_checked;

/// The rules file,
/// read again only when it has changed.
pub mod rules_on_disk;
