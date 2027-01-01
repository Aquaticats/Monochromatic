//! What:
//!  Shared helpers for the split placement input reference corpus tests.
//! Why:
//!  Each tree case copies its committed files into a disposable folder,
//!  strips `.fixture` from stored samples and creates the recorded links.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // mod split_placement_inputs_corpus_support;
//! ```

#[path = "split_placement_inputs_fixture_index.rs"]
mod split_placement_inputs_fixture_index;
#[path = "split_placement_inputs_fixture_tree.rs"]
mod split_placement_inputs_fixture_tree;
#[path = "split_placement_inputs_normalization.rs"]
mod split_placement_inputs_normalization;
#[path = "split_placement_inputs_pure_cases.rs"]
mod split_placement_inputs_pure_cases;
#[path = "split_placement_inputs_tree_cases.rs"]
mod split_placement_inputs_tree_cases;
