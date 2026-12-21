//! What:
//! The two messages a `cargo-shadow` copy prints when the account that ran it cannot read its own file:
//! the guard message of `src/arrival.rs`,
//! which carries the path the lookup chose and may say that cargo-shadow chose it and could not read it,
//! and the shared one line every shadow of the family prints,
//! which may only say what a stopped copy knows.
//! Why:
//! A copy of a shadow at mode 0100 can be started and cannot be read,
//! so the lookup that meets it sees no identity,
//! which is no verdict,
//! and chooses it (issue 6767,
//! measured for `pnpm-shadow` in merge `51115b0ce9`).
//! The copy then stops at once,
//! and until this round neither message said why the start before it could not see what the file is.
//! The two messages are held apart here because the evidence differs:
//! the guard carries the chosen path,
//! and the shared line is printed by a copy that was reached with no search choosing it as well (issue 6766).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const [guard] = runFixture(0o100, 'lookup');
//! assert(guard.stderr.includes('could not read it, so it could not see that it is a shadow'));
//! const [line] = runFixture(0o100, 'wrapper');
//! assert(line.stderr.includes('cannot be read by the account that ran it'));
//! assert(!line.stderr.includes('chose'));
//! ```

/// Imports the file helpers the modes and the wrapper are written with.
use std::fs;
/// Imports the executable-mode helper.
use std::os::unix::fs::PermissionsExt;
/// Imports the owned path type.
use std::path::PathBuf;
/// Imports the captured output of a run.
use std::process::Output;

/// Imports the deadline helpers,
/// so a run that starts shadows without end fails instead of hanging the suite.
use crate::shadow_path_fixtures::{
    SHADOW_FILE,
    TOOL,
    command_for,
    command_with_arguments,
    copy_program,
    expected_first_line,
    finished,
    link_as_tool,
    run_bounded,
    scratch,
    shadow_executable,
    write_real_script,
};

/// The mode of a copy that can be started and cannot be read,
/// and whose owner may start it,
/// which is the fixture issue 6767 built:
/// the lookup's open fails for the very account that runs the shadow.
const OWNER_EXECUTE_ONLY: u32 = 0o100;

/// What:
/// `fn only_when_this_account_cannot_read_the_copy(copy: &std::path::Path)` ends the test where this account reads
/// a copy of mode 0o100,
/// as a run as root does,
/// with the line the package's `test` task reads as a test that did not run.
/// Why:
/// The fixture is a copy the account that starts it cannot read,
/// and a run that reads it anyway exercises another message (issue 7132).
fn only_when_this_account_cannot_read_the_copy(copy: &std::path::Path) {
    if fs::File::open(copy).is_err() {
        return;
    }
    // What: the copy's mode is given back so the scratch folder can be removed when the test ends.
    // Why: a mode of 0o100 is one a plain account may not rewrite.
    fs::set_permissions(copy, fs::Permissions::from_mode(0o700)).expect("set the copy's mode");
    // What: the test's name is the name the runner gave its thread.
    // Why: the task leaves a test out of its run by that name.
    let test: String = std::thread::current()
        .name()
        .map(str::to_string)
        .unwrap_or_else(|| {
            return "a_copy_that_cannot_read_its_own_file".to_string();
        });
    panic!(
        "cargo-shadow tests: not run [{test}]: this account may read a copy of mode 0o100, as a test run as root does, so a copy that cannot read its own file cannot be built"
    );
}

/// What:
/// `const CANNOT_BE_READ: &str = "cannot be read by the account that ran it";` is the middle of the sentence the
/// shared one line adds when the account that ran the copy cannot read its own file.
/// Why:
/// Two arms below differ only in whether that sentence is on the line,
/// and the words themselves are held by the shared unit test in `src/shadow_identity_tests.rs`.
const CANNOT_BE_READ: &str = "cannot be read by the account that ran it";

/// What:
/// `const CHOSE_AND_COULD_NOT_READ: &str = "could not read it, so it could not see that it is a shadow";` is the
/// middle of the note the guard message prints beside the file its lookup chose.
/// Why:
/// That message carries the chosen path,
/// so it is the only place where the words may say that cargo-shadow chose this file and could not read it,
/// and this arm holds the sentence to that evidence.
const CHOSE_AND_COULD_NOT_READ: &str = "could not read it, so it could not see that it is a shadow";

/// What:
/// `fn fixture(copy_mode: u32) -> (tempfile::TempDir, PathBuf, PathBuf, PathBuf, PathBuf)` builds one world and
/// answers its folder,
/// the link named `cargo`,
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
    copy_program(&shadow_executable(), &first_folder.join(SHADOW_FILE));
    let link: PathBuf = link_as_tool(&first_folder);
    let copy: PathBuf = copy_folder.join(SHADOW_FILE);
    copy_program(&shadow_executable(), &copy);
    fs::set_permissions(&copy, fs::Permissions::from_mode(copy_mode)).expect("set the copy's mode");
    link_as_tool(&copy_folder);
    write_real_script(&real_folder);
    return (root, link, copy_folder, copy, real_folder);
}

/// What:
/// `fn keyed_marker_for_a_child_of_this_process(tool: &str) -> String` is the arrival marker this release writes,
/// meant for this test process's direct child:
/// the word `spawn`,
/// this test process's number and birth identity,
/// this crate's own identity text,
/// one start,
/// and the name the start looked up.
/// What it stands for:
/// the marker a `cargo-shadow` start leaves on the program it starts (`mark_start` in the shared rule),
/// which is the shape `the_arrival_marker.rs` builds for its own cases.
/// Why:
/// The wrapper route has no shadow writing a marker for this copy:
/// the shim that chose the wrapper wrote one for the wrapper,
/// and the wrapper's `exec` runs a different program in the same process.
/// The state a person meets is the same either way,
/// and this is the one a test can build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keyedMarkerForAChildOfThisProcess = (tool: string): string =>
///   `spawn ${process.pid} ${birthOf(process.pid)} monochromatic-cargo-shadow ${CURRENT_VERSION} hop=1 tool=${tool}`;
/// ```
fn keyed_marker_for_a_child_of_this_process(tool: &str) -> String {
    let own_pid: u32 = std::process::id();
    return format!(
        "spawn {own_pid} {} monochromatic-cargo-shadow {} hop=1 tool={tool}",
        crate::shadow_path_fixtures::birth_of(own_pid),
        crate::shadow_path_fixtures::OWN_VERSION,
    );
}

/// What:
/// `fn shared_line_of_a_copy_a_wrapper_reached(copy_mode: u32) -> (Output, String)` starts the copy itself under the
/// name the tool has,
/// with a `PATH` that holds that copy's folder and a stand-in behind it,
/// hands it a marker meant for this test process's child,
/// and answers the run with the copy's own path.
/// Why:
/// This is the wrapper state of issue 6766 as a person meets it:
/// a program named `cargo` that starts this shadow by name with no lookup of this shadow having chosen anything,
/// so the copy may say only what it can learn about itself.
/// A wrapper script is what does the narrowing at a person's terminal;
/// here the `PATH` is narrowed directly so the run needs no shell and the state is the same.
/// The two arms below differ only in the mode of the copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sharedLineOfACopyAWrapperReached(copyMode: number): [Output, string] {
///   const [root, , copyFolder, copy, realFolder] = fixture(copyMode);
///   const command = commandFor(join(copyFolder, 'cargo'), [copyFolder, realFolder]);
///   command.env(ARRIVAL_VARIABLE, keyedMarkerForAChildOfThisProcess('cargo'));
///   return [finished(runBounded(command)), realpath(copy)];
/// }
/// ```
fn shared_line_of_a_copy_a_wrapper_reached(copy_mode: u32) -> (Output, String) {
    // The folder is held for the run: it goes away with this binding, and not before the child has ended.
    let (_root, _link, copy_folder, copy, real_folder) = fixture(copy_mode);
    // What: a copy whose mode grants no read is probed on its own path before it is run.
    // Why: this account, as root, reads it anyway and the copy then prints the guard message instead of the shared line
    // (issue 7132).
    if copy_mode & 0o444 == 0 {
        only_when_this_account_cannot_read_the_copy(&copy);
    }
    let mut command: std::process::Command =
        command_for(&copy_folder.join(TOOL), &[&copy_folder, &real_folder]);
    command.env(
        crate::shadow_path_fixtures::ARRIVAL_VARIABLE,
        keyed_marker_for_a_child_of_this_process(TOOL),
    );
    let output: Output = finished(run_bounded(command));
    let copy_path: String = fs::canonicalize(&copy)
        .expect("the copy has a path the system can resolve")
        .display()
        .to_string();
    return (output, copy_path);
}

/// What:
/// `fn standard_error_of(output: &Output) -> String` is a finished run's standard error as text.
/// Why:
/// Both messages are printed there,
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
/// The guard message a cargo-shadow copy prints when a cargo-shadow lookup chose it and the account that ran it
/// cannot read the file:
/// the message names the file the lookup chose,
/// says that cargo-shadow could not read it,
/// and says that this is why it could not see that the file is a shadow.
/// Why:
/// This is the one message that carries the chosen path,
/// so it is the only place where the words may say that a search chose this copy.
/// Both routes of a start are run:
/// `cargo fmt --check` starts the chosen file as a child (a spawn guard),
/// and `cargo --version` replaces cargo-shadow with it (an exec guard),
/// and the note is the same in both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const args of [['fmt', '--check'], ['--version']]) {
///   const [, , , , real] = fixture(0o100);
///   const output = runBounded(commandWithArguments(link, [first, copy, real], args));
///   assert(output.stderr.includes('cargo-shadow was started by cargo-shadow'));
///   assert(output.stderr.includes(CHOSE_AND_COULD_NOT_READ));
/// }
/// ```
#[test]
fn the_guard_message_of_a_chosen_copy_says_cargo_shadow_chose_it_and_could_not_read_it() {
    for arguments in [&["fmt", "--check"][..], &["--version"][..]] {
        let (root, link, copy_folder, copy, real_folder) = fixture(OWNER_EXECUTE_ONLY);
        only_when_this_account_cannot_read_the_copy(&copy);
        let output: Output = finished(run_bounded(command_with_arguments(
            &link,
            &[
                root.path().join("first").as_path(),
                &copy_folder,
                &real_folder,
            ],
            arguments,
        )));

        let stderr: String = standard_error_of(&output);
        let copy_path: String = fs::canonicalize(&copy)
            .expect("the copy has a path the system can resolve")
            .display()
            .to_string();
        assert_eq!(
            output.status.code(),
            Some(2),
            "{arguments:?}: stderr: {stderr}"
        );
        // The guard message, not the shared one line: it is the message that carries the chosen path.
        assert!(
            stderr.contains("because cargo-shadow was started by cargo-shadow"),
            "{arguments:?}: the guard message did not print: {stderr}"
        );
        assert!(
            stderr.contains(&copy_path),
            "{arguments:?}: the message does not name the file the lookup chose at {copy_path}: {stderr}"
        );
        assert!(
            stderr.contains(CHOSE_AND_COULD_NOT_READ),
            "{arguments:?}: the note beside the chosen file does not say it could not be read: {stderr}"
        );
        // The shared sentence belongs to the other message: a copy that a lookup chose says more than one that a
        // wrapper reached, and the two must not be confused.
        assert!(
            !stderr.contains(CANNOT_BE_READ),
            "{arguments:?}: the guard message printed the shared sentence: {stderr}"
        );
        assert!(
            output.stdout.is_empty(),
            "{arguments:?}: the real cargo must not have run: {}",
            String::from_utf8_lossy(&output.stdout)
        );
    }
}

/// What:
/// The shared one line,
/// printed by a copy that a wrapper reached and whose own file the account cannot read:
/// it says the file cannot be read,
/// says that a search meeting such a file cannot see what it is and that this is one way to the stop,
/// gives the three repairs,
/// and never says that a search chose the copy.
/// Why:
/// No lookup stood between the wrapper and this copy,
/// so this is the arm that catches a sentence claiming more than the copy knows (issue 6766).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [output, copyPath] = wrapperRoute(0o100);
/// assert(output.status === 2 && output.stderr.includes(CANNOT_BE_READ));
/// assert(!output.stderr.includes('chose'));
/// ```
#[test]
fn the_shared_line_of_an_unreadable_copy_a_wrapper_reached_says_so_and_claims_no_search() {
    let (output, copy_path): (Output, String) =
        shared_line_of_a_copy_a_wrapper_reached(OWNER_EXECUTE_ONLY);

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
    assert!(
        stderr.contains("remove it, or put the real `cargo` before it on PATH"),
        "the line does not give the three repairs: {stderr}"
    );
    for claim in ["chose", "chosen", "picked", "took it for"] {
        assert!(
            !stderr.contains(claim),
            "the line says a search chose the copy: {stderr}"
        );
    }
    assert!(output.stdout.is_empty(), "the real cargo must not have run");
}

/// What:
/// The same wrapper route with the copy readable stops with the line and without the sentence,
/// because a copy that can read its own file learns nothing new about itself.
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
fn the_shared_line_of_a_readable_copy_a_wrapper_reached_is_the_line_it_always_was() {
    let (output, copy_path): (Output, String) = shared_line_of_a_copy_a_wrapper_reached(0o755);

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
    assert!(output.stdout.is_empty(), "the real cargo must not have run");
}

/// What:
/// The twin of the fixture issue 6767 built:
/// the same `PATH`,
/// with the copy at mode 0755.
/// Why:
/// A run that stopped for any other reason would satisfy the guard arm;
/// with the copy readable the lookup sees that it is a shadow,
/// skips it,
/// and the stand-in for the real cargo runs and ends with its own status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = runBounded(commandFor(link, [first, copy, real]));
/// assert(output.status === 0 && output.stdout.startsWith('REAL cargo'));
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
