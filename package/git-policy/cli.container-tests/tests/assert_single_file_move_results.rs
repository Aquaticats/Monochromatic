//! Behavioral controls for the single-file source mover against TypeScript captures.
//!
//! Every case replays a real TypeScript input from
//! `fixtures/assert-single-file-move-results`
//! in a disposable tree and compares the full outcome,
//! while the tests below also assert the named facts the original TypeScript
//! assertions read.

mod assert_single_file_move_results_support;

use assert_single_file_move_results_support::assert_commit_names;
use assert_single_file_move_results_support::moved_pairs;
use assert_single_file_move_results_support::placement_pairs;
use assert_single_file_move_results_support::read_tree_file;
use assert_single_file_move_results_support::replay_case;
use assert_single_file_move_results_support::replay_inner_folder_pass;
use assert_single_file_move_results_support::replay_move_case;
use assert_single_file_move_results_support::replay_sweep_and_two_files;
use assert_single_file_move_results_support::tree_text;
use assert_single_file_move_results_support::widened_lines;
use serde_json::Value;
use std::fs;
use std::path::Path;

#[test]
fn read_moved_tree_placement_refuses_missing_folder_and_leaving_names_alpha() {
    let replayed = replay_case("readers-moved-tree");
    assert_eq!(replayed.outcome["refusal"]["name"], "PlacementDataError");
    assert!(
        replayed.outcome["refusal"]["message"]
            .as_str()
            .expect("message")
            .contains("the source folder 'native/gone_folder' is not in this crate")
    );
    assert_eq!(
        placement_pairs(&replayed.outcome["answer"]),
        vec![
            "native/first_folder/alpha.rs -> native/second_folder/alpha.rs",
            "native/first_folder/alpha_tests.rs -> native/second_folder/alpha_tests.rs",
        ]
    );
    assert_eq!(replayed.outcome["leaving"]["theFolderGoes"], false);
    assert_eq!(
        replayed.outcome["leaving"]["modules"],
        Value::Array(vec![Value::String("alpha".to_string()), Value::String("alpha_tests".to_string())])
    );
}

#[test]
fn move_alpha_into_standing_folder_matches_moved_tree_capture() {
    let replayed = replay_move_case("move-alpha-to-standing-folder");
    let report = &replayed.outcome["report"];
    assert_eq!(report["commit"]["hash"], "<hash>");
    assert_eq!(
        placement_pairs(report),
        vec![
            "native/first_folder/alpha.rs -> native/second_folder/alpha.rs",
            "native/first_folder/alpha_tests.rs -> native/second_folder/alpha_tests.rs",
        ]
    );
    let root = Path::new(replayed.root.as_str());
    assert!(root.join("src/native/second_folder/alpha.rs").exists());
    assert!(root.join("src/native/second_folder/alpha_tests.rs").exists());
    assert!(!root.join("src/native/first_folder/alpha.rs").exists());
    let left = read_tree_file(replayed.root.as_str(), "src/native/first_folder/mod.rs");
    assert!(left.contains("//!  A moved tree whose one row changed after the folder was moved."));
    assert!(left.contains("pub mod beta;"));
    assert!(!left.contains("pub mod alpha;"));
    assert!(!left.contains("pub use alpha::Alpha;"));
    assert!(left.contains("the_name_one"));
    assert!(left.contains("pub use beta::"));
    assert!(!left.contains("`alpha.rs`"));
    assert!(left.contains("`beta.rs`"));
    let gained = read_tree_file(replayed.root.as_str(), "src/native/second_folder/mod.rs");
    assert!(gained.contains("pub mod gamma;"));
    assert!(gained.contains("pub mod alpha;"));
    assert!(gained.contains("`alpha.rs`"));
    assert!(gained.contains("pub use alpha::Alpha;"));
    assert!(gained.find("`alpha.rs`") < gained.find("`gamma.rs`"));
    assert_commit_names(
        report,
        &[
            "src/native/first_folder/alpha.rs",
            "src/native/second_folder/alpha.rs",
            "src/native/first_folder/alpha_tests.rs",
            "src/native/second_folder/alpha_tests.rs",
            "src/native/first_folder/mod.rs",
            "src/native/second_folder/mod.rs",
            "src/native/reader/reader.rs",
            "src/native/reader/reader_braced.rs",
            "src/native/first_folder/beta.rs",
        ],
    );
}

#[test]
fn move_delta_into_new_folder_writes_index_link_and_crate_root() {
    let replayed = replay_move_case("move-delta-to-new-folder");
    let created = read_tree_file(replayed.root.as_str(), "src/native/third_folder/mod.rs");
    assert!(created.contains("The fixture's folder no move has made yet"));
    assert!(created.contains("Files in this folder,"));
    assert!(created.contains("`delta.rs`"));
    assert!(created.contains("pub mod delta;"));
    let third_link = Path::new(replayed.root.as_str()).join("src/native/third_folder/uses/testing");
    assert!(fs::symlink_metadata(&third_link).expect("link metadata").file_type().is_symlink());
    assert_eq!(
        fs::read_link(&third_link).expect("link target"),
        Path::new("../../testing")
    );
    let root_text = read_tree_file(replayed.root.as_str(), "src/native/lib.rs");
    assert!(root_text.contains("pub mod third_folder;"));
    assert!(root_text.contains("pub mod first_folder;"));
    let first_link = Path::new(replayed.root.as_str()).join("src/native/first_folder/uses/testing");
    assert!(fs::symlink_metadata(&first_link).expect("link metadata").file_type().is_symlink());
    let delta = read_tree_file(replayed.root.as_str(), "src/native/third_folder/delta.rs");
    assert!(delta.contains("the_name_one"));
    assert!(delta.contains("the_name_two"));
}

#[test]
fn move_last_file_removes_folder_merges_index_and_root_declaration() {
    let replayed = replay_move_case("move-last-file-out");
    let mut moved = moved_pairs(&replayed.outcome["report"]);
    moved.sort();
    assert_eq!(
        moved,
        vec![
            "src/native/last_folder/mod.rs -> src/native/second_folder/mod.rs",
            "src/native/last_folder/only_file.rs -> src/native/second_folder/only_file.rs",
        ]
    );
    let root = Path::new(replayed.root.as_str());
    assert!(!root.join("src/native/last_folder").exists());
    assert!(root.join("src/native/second_folder/only_file.rs").exists());
    let gained = read_tree_file(replayed.root.as_str(), "src/native/second_folder/mod.rs");
    assert!(gained.contains("pub mod gamma;"));
    assert!(gained.contains("pub mod only_file;"));
    assert!(gained.contains("`only_file.rs`"));
    assert!(!read_tree_file(replayed.root.as_str(), "src/native/lib.rs").contains("pub mod last_folder;"));
}

#[test]
fn move_alpha_widens_beta_in_real_and_dry_run_reports() {
    let real = replay_move_case("move-alpha-to-standing-folder");
    assert_eq!(
        widened_lines(&real.outcome["report"]),
        vec!["src/native/first_folder/beta.rs: Beta"]
    );
    let beta = read_tree_file(real.root.as_str(), "src/native/first_folder/beta.rs");
    assert!(beta.contains("pub(crate) struct Beta;"));
    assert!(beta.contains("use crate::second_folder::alpha::Alpha;"));
    assert!(
        read_tree_file(real.root.as_str(), "src/native/reader/reader.rs")
            .contains("use crate::second_folder::alpha::Alpha;")
    );
    let braced = read_tree_file(real.root.as_str(), "src/native/reader/reader_braced.rs");
    assert!(braced.contains("use crate::second_folder::{"));
    assert!(braced.contains("alpha::Alpha"));
    let moved = read_tree_file(real.root.as_str(), "src/native/second_folder/alpha.rs");
    assert!(moved.contains("crate::first_folder::beta::Beta"));
    let dry = replay_move_case("move-alpha-to-standing-folder-dry-run");
    assert_eq!(dry.outcome["report"]["dryRun"], true);
    assert_eq!(
        widened_lines(&dry.outcome["report"]),
        vec!["src/native/first_folder/beta.rs: Beta"]
    );
    assert_eq!(dry.outcome["gitCalls"], Value::Array(Vec::new()));
    assert!(dry.outcome["report"]["commit"].is_null());
    assert!(Path::new(dry.root.as_str()).join("src/native/first_folder/alpha.rs").exists());
    assert!(!Path::new(dry.root.as_str()).join("src/native/second_folder/alpha.rs").exists());
}

#[test]
fn rewrite_text_staying_file_under_shelf_keeps_its_path() {
    let replayed = replay_case("rewrite-text-shelf-staying");
    assert_eq!(
        replayed.outcome["value"],
        "use crate::a_group_of_two_folders::the_folder::beta::Beta;\n"
    );
    assert!(
        !replayed.outcome["value"]
            .as_str()
            .expect("rewritten text")
            .contains("the_folder::the_folder")
    );
}

#[test]
fn move_shelf_parent_places_no_parent_index_as_child() {
    let replayed = replay_move_case("move-shelf-parent-nothing");
    assert_eq!(replayed.outcome["report"]["nothingToMove"], true);
    assert_eq!(replayed.outcome["report"]["placements"], Value::Array(Vec::new()));
    assert!(replayed.outcome["report"]["commit"].is_null());
    let root = Path::new(replayed.root.as_str());
    assert!(root.join("src/native/shelf_parent/mod.rs").exists());
    assert!(!root.join("src/native/shelf_parent/inner/mod.rs").exists());
}

#[test]
fn braced_use_rewrites_leave_staying_folder_names_alone() {
    let replayed = replay_case("braced-use-staying-folder");
    assert_eq!(replayed.outcome["ok"], true);
    assert_eq!(replayed.outcome["value"], Value::Array(Vec::new()));
}

#[test]
fn move_unheld_target_folder_refuses_and_leaves_tree() {
    let replayed = replay_move_case("move-unheld-target-folder-refused");
    assert_eq!(replayed.outcome["ok"], false);
    assert_eq!(replayed.outcome["name"], "SourceFolderMoveRefusalError");
    assert!(
        replayed.outcome["message"]
            .as_str()
            .expect("message")
            .contains(
                "which layout-placement/the-group-of-each-target-folder.json does not hold as a target folder"
            )
    );
    assert_eq!(replayed.outcome["gitCalls"], Value::Array(Vec::new()));
    assert_eq!(
        replayed.outcome["tree"],
        replayed.case["expected"]["tree"]
    );
}

#[test]
fn move_braced_two_folder_list_refuses_and_leaves_tree() {
    let replayed = replay_move_case("move-braced-two-folders-refused");
    assert_eq!(replayed.outcome["ok"], false);
    assert_eq!(replayed.outcome["name"], "SourceFolderMoveRefusalError");
    assert!(
        replayed.outcome["message"]
            .as_str()
            .expect("message")
            .contains("a braced item names one folder")
    );
    assert_eq!(replayed.outcome["gitCalls"], Value::Array(Vec::new()));
    assert_eq!(
        replayed.outcome["tree"],
        replayed.case["expected"]["tree"]
    );
}

#[test]
fn nested_allow_list_sweep_matches_two_file_moves() {
    let replayed = replay_sweep_and_two_files("nested-allow-list-sweep-and-two-files");
    let outcome = &replayed.outcome;
    assert_eq!(outcome["treesEqual"], true);
    assert_eq!(
        placement_pairs(&outcome["sweep"]["report"]),
        vec![
            "native/first_folder/alpha.rs -> native/second_folder/alpha.rs",
            "native/first_folder/alpha_tests.rs -> native/second_folder/alpha_tests.rs",
            "native/first_folder/delta.rs -> native/third_folder/delta.rs",
        ]
    );
    assert_eq!(
        placement_pairs(&outcome["byFile"]["first"]["report"]),
        vec![
            "native/first_folder/alpha.rs -> native/second_folder/alpha.rs",
            "native/first_folder/alpha_tests.rs -> native/second_folder/alpha_tests.rs",
        ]
    );
    assert_eq!(
        placement_pairs(&outcome["byFile"]["second"]["report"]),
        vec!["native/first_folder/delta.rs -> native/third_folder/delta.rs"]
    );
    let line = "missing-link src/native/other -> src/native/first_folder/inner";
    assert!(
        tree_text(
            &outcome["sweep"]["tree"],
            "layout-allow-list/folder-rule.txt"
        )
        .contains(line)
    );
    assert!(
        tree_text(
            &outcome["byFile"]["tree"],
            "layout-allow-list/folder-rule.txt"
        )
        .contains(line)
    );
}

#[test]
fn inner_folder_pass_moves_keep_inside_and_matches_single_file_form() {
    let replayed = replay_inner_folder_pass("inner-folder-pass");
    let outcome = &replayed.outcome;
    assert_eq!(outcome["firstPass"]["report"]["nothingToMove"], true);
    assert!(
        placement_pairs(&outcome["secondPass"]["report"])
            .iter()
            .any(|pair| return pair == "native/first_folder/inner/keep_inside.rs -> native/second_folder/keep_inside.rs")
    );
    assert_eq!(
        tree_text(&outcome["secondPass"]["tree"], "src/native/first_folder/inner/mod.rs"),
        ""
    );
    let published = tree_text(
        &outcome["secondPass"]["tree"],
        "src/native/source_guard/items_nameable_from_outside_release.txt",
    );
    assert!(published.contains("second_folder::keep_inside fn keep"));
    assert!(!published.contains("first_folder::inner::keep_inside"));
    assert_eq!(outcome["treesEqual"], true);
}

#[test]
fn move_missing_link_emptied_line_refuses_and_leaves_tree() {
    let replayed = replay_move_case("move-missing-link-emptied-refused");
    assert_eq!(replayed.outcome["ok"], false);
    assert_eq!(replayed.outcome["name"], "SourceFolderMoveRefusalError");
    let message = replayed.outcome["message"].as_str().expect("message");
    assert!(message.contains("missing-link src/native/other -> src/native/first_folder/emptied"));
    assert!(message.contains("write the line by hand for the folder its use lands in"));
    assert_eq!(replayed.outcome["gitCalls"], Value::Array(Vec::new()));
    assert_eq!(
        replayed.outcome["tree"],
        replayed.case["expected"]["tree"]
    );
}
