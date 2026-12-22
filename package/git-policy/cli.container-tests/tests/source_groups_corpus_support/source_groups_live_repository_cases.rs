//! What:
//!  The live repository checks that mirror the source-group-map TypeScript unit tests.
//! Why:
//!  One TypeScript case reads this checkout's group record and placement data,
//!  and another reads its linter configuration;
//!  both copy the live files into a disposable tree before the reading runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const reading = await layoutBlocksReadingOf({ root: REPOSITORY_ROOT });
//! ```

/// Import the repository root helper.
use git_policy_cli_container_tests::container_image_base_image_constants::repository_root;
/// Import the group checker.
use git_policy_cli_container_tests::source_groups_group_check::{
    check_the_group_of_the_placement_data,
    findings_of_the_group,
};
/// Import the group record constants.
use git_policy_cli_container_tests::source_groups_group_record::{
    THE_DECIDED_ROWS,
    THE_GROUP_FILE,
    THE_LIFTED_LIBRARIES,
    THE_PLACEMENT_DATA,
};
/// Import the row-source reading.
use git_policy_cli_container_tests::source_groups_group_row_sources::read_the_group_of_each_target_folder;
/// Import the layout block record constants.
use git_policy_cli_container_tests::source_groups_layout_block_record::{
    ALLOW_LIST_FOLDER,
    CORE_RUST_FOLDER,
    FILE_RULE_LIST_FILE,
    FOLDER_RULE_LIST_FILE,
    LAYOUT_BLOCK_PREFIX,
};
/// Import the layout configuration reader and constants.
use git_policy_cli_container_tests::source_groups_layout_configuration::{
    CONFIGURATION_FILE,
    COVERED_PACKAGES,
    layout_blocks_reading_of,
};
/// Import filesystem operations for live input copies.
use std::fs;
/// Import paths for live inputs and disposable roots.
use std::path::{
    Path,
    PathBuf,
};

use super::source_groups_fixture_tree::scratch_parent;

/// Copy one file from the live checkout into the disposable root.
fn copy_one(
    repository: &Path,
    root: &Path,
    relative: &str,
) {
    let from: PathBuf = repository.join(relative);
    let to: PathBuf = root.join(relative);
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent).expect("disposable parent folder is created");
    }
    fs::copy(&from, &to).unwrap_or_else(|error| {
        panic!("copy {} into the disposable tree: {error}", from.display())
    });
}

/// Copy the live group inputs into the disposable root.
fn copy_group_inputs(
    repository: &Path,
    root: &Path,
) {
    copy_one(repository, root, THE_GROUP_FILE);
    copy_one(repository, root, THE_LIFTED_LIBRARIES);
    copy_one(repository, root, THE_PLACEMENT_DATA);
    let decided_from: PathBuf = repository.join(THE_DECIDED_ROWS);
    let entries = fs::read_dir(&decided_from).expect("live decided rows folder is readable");
    for entry_result in entries {
        let entry = entry_result.expect("live decided row entry is readable");
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".json") {
            continue;
        }
        let relative: String = format!("{THE_DECIDED_ROWS}/{name}");
        copy_one(repository, root, &relative);
    }
}

/// Copy the live linter configuration and every covered package's allow lists.
fn copy_layout_inputs(
    repository: &Path,
    root: &Path,
) {
    copy_one(repository, root, CONFIGURATION_FILE);
    for job in COVERED_PACKAGES {
        let folder_rule: String = format!(
            "package/{job}/{CORE_RUST_FOLDER}/{ALLOW_LIST_FOLDER}/{FOLDER_RULE_LIST_FILE}"
        );
        copy_one(repository, root, &folder_rule);
        let file_rule: String = format!(
            "package/{job}/{CORE_RUST_FOLDER}/{ALLOW_LIST_FOLDER}/{FILE_RULE_LIST_FILE}"
        );
        copy_one(repository, root, &file_rule);
    }
}

#[test]
fn holds_every_target_folder_of_the_live_placement_data_and_names_no_fault() {
    let temporary = tempfile::tempdir_in(scratch_parent())
        .expect("disposable fixture directory is created");
    let repository: PathBuf = repository_root();
    copy_group_inputs(&repository, temporary.path());
    let read = read_the_group_of_each_target_folder(temporary.path())
        .expect("live group record reads");
    assert!(
        !read.placement.targets.is_empty(),
        "the live placement data names target folders"
    );
    let findings = findings_of_the_group(&read.the_group, &read.placement);
    assert!(findings.is_empty(), "live findings: {findings:?}");
    check_the_group_of_the_placement_data(&read.the_group, &read.placement)
        .expect("the live group record agrees with its data");
}

#[test]
fn reads_one_layout_block_for_each_covered_package_and_answers_no_fault() {
    let temporary = tempfile::tempdir_in(scratch_parent())
        .expect("disposable fixture directory is created");
    let repository: PathBuf = repository_root();
    copy_layout_inputs(&repository, temporary.path());
    let reading = layout_blocks_reading_of(temporary.path(), None);
    let mut covered: Vec<String> = reading
        .covered
        .iter()
        .map(|block| return block.job.clone())
        .collect();
    covered.sort();
    let mut expected: Vec<String> = COVERED_PACKAGES
        .iter()
        .map(|job| return (*job).to_string())
        .collect();
    expected.sort();
    assert_eq!(covered, expected, "each covered package has a block");
    assert!(
        reading.faults.is_empty(),
        "live layout faults: {:?}",
        reading.faults
    );
    for block in &reading.covered {
        assert!(
            block.block.starts_with(LAYOUT_BLOCK_PREFIX),
            "block name carries the layout prefix: {}",
            block.block
        );
    }
}
