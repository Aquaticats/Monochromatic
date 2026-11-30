//! Controls for the notice that names the ignored entries a copy left out because they stand on another file
//! system than the source root's own:
//! its words agree with the count for one entry and for many.

use super::*;
use std::path::PathBuf;

/// One entry reads as `stands` and `that entry stays`,
/// two read as `stand` and `those entries stay`,
/// and both say the count and the entry they name.
#[test]
fn the_notice_agrees_with_the_count_it_prints() {
    let source: PathBuf = PathBuf::from("/src");
    let one: String = another_file_system_notice(
        source.as_path(),
        &[b"package/vm-builder/cli/output".to_vec()],
    );
    assert_eq!(
        one,
        String::from(
            "monochromatic-git-policy-cli: left out 1 ignored entry that stands on another file system than \"/src\" does: \"package/vm-builder/cli/output\". The new worktree stays on the checkout's own file system, and that entry stays where it is.\n"
        )
    );
    let two: String = another_file_system_notice(
        source.as_path(),
        &[
            b"package/vm-builder/cli/output".to_vec(),
            b"images/disk.img".to_vec(),
        ],
    );
    assert_eq!(
        two,
        String::from(
            "monochromatic-git-policy-cli: left out 2 ignored entries that stand on another file system than \"/src\" does: \"package/vm-builder/cli/output\", \"images/disk.img\". The new worktree stays on the checkout's own file system, and those entries stay where they are.\n"
        )
    );
}
