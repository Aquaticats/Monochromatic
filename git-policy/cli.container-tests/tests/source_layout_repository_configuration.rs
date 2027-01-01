//! The live repository configuration check the layout block test carries.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::source_layout_layout_block::LAYOUT_BLOCK_PREFIX;
use git_policy_cli_container_tests::source_layout_layout_blocks::{
    COVERED_PACKAGES,
    layout_blocks_reading_of_repository,
};
use std::path::Path;
use std::path::PathBuf;

#[test]
fn source_layout_repository_configuration_has_one_block_for_each_covered_package() {
    let repository: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let reading = layout_blocks_reading_of_repository(repository.as_path());
    assert_eq!(reading.faults, Vec::new());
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
    assert_eq!(covered, expected);
    for block in &reading.covered {
        assert!(
            block.block.starts_with(LAYOUT_BLOCK_PREFIX),
            "block {} does not carry the layout prefix",
            block.block
        );
    }
}
