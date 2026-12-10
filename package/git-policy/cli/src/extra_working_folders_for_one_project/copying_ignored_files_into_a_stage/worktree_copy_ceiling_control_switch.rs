//! What:
//! The switch a control arms so one copy's last check before the installation answers that the copy's bound has passed.
//! Why:
//! The bound is six minutes,
//! and the check that stops a copy between its journal and its first entry is reached only when the clock passes that bound in the few instructions between the last entry the copy staged and that check.
//! A control that must see what a kill in the stop's window leaves cannot wait six minutes,
//! and a control that shortens the bound reaches the staging step's own stop first,
//! so the one check this switch names is the only way to reach the stop it is about.
//! It answers only in a build made for controls:
//! `test_only_switches` reads nothing without the `test-only-switches` feature,
//! so no release holds this answer (`doc/decision/cli-git-test-only-switches-compiled-out-of-release.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const armed = process.env.CLI_GIT_TEST_ONLY_COPY_CEILING_AT === 'before-the-installation'; // false in a release build
//! ```

/// What:
/// The variable a control sets to name the step at which the copy's bound has passed.
/// Why:
/// The switch names the step rather than a duration,
/// so one control reaches exactly the check it is about and no other stop of the same copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BOUND_HAS_PASSED_VARIABLE = 'CLI_GIT_TEST_ONLY_COPY_CEILING_AT';
/// ```
pub(crate) const BOUND_HAS_PASSED_VARIABLE: &str = "CLI_GIT_TEST_ONLY_COPY_CEILING_AT";

/// What:
/// The step the switch names:
/// the check between the copy's journal and its first entry.
/// Why:
/// A copy stopped here has staged everything,
/// journalled it,
/// and installed nothing,
/// which is the state whose record must exist before its journal and stage go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEFORE_THE_INSTALLATION = 'before-the-installation';
/// ```
pub(crate) const BEFORE_THE_INSTALLATION: &str = "before-the-installation";

/// What:
/// Whether a control has said that the copy's bound has passed at the check before the installation.
/// Why:
/// The copy asks this beside the clock's own answer,
/// so the step it guards behaves in a control build exactly as it does after six minutes in a release.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stoppedHere = ceiling.reached() || theBoundHasPassedBeforeTheInstallation();
/// ```
pub fn the_bound_has_passed_before_the_installation() -> bool {
    return crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::text(BOUND_HAS_PASSED_VARIABLE).as_deref()
        == Some(BEFORE_THE_INSTALLATION);
}
