//! Test that this tool's scratch folder is the shared crate's cache folder.

use super::{
    SCRATCH_TOOL_NAME,
    driver_site_from_environment,
};
use monochromatic_tool_folders::{
    PublisherPlacement,
    tool_folders_of_this_process,
};
use std::ffi::OsStr;

/// The linter's scratch folder is the crate's cache folder for this tool.
#[test]
fn the_scratch_folder_is_the_crates_cache_folder() {
    assert_eq!(
        driver_site_from_environment().scratch,
        tool_folders_of_this_process(
            OsStr::new(SCRATCH_TOOL_NAME),
            PublisherPlacement::WindowsOnly,
        )
        .cache,
    );
}
