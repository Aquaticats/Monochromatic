//! What:
//!  The two variable names this program's own run states a btrfs fixture root through,
//!  and the one call every control that needs such a root makes.
//! Why:
//!  The library that asks for a btrfs fixture root names no variable of this program's,
//!  because the names travel in as a value
//!  (`linux_file_and_disk_calls/file_operations_that_never_follow_a_link/fs_btrfs_test_support.rs`,
//!  `FixtureRootVariables`),
//!  and this file is the program's side of that,
//!  beside the fixture root's own name in `fixture_support_shared_by_both_test_targets.rs`,
//!  which every control of the workspace already reads.
//!  This file belongs to the library's own target:
//!  the executable's target reaches no btrfs control,
//!  so the module is declared in this index and not by that target's `#[path]`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const btrfsFixture = (name) => fixtureRootOnBtrfs(name, { acknowledged: 'CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED', fixtureRoot: FIXTURE_ROOT_VARIABLE });
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_btrfs_test_support::FixtureRootVariables;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_btrfs_test_support::btrfs_fixture as a_btrfs_root_the_library_makes;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::FIXTURE_ROOT_VARIABLE;
use std::path::PathBuf;

/// What:
///  The environment variable that acknowledges "this run has no btrfs fixture root",
///  which the container gate's image sets.
/// Why:
///  The name is this program's,
///  so it stands here rather than in the library that reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BTRFS_ABSENT_ACKNOWLEDGED_VARIABLE = 'CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED';
/// ```
pub(crate) const BTRFS_ABSENT_ACKNOWLEDGED_VARIABLE: &str = "CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED";

/// What:
///  A fresh fixture directory on btrfs,
///  or nothing after reporting that the control did not run,
///  under the variable names this program's run states.
/// Why:
///  A control that needs btrfs asks for its folder here,
///  and the library spells neither name it reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const btrfsFixture = (name) => fixtureRootOnBtrfs(name, { acknowledged: BTRFS_ABSENT_ACKNOWLEDGED_VARIABLE, fixtureRoot: FIXTURE_ROOT_VARIABLE });
/// ```
pub(crate) fn btrfs_fixture(name: &str) -> Option<PathBuf> {
    // What: `the_run_states_this()` hands the library this run's statements once: the fixture root
    //       the run named, which folders it keeps, and which absences it acknowledges.
    // Why: The library answers its own default root under the build folder until a program states
    //      the run, and a btrfs control that asked first would need btrfs under that default and
    //      fail although the run named a root on btrfs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // theRunStatesThis(); // idempotent: the library keeps the first statement it is handed
    // ```
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    return a_btrfs_root_the_library_makes(
        name,
        FixtureRootVariables {
            acknowledged: BTRFS_ABSENT_ACKNOWLEDGED_VARIABLE,
            fixture_root: FIXTURE_ROOT_VARIABLE,
        },
    );
}
