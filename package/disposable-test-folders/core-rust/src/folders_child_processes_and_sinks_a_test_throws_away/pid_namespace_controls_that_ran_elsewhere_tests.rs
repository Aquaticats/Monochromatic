//! What:
//!  The controls of the statement that lets a run which cannot mount a procfs of a PID namespace of its own say where
//!  the four controls which need one ran instead.
//! Why:
//!  The statement is what keeps a gate's suite container green without hiding a control,
//!  so what it does and what it never does are both proved here:
//!  the four names it covers are acknowledged,
//!  and a fifth name is not,
//!  which is the one thing that stops the statement from hiding a test nobody wrote it for.
//!  The decision is proved with the value given rather than with this process's environment,
//!  because the environment belongs to every test of one process
//!  (`doc/how-to-write-this-packages-code-and-tests.md`,
//!  "Nothing a test changes may be process-wide");
//!  the read of the variable itself is proved where a child process can set it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(thePlaceARunStates(THE_PIN_CONTROL, '1')).toBe(WHERE_THEY_RAN);
//! ```

/// What:
///  The four names and the statement's own decision,
///  which these controls read and prove.
/// Why:
///  A control of a rule reads the same names the rule reads,
///  so a name that moves makes this file fail rather than leaving a copy behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { THE_CONTROLS_IT_COVERS, THE_PIN_CONTROL, thePlaceARunStates } from './pid_namespace_controls_that_ran_elsewhere';
/// ```
use super::pid_namespace_controls_that_ran_elsewhere::{
    THE_COMMIT_CONTROL,
    THE_CONTROLS_IT_COVERS,
    THE_PIN_CONTROL,
    THE_SIGNAL_CONTROL,
    THE_WRITER_CONTROL,
    the_place_a_run_states,
};

/// What:
///  The name of this file's own control of the decision,
///  which is a name outside the four the statement covers.
/// Why:
///  The control of "a fifth name is not acknowledged" needs a name that is not one of the four and is a real test,
///  so it
///  names itself rather than a made-up word:
///  a name that belongs to no control would prove nothing about a control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THIS_CONTROL = 'folders_child_processes_and_sinks_a_test_throws_away::pid_namespace_controls_that_ran_elsewhere_tests::a_fifth_name_is_never_acknowledged';
/// ```
const THIS_CONTROL: &str = "folders_child_processes_and_sinks_a_test_throws_away::pid_namespace_controls_that_ran_elsewhere_tests::a_fifth_name_is_never_acknowledged";

/// What:
///  The value a gate's suite container sets,
///  which is any non-empty text.
/// Why:
///  The statement is a presence and not a word,
///  and `1` is what the image's own `CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED=1` writes beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_STATEMENT = '1';
/// ```
const THE_STATEMENT: &str = "1";

/// What:
///  The four controls' names in the order the statement lists them,
///  written out here so the statement's own list is compared with a second copy rather than with itself.
/// Why:
///  A list compared with the one it was built from answers nothing,
///  so a fifth name added to the statement appears here as a case this control did not expect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFourControlsByName(): readonly string[] { return [THE_SIGNAL_CONTROL, THE_PIN_CONTROL, THE_WRITER_CONTROL, THE_COMMIT_CONTROL]; }
/// ```
/// The four names the arms below hand the decision,
/// which are this library's own fixtures
/// and never a program's tests.
const THE_FOUR: [&str; 4] = [
    THE_SIGNAL_CONTROL,
    THE_PIN_CONTROL,
    THE_WRITER_CONTROL,
    THE_COMMIT_CONTROL,
];

fn the_four_controls_by_name() -> &'static [&'static str] {
    // What: the four names as one borrowed array of borrowed text, which `assert_eq!` compares a slice with.
    // Why: the statement's list is a slice, and this is the second copy the comparison needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [THE_SIGNAL_CONTROL, THE_PIN_CONTROL, THE_WRITER_CONTROL, THE_COMMIT_CONTROL];
    // ```
    return &[
        THE_SIGNAL_CONTROL,
        THE_PIN_CONTROL,
        THE_WRITER_CONTROL,
        THE_COMMIT_CONTROL,
    ];
}

/// What:
///  The four names the statement covers,
///  each acknowledged at the place the four ran,
///  and no other name.
/// Why:
///  The count is the claim:
///  a fifth name in the array would appear here as a fifth case,
///  and a control that was silently
///  let pass would appear as a case that answered something other than nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const control of THE_CONTROLS_IT_COVERS) expect(thePlaceARunStates(control, THE_STATEMENT)).toBeDefined();
/// ```
#[test]
fn the_four_names_are_acknowledged_and_no_fifth_is() {
    assert_eq!(
        THE_CONTROLS_IT_COVERS,
        the_four_controls_by_name(),
        "the statement covers the four controls that mount a procfs of a PID namespace of their own, and nothing else"
    );
    for control in THE_CONTROLS_IT_COVERS {
        // What: `the_place_a_run_states` answers `Some(place)` for a name the statement covers; `is_some()` asks which of
        //       the two variants it answered.
        // Why: every one of the four has to be acknowledged, or the gate's suite container is red on a control the gate
        //      ran elsewhere.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(place).toBeDefined();
        // ```
        let acknowledged: bool =
            the_place_a_run_states(control, Some(THE_STATEMENT), &THE_FOUR).is_some();
        assert!(
            acknowledged,
            "the statement covers {control}, so a run that sets it may name the place that control ran"
        );
    }
    assert_eq!(
        the_place_a_run_states(THIS_CONTROL, Some(THE_STATEMENT), &THE_FOUR),
        None,
        "a name outside the four is never acknowledged, so the statement cannot hide a fifth test"
    );
}

/// What:
///  A run that states nothing,
///  and one that states an empty value,
///  acknowledge no control at all.
/// Why:
///  The gate's own step on the machine sets nothing,
///  so the four really run there;
///  and a shell that exports the name with nothing after it is the same as a run that never set it,
///  which is how the btrfs and ZFS statements read their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(thePlaceARunStates(THE_PIN_CONTROL, undefined)).toBeUndefined();
/// expect(thePlaceARunStates(THE_PIN_CONTROL, '')).toBeUndefined();
/// ```
#[test]
fn a_run_that_states_nothing_and_one_that_states_an_empty_value_acknowledge_no_control() {
    assert_eq!(
        the_place_a_run_states(THE_PIN_CONTROL, None, &THE_FOUR),
        None,
        "a run that sets no value states nothing, so its own control mounts the procfs and runs"
    );
    assert_eq!(
        the_place_a_run_states(THE_PIN_CONTROL, Some(""), &THE_FOUR),
        None,
        "an empty value is no statement, as the btrfs and ZFS acknowledgements read their own"
    );
}

/// What:
///  The place a stated control is told it ran at is the gate's own step,
///  named by the module that holds it.
/// Why:
///  The line names the place a reader follows to the code that ran the four,
///  so a place that stops naming that module leaves a reader nowhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(WHERE_THEY_RAN).toContain('bin/native-rented-gate-pid-namespace-controls.ts');
/// ```
#[test]
fn the_place_it_names_is_the_gate_step_that_ran_the_four() {
    // What: `the_place_a_run_states` answers the place as `Option<&'static str>`, and `.unwrap_or` substitutes a text for
    //       the absent variant so the assertion below reads one value.
    // Why: this control asserts what the place says, and a run that answered nothing would otherwise panic before saying
    //      which of the four it asked about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const place = thePlaceARunStates(THE_SIGNAL_CONTROL, THE_STATEMENT) ?? '';
    // ```
    let place: &str = the_place_a_run_states(THE_SIGNAL_CONTROL, Some(THE_STATEMENT), &THE_FOUR)
        .unwrap_or("no place was stated");
    assert!(
        place.contains("the rented gate's own step"),
        "the place names the gate's own step, which is the state that made it necessary: {place}"
    );
    assert!(
        place.contains("outside the suite's container"),
        "the place says the four ran outside the suite's container, which is the state that made the step necessary: \
         {place}"
    );
}
