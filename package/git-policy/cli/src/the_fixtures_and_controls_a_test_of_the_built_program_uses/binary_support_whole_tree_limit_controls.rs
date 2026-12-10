//! What:
//!  The one place where a binary-level control asks whether the fixture root's filesystem gives the clone rung's
//!  whole-tree limit a value,
//!  and what it does where the filesystem gives none.
//! Why:
//!  The limit is the project's measured answer per filesystem
//! (`doc/decision/cli-git-clone-rung-four-answers-after-the-alpha-45-release-pass.md`,
//! "The dirty-tree limit on Btrfs (D2)"):
//! on ZFS and on a filesystem nobody measured a source with changes below
//!  `THE_FEWEST_TRACKED_BYTES_THAT_KEEP_THE_CLONE_RUNG` takes Git's own checkout,
//! and on btrfs it is cloned whatever its size,
//! so a control that asserts the limit's answer needs a root whose filesystem has one,
//! and one that asserts the btrfs answer needs a root whose filesystem has none.
//! The question is put to the package's own function with the kind its own reader answers for the fixture,
//! so a control names no filesystem itself and follows the decision if a value moves.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // if (!onAFilesystemWithTheWholeTreeLimit(fixture, 'the_control')) return;
//! ```

use crate::support_fixture_service::Fixture;
use git_policy_cli::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::{
    FilesystemKind,
    filesystem_kind,
};
use git_policy_cli::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_rung_limits::the_fewest_tracked_bytes_that_keep_the_clone_rung;

/// What:
///  The whole-tree limit the fixture root's filesystem gives the clone rung,
/// or nothing after one line naming the control and the answer that stopped it.
/// Why:
///   A control that asserts what the limit does has no route on a filesystem the decision exempted,
/// and it must not pass as coverage it has not got;
/// the reader a real add uses answers the kind,
/// so a control follows the decision rather than a filesystem name typed into a test.
/// An unreadable root takes the same path a real add takes (`FilesystemKind::Other`),
/// which is the limit the safest measured answer gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onAFilesystemWithTheWholeTreeLimit(fixture: Fixture, control: string): boolean;
/// ```
pub fn on_a_filesystem_with_the_whole_tree_limit(
    fixture: &Fixture,
    control: &str,
) -> bool {
    let kind: FilesystemKind =
        filesystem_kind(fixture.root.as_path()).unwrap_or(FilesystemKind::Other);
    if the_fewest_tracked_bytes_that_keep_the_clone_rung(kind).is_some() {
        return true;
    }
    eprintln!(
        "WHOLE-TREE LIMIT CONTROL NOT RUN: {control} (the fixture root {} is on {kind:?}, whose filesystem the project's answer gives no whole-tree limit, so a dirty source there is cloned whatever its size)",
        fixture.root.display()
    );
    return false;
}

/// What:
///  Whether the fixture root's filesystem gives the clone rung no whole-tree limit,
/// or `false` after one line naming the control and the filesystem's own limit.
/// Why:
///   The other half of the question above:
/// a control that asserts the btrfs answer needs a root the decision exempted,
/// and on a filesystem that has the limit that answer is wrong rather than unproven.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onAFilesystemWithNoWholeTreeLimit(fixture: Fixture, control: string): boolean;
/// ```
pub fn on_a_filesystem_with_no_whole_tree_limit(
    fixture: &Fixture,
    control: &str,
) -> bool {
    let kind: FilesystemKind =
        filesystem_kind(fixture.root.as_path()).unwrap_or(FilesystemKind::Other);
    if let Some(limit) = the_fewest_tracked_bytes_that_keep_the_clone_rung(kind) {
        eprintln!(
            "NO-LIMIT CLONE CONTROL NOT RUN: {control} (the fixture root {} is on {kind:?}, whose whole-tree limit is {limit} bytes, so a dirty source below it takes Git's own checkout there)",
            fixture.root.display()
        );
        return false;
    }
    return true;
}
