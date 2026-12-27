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
//! - `rules_as_written.rs`
//! - `rules_for_one_thing.rs`
//! - `rules_that_were_checked.rs`
//! - `rules_on_disk.rs`
//!
//! The patterns themselves live in their own package,
//! `package/pattern-for-the-whole-text/core-rust`,
//! and are used here under their old name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './rules_as_written';
//! export * from './rules_for_one_thing';
//! export * from './rules_that_were_checked';
//! export * from './rules_on_disk';
//! ```

/// What:
/// The pattern and the questions this crate asks it,
/// under the name the module had while it lived in this folder.
/// Why:
/// The checks live in one package that more than one program uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as patterns_for_the_whole_text from '@monochromatic-dev/pattern-for-the-whole-text-core-rust';
/// ```
pub use monochromatic_pattern_for_the_whole_text::patterns_for_the_whole_text;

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
