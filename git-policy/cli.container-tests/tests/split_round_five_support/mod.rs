//! What:
//!  Shared fixture,
//!  normalization,
//!  runner,
//!  index and named case modules for the split round five corpus.
//! Why:
//!  One integration test binary replays every committed case.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // mod split_round_five_support;
//! ```

#[path = "split_round_five_comment_and_placement_cases.rs"]
mod split_round_five_comment_and_placement_cases;
#[path = "split_round_five_extra_controls.rs"]
mod split_round_five_extra_controls;
#[path = "split_round_five_fixture_tree.rs"]
mod split_round_five_fixture_tree;
#[path = "split_round_five_index_cases.rs"]
mod split_round_five_index_cases;
#[path = "split_round_five_manifest_cases.rs"]
mod split_round_five_manifest_cases;
#[path = "split_round_five_normalization.rs"]
mod split_round_five_normalization;
#[path = "split_round_five_path_cases.rs"]
mod split_round_five_path_cases;
#[path = "split_round_five_runner.rs"]
mod split_round_five_runner;
#[path = "split_round_five_standing_cases.rs"]
mod split_round_five_standing_cases;
