//! What:
//!  Whether a unit test may go on to make a fixture whose name is not valid UTF-8,
//!  with this run's own fixture root.
//! Why:
//!  The decision and the tmpfs a refusal leads to live in one place
//!  (`monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_root_taking_any_name`,
//!  whose doc says how the re-execution works),
//!  so this wrapper only supplies the root the unit tests use:
//!  the directory under the build output that `CLI_GIT_TEST_ROOT` moves.
//!  A control that writes such a name proves nothing where the file system refuses it,
//!  and it must not pass by returning early either.
//!  This file is declared by the unit tests alone,
//!  because the binary controls' own crate includes test support by path
//!  and has a fixture root of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (!inAFixtureRootTakingAnyName('saving_copies_of_what_a_command_would_throw_away::the_facts_one_worktree_removal_audit_line_carries::worktree_audit::tests::a_pointer_to_a_directory_that_is_not_text_names_it')) return;
//! ```

#[cfg(target_os = "linux")]
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_root_taking_any_name::in_a_root_taking_any_name;
use crate::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root;

/// What:
///  Whether this run may go on to make a fixture whose name is not valid UTF-8,
///  starting the same test inside a namespace of its own where this run's fixture root refuses such a name.
/// Why:
///   `false` means this run is the outer half,
///  and the inner one has already run and passed,
///  or this host lets no unprivileged user namespace and the run said so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inAFixtureRootTakingAnyName(test: string): boolean;
/// ```
pub fn in_a_fixture_root_taking_any_name(test: &str) -> bool {
    return in_a_root_taking_any_name(fixture_root().as_path(), test);
}

/// Controls for the wrapper above.
#[cfg(all(test, target_os = "linux"))]
#[path = "fixture_root_taking_any_name_of_unit_tests_tests.rs"]
mod tests;
