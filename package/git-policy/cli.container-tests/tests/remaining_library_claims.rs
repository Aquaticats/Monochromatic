//! What:
//!  Rust controls for the remaining TypeScript claims about library placement readings from rounds ten,
//!  eleven and thirteen.
//! Why:
//!  Each listed TypeScript case asserts a round reading on a fixture tree that
//!  the older Rust tests checked only per library or on another fixture.
//!  These tests run the real round functions on those exact trees and compare
//!  the whole readings with the captured TypeScript oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts
//! ```

use monochromatic_empty_home as _;

#[path = "remaining_library_claims_support/mod.rs"]
mod support;
