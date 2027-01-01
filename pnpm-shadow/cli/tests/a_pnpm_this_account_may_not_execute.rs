//! What:
//! The controls of issue 6752:
//! a `pnpm` whose execute bit is set only for a class of user this account is not in is passed over,
//! and the working `pnpm` behind it runs;
//! and a `pnpm` this account may execute is still started.
//! Why:
//! The lookup used to accept a candidate when any of its three execute bits was set,
//! so the search stopped at a `pnpm` this account may not run,
//! the start failed with status 126,
//! and the working `pnpm` behind it never ran.
//! A shell's own search skips that file and runs the one behind it,
//! and `README.md` says the shadow never blocks pnpm.
//! The second control keeps the first honest:
//! a lookup that passed over every candidate would satisfy the first one and must not pass.
//! Every test here starts the built binary,
//! so it holds the program that ran and the status a person sees,
//! not a function that decides them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a-pnpm-this-account-may-not-execute.ts
//! test('a pnpm this account may not execute is passed over and the working one behind it runs', () => { ... });
//! test('a pnpm this account may execute is started and the one behind it does not run', () => { ... });
//! ```

use monochromatic_empty_home as _;

/// Includes the world builder from its own file in this test's folder.
#[path = "a_pnpm_this_account_may_not_execute/world.rs"]
mod world;

/// Imports the world builder and its constants.
use crate::world::{
    ARGUMENTS,
    EXECUTE_BY_ANOTHER_CLASS_OF_USER_ONLY_MODE,
    FIRST_MARKER,
    RUN_STATUS,
    RUNNABLE_MODE,
    STAND_IN_MARKER,
    World,
    a_folder_holding,
    a_program_named_pnpm,
    make_world,
    run,
    the_account_is_root,
};
/// Imports the exit code the shadow answers when the search found no program,
/// so the expectation and the code cannot disagree.
use pnpm_shadow::constants::NOT_FOUND_EXIT_CODE;
/// Imports the borrowed and owned path types.
use std::path::PathBuf;

/// What:
/// `fn stderr_of(output: &std::process::Output) -> String` answers one run's standard error as owned text (sibling:
/// `&str`,
/// the borrowed kind).
/// Why:
/// A working `pnpm` behind the passed-over entry must print nothing of its own,
/// and that is a statement about standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stderrOf = (output: Output): string => output.stderr.toString('utf8');
/// ```
fn stderr_of(output: &std::process::Output) -> String {
    // What:     `String::from_utf8_lossy(&output.stderr)` reads the captured bytes as text, replacing any byte that is
    // not valid UTF-8, and `.to_string()` copies the borrowed result into owned text.
    // Why:      The control compares text, and the run's answer is the whole of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return output.stderr.toString('utf8');
    // ```
    return String::from_utf8_lossy(&output.stderr).to_string();
}

/// What:
/// `fn stdout_of(output: &std::process::Output) -> String` answers one run's standard output as owned text.
/// Why:
/// A program says it ran on its standard output,
/// so the control reads which program did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stdoutOf = (output: Output): string => output.stdout.toString('utf8');
/// ```
fn stdout_of(output: &std::process::Output) -> String {
    // What:     `String::from_utf8_lossy(&output.stdout)` reads the captured bytes as text and `.to_string()` copies it.
    // Why:      The control compares text, and this is the run's own line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return output.stdout.toString('utf8');
    // ```
    return String::from_utf8_lossy(&output.stdout).to_string();
}

/// What:
/// `fn make_the_candidate_and_the_working_program(world: &World, candidate_mode: u32) -> Vec<PathBuf>` builds the
/// folder the candidate stands in,
/// the folder the working program stands in,
/// and the `PATH` of the shadow's own link followed by those two folders.
/// Why:
/// Both controls need the same three entries and differ only in the candidate's mode,
/// so the arrangement is built once and the mode is the one thing a control states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeTheCandidateAndTheWorkingProgram = (world: World, candidateMode: number): string[] => {
///   const first = aFolderHolding('first', world.root);
///   aProgramNamedPnpm(first, candidateMode, FIRST_MARKER);
///   const real = aFolderHolding('real', world.root);
///   aProgramNamedPnpm(real, RUNNABLE_MODE, STAND_IN_MARKER);
///   return [world.shadowFolder, first, real];
/// };
/// ```
fn make_the_candidate_and_the_working_program(
    world: &World,
    candidate_mode: u32,
) -> Vec<PathBuf> {
    let first: PathBuf = a_folder_holding("first", &world.root);
    a_program_named_pnpm(&first, candidate_mode, FIRST_MARKER);
    let real: PathBuf = a_folder_holding("real", &world.root);
    a_program_named_pnpm(&real, RUNNABLE_MODE, STAND_IN_MARKER);
    // What:     `vec![...]` builds a growable list of three owned paths, in the order the search reads them.
    // Why:      `PATH` order is the whole question of these controls,
    // so the list is written in the order the search must walk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [world.shadowFolder, first, real];
    // ```
    return vec![world.shadow_folder.clone(), first, real];
}

#[test]
fn a_pnpm_this_account_may_not_execute_is_passed_over_and_the_working_one_behind_it_runs() {
    if the_account_is_root() {
        // What:     `panic!` is the failure this control reports when its fixture can deny nothing.
        // Why:      Root may execute a file that carries any execute bit,
        // so the mode 0010 candidate denies root nothing and the control would test no rule at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('run the suite as an account that is not root');
        // ```
        panic!(
            "this control needs an account root is not: root may execute a file with any execute bit, so the mode 0010 candidate it builds denies root nothing. Run the suite as an account that is not root."
        );
    }
    let world: World = make_world();
    let path: Vec<PathBuf> = make_the_candidate_and_the_working_program(
        &world,
        EXECUTE_BY_ANOTHER_CLASS_OF_USER_ONLY_MODE,
    );

    let output = run(&world, &path);
    let stdout: String = stdout_of(&output);
    let stderr: String = stderr_of(&output);

    assert_eq!(
        output.status.code(),
        Some(RUN_STATUS),
        "the working pnpm behind the passed-over one did not run: {stderr}"
    );
    assert_eq!(
        stdout,
        format!("{STAND_IN_MARKER} {}\n", ARGUMENTS.join(" ")),
        "the program that ran is not the one behind the passed-over entry"
    );
    assert!(
        stderr.is_empty(),
        "a search that found a pnpm this account may run said something of its own: {stderr}"
    );
}

#[test]
fn a_pnpm_this_account_may_execute_is_started_and_the_one_behind_it_does_not_run() {
    let world: World = make_world();
    let path: Vec<PathBuf> = make_the_candidate_and_the_working_program(&world, RUNNABLE_MODE);

    let output = run(&world, &path);
    let stdout: String = stdout_of(&output);
    let stderr: String = stderr_of(&output);

    assert_eq!(
        output.status.code(),
        Some(RUN_STATUS),
        "the program the search should have started did not run: {stderr}"
    );
    assert_eq!(
        stdout,
        format!("{FIRST_MARKER} {}\n", ARGUMENTS.join(" ")),
        "the search did not start the first pnpm it may run: {stdout:?}"
    );
    assert!(
        !stdout.contains(STAND_IN_MARKER),
        "the search passed over a pnpm this account may execute and ran the one behind it: {stdout:?}"
    );
    assert!(
        stderr.is_empty(),
        "a search that found a pnpm said something of its own: {stderr}"
    );
}

#[test]
fn a_pnpm_this_account_may_not_execute_alone_is_named_with_the_bit_it_may_not_use() {
    if the_account_is_root() {
        // What:     `panic!` is the failure this control reports when its fixture can deny nothing.
        // Why:      Root may execute a file that carries any execute bit,
        // so the mode 0010 candidate denies root nothing and the line this control reads would name no reason.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('run the suite as an account that is not root');
        // ```
        panic!(
            "this control needs an account root is not: root may execute a file with any execute bit, so the mode 0010 candidate it builds denies root nothing. Run the suite as an account that is not root."
        );
    }
    let world: World = make_world();
    let first: PathBuf = a_folder_holding("first", &world.root);
    let candidate: PathBuf = a_program_named_pnpm(
        &first,
        EXECUTE_BY_ANOTHER_CLASS_OF_USER_ONLY_MODE,
        FIRST_MARKER,
    );
    let path: Vec<PathBuf> = vec![world.shadow_folder.clone(), first];

    let output = run(&world, &path);
    let stdout: String = stdout_of(&output);
    let stderr: String = stderr_of(&output);

    assert_eq!(
        output.status.code(),
        Some(NOT_FOUND_EXIT_CODE),
        "the search did not answer that it found no pnpm: {stderr}"
    );
    assert!(
        stdout.is_empty(),
        "a search that found nothing ran something anyway: {stdout:?}"
    );
    assert!(
        stderr.contains(&format!("{candidate:?}")),
        "the line does not name the entry it passed over: {stderr}"
    );
    // What:     `stderr.contains("is a file this account may not execute")` asks for the sentence of this reason.
    // Why:      A person told the file has no execute bit would run `chmod` for a bit that is already set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(stderr).toContain('is a file this account may not execute');
    // ```
    assert!(
        stderr.contains("is a file this account may not execute"),
        "the line does not say why the entry was passed over: {stderr}"
    );
    assert!(
        !stderr.contains("is a file with no execute bit"),
        "the line names a repair for a missing bit on a file that has one: {stderr}"
    );
    assert!(
        !stderr.contains("could not start"),
        "the search started the file it was deciding about: {stderr}"
    );
}
