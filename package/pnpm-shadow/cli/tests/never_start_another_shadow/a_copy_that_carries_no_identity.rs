//! What:
//! End-to-end tests of a `PATH` whose second `pnpm` is a copy of a `pnpm-shadow` release older than `0.1.3-alpha.1`,
//! such as `0.1.2`,
//! standing behind this shadow's own `pnpm`.
//! Why:
//! A release before `0.1.3-alpha.1` carries no `.monochromatic_shadow_identity` section,
//! so the identity check answers `None` for it and the lookup cannot skip it by its bytes.
//! Its own lookup does read `PNPM_SHADOW_GUARD`,
//! so this shadow hands it the one path it cannot learn by looking at a file:
//! this shadow's own resolved program (issue 6750).
//! Without that path the older release picks this shadow's link again,
//! `pnpm list` stops on arrival with status 2 while the real pnpm never runs,
//! and `pnpm --version` reaches the real pnpm after one more shadow start than the chain needs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const output = runBounded(commandWithArguments(first.join('pnpm'), [first, second, real], ['list']));
//! assert.equal(output.status, 0);
//! ```

/// Imports the deadline helpers that keep a possible loop from waiting without end.
use crate::bounded_run::{
    finished,
    run_bounded,
};
/// Imports the `PATH` fixture builders and the names they use.
use crate::fixtures::{
    OWN_VERSION,
    SHADOW_EXECUTABLE,
    TOOL,
    command_with_arguments,
    copy_program,
    scratch,
    write_a_release_that_carries_no_identity,
    write_real_script,
};
/// Imports the path types.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the child-process builder.
use std::process::Command;

/// The verb of an ordinary run:
/// no install-class verb,
/// so no manifest warning,
/// and no version or help word,
/// so the shadow replaces itself with the program it chose.
const ORDINARY_VERB: &str = "list";

/// What:
/// `fn the_path_of_the_report() -> (TempDir, PathBuf, PathBuf, PathBuf, PathBuf)` builds the `PATH` of issue 6750.
/// It stands in the order the issue names:
/// a copy of this shadow named `pnpm` first,
/// a release that carries no identity section second,
/// and a stand-in for the real pnpm third.
/// It also makes a runtime folder of its own for the notice handshake.
/// Why:
/// Every value that outlives the builders is returned,
/// and the scratch folder is returned first so it lives as long as the paths inside it.
/// The runtime folder is the fixture's own,
/// so no test writes a folder of the account's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePathOfTheReport() {
///   const root = scratch();
///   const [first, second, real, runtime] = ['first', 'second', 'real', 'runtime'].map((name) => join(root, name));
///   copyProgram(SHADOW_EXECUTABLE, join(first, TOOL));
///   writeAReleaseThatCarriesNoIdentity(second);
///   writeRealScript(real);
///   mkdir(runtime);
///   return [root, first, second, real, runtime];
/// }
/// ```
fn the_path_of_the_report() -> (tempfile::TempDir, PathBuf, PathBuf, PathBuf, PathBuf) {
    let root: tempfile::TempDir = scratch();
    let first: PathBuf = root.path().join("first");
    let second: PathBuf = root.path().join("second");
    let real: PathBuf = root.path().join("real");
    let runtime: PathBuf = root.path().join("runtime");
    copy_program(Path::new(SHADOW_EXECUTABLE), &first.join(TOOL));
    write_a_release_that_carries_no_identity(&second);
    write_real_script(&real);
    std::fs::create_dir_all(&runtime).expect("make the runtime folder");
    return (root, first, second, real, runtime);
}

/// What:
/// `fn command_with_a_runtime(link: &Path, folders: &[&Path], runtime: &Path, arguments: &[&str]) -> Command`.
/// It is the command builder every test of this file uses:
/// the bare environment and `PATH` of `fixtures::command_with_arguments`,
/// plus the runtime folder of this fixture.
/// Why:
/// The version and help routes leave a notice marker in the runtime folder,
/// and the handshake that keeps an outer instance silent needs one that this test owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandWithARuntime(link, folders, runtime, args) {
///   return commandWithArguments(link, folders, args).env('XDG_RUNTIME_DIR', runtime);
/// }
/// ```
fn command_with_a_runtime(
    link: &Path,
    folders: &[&Path],
    runtime: &Path,
    arguments: &[&str],
) -> Command {
    let mut command: Command = command_with_arguments(link, folders, arguments);
    command.env("XDG_RUNTIME_DIR", runtime);
    return command;
}

#[test]
fn an_ordinary_verb_through_a_copy_that_carries_no_identity_runs_the_real_pnpm() {
    let (_root, first, second, real, runtime) = the_path_of_the_report();

    let output = finished(run_bounded(command_with_a_runtime(
        &first.join(TOOL),
        &[&first, &second, &real],
        &runtime,
        &[ORDINARY_VERB],
    )));

    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    // What: the run reaches the third `pnpm`, so the status is the real tool's and its output is the only output.
    // Why: before the fix the older release picked this shadow's link again, the arrival stop ended the run at
    // status 2, and the real pnpm never started (issue 6750).
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    let expected: String = format!("REAL {TOOL} {ORDINARY_VERB}");
    assert_eq!(
        stdout.lines().next(),
        Some(expected.as_str()),
        "stdout: {stdout}"
    );
    assert!(stderr.is_empty(), "stderr: {stderr}");
}

#[test]
fn a_version_request_through_a_copy_that_carries_no_identity_prints_one_notice_and_reaches_the_real_pnpm()
 {
    let (_root, first, second, real, runtime) = the_path_of_the_report();

    let output = finished(run_bounded(command_with_a_runtime(
        &first.join(TOOL),
        &[&first, &second, &real],
        &runtime,
        &["--version"],
    )));

    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    let expected: String = format!("REAL {TOOL} --version");
    assert_eq!(
        stdout.lines().next(),
        Some(expected.as_str()),
        "stdout: {stdout}"
    );
    // What: the arrival marker of the real pnpm's run counts the shadow starts this chain made.
    // Why: this shadow writes one and the older release passes it on unchanged, so a count of two means the older
    // release picked this shadow's link again (issue 6750).
    let marker: &str = stdout.lines().nth(1).unwrap_or_default();
    let expected_end: String = format!(" {OWN_VERSION} hop=1 tool={TOOL}");
    assert!(
        marker.ends_with(&expected_end),
        "the real pnpm did not run after one shadow start: {marker}"
    );
    // What: exactly one notice across both streams, and it names the real pnpm the chain reached.
    // Why: the older release prints its notice on standard output and this build prints its own on standard
    //      error, so two notices from a broken handshake would hide on different streams if only one were read.
    let everything: String = format!("{stdout}{stderr}");
    let notices: Vec<&str> = everything
        .lines()
        .filter(|line| return line.contains("shadowing pnpm at"))
        .collect();
    assert_eq!(notices.len(), 1, "output: {everything}");
    let real_program: String = real.join(TOOL).display().to_string();
    assert!(
        notices[0].ends_with(&real_program),
        "the notice does not name the real pnpm: {everything}"
    );
}
