//! What:
//! The one line an arrival stop prints,
//! read from runs of this crate's own built shadow:
//! the two states issue 6766 names,
//! the stop a candidate whose identity cannot be read reaches (issue 6767),
//! and a folder name the line must not break on.
//! A folder whose name holds a byte that is no text is not among them:
//! this machine's file system refuses to create one at all (measured 2026-11-30:
//! `mkdir` answered `Invalid or incomplete multibyte or wide character` for a name holding the byte 0xFF),
//! so that case is held where no file is needed,
//! in the shared unit test of `path_text` in `src/shadow_identity_tests.rs`.
//! Why:
//! The line is built in `src/shadow_identity/arrival_marker.rs`,
//! one of the four copies,
//! and every test that read it until now asked only what the rule decided,
//! never what the line says a person has to act on.
//! So a line that named two crate-and-version texts and no path passed every test
//! (issue 6766),
//! and in the wrapper state below the stopped program's path is the only thing on the line
//! that a person can look up at all.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The wrapper state: PATH keeps a link to the shadow first, then a script that
//! // narrows PATH to that link and execs `pnpm` by name.
//! const line = stopLineOf(runWrapperFixture());
//! assert(lineContainsTheStoppedProgramsOwnPath(line));
//! assert(lineSaysHowToFindTheOtherProgramsOfThatNameOnPath(line));
//! ```

/// Imports the deadline helpers,
/// so a fixture that starts shadows without end fails instead of hanging the suite.
use crate::bounded_run::{
    finished,
    run_bounded,
};
/// Imports the fixture builders:
/// the built shadow's path,
/// the names,
/// the folder builder,
/// the link and program builders,
/// the stand-in real tool,
/// the command builders,
/// and the marker reader of the process births.
use crate::fixtures::{
    ARRIVAL_VARIABLE,
    SHADOW_EXECUTABLE,
    SHADOW_FILE,
    TOOL,
    birth_of,
    command_for,
    command_with_arguments,
    copy_program,
    expected_first_line,
    link_as_tool,
    scratch,
    write_real_script,
};
/// Imports the rule this crate's stop line shows a path with,
/// so the arm that reads the repair command expects the path exactly as the line writes it.
use pnpm_shadow::shadow_identity::path_text;
/// Imports the operating-system text type,
/// which carries a folder name exactly as the file system wrote it:
/// its siblings are `String` and `&str`,
/// which hold only valid UTF-8.
use std::ffi::OsStr;
/// Imports the file helpers the wrappers and modes are written with.
use std::fs;
/// Imports the executable-mode helper,
/// which writes the execute-only copy of the second state.
use std::os::unix::fs::PermissionsExt;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the child-process builder,
/// which the odd-name case adds its marker to.
use std::process::Command;
/// Imports the captured output of a run.
use std::process::Output;

/// The mode of a program that can be run and not read:
/// no read bit for anyone,
/// and the execute bits a file must keep to be started.
const EXECUTE_ONLY: u32 = 0o111;

/// The mode the round on issue 6767's fixture uses for the copy whose identity cannot be read:
/// the owner may start it and nobody may read it,
/// so the lookup's open fails for the very account that runs the shadow.
const OWNER_EXECUTE_ONLY: u32 = 0o100;

/// What:
///     `const FILE_CANNOT_BE_READ: &str = "cannot be read by the account that ran it";` is the middle of the one
///     sentence a copy whose own file the account cannot read adds to the stop line.
/// Why:
///     Several arms below differ only in whether that sentence is on the line,
///     and a fragment written once cannot drift from arm to arm.
///     The whole sentence is built by `unreadable_file_sentence` in `src/shadow_identity/arrival_stops.rs`,
///     and the unit test `an_unreadable_copies_line_says_it_cannot_be_read_and_never_says_a_search_chose_it` holds
///     its words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_CANNOT_BE_READ = 'cannot be read by the account that ran it';
/// ```
const FILE_CANNOT_BE_READ: &str = "cannot be read by the account that ran it";

/// What:
///     `const ONE_WAY_TO_THE_STOP: &str = "which is one way to reach this stop";` is the part of that sentence that
///     says a search meeting such a file is one way the stop is reached,
///     never that a search chose the copy.
/// Why:
///     A wrapper script that narrows `PATH` and starts the tool by name reaches the same stop with no search having
///     chosen anything (issue 6766),
///     so the sentence has to hedge,
///     and the wrapper arms below hold it to that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ONE_WAY_TO_THE_STOP = 'which is one way to reach this stop';
/// ```
const ONE_WAY_TO_THE_STOP: &str = "which is one way to reach this stop";

/// What:
///     `fn standard_error_of(output: &Output) -> String` is a finished run's standard error as text.
/// Why:
///     The stop line is printed there,
///     and every case below reads the same stream,
///     so the conversion is written once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standardErrorOf = (output: Output): string => output.stderr.toString('utf8');
/// ```
fn standard_error_of(output: &Output) -> String {
    return String::from_utf8_lossy(&output.stderr).to_string();
}

/// What:
///     `fn own_path_of_the_copy(program: &Path) -> String` is a shadow copy's path as the line is expected to print it:
///     the resolved path of the file,
///     which is what `/proc/self/exe` answers with.
/// Why:
///     The expectation has to be built the way the program builds it,
///     or a symbolic link above the fixture folder would fail the test for nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ownPathOfTheCopy = (program: string): string => realpathSync(program);
/// ```
fn own_path_of_the_copy(program: &Path) -> String {
    // What:     `fs::canonicalize` resolves every symbolic link in the path and answers the result as an owned path.
    // Why:      The program prints the path the kernel gives it, and that path has no link left in it.
    let resolved: PathBuf =
        fs::canonicalize(program).expect("the copy has a path the system can resolve");
    return resolved.display().to_string();
}

#[test]
fn the_line_names_the_stopped_programs_own_path_when_a_wrapper_narrowed_path_and_execed_the_name() {
    let root = scratch();
    let (link_folder, wrapper_folder, real_folder) = (
        root.path().join("link"),
        root.path().join("wrapper"),
        root.path().join("real"),
    );
    let copy: PathBuf = link_folder.join(SHADOW_FILE);
    copy_program(Path::new(SHADOW_EXECUTABLE), &copy);
    let link: PathBuf = link_as_tool(&link_folder);
    // The wrapper is what a person's own `pnpm` may be:
    // it narrows `PATH` to the link's folder and execs `pnpm` by name,
    // so the name it runs is the one this shadow's link answers to.
    fs::create_dir_all(&wrapper_folder).expect("make the wrapper's folder");
    fs::write(
        wrapper_folder.join(TOOL),
        format!(
            "#!/bin/sh\nPATH={} exec {TOOL} \"$@\"\n",
            link_folder.display()
        ),
    )
    .expect("write the wrapper");
    fs::set_permissions(wrapper_folder.join(TOOL), fs::Permissions::from_mode(0o755))
        .expect("make the wrapper executable");
    write_real_script(&real_folder);

    let output: Output = finished(run_bounded(command_for(
        &link,
        &[&link_folder, &wrapper_folder, &real_folder],
    )));

    let stderr: String = standard_error_of(&output);
    assert_eq!(output.status.code(), Some(2), "stderr: {stderr}");
    assert_eq!(stderr.lines().count(), 1, "the stop is one line: {stderr}");
    // The stopped program is this copy, and the line has to name it by its own path:
    // in this state nothing else on the line can be looked up in the person's file system.
    let own_path: String = own_path_of_the_copy(&copy);
    assert!(
        stderr.contains(&own_path),
        "the line does not name the stopped program at {own_path}: {stderr}"
    );
    // The person still needs the entries of that name, and the line names the ones the shadow's own PATH held:
    // the wrapper cut PATH down to the link's folder, so that folder's `pnpm` is the whole list.
    assert!(
        stderr.contains(&link_folder.join(TOOL).display().to_string()),
        "the line does not name the `{TOOL}` the PATH it was given holds: {stderr}"
    );
    let outer_path_entry: String = wrapper_folder.join(TOOL).display().to_string();
    assert!(
        !stderr.contains(&outer_path_entry),
        "the line names a PATH entry the stopped shadow was never given: {stderr}"
    );
    assert!(output.stdout.is_empty(), "the real tool must not have run");
}

#[test]
fn the_line_names_the_stopped_programs_own_path_when_an_unreadable_copy_came_second_on_path() {
    let root = scratch();
    let (first_folder, second_folder, real_folder) = (
        root.path().join("first"),
        root.path().join("second"),
        root.path().join("real"),
    );
    let first_copy: PathBuf = first_folder.join(SHADOW_FILE);
    copy_program(Path::new(SHADOW_EXECUTABLE), &first_copy);
    let link: PathBuf = link_as_tool(&first_folder);
    // The second copy can be run and cannot be read,
    // so the lookup of the first shadow cannot tell what it is and chooses it as the real tool.
    let second_copy: PathBuf = second_folder.join(SHADOW_FILE);
    copy_program(Path::new(SHADOW_EXECUTABLE), &second_copy);
    fs::set_permissions(&second_copy, fs::Permissions::from_mode(EXECUTE_ONLY))
        .expect("make the second copy execute-only");
    link_as_tool(&second_folder);
    write_real_script(&real_folder);

    let output: Output = finished(run_bounded(command_for(
        &link,
        &[&first_folder, &second_folder, &real_folder],
    )));

    let stderr: String = standard_error_of(&output);
    assert_eq!(output.status.code(), Some(2), "stderr: {stderr}");
    assert_eq!(stderr.lines().count(), 1, "the stop is one line: {stderr}");
    // The shadow that stopped is the second copy, which is the only one of the two that can be acted on.
    let own_path: String = own_path_of_the_copy(&second_copy);
    assert!(
        stderr.contains(&own_path),
        "the line does not name the stopped program at {own_path}: {stderr}"
    );
    let other_path: String = own_path_of_the_copy(&first_copy);
    assert!(
        !stderr.contains(&other_path),
        "the line names the shadow that started it as the one to act on: {stderr}"
    );
    // Every entry of that name the PATH the shadow was given holds is named, the two copies included, so the person
    // can tell the one that stopped from the one that started it and from the real tool behind them.
    for entry in [
        first_folder.join(TOOL),
        second_folder.join(TOOL),
        real_folder.join(TOOL),
    ] {
        assert!(
            stderr.contains(&entry.display().to_string()),
            "the line does not name {entry:?}: {stderr}"
        );
    }
    assert!(output.stdout.is_empty(), "the real tool must not have run");
}

/// What:
///     The control the README's section "A candidate whose identity cannot be read" rests on.
///     It builds a copy of the shadow at mode `0100`,
///     second on `PATH`,
///     and the same `PATH` without that copy,
///     and runs both.
/// Why:
///     The README says such a copy is chosen as the real tool,
///     and that the call ends at the stop instead of at a real tool.
///     It says the line names the copy,
///     and that the real `pnpm` put before that entry on `PATH` is what runs.
///     The twin tells the two arms apart,
///     because a run that failed for any reason at all would satisfy the first arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stopped = runWith([firstFolder, copyFolder, realFolder]);
/// assert(stopped.status === 2 && !ranTheStandIn(stopped));
/// assert(stopped.stderr.includes(copyPath) && stopped.stderr.includes(copyFolder + '/pnpm'));
/// const ran = runWith([firstFolder, realFolder]);
/// assert(ran.status === 0 && ran.stdout.startsWith('REAL pnpm'));
/// ```
#[test]
fn an_execute_only_copy_second_on_path_stops_at_the_line_and_its_twin_without_the_copy_runs_the_stand_in()
 {
    let root = scratch();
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
    // The candidate whose identity cannot be read is a copy of the shadow that has no read bit for anyone.
    let copy: PathBuf = copy_folder.join(SHADOW_FILE);
    copy_program(Path::new(SHADOW_EXECUTABLE), &copy);
    fs::set_permissions(&copy, fs::Permissions::from_mode(EXECUTE_ONLY))
        .expect("make the second copy execute-only");
    link_as_tool(&copy_folder);
    write_real_script(&real_folder);

    // The two `PATH` values the arms differ in; each entry is borrowed from the folder it is built in.
    let with_the_copy: [&Path; 3] = [&first_folder, &copy_folder, &real_folder];
    let without_the_copy: [&Path; 2] = [&first_folder, &real_folder];
    // The line names the stopped program by the path the kernel started it from, which is the copy's own file.
    let copy_path: String = own_path_of_the_copy(&copy);
    // The entry a person removes is the program of the tool's name in that folder, which is not the file named above.
    let copy_entry: String = copy_folder.join(TOOL).display().to_string();

    // The route that replaces the shadow with pnpm: the call ends at the stop, and the stand-in behind the copy never runs.
    let stopped: Output = finished(run_bounded(command_for(&link, &with_the_copy)));
    let stderr: String = standard_error_of(&stopped);
    assert_eq!(stopped.status.code(), Some(2), "stderr: {stderr}");
    assert_eq!(stderr.lines().count(), 1, "the stop is one line: {stderr}");
    assert!(
        stderr.contains(&copy_path),
        "the line does not name the copy at {copy_path}: {stderr}"
    );
    assert!(
        stderr.contains(&copy_entry),
        "the line does not name the entry to remove at {copy_entry}: {stderr}"
    );
    assert!(
        stopped.stdout.is_empty(),
        "the real tool must not have run: {}",
        String::from_utf8_lossy(&stopped.stdout)
    );

    // The route that waits for pnpm: a lone version word reaches the copy the same way and stops on the same rule.
    let waited: Output = finished(run_bounded(command_with_arguments(
        &link,
        &with_the_copy,
        &["--version"],
    )));
    let waited_stderr: String = standard_error_of(&waited);
    assert_eq!(waited.status.code(), Some(2), "stderr: {waited_stderr}");
    assert_eq!(
        waited_stderr.lines().count(),
        1,
        "the stop is one line: {waited_stderr}"
    );
    assert!(
        waited_stderr.contains(&copy_path),
        "the line does not name the copy at {copy_path}: {waited_stderr}"
    );
    assert!(
        waited.stdout.is_empty(),
        "the real tool must not have run: {}",
        String::from_utf8_lossy(&waited.stdout)
    );

    // The twin: the same `PATH` without the copy reaches the stand-in and ends with its status.
    let ran: Output = finished(run_bounded(command_for(&link, &without_the_copy)));
    let stdout: String = String::from_utf8_lossy(&ran.stdout).to_string();
    assert!(
        ran.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    assert_eq!(
        stdout.lines().next(),
        Some(expected_first_line().as_str()),
        "stdout: {stdout}"
    );
}

/// What:
///     `fn stop_line_of_a_shadow_in_a_folder_named(name: &OsStr) -> (String, String)` builds one case,
///     runs it,
///     and answers the standard error of the run with the stopped program's own path beside it.
/// Why:
///     The one thing the two odd-name cases differ in is the bytes of the folder's name,
///     and every other part of the fixture is the same:
///     the built shadow,
///     a link named after the tool,
///     a stand-in for the real tool,
///     and a marker meant for the shadow's direct parent,
///     which is this test process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopLineOfAShadowInAFolderNamed(name: Buffer): [string, string] { /* build, run, read stderr */ }
/// ```
fn stop_line_of_a_shadow_in_a_folder_named(name: &OsStr) -> (String, String) {
    let root = scratch();
    let odd_folder: PathBuf = root.path().join(name);
    let copy: PathBuf = odd_folder.join(SHADOW_FILE);
    copy_program(Path::new(SHADOW_EXECUTABLE), &copy);
    let link: PathBuf = link_as_tool(&odd_folder);
    let real_folder: PathBuf = root.path().join("real");
    write_real_script(&real_folder);
    // The marker names this test process as the shadow's starter,
    // and a marker is believed only for the process it names or for that process's direct child.
    let own_pid: u32 = std::process::id();
    let marker: String = format!(
        "spawn {own_pid} {} s 1 hop=1 tool={TOOL}",
        birth_of(own_pid)
    );
    let mut command: Command =
        command_with_arguments(&link, &[&odd_folder, &real_folder], &["run", "task"]);
    command.env(ARRIVAL_VARIABLE, marker);

    let output: Output = finished(run_bounded(command));

    let stderr: String = standard_error_of(&output);
    assert_eq!(output.status.code(), Some(2), "stderr: {stderr}");
    assert!(
        output.stdout.is_empty(),
        "the real tool must not have run: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    return (stderr, own_path_of_the_copy(&copy));
}

#[test]
fn a_newline_or_a_control_character_in_the_stopped_programs_path_does_not_break_the_one_line() {
    // A folder name a person can make and a shell can hold:
    // a newline,
    // a carriage return,
    // a backtick,
    // a double quote,
    // and an escape character,
    // each of which would break the line or change how it reads if it were printed as it is.
    let (stderr, own_path): (String, String) =
        stop_line_of_a_shadow_in_a_folder_named(OsStr::new("odd\nna`me\"\u{1b}cr\r"));

    assert_eq!(
        stderr.lines().count(),
        1,
        "a path with a line break in it must not end the line: {stderr:?}"
    );
    // The path is on the line, escaped rather than raw:
    // the folder's own newline arrives as the two characters `\` and `n`,
    // and no escape character of its own reaches the terminal.
    let escaped_own_path: String = own_path
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\u{1b}', "\\u{1b}");
    assert!(
        stderr.contains(&escaped_own_path),
        "the line does not name the stopped program as {escaped_own_path}: {stderr:?}"
    );
    assert!(
        !stderr.contains('\u{1b}'),
        "an escape character of the path reached the terminal: {stderr:?}"
    );
}

//region The sentence a copy adds when the account that ran it cannot read its own file

/// What:
///     The copy of this crate that stops because a search met it and could not read it.
///     A link to a readable copy comes first on `PATH`,
///     a copy whose own file this account cannot read comes second under the tool's name,
///     and a stand-in for the real tool comes third.
/// Why:
///     This is the state issue 6767 measured for `pnpm-shadow`:
///     the lookup asks whether a candidate leads to a shadow by opening it,
///     an execute-only copy cannot be opened,
///     that is no verdict,
///     so the copy is chosen and stops at the arrival stop,
///     and the real tool behind it never runs.
///     Both routes are here because a stop that answered on one of them would leave the other silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = scratch();
/// copyProgram(SHADOW_EXECUTABLE, join(root, 'first', SHADOW_FILE));
/// const link = linkAsTool(join(root, 'first'));
/// copyProgram(SHADOW_EXECUTABLE, join(root, 'copy', SHADOW_FILE));
/// chmod(join(root, 'copy', SHADOW_FILE), 0o100);
/// linkAsTool(join(root, 'copy'));
/// writeRealScript(join(root, 'real'));
/// ```
#[test]
fn a_copy_that_cannot_read_its_own_file_stops_with_the_sentence_that_says_so_on_both_routes() {
    let root = scratch();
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
    // The candidate whose identity cannot be read is a copy the owner may start and nobody may read.
    let copy: PathBuf = copy_folder.join(SHADOW_FILE);
    copy_program(Path::new(SHADOW_EXECUTABLE), &copy);
    fs::set_permissions(&copy, fs::Permissions::from_mode(OWNER_EXECUTE_ONLY))
        .expect("make the second copy unreadable to its owner");
    link_as_tool(&copy_folder);
    write_real_script(&real_folder);

    let path_folders: [&Path; 3] = [&first_folder, &copy_folder, &real_folder];
    let copy_path: String = own_path_of_the_copy(&copy);

    // The route that replaces the shadow with pnpm.
    let replaced: Output = finished(run_bounded(command_for(&link, &path_folders)));
    // The route that waits for pnpm, reached by a lone version word.
    let waited: Output = finished(run_bounded(command_with_arguments(
        &link,
        &path_folders,
        &["--version"],
    )));

    for (route, output) in [("replacing", &replaced), ("waiting", &waited)] {
        let stderr: String = standard_error_of(output);
        assert_eq!(output.status.code(), Some(2), "{route}: stderr: {stderr}");
        assert_eq!(
            stderr.lines().count(),
            1,
            "{route}: the stop is one line: {stderr}"
        );
        // The copy is the program a person has to act on, and its own path is how they find it.
        assert!(
            stderr.contains(&copy_path),
            "{route}: the line does not name the copy at {copy_path}: {stderr}"
        );
        // The sentence, which did not exist before this round, so this arm was red at the base.
        assert!(
            stderr.contains(FILE_CANNOT_BE_READ),
            "{route}: the line does not say the copy cannot read its own file: {stderr}"
        );
        assert!(
            stderr.contains(ONE_WAY_TO_THE_STOP),
            "{route}: the line does not say that a search meeting such a file is one way to the stop: {stderr}"
        );
        // The repairs, including the one that is on the file itself.
        assert!(
            stderr.contains(&format!("`chmod u+r {}`", path_text(Path::new(&copy_path)))),
            "{route}: the line does not give the repair on the file: {stderr}"
        );
        // What the copy does not know: that a search chose it.
        assert!(
            !stderr.contains("chose"),
            "{route}: the line says a search chose the copy: {stderr}"
        );
        assert!(
            output.stdout.is_empty(),
            "{route}: the real tool must not have run: {}",
            String::from_utf8_lossy(&output.stdout)
        );
    }
}

/// What:
///     The twin of the arm above,
///     and the control that says the stop is caused by the copy being unreadable rather
///     than by the fixture:
///     the same `PATH`,
///     with the same copy at mode 0755.
/// Why:
///     A run that stopped for any other reason would satisfy the arm above;
///     with the copy readable the lookup sees what the file is,
///     skips it,
///     and the stand-in for the real tool runs and ends with its own status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmod(join(root, 'copy', SHADOW_FILE), 0o755);
/// const ran = run(commandFor(link, [first, copy, real]));
/// assert(ran.status === 0 && ran.stdout.startsWith('REAL pnpm'));
/// ```
#[test]
fn the_same_path_with_the_copy_readable_runs_the_stand_in_instead() {
    let root = scratch();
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
    // The one difference from the arm above: this copy can be read, so the lookup sees that it is a shadow.
    fs::set_permissions(&copy, fs::Permissions::from_mode(0o755))
        .expect("make the second copy readable");
    link_as_tool(&copy_folder);
    write_real_script(&real_folder);

    let ran: Output = finished(run_bounded(command_for(
        &link,
        &[&first_folder, &copy_folder, &real_folder],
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
        !stderr.contains(FILE_CANNOT_BE_READ),
        "a run that reached the real tool printed the stop's sentence: {stderr}"
    );
}

/// What:
///     `fn wrapper_route_output(copy_mode: u32) -> (Output, String)` builds the wrapper state of issue 6766 and runs
///     it once:
///     a link to a readable copy first on `PATH`,
///     a script named after the tool that narrows `PATH` to a folder holding the copy and execs the tool by name,
///     and a stand-in for the real tool behind them.
/// Why:
///     The two arms below differ only in the mode of the copy the wrapper reaches,
///     so the fixture is written once,
///     and the sentence can be held to what the copy knows in both states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wrapperRouteOutput(copyMode: number): [Output, string] { /* build, chmod, run, return */ }
/// ```
fn wrapper_route_output(copy_mode: u32) -> (Output, String) {
    let root = scratch();
    let (first_folder, copy_folder, wrapper_folder, real_folder) = (
        root.path().join("first"),
        root.path().join("copy"),
        root.path().join("wrapper"),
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
    // The wrapper is what a person's own `pnpm` may be: it narrows `PATH` and execs `pnpm` by name,
    // so the copy is started by a name and no lookup of this shadow's chose it.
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
    write_real_script(&real_folder);

    let output: Output = finished(run_bounded(command_for(
        &link,
        &[&first_folder, &wrapper_folder, &real_folder],
    )));
    let copy_path: String = own_path_of_the_copy(&copy);
    return (output, copy_path);
}

/// What:
///     A copy this account can read,
///     reached through the wrapper,
///     stops with the line and without the sentence.
/// Why:
///     This is the arm that catches a sentence claiming too much:
///     the wrapper state reaches the stop with no search having chosen anything,
///     so a copy that can read itself must print exactly the line it printed before this round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [output, copyPath] = wrapperRouteOutput(0o755);
/// assert(output.status === 2 && !output.stderr.includes(FILE_CANNOT_BE_READ));
/// ```
#[test]
fn a_readable_copy_reached_through_a_wrapper_stops_without_the_sentence() {
    let (output, copy_path): (Output, String) = wrapper_route_output(0o755);

    let stderr: String = standard_error_of(&output);
    assert_eq!(output.status.code(), Some(2), "stderr: {stderr}");
    assert_eq!(stderr.lines().count(), 1, "the stop is one line: {stderr}");
    assert!(
        stderr.contains(&copy_path),
        "the line does not name the stopped program at {copy_path}: {stderr}"
    );
    assert!(
        !stderr.contains(FILE_CANNOT_BE_READ),
        "a copy whose file can be read gained the sentence: {stderr}"
    );
    assert!(output.stdout.is_empty(), "the real tool must not have run");
}

/// What:
///     A copy this account cannot read,
///     reached through the same wrapper,
///     stops with the line and with the sentence,
///     and the line still does not say that a search chose the copy.
/// Why:
///     The wrapper state has no lookup between the person and the copy,
///     so the sentence is the one thing that can be wrong here:
///     it may say that the file cannot be read,
///     and it may not say that a search chose it,
///     which this arm holds by the absence of every such word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [output, copyPath] = wrapperRouteOutput(0o100);
/// assert(output.status === 2 && output.stderr.includes(FILE_CANNOT_BE_READ));
/// assert(!output.stderr.includes('chose'));
/// ```
#[test]
fn an_unreadable_copy_reached_through_a_wrapper_stops_with_the_sentence_and_no_search_claimed() {
    let (output, copy_path): (Output, String) = wrapper_route_output(OWNER_EXECUTE_ONLY);

    let stderr: String = standard_error_of(&output);
    assert_eq!(output.status.code(), Some(2), "stderr: {stderr}");
    assert_eq!(stderr.lines().count(), 1, "the stop is one line: {stderr}");
    assert!(
        stderr.contains(&copy_path),
        "the line does not name the stopped program at {copy_path}: {stderr}"
    );
    assert!(
        stderr.contains(FILE_CANNOT_BE_READ),
        "the line does not say the copy cannot read its own file: {stderr}"
    );
    assert!(
        stderr.contains(ONE_WAY_TO_THE_STOP),
        "the line does not hedge how the stop was reached: {stderr}"
    );
    // No search stood between the wrapper and this copy, so no word on the line may say one chose it.
    for claim in ["chose", "chosen", "picked", "took it for"] {
        assert!(
            !stderr.contains(claim),
            "the line says a search chose the copy: {stderr}"
        );
    }
    assert!(output.stdout.is_empty(), "the real tool must not have run");
}

//endregion
