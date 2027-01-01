//! What:
//!  The fixture helpers the program's tests read from this folder:
//!  the ones that need a type of the program,
//!  which no test-support package can name,
//!  and the declarations of the controls that stay beside the program.
//! Why:
//!  The helpers that need nothing of the program moved to `monochromatic-git-policy-test-fixtures`,
//!  and this module re-exports them so the program's tests keep one path for each.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from 'monochromatic-git-policy-test-fixtures/the-fixtures-a-git-policy-test-starts/git-fixtures-shared-by-the-controls';
//! export { shownNotices, gitContext };
//! ```

/// Every helper of the test-support package's Git fixtures,
/// re-exported at the path the program's tests name.
pub(crate) use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::*;

/// What:
///  Shows each notice to a buffer and answers the words it wrote,
/// as a command's standard error would have received them without the newline the show adds.
/// Why:
///   A record goes only once its words are written out,
/// so a control reads them through the step the person's terminal receives them by,
/// and a record whose words could not be written stays as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// notices.map((notice) => { const out = []; notice.show(out); return out.join('').replace(/\n$/, '') })
/// ```
pub(crate) fn shown_notices(
    notices: Vec<crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_shown_then_removed::Notice>
) -> Vec<String> {
    let mut texts: Vec<String> = Vec::new();
    for notice in notices {
        let mut written: Vec<u8> = Vec::new();
        notice.show(&mut written).expect("a buffer takes the words");
        let text: String = String::from_utf8(written).expect("the words are UTF-8");
        texts.push(text.strip_suffix('\n').map(str::to_owned).unwrap_or(text));
    }
    return texts;
}

/// What:
///  A transaction Git context running the real fixture Git with the isolating overlay.
/// Why:
///   Recovery and landing tests start Git through the production runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const context = { gitPath: '/usr/bin/git', overlay: isolatedOverlay(), globalPrefix: [] };
/// ```
pub(crate) fn git_context()
-> crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext{
    return crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext::for_a_control_fixture();
}

/// Controls for the fixture helpers above.
#[path = "git_fixtures_shared_by_the_controls_tests.rs"]
mod tests;

/// The controls of the bounded query of a fixture Git.
#[cfg(test)]
#[path = "fixture_git_commands_tests.rs"]
mod fixture_git_commands_tests;

/// The controls of the repository a fixture is given.
#[cfg(test)]
#[path = "fixture_repository_makers_tests.rs"]
mod fixture_repository_makers_tests;

/// The controls of the Cargo lock a repair's clean displaces and restores,
/// which make their fixtures through this file's wrapper,
/// so they stand here and not in the library that owns them.
#[cfg(test)]
#[path = "the_cargo_lock_a_clean_displaces_tests.rs"]
pub(crate) mod the_cargo_lock_a_clean_displaces_tests;

/// The controls of the Cargo repair of a new worktree's workspaces.
#[cfg(test)]
#[path = "the_cargo_repair_of_a_worktree_tests.rs"]
pub(crate) mod the_cargo_repair_of_a_worktree_tests;

/// The controls of the one tool a repair runs.
#[cfg(test)]
#[path = "the_tool_a_repair_runs_tests.rs"]
pub(crate) mod the_tool_a_repair_runs_tests;

/// The controls of a tree clone a repair makes.
#[cfg(test)]
#[path = "a_tree_clone_of_a_repair_tests.rs"]
pub(crate) mod a_tree_clone_of_a_repair_tests;

/// The controls of what a worktree's own inside means.
#[cfg(test)]
#[path = "a_paths_own_inside_tests.rs"]
pub(crate) mod a_paths_own_inside_tests;
