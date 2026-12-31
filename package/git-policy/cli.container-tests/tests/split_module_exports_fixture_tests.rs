//! What:
//!  The captured TypeScript tests for inline module shapes,
//!  re-export paths and the round 6 lines that stay left out.
//! Why:
//!  Every named TypeScript test keeps its own Rust test through the committed reference capture,
//!  and the extra edge cases cover the negative branches beside them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-re-exports-in-a-text-and-of-an-inline-module.unit.test.ts
//! ```

use monochromatic_empty_home as _;

/// Shared fixture loading,
/// typed records and index verification.
#[path = "split_module_exports_test_support/mod.rs"]
mod support;

/// Line-preserving blanking over the existing non-code piece scanner.
#[path = "split_module_exports_test_support/split_module_exports_blanking.rs"]
mod blanking;

/// Replay helpers for captured calls and round 6 readings.
#[path = "split_module_exports_test_support/split_module_exports_replay.rs"]
mod replay;

/// The direct blanking,
/// shape and re-export path named tests.
#[path = "split_module_exports_test_support/split_module_exports_direct_tests.rs"]
mod direct_tests;

/// The captured one-text round 6 named tests.
#[path = "split_module_exports_test_support/split_module_exports_text_cases_tests.rs"]
mod text_cases_tests;

/// The captured disposable-tree round 6 named tests.
#[path = "split_module_exports_test_support/split_module_exports_tree_cases_tests.rs"]
mod tree_cases_tests;

/// Extra edge cases and fixture index digest checks.
#[path = "split_module_exports_test_support/split_module_exports_extra_cases_tests.rs"]
mod extra_cases_tests;
