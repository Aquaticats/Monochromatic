//! What:
//! Whether this process's test stated that the process environment is its subject,
//! and the guard refusing a test which lets this tool resolve one of the account's own folders from it.
//! Why:
//! `crate::toolchain::scope::EnvMap::from_process()` reads `HOME`,
//! `USERPROFILE`,
//! `XDG_DATA_HOME`,
//! `XDG_CONFIG_HOME`,
//! `CARGO_HOME`,
//! `PNPM_HOME` and `UV_TOOL_BIN_DIR`,
//! and this tool computes its own folders from them:
//! `<data home>/monochromatic-dev/mpm-shadow` holds the locks a run read,
//! and the next run reads them again;
//! `<data home>/monochromatic-dev/toolchain` and `toolchain-global` hold the tool payloads;
//! `<config home>/monochromatic-dev/toolchain` holds the machine-wide plan and lock;
//! `$CARGO_HOME/bin` holds the installed programs and their record;
//! and `$PNPM_HOME` holds pnpm's store.
//! In a test process those variables name the person's own folders,
//! so a test that reads them here reads the person's records and can write them (issue 6873).
//! A test hands its own folders in through `EnvMap::from_pairs` instead,
//! and a read of the process environment is refused unless the test says that environment is its subject.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // test-scratch/stated-process-environment.ts
//! let stated: 'the-environment-is-this-tests-subject' | undefined = undefined
//! export const theEnvironmentIsThisTestsSubject = (): void => { stated = 'the-environment-is-this-tests-subject' }
//! export const refuseUnlessStated = (): void => { if (stated === undefined) crash('a test of this crate resolved the account\'s own folders') }
//! ```

/// What:
/// `use std::sync::OnceLock` imports the cell this process's statement is kept in,
/// which one thread writes first and every thread reads afterwards.
/// Why:
/// The statement is a property of the process rather than of a thread:
/// a second control cannot make another statement,
/// and a thread that read the environment instead would be the read the guard exists to refuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let stated: 'the-environment-is-this-tests-subject' | undefined = undefined
/// ```
use std::sync::OnceLock;

/// What:
/// `static STATED` is the one statement this process's test made,
/// and its value carries nothing because there is only one thing to say.
/// Why:
/// `refuse_unless_stated` asks whether a test said the process environment is its subject,
/// so the answer is presence alone and no second field can disagree with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let stated: 'the-environment-is-this-tests-subject' | undefined = undefined
/// ```
static STATED: OnceLock<()> = OnceLock::new();

/// What:
/// `const REFUSAL` is the sentence the guard fails a test with,
/// saying what the test did,
/// what the environment names,
/// and the two ways to say what it meant.
/// Why:
/// The test runner names the failing test and this line has to say why it failed and what to write instead,
/// so a reader of a red run needs nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REFUSAL = 'a test of this crate resolved the account\'s own folders from this process\'s environment ...'
/// ```
const REFUSAL: &str = "a test of this crate resolved the account's own folders from this process's environment (`HOME`, `USERPROFILE`, `XDG_DATA_HOME`, `XDG_CONFIG_HOME`, `CARGO_HOME`, `PNPM_HOME` or `UV_TOOL_BIN_DIR`), and those are the person's records and tool payloads (issue 6873): hand this test's own folders in (`EnvMap::from_pairs`) or state that the environment is its subject (`crate::test_scratch::stated_process_environment::the_environment_is_this_tests_subject()`)";

/// What:
/// `pub(crate) fn the_environment_is_this_tests_subject()` states that this test reads the process environment on
/// purpose.
/// Why:
/// The one test that needs it is told where to work through its environment (a child of a launcher test),
/// and it reads the two variables without opening anything of the account's until it writes under the folders it was
/// handed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theEnvironmentIsThisTestsSubject = (): void => { stated = 'the-environment-is-this-tests-subject' }
/// ```
pub(crate) fn the_environment_is_this_tests_subject() {
    // What: `.set(())` writes the cell once; `is_ok()` is false when it already held a statement.
    // Why: a process that already stated this is a process running two controls that each stated it,
    // and the second must say so instead of silently reading the first one's statement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stated !== undefined) throw new Error('this process already stated that its environment is a test\'s subject');
    // ```
    assert!(
        STATED.set(()).is_ok(),
        "this process already stated that its environment is a test's subject, and a second test of one process cannot state another"
    );
}

/// What:
/// `pub(crate) fn refuse_unless_stated()` is the guard's refusal when nothing was stated.
/// Why:
/// `EnvMap::from_process()` asks this before it reads a variable,
/// so a test that never stated the environment as its subject fails where it would have read the account's folders,
/// naming itself and the two calls that say what it meant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refuseUnlessStated = (): void => { if (stated === undefined) crash(REFUSAL) }
/// ```
pub(crate) fn refuse_unless_stated() {
    // What: `.expect(message)` panics with that message when nothing was stated, and answers the statement otherwise.
    // Why: the message is the guard's whole finding: the test runner names the test that reached the account's
    //  folders, and this line says which calls say what the test meant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stated === undefined) crash(REFUSAL);
    // ```
    STATED.get().expect(REFUSAL);
}
