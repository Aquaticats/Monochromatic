//! Direct Rust controls for source-move visibility branches the corpus reads indirectly.

use git_policy_cli_container_tests::source_move_visibility_source_paths::without_level;
use git_policy_cli_container_tests::source_move_visibility_taken_targets::a_retired_index_whose_child_still_stands;
use git_policy_cli_container_tests::source_move_visibility_taken_targets::refuse_collisions;
use git_policy_cli_container_tests::source_move_visibility_types::RetiredIndexReference;
use git_policy_cli_container_tests::source_move_visibility_types::VisibilityPlacement;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::path::PathBuf;

/// One placement record for the direct refusal controls.
fn placement(
    source: &str,
    target: &str,
    target_folder: &str,
) -> VisibilityPlacement {
    return VisibilityPlacement {
        source: source.to_string(),
        target: target.to_string(),
        target_folder: target_folder.to_string(),
        module_path: target_folder.to_string(),
    };
}

/// The mode a fixture folder gets so its entries can be read again.
const READABLE_FOLDER_MODE: u32 = 0o755;

/// The mode a fixture folder gets to make one read fail with a permission error.
const LOCKED_FOLDER_MODE: u32 = 0o000;

/// Create one disposable folder under the package build directory.
fn disposable_dir() -> tempfile::TempDir {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&parent).expect("package target directory is created");
    return tempfile::tempdir_in(&parent).expect("disposable fixture directory is created");
}

/// Restore a folder's permissions before its temporary directory is removed.
fn restore_folder_mode(path: &PathBuf) {
    let permissions = fs::Permissions::from_mode(READABLE_FOLDER_MODE);
    fs::set_permissions(path, permissions).expect("folder permissions are restored");
}

#[test]
fn collision_refusal_joins_three_sources_in_placement_order() {
    let crate_root: PathBuf = PathBuf::from("/unused-collision-root");
    let placements: [VisibilityPlacement; 3] = [
        placement("native/a.rs", "native/target/one.rs", "target"),
        placement("native/b.rs", "native/target/one.rs", "target"),
        placement("native/c.rs", "native/target/one.rs", "target"),
    ];
    let error = refuse_collisions(&crate_root, &placements)
        .expect_err("three sources at one target are refused");
    assert_eq!(error.name(), "SourceFolderMoveRefusalError");
    assert_eq!(
        error.message(),
        "'native/a.rs' and 'native/b.rs' and 'native/c.rs' would both end at 'native/target/one.rs': the data places two source files at one target name"
    );
}

#[test]
fn collision_existing_folder_target_is_refused() {
    let temp = disposable_dir();
    let target_folder: PathBuf = temp.path().join("src/native/target/alpha.rs");
    fs::create_dir_all(&target_folder).expect("target folder is created");
    let placements: [VisibilityPlacement; 1] = [
        placement("native/source/alpha.rs", "native/target/alpha.rs", "target"),
    ];
    let error = refuse_collisions(temp.path(), &placements)
        .expect_err("an existing folder at the target is refused");
    assert_eq!(error.name(), "SourceFolderMoveRefusalError");
    assert_eq!(
        error.message(),
        "'native/target/alpha.rs' already holds a file: the target of 'native/source/alpha.rs' is not empty"
    );
}

#[test]
fn collision_lookup_refuses_with_the_gate_error_name() {
    let temp = disposable_dir();
    let locked_folder: PathBuf = temp.path().join("src/native/target/locked");
    fs::create_dir_all(&locked_folder).expect("locked folder is created");
    let locked_permissions = fs::Permissions::from_mode(LOCKED_FOLDER_MODE);
    fs::set_permissions(&locked_folder, locked_permissions)
        .expect("locked folder permissions are set");
    let placements: [VisibilityPlacement; 1] = [
        placement(
            "native/source/alpha.rs",
            "native/target/locked/alpha.rs",
            "target",
        ),
    ];
    let outcome = refuse_collisions(temp.path(), &placements);
    restore_folder_mode(&locked_folder);
    let error = outcome.expect_err("an unreadable target lookup is refused");
    assert_eq!(error.name(), "NativeGateError");
    assert!(
        error
            .message()
            .contains("could not be looked at, so what it is stays unknown"),
        "message: {}",
        error.message()
    );
}

#[test]
fn retired_index_unreadable_child_folder_names_the_index_and_child() {
    let temp = disposable_dir();
    let child_folder: PathBuf = temp.path().join("src/native/parent/child");
    fs::create_dir_all(&child_folder).expect("child folder is created");
    let locked_permissions = fs::Permissions::from_mode(LOCKED_FOLDER_MODE);
    fs::set_permissions(&child_folder, locked_permissions)
        .expect("child folder permissions are set");
    let retired: [RetiredIndexReference; 1] = [RetiredIndexReference {
        source: "native/parent/mod.rs".to_string(),
        folder: "native/parent".to_string(),
        children: vec!["child".to_string(), "other".to_string()],
    }];
    let placements = [placement(
        "native/parent/mod.rs",
        "native/target/mod.rs",
        "target",
    )];
    let outcome = a_retired_index_whose_child_still_stands(
        temp.path(),
        &placements,
        &retired,
    );
    restore_folder_mode(&child_folder);
    let error = outcome.expect_err("an unreadable child folder refuses the retirement");
    assert_eq!(error.name(), "SourceFolderMoveRefusalError");
    assert!(
        error
            .message()
            .starts_with("the move cannot read 'src/native/parent/child', where the index 'native/parent/mod.rs' declares the child folder 'child, other': "),
        "message: {}",
        error.message()
    );
    assert!(
        error
            .message()
            .ends_with("and a folder it cannot read may still hold the module that line declares, so nothing of this move is written"),
        "message: {}",
        error.message()
    );
}

#[test]
fn without_level_removes_the_source_level_from_both_path_shapes() {
    assert_eq!(
        without_level("src/native/a_group/folder", "native"),
        "src/a_group/folder"
    );
    assert_eq!(
        without_level("native/a_group/folder", "native"),
        "a_group/folder"
    );
    assert_eq!(
        without_level("other/a_group", "native"),
        "other/a_group"
    );
}
