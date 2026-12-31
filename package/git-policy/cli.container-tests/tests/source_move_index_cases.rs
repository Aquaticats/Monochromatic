//! Captured TypeScript source-move index cases replayed against the Rust port.
//!
//! What:
//!  The integration test crate that loads the shared fixture support and the case families.
//! Why:
//!  One test binary holds every captured case while each family keeps its tests under the file line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of corpus.cases) assert.deepStrictEqual(actualOf(testCase), testCase.expected, testCase.name);
//! ```

use monochromatic_empty_home as _;

/// Shared fixture support and case families.
mod source_move_index_support;
