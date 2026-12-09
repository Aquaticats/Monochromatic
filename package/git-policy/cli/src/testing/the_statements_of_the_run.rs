//! What:
//!  The statements this program's test runs make about themselves,
//!  read from this program's own environment
//!  and handed to the test-folders library once per process.
//! Why:
//!  The library that makes this program's fixtures names no part of this program
//!  (`doc/where-the-test-helpers-of-the-wrapper-went-2026-12-08.md`),
//!  so the six `CLI_GIT_` variable names and the four PID-namespace control names
//!  live here,
//!  in the test support of the program that reads them
//!  (`doc/planning/cli-git-source-layout-target-tree.md`, line 1836:
//!  "Variable names such as `CLI_GIT_KEEP_FIXTURES` become values the caller passes in").
//!  One value is handed in,
//!  from the one function every test of this crate already reaches before it makes a fixture,
//!  so no test has to hand anything in itself
//!  and the library reads no environment variable of this program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! theRunStatesThis({ fixtureRoot: process.env.CLI_GIT_TEST_ROOT, fixturesAreKept: process.env.CLI_GIT_KEEP_FIXTURES !== undefined, ... });
//! ```

use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_statements_of_the_run::{
    TheStatementsOfTheRun,
    the_run_states_this as hand_the_statements_to_the_library,
};
use std::path::PathBuf;

/// The variable that moves every fixture root,
/// for example onto a tmpfs for speed or onto a file system a control needs.
pub(crate) const FIXTURE_ROOT_VARIABLE: &str = "CLI_GIT_TEST_ROOT";

/// The variable that keeps every fixture on disk after its test ends,
/// for looking at a failure.
pub(crate) const KEEP_FIXTURES_VARIABLE: &str = "CLI_GIT_KEEP_FIXTURES";

/// The variable that states this run has no `strace`.
pub(crate) const STRACE_ABSENT_ACKNOWLEDGED_VARIABLE: &str = "CLI_GIT_STRACE_ABSENT_ACKNOWLEDGED";

/// The variable that states this host makes no user namespace.
pub(crate) const NO_USER_NAMESPACES_ACKNOWLEDGED_VARIABLE: &str = "CLI_GIT_TEST_NO_USER_NAMESPACES";

/// The variable that states where this run's PID-namespace controls ran.
pub(crate) const PID_NAMESPACE_CONTROLS_RAN_ELSEWHERE_VARIABLE: &str =
    "CLI_GIT_PID_NAMESPACE_CONTROLS_RAN_ELSEWHERE";

/// The four controls the suite's statement covers,
/// as nextest names them inside this crate's own targets.
pub(crate) const THE_FOUR_PID_NAMESPACE_CONTROLS: &[&str] = &[
    "worktree_clone_forced_removal::blocker_end::tests::a_signal_goes_to_the_pinned_process_and_not_to_a_task_that_took_its_number",
    "worktree_clone_forced_removal::blocker_end::tests::the_pin_names_the_process_and_not_its_number",
    "lock::stale_ref_locks::tests::a_writer_in_a_real_nested_namespace_is_not_judged_gone",
    "service_commit::a_commit_from_a_pid_namespace_lands",
];

/// What:
///  Hand this run's statements to the library,
///  read from this program's environment once.
/// Why:
///  The library states nothing until a program hands it something,
///  and every test that makes a fixture comes through here first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRunStatesThis(): void; // idempotent
/// ```
pub(crate) fn the_run_states_this() {
    // Whether the variable is set at all, which is what the two acknowledgements ask:
    // their value means nothing beyond being non-empty.
    let stated = |variable: &str| -> bool {
        return std::env::var_os(variable).is_some_and(|value| {
            return !value.is_empty();
        });
    };
    the_run_states_this_once(TheStatementsOfTheRun {
        fixture_root: std::env::var_os(FIXTURE_ROOT_VARIABLE).map(PathBuf::from),
        fixtures_are_kept: std::env::var_os(KEEP_FIXTURES_VARIABLE).is_some(),
        no_strace_acknowledged: stated(STRACE_ABSENT_ACKNOWLEDGED_VARIABLE),
        no_user_namespaces_acknowledged: stated(NO_USER_NAMESPACES_ACKNOWLEDGED_VARIABLE),
        pid_namespace_controls_ran_elsewhere: std::env::var(
            PID_NAMESPACE_CONTROLS_RAN_ELSEWHERE_VARIABLE,
        )
        .ok(),
        pid_namespace_controls: {
            let mut four: [String; 4] = Default::default();
            for (slot, name) in four.iter_mut().zip(THE_FOUR_PID_NAMESPACE_CONTROLS.iter()) {
                *slot = (*name).to_owned();
            }
            four
        },
    });
}

/// The library's own taker, under a name of this file,
/// so every reader of this module sees one call shape.
fn the_run_states_this_once(statements: TheStatementsOfTheRun) {
    hand_the_statements_to_the_library(statements);
}

/// The four control names, one constant each,
/// so a control passes its own name without copying the sentence.
pub(crate) const THE_SIGNAL_CONTROL: &str = THE_FOUR_PID_NAMESPACE_CONTROLS[0];
/// The pin control's name.
pub(crate) const THE_PIN_CONTROL: &str = THE_FOUR_PID_NAMESPACE_CONTROLS[1];
/// The nested-namespace writer's name.
pub(crate) const THE_WRITER_CONTROL: &str = THE_FOUR_PID_NAMESPACE_CONTROLS[2];
/// The commit-from-a-namespace control's name.
pub(crate) const THE_COMMIT_CONTROL: &str = THE_FOUR_PID_NAMESPACE_CONTROLS[3];

/// What:
///  Whether this run states that `control` ran elsewhere,
///  with this run's statements handed to the library first.
/// Why:
///  A control asks this before it makes any fixture,
///  so nothing has installed the statements yet;
///  the library fixes its first reading,
///  and an ask answered before the install would say "nothing stated" for a run that states the place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theRunStatesThisControlRanElsewhere(control: string): boolean {
///   theRunStatesThis();
///   return theLibrary.theRunStatesThisControlRanElsewhere(control);
/// }
/// ```
pub(crate) fn the_run_states_this_control_ran_elsewhere(control: &str) -> bool {
    the_run_states_this();
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::pid_namespace_controls_that_ran_elsewhere::the_run_states_this_control_ran_elsewhere(control);
}
