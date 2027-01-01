//! What:
//!  The captured TypeScript round six readings for the remaining re-export cases,
//!  checked through the real round six function over the same trees and texts.
//! Why:
//!  The earlier helper replay checked the captured round readings against a
//!  test-side formula and never called the ported round six function.
//!  Each named TypeScript case now runs the real function on its captured
//!  input and compares the whole reading to the captured TypeScript record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-re-exports-in-a-text-and-of-an-inline-module.unit.test.ts
//! // expect(roundSix({ root, sources })).toEqual(capturedReading);
//! ```

use monochromatic_empty_home as _;

/// Shared fixture loading,
/// runner and named case modules for the remaining re-export corpus.
#[path = "remaining_reexports_support/mod.rs"]
mod support;
