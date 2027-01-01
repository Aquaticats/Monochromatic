//! What:
//! The library behind the `before-enter` program:
//! a folder for each step,
//! from a typed line to an answer.
//! Why:
//! Kept apart from `main.rs`,
//! so tests can call each step without starting a process.
//! Each folder uses only folders declared before it,
//! and the links in its `uses` folder say which.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './reading_shell_text';
//! export * from './reading_rule_files';
//! export * from './preparing_rules';
//! export * from './applying_rules_to_a_line';
//! export * from './answering_the_shell_and_the_person';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Understands a typed line the way its shell does:
/// its commands,
/// words,
/// quotes and variables.
pub mod reading_shell_text;

/// Reads the rule files a person wrote,
/// and keeps the line of everything in them.
pub mod reading_rule_files;

/// Makes the rules ready to run:
/// looks up names,
/// joins strings and compiles patterns.
pub mod preparing_rules;

/// Applies the rules to one typed line.
pub mod applying_rules_to_a_line;

/// Talks to the shell and to the person:
/// the command line,
/// the hooks,
/// the answer and the notifications.
pub mod answering_the_shell_and_the_person;
