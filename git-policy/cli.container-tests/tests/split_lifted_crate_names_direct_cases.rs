//! Direct Rust controls for split lifted crate names branches the corpus does not reach.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::crate_loop_json_order::OrderedJson;
use git_policy_cli_container_tests::crate_loop_json_order::ordered_json_from_str;
use git_policy_cli_container_tests::split_lifted_crate_names_json_object_values::{
    is_an_object,
    js_entries_of,
};
use git_policy_cli_container_tests::split_lifted_crate_names_library_names::{
    library_manifest_path_of,
    library_package_folder_of,
};
use git_policy_cli_container_tests::split_lifted_crate_names_one_line::one_line;
use std::path::Path;
use std::path::PathBuf;

#[test]
fn split_lifted_crate_names_one_line_folds_every_whitespace_kind() {
    assert_eq!(one_line(" a\t\n\r\u{000C}\u{000B} b "), "a b");
    assert_eq!(one_line(""), "");
    assert_eq!(one_line(" \t\n "), "");
    assert_eq!(one_line("one"), "one");
}

#[test]
fn split_lifted_crate_names_json_object_helpers_follow_javascript_order() {
    let array: OrderedJson =
        ordered_json_from_str(r#"["zero", 1, "two"]"#).expect("fixture is valid JSON");
    assert!(is_an_object(&array));
    let entries: Vec<(String, OrderedJson)> = js_entries_of(&array);
    let keys: Vec<String> = entries.iter().map(|one| return one.0.clone()).collect();
    assert_eq!(keys, vec!["0", "1", "2"]);
    let scalar: OrderedJson = ordered_json_from_str("7").expect("fixture is valid JSON");
    assert!(!is_an_object(&scalar));
    assert!(js_entries_of(&scalar).is_empty());
}

#[test]
fn split_lifted_crate_names_paths_join_an_empty_or_root_base() {
    let empty: &Path = Path::new("");
    assert_eq!(
        library_package_folder_of(empty, "a-library"),
        PathBuf::from("package/a-library/core-rust")
    );
    assert_eq!(
        library_manifest_path_of(empty, "a-library"),
        PathBuf::from("package/a-library/core-rust/Cargo.toml")
    );
    let root: &Path = Path::new("/");
    assert_eq!(
        library_package_folder_of(root, "a-library"),
        PathBuf::from("/package/a-library/core-rust")
    );
}
