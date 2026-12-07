//! The unit tests of the print of a refused start:
//! the sentence the start's check answers,
//! and the system's own answer,
//! each with the line that says what the exit status means.
//! Why a unit test reaches the check's refusal:
//! the `PATH` lookup passes over a candidate that is,
//! or leads to,
//! a shadow,
//! so only a swap between that lookup and the check reaches that arm,
//! and a fixture cannot hold that instant open
//! (`package/pnpm-shadow/cli/doc/the-three-parts-of-a-refused-start-name-the-repair-and-the-status.md`,
//! "a program that is,
//! or leads to,
//! a shadow:
//! no fixture reaches it").
//! So the sentence is read from the check itself,
//! on a program each shape is made of,
//! and the print is read from the one function that builds it.
//!
//! The shape the system refused is held here too,
//! because the two shapes print one part in common,
//! and a control of one alone would not show that the other has it.

/// Imports the file-system module,
/// which makes the programs these controls refuse:
/// a copy of this test program,
/// which carries the shadow's identity,
/// and a launcher recording one that never reaches a program.
/// Why:
/// A refusal shape is a property of a file,
/// so every shape is written here rather than described.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// Imports the answer the kernel gives for a file it will not start,
/// built from the number itself,
/// and the answer for a failure this crate has no sentence of its own for.
/// Why:
/// The system's words are the part of the print the system wrote,
/// so the control reads them from the error the kernel answers with,
/// not from a sentence copied into this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `new Error(...)` with an `errno`, built by the runtime.
/// ```
use std::io::{
    Error,
    ErrorKind,
};

/// Imports the trait that adds `from_mode` to a set of permissions.
/// Why:
/// A program is only started when a user may run it,
/// and the check of a shadow runs before any start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // chmodSync(program, 0o755).
/// ```
use std::os::unix::fs::PermissionsExt;

/// Imports the owned path type.
/// Why:
/// Each shape is a path the check is given,
/// and the fixtures that hold one outlive the call,
/// so the path is owned rather than lent (`&Path` is the sibling that only lends one).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings.
/// ```
use std::path::PathBuf;

/// Imports the print under test,
/// and the two shapes it takes.
/// Why:
/// The four sites and this control read one function,
/// so a part that one site printed and another did not is what this file holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RefusedStart } from './refused_start';
/// ```
use crate::refused_start::RefusedStart;

/// Imports the exit code the print explains.
/// Why:
/// The expected line is built from the same number the shadow returns,
/// so a control that read a different number from the print would fail here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EXEC_FAILED_EXIT_CODE } from './constants';
/// ```
use crate::constants::EXEC_FAILED_EXIT_CODE;

/// What:
/// `use crate::test_scratch::probe_test_in_a_child::{is_the_child, the_same_test_in_a_child};` imports the re-run that
/// reads what this process wrote to its own standard error,
/// and the mark that tells the child half from the outer one.
/// Why:
/// The two calls the four sites make write with `eprintln!`,
/// which no test can read back from inside the process that wrote it,
/// so their text is read the way a person meets it:
/// from a child started again for this one test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isTheChild, theSameTestInAChild } from 'test-scratch/probe-test-in-a-child';
/// ```
use crate::test_scratch::probe_test_in_a_child::{
    is_the_child,
    the_same_test_in_a_child,
};
/// Imports the scratch directories of the unit tests.
/// Why:
/// Each shape is a file,
/// and a file of a control belongs in the build directory and nowhere else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `fs.mkdtempSync(path.join(targetDir, 'scratch-'))`.
/// ```
use crate::test_scratch::scratch;
/// Imports a span of time.
/// Why:
/// The child is a program of this suite,
/// and one that never ended would hold the whole run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::Duration;

/// What:
/// `const EXEC_FORMAT_ERROR: i32 = 8;` is the number the kernel answers a file it will not start with
/// (`i32` is the 32-bit signed integer the other error numbers are written in;
/// the siblings `u32` and `i64` hold eight too,
/// and `raw_os_error` answers `i32`).
/// Why:
/// The refusal this control holds is the kernel's `ENOEXEC`,
/// and `std::io::ErrorKind` has no variant of its own for it,
/// so a real error is built from the number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXEC_FORMAT_ERROR = 8;
/// ```
const EXEC_FORMAT_ERROR: i32 = 8;

/// What:
/// `const NO_SUCH_FILE: i32 = 2;` is the number the kernel answers for a path nothing stands at
/// (`i32` and its siblings as above).
/// Why:
/// The most common refused start is a program the lookup found and the kernel could not find again,
/// and this control holds the print for that answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_SUCH_FILE = 2;
/// ```
const NO_SUCH_FILE: i32 = 2;

/// What:
/// `const PERMISSION_DENIED: i32 = 13;` is the number the kernel answers when this account may not start the file
/// (`i32` and its siblings as above).
/// Why:
/// A mode,
/// a folder on the way and a `noexec` mount all answer it,
/// and the print must explain the status for that answer as it does for every other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PERMISSION_DENIED = 13;
/// ```
const PERMISSION_DENIED: i32 = 13;

/// What:
/// `const EXECUTABLE_FILE_BUSY: i32 = 26;` is the number the kernel answers for a file another process holds open for
/// writing
/// (`i32` and its siblings as above).
/// Why:
/// An install or an upgrade writing the real cargo answers it,
/// and it is the one answer the print's material speaks of as a wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTABLE_FILE_BUSY = 26;
/// ```
const EXECUTABLE_FILE_BUSY: i32 = 26;

/// What:
/// `const THE_LINES_OF_A_REFUSED_START: usize = 2;` is how many lines one refused start prints:
/// the cause,
/// and what the exit status means
/// (`usize` is the unsigned integer wide enough to hold a count on this platform;
/// the siblings `u32` and `u16` hold two too,
/// and `usize` is what a list's length answers).
/// Why:
/// The control of the two calls counts the lines of two refused starts,
/// and that count is read from this one rather than written twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LINES_OF_A_REFUSED_START = 2;
/// ```
const THE_LINES_OF_A_REFUSED_START: usize = 2;

/// What:
/// `fn the_status_part_the_crate_prints() -> String` is the second line of the print,
/// spelt out here rather than read from the module.
/// Why:
/// A control that read the same function that built the line would hold nothing:
/// the words of the line are the claim a person reads,
/// so they stand here,
/// with the number read from the crate's own constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theStatusPartTheCratePrints = (): string =>
///   `cargo-shadow: exit status: cargo-shadow exits with ${EXEC_FAILED_EXIT_CODE}, the shell convention for a program that was found but could not be started; the command you ran therefore reports ${EXEC_FAILED_EXIT_CODE}, not an exit status of cargo's own, and nothing of cargo ran`;
/// ```
fn the_status_part_the_crate_prints() -> String {
    // What:     `format!` builds the sentence the crate prints, from the exit code's own value and the tool's name.
    // Why:      Every one of the four sites ends with that number,
    //           so a control that read a different number here would fail on the print under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cargo-shadow: exit status: ... ${EXEC_FAILED_EXIT_CODE} ...`;
    // ```
    return format!(
        "cargo-shadow: exit status: cargo-shadow exits with {EXEC_FAILED_EXIT_CODE}, the shell convention for a program that was found but could not be started; the command you ran therefore reports {EXEC_FAILED_EXIT_CODE}, not an exit status of cargo's own, and nothing of cargo ran"
    );
}

/// What:
/// `fn a_copy_of_this_test_program() -> (tempfile::TempDir, PathBuf)` is a file that carries a shadow's identity and is not
/// the running image,
/// with the folder that holds it.
/// Why:
/// The check refuses a file it recognizes as a shadow,
/// and this test program links the crate,
/// so it carries that identity in its own file:
/// the copy is the shadow-shaped fixture,
/// and copying it is what keeps the check from answering that the path names the running image itself.
/// The folder comes back with the path because a scratch directory deletes itself when it goes:
/// a path whose folder is already gone is the shape of a program that cannot be opened,
/// not of a shadow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aCopyOfThisTestProgram(): [folder: string, program: string] { const folder = scratch(); const path = join(folder, 'cargo'); fs.copyFileSync(process.execPath, path); fs.chmodSync(path, 0o755); return [folder, path]; }
/// ```
fn a_copy_of_this_test_program() -> (tempfile::TempDir, PathBuf) {
    // What:     `scratch()` is a directory of this test's own inside the build directory.
    // Why:      The copy is a whole program, and it must not be left in a folder another test uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch();
    // ```
    let folder: tempfile::TempDir = scratch();
    // What:     `folder.path().join("cargo")` is the path the copy takes: the name a program is looked up under, in a
    //           folder of this control's own.
    // Why:      The check and the print both name this path, so it has to be the name a person would have typed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program: string = path.join(folder.path, 'cargo');
    // ```
    let program: PathBuf = folder.path().join("cargo");
    // What:     `std::env::current_exe()` is the path of the running test program, and `fs::copy` writes its bytes to
    //           the path above; the copy carries the identity section the crate places in every program that links it.
    // Why:      A copy is a different file with the same bytes, which is exactly the state the check refuses as a
    //           shadow, and the file this test runs is not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.copyFileSync(process.execPath, program);
    // ```
    let image: PathBuf = std::env::current_exe().expect("this test program's own path");
    fs::copy(&image, &program).expect("copy this test program");
    // What:     `fs::set_permissions(.., Permissions::from_mode(0o755))` gives the copy the execute bits a program
    //           needs.
    // Why:      The check runs before any start, and a file no user may run is a different shape of refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.chmodSync(program, 0o755);
    // ```
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755))
        .expect("make the copy executable");
    // What:     `program` and the folder that holds it are this call's answer.
    // Why:      The caller hands the path to the check, which is where the sentence under test comes from, and holds
    //           the folder so the file is still there when it does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [folder, program];
    // ```
    return (folder, program);
}

/// `aRefusedStartOfAShadowPrintsTheCauseAndTheExitStatus` reads the two lines printed for a program the check refused
/// as a shadow.
/// Why:
/// This is the shape no fixture reaches,
/// because the lookup passes such a candidate over,
/// and it is the shape a person meets after a swap only:
/// the line has to say what the status means there as well as at a start the kernel refused.
#[test]
fn a_refused_start_of_a_shadow_prints_the_cause_and_the_exit_status() {
    let (_folder, program): (tempfile::TempDir, PathBuf) = a_copy_of_this_test_program();
    // What:     `crate::real_binary::vet(&program, OsStr::new("cargo"))` is the check the shadow makes right before
    //           it starts a chosen program; `.err().expect(..)` keeps its refusal, which is the sentence under test.
    // Why:      The print's first line for this shape is that sentence,
    //           so the control reads it from the check rather than copying its words here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sentence: string = vet(program, 'cargo').error.message;
    // ```
    let sentence: String = crate::real_binary::vet(&program, std::ffi::OsStr::new("cargo"))
        .err()
        .expect("a program that is a shadow is refused");
    // What:     `printed` is the text every site prints for this shape.
    // Why:      One function builds it for the four sites and this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const printed: string = RefusedStart.printed({ kind: 'the check refused', sentence });
    // ```
    let printed: String = RefusedStart::RefusedByTheCheck {
        sentence: &sentence,
    }
    .printed();

    // What:     `printed.lines()` walks the text line by line, so the control reads the cause and the status part
    //           apart.
    // Why:      The two are separate lines, and a print that joined them would read as one sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: string[] = printed.split('\n');
    // ```
    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(
        lines.len(),
        2,
        "a refused start prints two lines: {printed}"
    );
    assert_eq!(
        lines[0],
        format!("cargo-shadow: {sentence}"),
        "the first line is the check's own sentence: {printed}"
    );
    assert!(
        sentence.contains("a shadow, so it was not started"),
        "this control needs the shadow shape of the refusal: {sentence}"
    );
    assert_eq!(
        lines[1],
        the_status_part_the_crate_prints(),
        "the second line says what the exit status means: {printed}"
    );
}

/// `aRefusedStartOfAProgramThatNamesThisProgramPrintsTheCauseAndTheExitStatus` reads the two lines printed for the
/// running image itself.
/// Why:
/// The check refuses the running image before it refuses a shadow,
/// so this is the shape an install that swapped a hard link of the shadow into the chosen path meets,
/// and its print must explain the status too.
#[test]
fn a_refused_start_of_a_program_that_names_this_program_prints_the_cause_and_the_exit_status() {
    // What:     `std::env::current_exe()` is this test program, which the check recognizes as the running image.
    // Why:      That recognition is the second shape of the check's refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program: string = process.execPath;
    // ```
    let program: PathBuf = std::env::current_exe().expect("this test program's own path");
    let sentence: String = crate::real_binary::vet(&program, std::ffi::OsStr::new("cargo"))
        .err()
        .expect("the running image is refused");
    let printed: String = RefusedStart::RefusedByTheCheck {
        sentence: &sentence,
    }
    .printed();

    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(
        lines.len(),
        2,
        "a refused start prints two lines: {printed}"
    );
    assert!(
        sentence.contains(
            "names this program itself at the moment of the start, so it was not started"
        ),
        "this control needs the running-image shape of the refusal: {sentence}"
    );
    assert_eq!(
        lines[0],
        format!("cargo-shadow: {sentence}"),
        "the first line is the check's own sentence: {printed}"
    );
    assert_eq!(
        lines[1],
        the_status_part_the_crate_prints(),
        "the second line says what the exit status means: {printed}"
    );
}

/// `aRefusedStartOfAProgramThatCannotBeOpenedPrintsTheCauseAndTheExitStatus` reads the two lines printed for a path
/// nothing stands at.
/// Why:
/// This is the third shape of the check's refusal:
/// the file the lookup found a moment earlier is gone,
/// and the print has to keep the system's own words for it.
#[test]
fn a_refused_start_of_a_program_that_cannot_be_opened_prints_the_cause_and_the_exit_status() {
    let folder: tempfile::TempDir = scratch();
    // What:     A path in this control's own folder that nothing was written at.
    // Why:      The open is what fails, so the file has to be absent and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program: string = path.join(folder.path, 'no-such-cargo');
    // ```
    let program: PathBuf = folder.path().join("no-such-cargo");
    let sentence: String = crate::real_binary::vet(&program, std::ffi::OsStr::new("cargo"))
        .err()
        .expect("a path nothing stands at is refused");
    let printed: String = RefusedStart::RefusedByTheCheck {
        sentence: &sentence,
    }
    .printed();

    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(
        lines.len(),
        2,
        "a refused start prints two lines: {printed}"
    );
    assert!(
        sentence.contains("No such file or directory (os error 2)"),
        "this control needs the shape of a file that cannot be opened: {sentence}"
    );
    assert_eq!(
        lines[0],
        format!("cargo-shadow: {sentence}"),
        "the first line is the check's own sentence: {printed}"
    );
    assert_eq!(
        lines[1],
        the_status_part_the_crate_prints(),
        "the second line says what the exit status means: {printed}"
    );
}

/// `everyAnswerOfTheSystemPrintsTheProgramAndTheExitStatus` reads the two lines printed for each answer the kernel gives
/// a start it refused.
/// Why:
/// The system names no program,
/// so the first line has to carry the path the lookup chose,
/// and every one of these answers ends the shadow with the same status,
/// which the second line explains.
#[test]
fn every_answer_of_the_system_prints_the_program_and_the_exit_status() {
    // What:     `scratch()` is this control's own folder, and the path below stands for the program the lookup chose.
    // Why:      The print names that path, and no folder is created for it: the errors are built from their numbers
    //           and nothing is started.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch(); const program = path.join(folder.path, 'cargo');
    // ```
    let folder: tempfile::TempDir = scratch();
    let program: PathBuf = folder.path().join("cargo");
    // What:     The kernel's answers this control reads are held as numbers, in the order a start meets them.
    // Why:      A loop over them keeps one control's worth of words for every answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answers: number[] = [NO_SUCH_FILE, PERMISSION_DENIED, EXECUTABLE_FILE_BUSY, EXEC_FORMAT_ERROR];
    // ```
    let answers: [i32; 4] = [
        NO_SUCH_FILE,
        PERMISSION_DENIED,
        EXECUTABLE_FILE_BUSY,
        EXEC_FORMAT_ERROR,
    ];
    for number in answers {
        // What:     `Error::from_raw_os_error(number)` builds the answer the kernel itself gives, text and all, so the
        //           control reads the system's words instead of copying them.
        // Why:      A sentence typed into this file would pass whatever the system really says.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const error = new Error(util.getSystemErrorMessage(number)); error.errno = number;
        // ```
        let error: Error = Error::from_raw_os_error(number);
        let printed: String = RefusedStart::RefusedByTheSystem {
            program: &program,
            error: &error,
        }
        .printed();

        let lines: Vec<&str> = printed.lines().collect();
        assert_eq!(
            lines.len(),
            2,
            "a refused start prints two lines: {printed}"
        );
        assert_eq!(
            lines[0],
            format!(
                "cargo-shadow: could not start {}: {error}",
                program.display()
            ),
            "the first line names the program the lookup chose and the system's own words: {printed}"
        );
        assert_eq!(
            lines[1],
            the_status_part_the_crate_prints(),
            "the second line says what the exit status means: {printed}"
        );
    }
}

/// `theSiteCallPrintsTheTextAndAnswersTheStatusItExplains` reads the two calls the four sites make.
/// Why:
/// A site prints the text and returns the number as one decision,
/// so a control that read the text alone would pass on a site that ended with another number,
/// and a script would then act on a status nothing explained.
#[test]
fn the_site_call_prints_the_text_and_answers_the_status_it_explains() {
    let sentence: String = String::from("a sentence the check answered");
    // What:     `refused_by_the_check` prints the whole text for a start the check refused and answers its status.
    // Why:      Two of the four sites call it, and both return what it answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(refusedByTheCheck(sentence), EXEC_FAILED_EXIT_CODE);
    // ```
    assert_eq!(
        crate::refused_start::refused_by_the_check(&sentence),
        EXEC_FAILED_EXIT_CODE,
        "the check's arm answers the status its last line explains"
    );
    let folder: tempfile::TempDir = scratch();
    let program: PathBuf = folder.path().join("cargo");
    let error: Error = Error::from_raw_os_error(NO_SUCH_FILE);
    // What:     `refused_by_the_system` prints the whole text for a start the kernel refused and answers its status.
    // Why:      The other two sites call it, and the same number has to come back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(refusedByTheSystem(program, error), EXEC_FAILED_EXIT_CODE);
    // ```
    assert_eq!(
        crate::refused_start::refused_by_the_system(&program, &error),
        EXEC_FAILED_EXIT_CODE,
        "the system's arm answers the status its last line explains"
    );
}

/// `theTwoCallsPrintTheTextOnStandardError` reads what the two calls the four sites make wrote to standard
/// error,
/// in a child process,
/// because that is where a person meets it.
/// Why:
/// A control that read only the values the calls answered would pass on a crate whose print said nothing,
/// and the print is the whole point of this module.
#[test]
fn the_two_calls_print_the_text_a_person_reads_on_standard_error() {
    if is_the_child() {
        // What: the child's half is the work itself: two refused starts printed by the two calls the sites make.
        // Why: the outer half started this test again for exactly this name, so what it printed is what a site
        // prints.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // refusedByTheCheck('a sentence the check answered'); refusedByTheSystem('cargo', new Error('ENOENT'));
        // ```
        let sentence: String = String::from("a sentence the check answered");
        crate::refused_start::refused_by_the_check(&sentence);
        let folder: tempfile::TempDir = scratch();
        let program: PathBuf = folder.path().join("cargo");
        let error: Error = Error::from_raw_os_error(NO_SUCH_FILE);
        crate::refused_start::refused_by_the_system(&program, &error);
        return;
    }
    // What: `the_same_test_in_a_child` is the child's whole standard error, and it fails this call when the child
    // did not run or did not pass, which keeps a control from passing on nothing.
    // Why: a line written to the process's own standard error is no value the writer can read back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const heard: string = theSameTestInAChild(180_000, []);
    // ```
    let heard: String = the_same_test_in_a_child(Duration::from_secs(180), &[]);
    // What: `lines` keeps the lines of the print alone, so the runner's own output cannot be read as a refused
    // start's.
    // Why: every line of the print begins with this program's name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: string[] = heard.split('\n').filter((line) => line.startsWith('cargo-shadow: '));
    // ```
    let lines: Vec<&str> = heard
        .lines()
        .filter(|line| {
            return line.starts_with("cargo-shadow: ");
        })
        .collect();
    assert_eq!(
        lines.len(),
        THE_LINES_OF_A_REFUSED_START * 2,
        "two refused starts print four lines: {heard}"
    );
    assert_eq!(
        lines[0], "cargo-shadow: a sentence the check answered",
        "the check's cause is printed, and nothing else is added to a sentence that names its own program: {heard}"
    );
    assert_eq!(
        lines[1],
        the_status_part_the_crate_prints(),
        "the check's arm prints the status part: {heard}"
    );
    assert!(
        lines[2].starts_with("cargo-shadow: could not start ")
            && lines[2].ends_with("No such file or directory (os error 2)"),
        "the system's cause names the program and keeps the kernel's words: {heard}"
    );
    assert_eq!(
        lines[3],
        the_status_part_the_crate_prints(),
        "the system's arm prints the status part: {heard}"
    );
}

/// `anAnswerNoArmOfThisCrateNamesStillPrintsTheExitStatus` reads the two lines printed for a fault this crate has no
/// sentence of its own for.
/// Why:
/// The status part belongs to the start and not to the fault,
/// so a fault nobody wrote words for gets the same explanation,
/// which is what a script that keys on the status reads.
#[test]
fn an_answer_no_arm_of_this_crate_names_still_prints_the_exit_status() {
    let folder: tempfile::TempDir = scratch();
    let program: PathBuf = folder.path().join("cargo");
    // What:     `Error::from(ErrorKind::Other)` is a failure with no number behind it, which no arm of this crate
    //           names.
    // Why:      The status part must not depend on the arm a fault takes, and this is the fault with no arm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error = new Error('a fault no arm names');
    // ```
    let error: Error = Error::from(ErrorKind::Other);
    let printed: String = RefusedStart::RefusedByTheSystem {
        program: &program,
        error: &error,
    }
    .printed();

    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(
        lines.len(),
        2,
        "a refused start prints two lines: {printed}"
    );
    assert_eq!(
        lines[1],
        the_status_part_the_crate_prints(),
        "the second line says what the exit status means, whatever the fault: {printed}"
    );
}
