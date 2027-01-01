//! What:
//! the generator's tests for files Slint's own compiler refuses and files it accepts.
//! Why:
//! a `.slint` file that Slint's build refuses must stop the generator with Slint's own message,
//! file and line,
//! and write no output,
//! while a file that compiles with warnings still writes Kotlin.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('refusing what Slint refuses', () => { ... });
//! ```

/// Import the placeholder that makes this test binary start with an empty home.
/// What:
/// `monochromatic_empty_home` has no names to call:
/// importing it runs its start-up code,
/// which points HOME and the XDG folders at a disposable folder before main.
/// Why:
/// every test binary here starts the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import '@monochromatic-dev/empty-home';
/// ```
use monochromatic_empty_home as _;

/// Import a disposable folder under cargo's build test directory.
/// What:
/// `tempfile::TempDir` owns a directory that is deleted when the value is dropped,
/// and `tempdir_in` creates it inside the test target's own temporary folder.
/// Why:
/// rule `ATH` keeps test scratch out of the system temporary folder,
/// and a test needs one folder for its output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync } from 'node:fs';
/// ```
use tempfile::TempDir;

/// Import the path type fixtures and output folders are built from.
/// What:
/// `std::path::PathBuf` is an owned file path,
/// a growable string for a path built from parts.
/// Why:
/// each fixture path joins the crate's `tests/fixtures` folder with a file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the command runner that starts the real generator program.
/// What:
/// `std::process::Command` starts another program with chosen arguments and captures what it prints.
/// Why:
/// a person runs the generator program,
/// so the test checks the program's status,
/// message and output folder rather than a library call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
/// `fn fixtures_folder() -> PathBuf` returns the folder holding the small `.slint` files for these tests.
/// Why:
/// every test reads the fixture by its own file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixturesFolder(): string { return path.join(__dirname, 'fixtures'); }
/// ```
fn fixtures_folder() -> PathBuf {
    // The crate's own folder plus its `tests/fixtures` subfolder.
    return PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures");
}

/// What:
/// `fn fixture_folder() -> TempDir` creates one disposable folder under cargo's build test directory.
/// Why:
/// each test needs an output folder that must stay absent on refusal and receive files on success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixtureFolder(): TempDir { return mkdtempSync(join(targetTmpDir, 'fixture-')); }
/// ```
fn fixture_folder() -> TempDir {
    // Create the folder under cargo's own target temporary directory.
    return tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("a disposable folder");
}

/// What:
/// `fn run_generator(fixture, output) -> std::process::Output` runs the real generator on one fixture.
/// Why:
/// all refusal and successful-generation tests meet the command line program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runGenerator(fixture: string, output: string) {
///   return spawnSync(generatorBinary, ['--slint-file', fixture, '--component', '*', '--kotlin-package', 'test.screens', '--output-folder', output], { encoding: 'utf8' });
/// }
/// ```
fn run_generator(
    fixture: &Path,
    output: &Path,
) -> std::process::Output {
    // Start the generator binary cargo built for this integration test.
    return Command::new(env!("CARGO_BIN_EXE_compose-from-slint"))
        .args([
            "--slint-file",
            fixture.to_str().expect("a UTF-8 fixture path"),
            "--component",
            "*",
            "--kotlin-package",
            "test.screens",
            "--output-folder",
            output.to_str().expect("a UTF-8 output path"),
        ])
        .output()
        .expect("running the generator");
}

/// What:
/// `fn assert_refused_with_message_at(fixture_name, expected)` runs the generator on one fixture and checks its refusal.
/// Why:
/// a refused file must end nonzero,
/// print Slint's own message with the fixture's file and line,
/// and create no output folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertRefusedWithMessageAt(fixtureName: string, expected: string) {
///   const folder = fixtureFolder();
///   const output = path.join(folder.path, 'out');
///   const result = runGenerator(path.join(fixturesFolder(), fixtureName), output);
///   assert(!result.status);
///   assert(result.stderr.includes(expected));
///   assert(!existsSync(output));
/// }
/// ```
fn assert_refused_with_message_at(
    fixture_name: &str,
    expected: &str,
) {
    // Disposable folder holding the output folder that must stay absent.
    let folder = fixture_folder();
    // Output folder the generator would write Kotlin into on success.
    let output = folder.path().join("out");
    // Run the real generator on the fixture.
    let result = run_generator(&fixtures_folder().join(fixture_name), &output);
    // A file Slint refuses must fail the generator.
    assert!(
        !result.status.success(),
        "fixture {fixture_name} was accepted; stdout: {}",
        String::from_utf8_lossy(&result.stdout)
    );
    // The refusal is on standard error, where the command line prints it.
    let refusal = String::from_utf8(result.stderr).expect("UTF-8 refusal");
    // Slint's own wording and file-and-line place must reach the person unchanged.
    assert!(refusal.contains(expected), "refusal: {refusal}");
    // Nothing may be written when the generation is refused.
    assert!(
        !output.exists(),
        "a refused generation wrote an output folder"
    );
}

/// What:
/// `fn assert_written(fixture_name, written_name)` runs the generator on a file it accepts and checks its output.
/// Why:
/// an accepted file,
/// including one Slint warns about,
/// must still write Kotlin and end successfully.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertWritten(fixtureName: string, writtenName: string) {
///   const folder = fixtureFolder();
///   const output = path.join(folder.path, 'out');
///   const result = runGenerator(path.join(fixturesFolder(), fixtureName), output);
///   assert(result.status === 0);
///   assert(existsSync(path.join(output, writtenName)));
/// }
/// ```
fn assert_written(
    fixture_name: &str,
    written_name: &str,
) {
    // Disposable folder holding the output folder and generated files.
    let folder = fixture_folder();
    // Output folder the accepted generation writes into.
    let output = folder.path().join("out");
    // Run the real generator on the fixture.
    let result = run_generator(&fixtures_folder().join(fixture_name), &output);
    // An accepted file must succeed.
    assert!(
        result.status.success(),
        "fixture {fixture_name} was refused; stderr: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    // The window's Kotlin file must exist in the output folder.
    let written = output.join(written_name);
    assert!(
        written.is_file(),
        "missing output file: {}",
        written.display()
    );
}

/// What:
/// `a_role_chosen_at_run_time_is_refused_with_slints_message` checks the accessible-role error.
/// Why:
/// a screen-reader role that depends on a property is not the constant expression Slint requires.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a role chosen at run time is refused', () => { ... });
/// ```
#[test]
fn a_role_chosen_at_run_time_is_refused_with_slints_message() {
    // Slint's own accessible-role error is printed with the binding's line.
    assert_refused_with_message_at(
        "role_choice.slint",
        "role_choice.slint:11:26: The `accessible-role` property must be a constant expression",
    );
}

/// What:
/// `a_parent_sized_child_in_a_content_width_card_is_refused_as_a_loop` checks the width loop error.
/// Why:
/// a layout child whose width follows its parent while the parent's width follows its contents loops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a parent-sized child in a content-width card is refused as a loop', () => { ... });
/// ```
#[test]
fn a_parent_sized_child_in_a_content_width_card_is_refused_as_a_loop() {
    // Slint names the looping property and its binding loop message.
    assert_refused_with_message_at(
        "parent_width_card.slint",
        "parent_width_card.slint:3:12: The binding for the property 'fixed-width' is part of a binding loop",
    );
}

/// What:
/// `a_row_reading_its_window_place_for_its_height_is_refused_as_a_loop` checks the place loop error.
/// Why:
/// a row whose padding and height read its own window place feeds its own layout position back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a row reading its window place for its height is refused as a loop', () => { ... });
/// ```
#[test]
fn a_row_reading_its_window_place_for_its_height_is_refused_as_a_loop() {
    // Slint names the looping property and its binding loop message.
    assert_refused_with_message_at(
        "absolute_place_row.slint",
        "absolute_place_row.slint:10:39: The binding for the property 'layout-row-top' is part of a binding loop",
    );
}

/// What:
/// `a_file_both_accept_generates_kotlin` checks that a valid fixture still writes its screen.
/// Why:
/// the check must not refuse a file both compilers accept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a file both accept generates Kotlin', () => { ... });
/// ```
#[test]
fn a_file_both_accept_generates_kotlin() {
    // A plain window accepted by Slint and the generator writes its window file.
    assert_written("accepted.slint", "AcceptedWindow.kt");
}

/// What:
/// `a_warning_does_not_stop_generation` checks that Slint's warnings do not refuse a file.
/// Why:
/// only errors stop Slint's build,
/// so a warning about a root visible binding must still write Kotlin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a warning does not stop generation', () => { ... });
/// ```
#[test]
fn a_warning_does_not_stop_generation() {
    // A window whose root visible binding warns in Slint still generates its window file.
    assert_written("warning_accepted.slint", "WarningAcceptedWindow.kt");
}
