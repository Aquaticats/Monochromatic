//! What:
//! Patterns that have to fit a text from its start to its end,
//! with the checks a program makes of one.
//! Why:
//! More than one program decides with the same rules,
//! and a copy of them could drift apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './patterns_for_the_whole_text.ts';
//! export * from './sites_that_anyone_could_own.ts';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Finds patterns for sites that would also fit a stranger's site.
pub mod sites_that_anyone_could_own;

/// Patterns that have to fit a text from start to end.
pub mod patterns_for_the_whole_text;

/// Whether the language of a pattern holds every text.
mod texts_a_pattern_fits;
