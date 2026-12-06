//! What:
//! The one line `mpm-shadow` prints when the account that ran it cannot read the program's own file:
//! on the route a lookup reaches,
//! and on the route a wrapper script reaches with no lookup of this shadow choosing anything.
//! Why:
//! A copy of a shadow at mode 0100 can be started and cannot be read,
//! so a lookup that meets it sees no identity,
//! which is no verdict,
//! and chooses it (issue 6767,
//! measured for `pnpm-shadow` in merge `51115b0ce9`).
//! The copy then stops at the arrival stop,
//! and until this round the line did not say why the start before it could not see what the file is.
//! `mpm-shadow` has one message for this state,
//! the shared line,
//! so every arm here reads that line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const [stopped] = runFixture(0o100, 'lookup');
//! assert(stopped.stderr.includes('cannot be read by the account that ran it'));
//! const [wrapper] = runFixture(0o100, 'wrapper');
//! assert(wrapper.stderr.includes('cannot be read by the account that ran it') && !wrapper.stderr.includes('chose'));
//! ```

/// Imports the file helpers the modes and the wrapper are written with.
use std::fs;
/// Imports the executable-mode helper.
use std::os::unix::fs::PermissionsExt;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the captured output of a run.
use std::process::Output;

/// Imports the deadline helpers,
/// so a run that starts shadows without end fails instead of hanging the suite.
use super::fixtures_and_bounded_runs::{
    SHADOW_EXECUTABLE,
    SHADOW_FILE,
    TOOL,
    command_for,
    copy_program,
    expected_first_line,
    finished,
    link_as_tool,
    run_bounded,
    scratch,
    write_real_script,
};

/// The mode of a copy that its owner may start and nobody may read,
/// which is the fixture issue 6767 built:
/// the lookup's open fails for the very account that runs the shadow.
const OWNER_EXECUTE_ONLY: u32 = 0o100;

/// What:
/// `const CANNOT_BE_READ: &str = "cannot be read by the account that ran it";` is the middle of the sentence the line
/// adds when the account that ran the copy cannot read its own file.
/// Why:
/// The arms below differ only in whether that sentence is on the line,
/// and the words themselves are held by the shared unit test in `src/shadow_identity_tests.rs`.
const CANNOT_BE_READ: &str = "cannot be read by the account that ran it";

/// What:
/// `fn fixture(copy_mode: u32) -> (tempfile::TempDir, PathBuf, PathBuf, PathBuf, PathBuf)` builds one world and
/// answers its folder,
/// the link named `mpm`,
/// the copy's folder,
/// the copy's program and the stand-in's folder.
/// Why:
/// Every arm here differs only in the copy's mode and in the route,
/// so the arrangement is written once and no two arms can drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixture(copyMode: number) { /* first/, copy/, real/, link */ }
/// ```
fn fixture(copy_mode: u32) -> (tempfile::TempDir, PathBuf, PathBuf, PathBuf, PathBuf) {
    let root: tempfile::TempDir = scratch();
    let (first_folder, copy_folder, real_folder) = (
        root.path().join("first"),
        root.path().join("copy"),
        root.path().join("real"),
    );
    copy_program(
        Path::new(SHADOW_EXECUTABLE),
        &first_folder.join(SHADOW_FILE),
    );
    let link: PathBuf = link_as_tool(&first_folder);
    let copy: PathBuf = copy_folder.join(SHADOW_FILE);
    copy_program(Path::new(SHADOW_EXECUTABLE), &copy);
    fs::set_permissions(&copy, fs::Permissions::from_mode(copy_mode)).expect("set the copy's mode");
    link_as_tool(&copy_folder);
    write_real_script(&real_folder);
    return (root, link, copy_folder, copy, real_folder);
}

/// What:
/// `fn standard_error_of(output: &Output) -> String` is a finished run's standard error as text.
/// Why:
/// The line is printed there,
/// and every arm below reads the same stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standardErrorOf = (output: Output): string => output.stderr.toString('utf8');
/// ```
fn standard_error_of(output: &Output) -> String {
    return String::from_utf8_lossy(&output.stderr).to_string();
}

/// What:
/// `fn own_path_of_the_copy(copy: &Path) -> String` is a copy's path as the line prints it:
/// the resolved path of the file,
/// which is what the system answers for the program that is running.
/// Why:
/// The expectation has to be built the way the program builds it,
/// or a symbolic link above the fixture folder would fail the test for nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ownPathOfTheCopy = (copy: string): string => realpathSync(copy);
/// ```
fn own_path_of_the_copy(copy: &Path) -> String {
    return fs::canonicalize(copy)
        .expect("the copy has a path the system can resolve")
        .display()
        .to_string();
}

/// What:
/// The copy a lookup reaches:
/// a link to a readable copy comes first on `PATH`,
/// a copy whose own file this account cannot read comes second under the tool's name,
/// and a stand-in for the real `mpm` comes third.
/// The copy stops with one line that names its own path,
/// says that its file cannot be read,
/// says that a search meeting such a file cannot see what it is and that this is one way to the stop,
/// gives the three repairs,
/// and never says that a search chose it.
/// Why:
/// This is the state issue 6767 measured:
/// the lookup asks whether a candidate leads to a shadow by opening it,
/// an execute-only copy cannot be opened,
/// that is no verdict,
/// so the copy is chosen and stops,
/// and the real tool behind it never runs.
/// `mpm-shadow` starts the program it finds and waits for it,
/// so this is its only route.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [root, link, copyFolder, copy, real] = fixture(0o100);
/// const output = finished(runBounded(commandFor(link, [first, copyFolder, real])));
/// assert(output.status === 2 && output.stderr.includes(CANNOT_BE_READ));
/// ```
#[test]
fn a_copy_that_cannot_read_its_own_file_stops_with_the_sentence_that_says_so() {
    let (root, link, copy_folder, copy, real_folder) = fixture(OWNER_EXECUTE_ONLY);

    let stopped: Output = finished(run_bounded(command_for(
        &link,
        &[
            root.path().join("first").as_path(),
            &copy_folder,
            &real_folder,
        ],
    )));

    let stderr: String = standard_error_of(&stopped);
    let copy_path: String = own_path_of_the_copy(&copy);
    assert_eq!(stopped.status.code(), Some(2), "stderr: {stderr}");
    assert_eq!(stderr.lines().count(), 1, "the stop is one line: {stderr}");
    assert!(
        stderr.contains(&copy_path),
        "the line does not name the copy at {copy_path}: {stderr}"
    );
    // The sentence, which did not exist before this round, so this arm was red at the base.
    assert!(
        stderr.contains(CANNOT_BE_READ),
        "the line does not say the copy cannot read its own file: {stderr}"
    );
    assert!(
        stderr.contains("which is one way to reach this stop"),
        "the line does not say that a search meeting such a file is one way to the stop: {stderr}"
    );
    assert!(
        stderr.contains("remove it, or put the real `mpm` before it on PATH"),
        "the line does not give the three repairs: {stderr}"
    );
    // What the copy does not know: that a search chose it.
    assert!(
        !stderr.contains("chose"),
        "the line says a search chose the copy: {stderr}"
    );
    assert!(stopped.stdout.is_empty(), "the real mpm must not have run");
}

/// What:
/// The twin of the arm above,
/// and the control that says the stop is caused by the copy being unreadable rather
/// than by the fixture:
/// the same `PATH`,
/// with the same copy at mode 0755.
/// Why:
/// A run that stopped for any other reason would satisfy the arm above;
/// with the copy readable the lookup sees what the file is,
/// skips it,
/// and the stand-in for the real `mpm` runs and ends with its own status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmod(join(copyFolder, SHADOW_FILE), 0o755);
/// const ran = run(commandFor(link, [first, copyFolder, real]));
/// assert(ran.status === 0 && ran.stdout.startsWith('REAL mpm'));
/// ```
#[test]
fn the_same_path_with_the_copy_readable_runs_the_stand_in_instead() {
    let (root, link, copy_folder, _copy, real_folder) = fixture(0o755);

    let ran: Output = finished(run_bounded(command_for(
        &link,
        &[
            root.path().join("first").as_path(),
            &copy_folder,
            &real_folder,
        ],
    )));

    let stdout: String = String::from_utf8_lossy(&ran.stdout).to_string();
    let stderr: String = standard_error_of(&ran);
    assert!(ran.status.success(), "stderr: {stderr}");
    assert_eq!(
        stdout.lines().next(),
        Some(expected_first_line().as_str()),
        "the stand-in did not run: {stdout}"
    );
    assert!(
        !stderr.contains(CANNOT_BE_READ),
        "a run that reached the real tool printed the stop's sentence: {stderr}"
    );
}

/// What:
/// `fn wrapper_route(copy_mode: u32) -> (Output, String)` builds the wrapper state of issue 6766 and runs it once:
/// a link to a readable copy first on `PATH`,
/// a script named `mpm` that narrows `PATH` to the copy's folder and execs `mpm` by name,
/// and a stand-in for the real `mpm` behind them.
/// Why:
/// That route reaches the shared line with no lookup of this shadow having chosen the copy,
/// which is the state the sentence has to stay honest in;
/// the two arms below differ only in the mode of the copy the wrapper reaches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wrapperRoute(copyMode: number): [Output, string] { /* build, run, return the output and the copy's path */ }
/// ```
fn wrapper_route(copy_mode: u32) -> (Output, String) {
    let (root, link, copy_folder, copy, real_folder) = fixture(copy_mode);
    let wrapper_folder: PathBuf = root.path().join("wrapper");
    fs::create_dir_all(&wrapper_folder).expect("make the wrapper's folder");
    fs::write(
        wrapper_folder.join(TOOL),
        format!(
            "#!/bin/sh\nPATH={} exec {TOOL} \"$@\"\n",
            copy_folder.display()
        ),
    )
    .expect("write the wrapper");
    fs::set_permissions(wrapper_folder.join(TOOL), fs::Permissions::from_mode(0o755))
        .expect("make the wrapper executable");
    let output: Output = finished(run_bounded(command_for(
        &link,
        &[
            root.path().join("first").as_path(),
            &wrapper_folder,
            &real_folder,
        ],
    )));
    return (output, own_path_of_the_copy(&copy));
}

/// What:
/// A copy this account cannot read,
/// reached through the wrapper,
/// stops with the line and with the sentence,
/// and the line still does not say that a search chose the copy.
/// Why:
/// The wrapper state has no lookup between the person and the copy,
/// so the sentence is the one thing that can be wrong here:
/// it may say that the file cannot be read,
/// and it may not say that a search chose it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [output, copyPath] = wrapperRoute(0o100);
/// assert(output.status === 2 && output.stderr.includes(CANNOT_BE_READ));
/// assert(!output.stderr.includes('chose'));
/// ```
#[test]
fn an_unreadable_copy_reached_through_a_wrapper_stops_with_the_sentence_and_no_search_claimed() {
    let (output, copy_path): (Output, String) = wrapper_route(OWNER_EXECUTE_ONLY);

    let stderr: String = standard_error_of(&output);
    assert_eq!(output.status.code(), Some(2), "stderr: {stderr}");
    assert_eq!(stderr.lines().count(), 1, "the stop is one line: {stderr}");
    assert!(
        stderr.contains(&copy_path),
        "the line does not name the stopped program at {copy_path}: {stderr}"
    );
    assert!(
        stderr.contains(CANNOT_BE_READ),
        "the line does not say the copy cannot read its own file: {stderr}"
    );
    assert!(
        stderr.contains("which is one way to reach this stop"),
        "the line does not hedge how the stop was reached: {stderr}"
    );
    for claim in ["chose", "chosen", "picked", "took it for"] {
        assert!(
            !stderr.contains(claim),
            "the line says a search chose the copy: {stderr}"
        );
    }
    assert!(output.stdout.is_empty(), "the real mpm must not have run");
}

/// What:
/// The same wrapper route with the copy readable stops with the line and without the sentence.
/// Why:
/// This is the twin of the arm above:
/// the route,
/// the wrapper and the arguments are the same,
/// and the one difference is the read bit,
/// so a sentence that appeared for any other reason would show up here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [output] = wrapperRoute(0o755);
/// assert(output.status === 2 && !output.stderr.includes(CANNOT_BE_READ));
/// ```
#[test]
fn a_readable_copy_reached_through_a_wrapper_stops_without_the_sentence() {
    let (output, copy_path): (Output, String) = wrapper_route(0o755);

    let stderr: String = standard_error_of(&output);
    assert_eq!(output.status.code(), Some(2), "stderr: {stderr}");
    assert_eq!(stderr.lines().count(), 1, "the stop is one line: {stderr}");
    assert!(
        stderr.contains(&copy_path),
        "the line does not name the stopped program at {copy_path}: {stderr}"
    );
    assert!(
        !stderr.contains(CANNOT_BE_READ),
        "a copy whose file can be read gained the sentence: {stderr}"
    );
    assert!(output.stdout.is_empty(), "the real mpm must not have run");
}
