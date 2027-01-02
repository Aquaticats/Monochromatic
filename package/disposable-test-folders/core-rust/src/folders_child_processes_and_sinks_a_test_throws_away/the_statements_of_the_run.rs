//! What:
//!  What a run states about itself,
//!  handed in by the program whose tests use this library:
//!  where its fixtures live,
//!  whether it keeps them,
//!  and which of the statements its gate makes about the machine hold.
//! Why:
//!  This library names no part of any program
//!  (`package/git-policy/cli/doc/where-the-test-helpers-of-the-wrapper-went-2026-12-08.md`),
//!  and until this file stood,
//!  eleven files of it spelled sixteen `CLI_GIT_` variable names
//!  and four test names of the program's own targets
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  line 1836:
//!  "Variable names such as `CLI_GIT_KEEP_FIXTURES` become values the caller passes in").
//!  So the program's test support reads its own environment
//!  and hands the answers here once per process,
//!  which is the smallest shape:
//!  one value,
//!  one place,
//!  and no name of a program in a code line of this package.
//!  A run that hands nothing in is a run that states nothing,
//!  which is what this library's own tests state.
//!
//!  The three markers this library sets for its own children are not here:
//!  it writes and reads them itself,
//!  so they are its own names and never a program's.

use std::path::PathBuf;
use std::sync::OnceLock;

/// What a run states about itself,
/// as the program whose tests use this library read its own environment.
///
/// Every field is an answer and never a name:
/// the library never sees a `CLI_GIT_` word.
#[derive(Debug, Clone, Default)]
pub struct TheStatementsOfTheRun {
    /// The folder the run keeps its fixtures in,
    /// when it states one.
    pub fixture_root: Option<PathBuf>,
    /// Whether the run asked for every fixture to be kept after its test ends.
    pub fixtures_are_kept: bool,
    /// Whether the run states that this host has no `strace`,
    /// so a control that needs one reports its absence instead of failing.
    pub no_strace_acknowledged: bool,
    /// Whether the run states that this host makes no user namespace,
    /// so a control that needs one reports its absence instead of failing.
    pub no_user_namespaces_acknowledged: bool,
    /// Where the run states its PID-namespace controls ran,
    /// when it states it.
    pub pid_namespace_controls_ran_elsewhere: Option<String>,
    /// The four tests of the program that statement covers,
    /// by the module path the program's own test binaries give them.
    pub pid_namespace_controls: [String; 4],
}

/// The statements of this process,
/// set once by the program whose tests use this library.
static THE_STATEMENTS: OnceLock<TheStatementsOfTheRun> = OnceLock::new();

/// What:
///  Take what this run states about itself.
/// Why:
///  The program's test support reads its own environment once per process
///  and hands the answers here;
///  the first call wins,
///  because a run states one thing.
///  A library test that states nothing never calls this,
///  and every reader answers as a run that states nothing would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRunStatesThis(statements: TheStatementsOfTheRun): void; // first call wins
/// ```
pub fn the_run_states_this(statements: TheStatementsOfTheRun) {
    // What: `set` stores the value once and answers the value already stored when one stands.
    // Why: a second caller states nothing new, and a panic there would fail a test that only asked twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!THE_STATEMENTS.hasValue) THE_STATEMENTS.set(statements);
    // ```
    let _already_stated: Result<(), TheStatementsOfTheRun> = THE_STATEMENTS.set(statements);
    return;
}

/// What:
///  What this run states about itself,
///  or nothing where the program handed nothing in.
/// Why:
///  Every reader of a run's statement asks here,
///  so the library reads no environment variable a program names.
fn the_statements() -> &'static TheStatementsOfTheRun {
    // What: `get_or_init` reads the stored value, and the closure runs only when none stands.
    // Why: a run that stated nothing answers the empty statements, which is the same answer as an unset variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return THE_STATEMENTS.get() ?? NOTHING_STATED;
    // ```
    return THE_STATEMENTS.get_or_init(TheStatementsOfTheRun::default);
}

/// Where this run keeps its fixtures,
/// asked of the statements and never of an environment variable of a program.
pub(crate) fn fixture_root() -> Option<PathBuf> {
    return the_statements().fixture_root.clone();
}

/// Whether this run asked for every fixture to be kept after its test ends.
pub(crate) fn fixtures_are_kept() -> bool {
    return the_statements().fixtures_are_kept;
}

/// The variable this library's own tests set for a child of theirs,
/// naming the absence of `strace`;
/// the library's own name,
/// because a child cannot be handed a value the parent stated.
pub const NO_STRACE_CHILD_VARIABLE: &str = "DISPOSABLE_TEST_FOLDERS_NO_STRACE_ACKNOWLEDGED";

/// The variable this library's own tests set for a child of theirs,
/// naming the absence of a user namespace;
/// the library's own name,
/// for the same reason.
pub const NO_USER_NAMESPACE_CHILD_VARIABLE: &str =
    "DISPOSABLE_TEST_FOLDERS_NO_USER_NAMESPACE_ACKNOWLEDGED";

/// Whether this run states that this host has no `strace`,
/// either by handing the statement in
/// or through this library's own variable,
/// which only its own tests set.
pub(crate) fn no_strace_acknowledged() -> bool {
    return the_statements().no_strace_acknowledged
        || std::env::var_os(NO_STRACE_CHILD_VARIABLE).is_some_and(|value| {
            return !value.is_empty();
        });
}

/// Whether this run states that this host makes no user namespace.
#[cfg(target_os = "linux")]
pub(crate) fn no_user_namespaces_acknowledged() -> bool {
    return the_statements().no_user_namespaces_acknowledged
        || std::env::var_os(NO_USER_NAMESPACE_CHILD_VARIABLE).is_some_and(|value| {
            return !value.is_empty();
        });
}

/// Where this run states its PID-namespace controls ran,
/// and the four tests that statement covers.
#[cfg(target_os = "linux")]
pub(crate) fn pid_namespace_controls_ran_elsewhere() -> Option<(String, [String; 4])> {
    let statements: &TheStatementsOfTheRun = the_statements();
    let place: &Option<String> = &statements.pid_namespace_controls_ran_elsewhere;
    let stated: &String = place.as_ref()?;
    return Some((stated.clone(), statements.pid_namespace_controls.clone()));
}
