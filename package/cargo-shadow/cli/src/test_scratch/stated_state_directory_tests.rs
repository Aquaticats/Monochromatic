//! What:
//! The controls of the state directory a test states,
//! and of the guard that refuses a test which lets the tool resolve it from the environment.
//! Why:
//! The guard is the thing that keeps a test off this account's own directory,
//! so its refusal has to be shown by a control of its own rather than assumed from a green suite:
//! a guard that never fired and a guard that fired in every test read the same to a run that only counted failures.
//! The third answer,
//! that the environment is a test's subject,
//! is controlled where the resolution itself is read,
//! `lean_progress_tests::the_state_directory_is_the_state_home_or_the_home_for_that`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // test-scratch/stated-state-directory.unit.test.ts
//! ```

/// What:
/// `use crate::test_scratch::stated_state_directory::{none, of_this_process, own}`
/// imports the two answers a test states and the guard that reads them.
/// Why:
/// Each control states one answer and then reads what the tool's own resolver answers for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { none, ofThisProcess, own } from './stated-state-directory.ts';
/// ```
use crate::test_scratch::stated_state_directory::{
    Stated,
    none,
    of_this_process,
    own,
};

/// What:
/// `#[test] fn a_directory_a_test_states_is_the_one_the_tool_resolves()` states a directory of this test's own
/// and reads the resolver.
/// Why:
/// This is the arm every test that reads or writes a record of this tool's uses,
/// so the resolver is shown to answer the fixture's directory rather than a path from the environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a directory a test states is the one the tool resolves', () => { const state = own(); expect(stateDirectory()).toBe(state.directory()); });
/// ```
#[test]
fn a_directory_a_test_states_is_the_one_the_tool_resolves() {
    // What: `state` is this test's own state directory, stated as it is made, and kept until the test ends.
    // Why: the folder it lives in is removed when the value drops, so no record of this run outlives the test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = own();
    // ```
    let state = own();
    assert_eq!(
        crate::lean_progress::state_directory().as_deref(),
        Some(state.directory()),
        "the resolver answered something other than the directory this test stated"
    );
    // What: the directory is inside this crate's own scratch root, which is under the build output.
    // Why: a stated directory that named a person's folder would be the read this guard exists to refuse.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(state.directory().startsWith(scratchRoot())).toBe(true);
    // ```
    assert!(
        state
            .directory()
            .starts_with(crate::test_scratch::scratch_root()),
        "a stated state directory is not inside this crate's scratch root: {}",
        state.directory().display()
    );
}

/// What:
/// `#[test] fn a_test_that_states_no_directory_has_none()` states the absence and reads the resolver.
/// Why:
/// The lines a pass prints when there is no directory are a test's subject,
/// and they are reached without naming anything of the account's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a test that states no directory has none', () => { none(); expect(stateDirectory()).toBeUndefined(); });
/// ```
#[test]
fn a_test_that_states_no_directory_has_none() {
    none();
    assert_eq!(
        crate::lean_progress::state_directory(),
        None,
        "the resolver named a directory, and it names nothing on a process whose test stated none"
    );
}

/// What:
/// `#[test] #[should_panic(expected = "...")] fn a_test_that_states_nothing_is_refused()` reads the resolver with nothing stated.
/// Why:
/// This is the guard itself:
/// a test that reaches for the account's own directory here instead of panicking would be the defect,
/// so the control fails when the read succeeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a test that states nothing is refused', () => { expect(() => stateDirectory()).toThrow('a test of this crate resolved this tool\'s own state directory'); });
/// ```
#[test]
#[should_panic(
    expected = "a test of this crate resolved this tool's own state directory from its environment"
)]
fn a_test_that_states_nothing_is_refused() {
    // What: `answer` is what the resolver answers, and the panic above ends the test before this line is reached.
    // Why: a value that came back at all is the finding, and the assertion names what a green run would have read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = stateDirectory(); expect(answer).toBeUndefined();
    // ```
    let answer: Option<std::path::PathBuf> = crate::lean_progress::state_directory();
    assert_eq!(
        answer, None,
        "the resolver read the environment instead of refusing it"
    );
}

/// What:
/// `#[test] fn the_guard_answers_the_state_a_test_stated()` reads the cell the three arms above wrote.
/// Why:
/// The cell is what the resolver reads,
/// and a control that only saw the resolver's answer could not tell a stated directory from one the resolver invented.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the guard answers the state a test stated', () => { own(); expect(ofThisProcess()).toEqual({ kind: 'names', directory: ... }); });
/// ```
#[test]
fn the_guard_answers_the_state_a_test_stated() {
    // What: `state` is this test's own directory, stated as it is made.
    // Why: the answer read below has to be that directory and no other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = own();
    // ```
    let state = own();
    match of_this_process() {
        // What: the stated answer is a directory, and the test compares it with the one it made.
        // Why: `Stated::None` and `Stated::ReadFromTheEnvironment` here would mean the cell holds an answer this test did not state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'names': expect(stated.directory).toBe(state.directory()); break;
        // ```
        Stated::Names(chosen) => assert_eq!(chosen.as_path(), state.directory()),
        Stated::None | Stated::ReadFromTheEnvironment => {
            panic!("the guard answered a state this test never stated")
        }
    }
}
