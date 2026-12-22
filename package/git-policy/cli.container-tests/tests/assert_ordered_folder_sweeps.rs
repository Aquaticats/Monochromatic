//! What:
//!  Behavioral controls for the every-source-folder sweep assertions the initial port lacked.
//! Why:
//!  Each test replays one captured TypeScript case through the real Rust binary,
//!  or reads the live placement data,
//!  so the original assertions keep teeth after the port.

/// Import the private support helpers for this suite.
#[path = "assert_ordered_folder_sweeps_support/mod.rs"]
mod assert_ordered_folder_sweeps_support;

/// Import the captured-case replay helper.
use assert_ordered_folder_sweeps_support::replay_case;
/// Import the live placement and stand-in helpers.
use assert_ordered_folder_sweeps_support::{
    assert_compiled_stand_in_answers_from_search_path,
    assert_live_split_folders_place_without_refusal,
};

/// A non-dry-run sweep refuses a two-path modified and untracked tree before any move.
#[test]
fn dirty_tree_two_paths_real_refuses_before_any_move() {
    replay_case("dirty-tree-two-paths-real");
}

/// A non-dry-run sweep leaves an unnamed standing folder untouched and exits nonzero.
#[test]
fn unnamed_real_leaves_the_unnamed_folder_untouched() {
    replay_case("unnamed-real");
}

/// A placement-stage refusal at the first folder writes nothing and commits nothing.
#[test]
fn refuses_first_folder_at_placement_and_writes_nothing() {
    replay_case("refuses-first-folder-placement");
}

/// A real sweep moves and commits the first folder before refusing the second at placement.
#[test]
fn moves_first_folder_then_refuses_second_at_placement() {
    replay_case("moves-first-then-refuses-second-placement");
}

/// Starting below the repository root still reads uncommitted status at that root.
#[test]
fn dirty_tree_below_root_reads_status_at_repository_root() {
    replay_case("dirty-tree-below-root");
}

/// A nested folder is reported already at its target after its parent moved its files.
#[test]
fn nested_folder_is_already_at_its_target_after_parent_move() {
    replay_case("nested-folder-already-target");
}

/// A second real sweep moves nothing and makes no new commit.
#[test]
fn second_real_sweep_moves_nothing_and_makes_no_commit() {
    replay_case("second-real-sweep");
}

/// The two split folders place every live file and refuse none.
#[test]
fn live_split_folders_place_every_file_and_refuse_none() {
    assert_live_split_folders_place_without_refusal();
}

/// The compiled stand-in runs as `git` from a closed search path without Node.
#[test]
fn compiled_stand_in_runs_as_git_from_search_path_without_node() {
    assert_compiled_stand_in_answers_from_search_path();
}
