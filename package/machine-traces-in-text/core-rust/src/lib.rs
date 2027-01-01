//! What:
//!     Finds the machine traces a branch may not publish in one line of text.
//! Why:
//!     Calls that read a line for addresses,
//!     identifiers,
//!     keys,
//!     account shapes or listing rows share these parsers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Exports the line classifiers and branch-text readers of the branch scan.
//! ```

/// Gives this library's test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;
