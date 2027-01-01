//! What:
//!  Shared helpers for the split placement tree reference corpus tests.
//! Why:
//!  Each tree case copies its committed files into a disposable folder,
//!  strips `.fixture` from stored samples and applies the recorded overlay,
//!  and the direct TypeScript cases reuse the same materializer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // mod split_placement_tree_support;
//! ```

#[path = "split_placement_tree_fixture_index.rs"]
mod split_placement_tree_fixture_index;
#[path = "split_placement_tree_fixture_tree.rs"]
mod split_placement_tree_fixture_tree;
#[path = "split_placement_tree_normalization.rs"]
mod split_placement_tree_normalization;
#[path = "split_placement_tree_outcomes.rs"]
mod split_placement_tree_outcomes;
#[path = "split_placement_tree_placement_values.rs"]
mod split_placement_tree_placement_values;
#[path = "split_placement_tree_pure_cases.rs"]
mod split_placement_tree_pure_cases;
#[path = "split_placement_tree_rows_cases.rs"]
mod split_placement_tree_rows_cases;
#[path = "split_placement_tree_tree_cases.rs"]
mod split_placement_tree_tree_cases;
#[path = "split_placement_tree_typescript_cases.rs"]
mod split_placement_tree_typescript_cases;
