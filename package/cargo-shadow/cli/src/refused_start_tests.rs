//! The unit tests of the print of a refused start:
//! the sentence the start's check answers,
//! and the system's own answer,
//! each with the line that says what to do about it
//! and the line that says what the exit status means.
//! The states a fixture cannot hold open are read here,
//! one arm each,
//! because the arm's own words are what a person acts on.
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

/// Imports the borrowed and owned path types.
/// Why:
/// Each shape is a path the check is given,
/// and the fixtures that hold one outlive the call,
/// so the path is owned rather than lent (`&Path` is the sibling that only lends one).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Imports the borrowed operating-system text type,
/// which carries the name the check is given for the program it opens
/// (its sibling `String` only holds valid UTF-8).
/// Why:
/// The check takes the name the tool is started under,
/// and the fixture is opened under the tool's own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string the runtime keeps as bytes rather than as text.
/// ```
use std::ffi::OsStr;

/// Imports the check of the chosen program,
/// which answers the refusal this control prints.
/// Why:
/// The program is named by the print and never by the check's own words,
/// which is what the control after this import reads (issue 6764).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { vet } from './shadow_identity';
/// ```
use crate::shadow_identity::vet;

/// Imports the fixture that makes both of the check's opens fail,
/// and the guard that gives the folder its search bit back.
/// Why:
/// A folder that denies the search is the only state in which the open by path only is denied as well,
/// so the print about a file the check cannot open is read from a real refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AFileNothingMayOpen, aFileNothingMayOpen } from './shadow_identity_tests';
/// ```
use crate::shadow_identity_tests::{
    AFileNothingMayOpen,
    a_file_nothing_may_open,
};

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

/// Imports what the check found,
/// as the value the check hands back.
/// Why:
/// The print is built from that value now,
/// so an arm about a shadow and an arm about a file that went are read from the shapes the check really answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VetRefusal } from './shadow_identity';
/// ```
use crate::shadow_identity::VetRefusal;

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
use crate::test_scratch::{
    scratch,
    skip_or_fail,
};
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
/// `fn the_status_part_the_crate_prints() -> String` is the last line of the print,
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

/// What:
/// `const THE_PARTS_OF_A_REFUSED_START: usize = 3;` is how many lines a refused start prints,
/// as the second line's own lead says:
/// the cause,
/// the repair,
/// and the status
/// (`usize` is the unsigned integer wide enough to hold a count on this platform;
/// the siblings `u32` and `u16` would hold three too,
/// and `usize` is what a list's length answers).
/// Why:
/// The controls below read the repair part by its lead,
/// so the count and the lead have to agree with the crate,
/// and a print that lost the repair line would fail on every arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PARTS_OF_A_REFUSED_START = 3;
/// ```
const THE_PARTS_OF_A_REFUSED_START: usize = 3;

/// What:
/// `const WHAT_TO_DO_LEAD: &str = "cargo-shadow: what to do: ";` is the beginning of the second line a refused start
/// prints.
/// Why:
/// The lead is how a reader and this control tell the repair part from the cause and the status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WHAT_TO_DO_LEAD = 'cargo-shadow: what to do: ';
/// ```
const WHAT_TO_DO_LEAD: &str = "cargo-shadow: what to do: ";

/// What:
/// `fn the_repair_of(printed: &str) -> String` is the second line of one refused start,
/// without the lead that marks it.
/// Why:
/// Every arm's control reads the sentence a person acts on,
/// and the sentences are long enough that a whole line compared in place would bury the assertion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theRepairOf = (printed: string): string => printed.split('\n')[1].slice(WHAT_TO_DO_LEAD.length);
/// ```
fn the_repair_of(printed: &str) -> String {
    // What:     `.lines().nth(1)` takes the second line of the print, and `.expect(..)` fails the control when the print
    //           has no second line.
    // Why:      A print that lost its repair line is the defect these controls exist for, so it has to say so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const second = printed.split('\n')[1];
    // ```
    let second: &str = printed
        .lines()
        .nth(1)
        .expect("a refused start prints a second line");
    // What:     `.strip_prefix(WHAT_TO_DO_LEAD)` drops the lead and answers the sentence, and `.expect(..)` fails when the
    //           line does not begin with it.
    // Why:      The lead is what makes the line the repair part rather than another cause.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repair = second.startsWith(WHAT_TO_DO_LEAD) ? second.slice(WHAT_TO_DO_LEAD.length) : panic('no lead');
    // ```
    let repair: &str = second
        .strip_prefix(WHAT_TO_DO_LEAD)
        .expect("the second line of a refused start begins with the words that mark the repair");
    // What:     `.to_string()` copies the borrowed sentence into text the caller owns.
    // Why:      The callers build their expected sentence with `format!` and compare the two values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return repair;
    // ```
    return repair.to_string();
}

/// What:
/// `fn the_what_to_do_part_of_a_shadow_on_path() -> String` is the repair for a program on `PATH` that is,
/// or leads to,
/// a shadow.
/// Why:
/// Two of the check's shapes print it,
/// and the sentence is a promise this control reads whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWhatToDoPartOfAShadowOnPath = (): string => 'put the real `cargo` before the shadows on PATH, or remove the program on PATH that is or leads to a shadow, then run the command again';
/// ```
fn the_what_to_do_part_of_a_shadow_on_path() -> String {
    // What:     The sentence names the two commands a person has before it says to run the command again.
    // Why:      Either one repairs the state, and both are what a person needs to be told.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'put the real `cargo` before the shadows on PATH, or remove the program on PATH that is or leads to a shadow, then run the command again';
    // ```
    return String::from(
        "put the real `cargo` before the shadows on PATH, or remove the program on PATH that is or leads to a shadow, then run the command again",
    );
}

/// What:
/// `fn a_file_this_account_may_not_search() -> (tempfile::TempDir, PathBuf)` is a folder whose mode denies every other
/// user,
/// with a `cargo` in it whose mode would run,
/// and the folder that holds the denied one.
/// Why:
/// The check opens the file for reading and then by path alone,
/// and a folder that denies the search refuses both,
/// which is the one shape of the check's open failure a fixture reaches without root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFileThisAccountMayNotSearch(): [folder: string, program: string] { const folder = scratch(); mkdirSync(join(folder, 'denied'), { mode: 0 }); writeFileSync(join(folder, 'denied', 'cargo'), '#!/bin/sh\n'); chmodSync(..., 0o755); chmodSync(join(folder, 'denied'), 0o000); return [folder, join(folder, 'denied', 'cargo')]; }
/// ```
fn a_file_this_account_may_not_search() -> (tempfile::TempDir, PathBuf) {
    // What:     `scratch()` is this control's own folder inside the build directory.
    // Why:      A folder of mode `0o000` has to be a folder this control made, which it can then give back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch();
    // ```
    let folder: tempfile::TempDir = scratch();
    // What:     The folder inside it whose mode denies the search, and the program inside that one.
    // Why:      The denial has to be on the way to the file, not on the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const denied: string = join(folder.path, 'denied');
    // ```
    let denied: PathBuf = folder.path().join("denied");
    fs::create_dir(&denied).expect("make the folder the search is denied at");
    // What:     The program the check is given, which names an interpreter that is there.
    // Why:      The file itself is no shadow and its mode would run it, so only the folder can refuse the check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program: string = join(denied, 'cargo');
    // ```
    let program: PathBuf = denied.join("cargo");
    fs::write(&program, "#!/bin/sh\n").expect("write the program");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("make it executable");
    // What:     `fs::set_permissions(&denied, from_mode(0o000))` takes every permission from the folder, so nothing below
    //           it can be reached by name.
    // Why:      This is the mode the check's `Permission denied` is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(denied, 0o000);
    // ```
    fs::set_permissions(&denied, fs::Permissions::from_mode(0o000))
        .expect("deny the search of that folder");
    // What:     The folder and the path behind the denied one are this call's answer.
    // Why:      The caller hands the path to the check and holds the temp folder so the denial lasts while it does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [folder, program];
    // ```
    return (folder, program);
}

/// What:
/// `aRefusedStartOfAShadowPrintsTheCauseTheRepairAndTheExitStatus` reads the three lines printed for a program the check
/// refused as a shadow.
/// Why:
/// This is the shape no fixture reaches,
/// because the lookup passes such a candidate over,
/// and it is the shape a person meets after a swap only:
/// the repair has to be the one for a shadow on PATH,
/// and the status line has to be there too.
#[test]
fn a_refused_start_of_a_shadow_prints_the_cause_the_repair_and_the_exit_status() {
    let (_folder, program): (tempfile::TempDir, PathBuf) = a_copy_of_this_test_program();
    // What:     `crate::shadow_identity::vet(&program, OsStr::new("cargo"))` is the check the shadow makes right before
    //           it starts a chosen program; `.err().expect(..)` keeps its refusal, which is what the print is built from.
    // Why:      The print's first line for this shape is that refusal,
    //           so the control reads it from the check rather than copying its words here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refusal: VetRefusal = vet(program, 'cargo').error;
    // ```
    let refusal: VetRefusal = crate::shadow_identity::vet(&program, std::ffi::OsStr::new("cargo"))
        .err()
        .expect("a program that is a shadow is refused");
    // What:     `printed` is the text every site prints for this shape.
    // Why:      One function builds it for the four sites and this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const printed: string = RefusedStart.printed({ kind: 'the check refused', refusal });
    // ```
    let printed: String = RefusedStart::RefusedByTheCheck {
        program: &program,
        refusal: &refusal,
    }
    .printed();

    // What:     `printed.lines()` walks the text line by line, so the control reads the cause, the repair and the status
    //           part apart.
    // Why:      The three are separate lines, and a print that joined them would read as one sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: string[] = printed.split('\n');
    // ```
    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(
        lines.len(),
        THE_PARTS_OF_A_REFUSED_START,
        "a refused start prints its three parts: {printed}"
    );
    assert!(matches!(refusal, VetRefusal::LeadsToShadow { .. }));
    assert_eq!(
        lines[0],
        format!("cargo-shadow: {refusal}"),
        "the first line is the check's own sentence: {printed}"
    );
    assert_eq!(
        the_repair_of(&printed),
        the_what_to_do_part_of_a_shadow_on_path(),
        "the second line is the way out of a shadow on PATH: {printed}"
    );
    assert_eq!(
        lines[2],
        the_status_part_the_crate_prints(),
        "the third line says what the exit status means: {printed}"
    );
}

/// What:
/// `aRefusedStartOfAProgramThatCarriesThisShadowsIdentityPrintsTheCauseTheRepairAndTheExitStatus` reads the three lines
/// printed for the running image itself.
/// Why:
/// Every program of this crate carries the shadow identity in its own file (`src/shadow_identity/identity_text.rs`),
/// so the running image is refused as a shadow of the tool,
/// which is the shape an install that swapped a hard link of the shadow into the chosen path meets;
/// its repair is the way out of a shadow on PATH.
#[test]
fn a_refused_start_of_a_program_that_carries_this_shadows_identity_prints_the_cause_the_repair_and_the_exit_status()
 {
    // What:     `std::env::current_exe()` is this test program, which carries the identity text of a shadow.
    // Why:      That text is what the check reads from the open file, and reading it is the shape this control holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program: string = process.execPath;
    // ```
    let program: PathBuf = std::env::current_exe().expect("this test program's own path");
    let refusal: VetRefusal = crate::shadow_identity::vet(&program, std::ffi::OsStr::new("cargo"))
        .err()
        .expect("the running image is refused");
    let printed: String = RefusedStart::RefusedByTheCheck {
        program: &program,
        refusal: &refusal,
    }
    .printed();

    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(
        lines.len(),
        THE_PARTS_OF_A_REFUSED_START,
        "a refused start prints its three parts: {printed}"
    );
    assert!(matches!(refusal, VetRefusal::LeadsToShadow { .. }));
    assert_eq!(
        lines[0],
        format!("cargo-shadow: {refusal}"),
        "the first line is the check's own sentence: {printed}"
    );
    assert_eq!(
        the_repair_of(&printed),
        the_what_to_do_part_of_a_shadow_on_path(),
        "the second line is the way out of a shadow on PATH: {printed}"
    );
    assert_eq!(
        lines[2],
        the_status_part_the_crate_prints(),
        "the third line says what the exit status means: {printed}"
    );
}

/// What:
/// `aRefusedStartOfAProgramThatCannotBeOpenedPrintsTheCauseTheRepairAndTheExitStatus` reads the three lines printed for a
/// path nothing stands at.
/// Why:
/// This is the other shape the check's refusal comes in:
/// the file the lookup found a moment earlier is gone,
/// the print has to keep the system's own words for it,
/// and the repair is the one for a file that went.
#[test]
fn a_refused_start_of_a_program_that_cannot_be_opened_prints_the_cause_the_repair_and_the_exit_status()
 {
    let folder: tempfile::TempDir = scratch();
    // What:     A path in this control's own folder that nothing was written at.
    // Why:      The open is what fails, so the file has to be absent and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program: string = path.join(folder.path, 'no-such-cargo');
    // ```
    let program: PathBuf = folder.path().join("no-such-cargo");
    let refusal: VetRefusal = crate::shadow_identity::vet(&program, std::ffi::OsStr::new("cargo"))
        .err()
        .expect("a path nothing stands at is refused");
    let printed: String = RefusedStart::RefusedByTheCheck {
        program: &program,
        refusal: &refusal,
    }
    .printed();

    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(
        lines.len(),
        THE_PARTS_OF_A_REFUSED_START,
        "a refused start prints its three parts: {printed}"
    );
    assert!(
        printed.contains("No such file or directory (os error 2)"),
        "this control needs the shape of a file that cannot be opened: {printed}"
    );
    assert_eq!(
        lines[0],
        format!(
            "cargo-shadow: the check could not open {}: {refusal}",
            program.display()
        ),
        "the first line names the program the lookup chose and the check's own answer: {printed}"
    );
    assert_eq!(
        the_repair_of(&printed),
        the_what_to_do_part_of_a_program_that_went_by_the_checks_own_open(),
        "the second line is the way out of a file that went: {printed}"
    );
    assert_eq!(
        lines[2],
        the_status_part_the_crate_prints(),
        "the third line says what the exit status means: {printed}"
    );
}

/// What:
/// `fn the_what_to_do_part_of_a_program_that_went_by_the_checks_own_open() -> String` is the repair for a path the
/// check found nothing at a moment after the lookup chose it.
/// Why:
/// The file the check could not open and the file the kernel could not start are the same state,
/// and a person reads one sentence for it whichever check found it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWhatToDoPartOfAProgramThatWentByTheChecksOwnOpen = (): string => 'the check found this path a moment ago, ...';
/// ```
fn the_what_to_do_part_of_a_program_that_went_by_the_checks_own_open() -> String {
    // What:     The sentence says which check found the path and names the two repairs that put a program back.
    // Why:      A person has to know that the file went rather than that cargo is not installed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'the check found this path a moment ago, so the file, or a folder on the way to it, is not there any more: run the command again, and if this line comes back, install the real `cargo` again or put the folder that holds it before this one on PATH';
    // ```
    return String::from(
        "the check found this path a moment ago, so the file, or a folder on the way to it, is not there any more: run the command again, and if this line comes back, install the real `cargo` again or put the folder that holds it before this one on PATH",
    );
}

/// What:
/// `fn the_what_to_do_part_of_a_file_this_account_may_not_open() -> String` is the repair for a file the check may
/// neither read nor open by path alone.
/// Why:
/// The state is a mode on the way to the file or on the file,
/// and the sentence names the reading that finds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWhatToDoPartOfAFileThisAccountMayNotOpen = (): string => 'this account may not open the file, nor open it by path alone, ...';
/// ```
fn the_what_to_do_part_of_a_file_this_account_may_not_open() -> String {
    // What:     The sentence names the two denials and the `ls -ld` that shows which folder is the one.
    // Why:      Nothing else in the state is under a person's control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'this account may not open the file, nor open it by path alone, so a folder on the way to it denies the search, or the file denies every read: let this account search every folder above it and read the file (`ls -ld` on each names the mode), then run the command again';
    // ```
    return String::from(
        "this account may not open the file, nor open it by path alone, so a folder on the way to it denies the search, or the file denies every read: let this account search every folder above it and read the file (`ls -ld` on each names the mode), then run the command again",
    );
}

/// What:
/// `fn the_what_to_do_part_of_a_file_this_program_may_not_read(program: &Path) -> String` is the repair for a file that
/// is there and executable and whose first line this program may not read.
/// Why:
/// The line that would name the interpreter or the loader cannot be read,
/// so the repair is the mode that lets the next print name it,
/// and the install that writes a whole new copy of the program into place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWhatToDoPartOfAFileThisProgramMayNotRead = (program: string): string => `give the file a mode this account can read (\`chmod u+r\` on ${program}), ...`;
/// ```
fn the_what_to_do_part_of_a_file_this_program_may_not_read(program: &Path) -> String {
    // What:     `format!` puts the program's path into the `chmod` the sentence names.
    // Why:      A person has one command to type, and the line gives it whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `give the file a mode this account can read (\`chmod u+r\` on ${program}), then run the command again so that the line can name the interpreter or loader that is missing, or install the real \`cargo\` again, which writes a whole new copy of the program into place`;
    // ```
    return format!(
        "give the file a mode this account can read (`chmod u+r` on {}), then run the command again so that the line can name the interpreter or loader that is missing, or install the real `cargo` again, which writes a whole new copy of the program into place",
        program.display()
    );
}

/// What:
/// `fn the_what_to_do_part_of_a_program_that_went(program: &Path) -> String` is the repair for a path the kernel could
/// not find and the file system no longer describes.
/// Why:
/// It is the state an install or an upgrade leaves behind,
/// both ways to put the program back are named in it,
/// and the sentence names the program that is missing by its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWhatToDoPartOfAProgramThatWent = (program: string): string => `the lookup found this path a moment ago, so the program ${program} is not there any more: ...`;
/// ```
fn the_what_to_do_part_of_a_program_that_went(program: &Path) -> String {
    // What:     The sentence is the one the check's own open prints for the same state, with the lookup named as the
    //           search that found the path and the program's own path named in it.
    // Why:      A person meets one sentence for one state, whichever of the two checks found it,
    //           and the sentence names the one file that is missing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the lookup found this path a moment ago, so the program ${program} is not there any more: run the command again, and if this line comes back, install the real \`cargo\` again or put the folder that holds it before this one on PATH`;
    // ```
    return format!(
        "the lookup found this path a moment ago, so the program {} is not there any more: run the command again, and if this line comes back, install the real `cargo` again or put the folder that holds it before this one on PATH",
        program.display()
    );
}

/// What:
/// `fn the_what_to_do_part_of_a_compiled_program_whose_loader_is_missing(loader: &Path) -> String` is the repair for a
/// compiled program whose interpreter entry names a loader that is not there.
/// Why:
/// The sentence has to name the loader the program itself carries,
/// because that is the file a person has to install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWhatToDoPartOfACompiledProgramWhoseLoaderIsMissing = (loader: string): string => `the file exists and is executable and is a compiled program, and the loader it names is ${loader}, which is not there: ...`;
/// ```
fn the_what_to_do_part_of_a_compiled_program_whose_loader_is_missing(
    loader: &Path,
) -> String {
    // What:     `format!` puts the loader's path into the sentence twice: once for what is missing and once for the install.
    // Why:      The loader's path is the one file that is missing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the file exists and is executable and is a compiled program, and the loader it names is ${loader}, which is not there: use a build of the program made for this machine, or install ${loader}, then run the command again`;
    // ```
    return format!(
        "the file exists and is executable and is a compiled program, and the loader it names is {}, which is not there: use a build of the program made for this machine, or install {}, then run the command again",
        loader.display(),
        loader.display()
    );
}

/// What:
/// `fn the_what_to_do_part_of_a_missing_working_folder(cwd: &Path) -> String` is the repair for a start whose working
/// folder is not there.
/// Why:
/// The kernel answers the same `No such file or directory` for a missing working folder as for a missing program,
/// so the sentence has to name the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWhatToDoPartOfAMissingWorkingFolder = (cwd: string): string => `the working folder ${cwd} is not there, so the kernel could not start the program from it: run the command again from a folder that exists`;
/// ```
fn the_what_to_do_part_of_a_missing_working_folder(cwd: &Path) -> String {
    // What:     `format!` puts the missing folder's path into the sentence.
    // Why:      The missing folder is the one path a person has to restore or leave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the working folder ${cwd} is not there, so the kernel could not start the program from it: run the command again from a folder that exists`;
    // ```
    return format!(
        "the working folder {} is not there, so the kernel could not start the program from it: run the command again from a folder that exists",
        cwd.display()
    );
}

/// What:
/// `fn a_small_compiled_program_naming(loader: &Path) -> Vec<u8>` builds the bytes of a small 64-bit little-endian
/// ELF file whose program-header table holds one entry naming `loader` as its interpreter.
/// Why:
/// The arm about a missing loader is read from that entry,
/// so the bytes carry the entry in the places the ELF64 header and its program header put it,
/// and the string the entry points at stands where its offset says.
/// `loader` is made up for this control and names no file this machine has:
/// it is a fixture,
/// not a stand-in for another program's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aSmallCompiledProgramNaming(loader: string): Buffer { /* a 64-byte header, one 56-byte PT_INTERP entry, then the string */ }
/// ```
fn a_small_compiled_program_naming(loader: &Path) -> Vec<u8> {
    // What:     `loader.as_os_str().as_encoded_bytes()` are the loader path as bytes.
    // Why:      The entry points at those bytes in the file, with the closing zero the kernel reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = Buffer.from(loader, 'utf8');
    // ```
    let named: &[u8] = loader.as_os_str().as_encoded_bytes();
    // What:     `vec![0u8; 120 + named.len() + 1]` is a zero-filled run of that many bytes,
    //           the 64 bytes of the header, the 56 bytes of its one program header
    //           and the loader's path with its closing zero.
    // Why:      Every field the reader reads stands at a fixed offset in that run,
    //           and a field nothing writes reads zero, which is the value no entry matches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = Buffer.alloc(120 + named.length + 1);
    // ```
    let mut bytes: Vec<u8> = vec![0u8; 120 + named.len() + 1];
    // What:     `bytes[0..4].copy_from_slice(b"\x7fELF")` writes the magic a compiled program begins with.
    // Why:      Those four bytes are what tells a compiled program from a script.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Buffer.from([0x7f, 69, 76, 70]).copy(bytes, 0);
    // ```
    bytes[0..4].copy_from_slice(b"\x7fELF");
    // What:     Byte 4 is 2 (the 64-bit class) and byte 5 is 1 (little-endian numbers).
    // Why:      Those two bytes say where the numbers below stand and how wide they are.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bytes[4] = 2; bytes[5] = 1;
    // ```
    bytes[4] = 2;
    bytes[5] = 1;
    // What:     `bytes[32..40]` holds 64, the offset of the program-header table,
    //           `bytes[54..56]` holds 56, one entry's size,
    //           and `bytes[56..58]` holds 1, the number of entries.
    // Why:      Those fields are where a reader of a 64-bit header finds the table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bytes.writeBigUInt64LE(64n, 32); bytes.writeUInt16LE(56, 54); bytes.writeUInt16LE(1, 56);
    // ```
    bytes[32..40].copy_from_slice(&64u64.to_le_bytes());
    bytes[54..56].copy_from_slice(&56u16.to_le_bytes());
    bytes[56..58].copy_from_slice(&1u16.to_le_bytes());
    // What:     `bytes[64..68]` holds 3, the interpreter entry's type,
    //           `bytes[72..80]` holds 120, where the loader's path stands,
    //           and `bytes[96..104]` holds the path's length with its closing zero.
    // Why:      Those fields are where a reader of a 64-bit program header finds the interpreter's path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bytes.writeUInt32LE(3, 64); bytes.writeBigUInt64LE(120n, 72); bytes.writeBigUInt64LE(BigInt(named.length + 1), 96);
    // ```
    bytes[64..68].copy_from_slice(&3u32.to_le_bytes());
    bytes[72..80].copy_from_slice(&120u64.to_le_bytes());
    bytes[96..104].copy_from_slice(&((named.len() + 1) as u64).to_le_bytes());
    // What:     `bytes[120..120 + named.len()]` holds the loader's path, and the byte after it stays zero.
    // Why:      The entry points at that text, and the kernel reads it to its closing zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // named.copy(bytes, 120);
    // ```
    bytes[120..120 + named.len()].copy_from_slice(named);
    // What:     `bytes` is this call's answer: the whole small file.
    // Why:      The caller writes it where a lookup would choose it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return bytes;
    // ```
    return bytes;
}

/// What:
/// `fn the_what_to_do_part_of_a_start_whose_things_all_stand(program: &Path, cwd: &Path) -> String` is the repair for a
/// start whose program,
/// loader and working folder all stand and which failed again.
/// Why:
/// The sentence has to say that all three stand and the start failed again,
/// instead of naming a loader that is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWhatToDoPartOfAStartWhoseThingsAllStand = (program: string, cwd: string): string => `the program ${program}, the loader it names, and the working folder ${cwd} all stand, and the start failed again: ...`;
/// ```
fn the_what_to_do_part_of_a_start_whose_things_all_stand(
    program: &Path,
    cwd: &Path,
) -> String {
    // What:     `format!` puts the program's path and the working folder's path into the sentence.
    // Why:      A person reads which two paths stood and that the failure came again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the program ${program}, the loader it names, and the working folder ${cwd} all stand, and the start failed again: read the system's answer in the line above`;
    // ```
    return format!(
        "the program {}, the loader it names, and the working folder {} all stand, and the start failed again: read the system's answer in the line above",
        program.display(),
        cwd.display()
    );
}

/// What:
/// `fn the_what_to_do_part_of_a_mode_that_denies_the_start(program: &Path) -> String` is the repair for a start this
/// account may not make.
/// Why:
/// A mode,
/// a folder,
/// a script's interpreter and a `noexec` mount all answer it,
/// and only a sentence that names each of the four sends a person to the one that is theirs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWhatToDoPartOfAModeThatDeniesTheStart = (program: string): string => `check what this account may run: ...`;
/// ```
fn the_what_to_do_part_of_a_mode_that_denies_the_start(program: &Path) -> String {
    // What:     `format!` puts the program's path where the `ls -l` names it.
    // Why:      The command a person types names the file they are looking at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `check what this account may run: the file's own mode (\`ls -l\` on ${program}), ...`;
    // ```
    return format!(
        "check what this account may run: the file's own mode (`ls -l` on {}), every folder on the way to it, and, when it is a script, the interpreter its first line names; give whichever denies this account a mode that allows it (`chmod u+x` on that file when it is yours), and check that the file system it sits on is not mounted `noexec`, which refuses every program on it; then run the command again",
        program.display()
    );
}

/// What:
/// `fn the_what_to_do_part_of_a_writer_that_holds_the_file_open(program: &Path) -> String` is the repair for a file
/// another process holds open for writing.
/// Why:
/// The only repair is to wait for that write to end,
/// and the sentence names the tool that shows whose it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWhatToDoPartOfAWriterThatHoldsTheFileOpen = (program: string): string => `wait for the write that holds it open to finish, ...`;
/// ```
fn the_what_to_do_part_of_a_writer_that_holds_the_file_open(program: &Path) -> String {
    // What:     `format!` puts the program's path where the `lsof` names it.
    // Why:      A person needs the exact command that names the writer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `wait for the write that holds it open to finish, which is what an install or an upgrade writing that file does (\`lsof\` on ${program} names the process holding it open), then run the command again`;
    // ```
    return format!(
        "wait for the write that holds it open to finish, which is what an install or an upgrade writing that file does (`lsof` on {} names the process holding it open), then run the command again",
        program.display()
    );
}

/// What:
/// `fn the_what_to_do_part_of_a_fault_no_arm_names() -> String` is the repair for an answer this crate has no sentence of
/// its own for.
/// Why:
/// The system's own words are the evidence,
/// and the repair sends the reader to them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWhatToDoPartOfAFaultNoArmNames = (): string => `read the system's answer in the line above: ...`;
/// ```
fn the_what_to_do_part_of_a_fault_no_arm_names() -> String {
    // What:     The sentence names the two faults people meet most and says that freeing or repairing them is the way
    //           out.
    // Why:      Nothing in this crate knows which fault it is, so the system's words are what a person acts on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `read the system's answer in the line above: it names what refused, such as too many open files or an input/output error on the file system, and freeing or repairing that is the way out; run the command again afterwards`;
    // ```
    return String::from(
        "read the system's answer in the line above: it names what refused, such as too many open files or an input/output error on the file system, and freeing or repairing that is the way out; run the command again afterwards",
    );
}

/// What:
/// `a_start_from_a_working_folder_that_is_not_there_names_that_folder` holds a start whose working folder went
/// between the lookup and the start.
/// Why:
/// The kernel answers `No such file or directory` for that state as it does for a program that went,
/// so the sentence has to name the folder.
/// The state is held by the child half of this test:
/// it makes a folder,
/// stands in it,
/// removes it,
/// and prints the refusal for a program that stands with its loader standing,
/// so the only thing that is not there is the folder.
/// The outer half reads what the child printed the way a person reads it.
#[test]
fn a_start_from_a_working_folder_that_is_not_there_names_that_folder() {
    if is_the_child() {
        // What:     `scratch()` is this child's own folder, and `gone` below it is the folder it stands in and removes.
        // Why:      The removal has to leave the folder empty,
        //           and a folder below the scratch folder is this child's to remove.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = scratch(); const gone = join(folder, 'the-working-folder-that-is-gone'); mkdirSync(gone);
        // ```
        let folder: tempfile::TempDir = scratch();
        let gone: PathBuf = folder.path().join("the-working-folder-that-is-gone");
        fs::create_dir(&gone).expect("make the folder the child stands in");
        // What:     `libc::chdir` takes the NUL-terminated bytes of the folder and makes it this child's working
        //           folder.
        // Why:      Only a process whose working folder is gone meets this state,
        //           and this runs in the child process the outer half started for this one test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.chdir(gone);
        // ```
        let gone_bytes: std::ffi::CString =
            std::ffi::CString::new(gone.as_os_str().as_encoded_bytes())
                .expect("the folder's path holds no zero byte");
        let changed: libc::c_int = unsafe { libc::chdir(gone_bytes.as_ptr()) };
        assert_eq!(changed, 0, "stand in the folder that goes");
        // What:     `fs::remove_dir(&gone)` removes the empty folder this child stands in.
        // Why:      After it, the working folder is not there,
        //           and every path the start enters through it answers the same words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rmdirSync(gone);
        // ```
        fs::remove_dir(&gone).expect("remove the folder the child stands in");
        // What:     `std::env::current_exe()` is a compiled program that stands here,
        //           with the loader its entry names standing.
        // Why:      The program and its loader standing leave the folder as the only thing not there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const program = process.execPath;
        // ```
        let program: PathBuf = std::env::current_exe().expect("this test program's own path");
        // What:     `crate::refused_start::refused_by_the_system(&program, &error)` prints the whole text for this
        //           start to this child's standard error.
        // Why:      That text is what a person reads for this state,
        //           and the outer half reads it back from the child's standard error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // refusedByTheSystem(program, noSuchFile());
        // ```
        let error: Error = Error::from_raw_os_error(NO_SUCH_FILE);
        crate::refused_start::refused_by_the_system(&program, &error);
        return;
    }
    // What:     `the_same_test_in_a_child` is this test again in a child process,
    //           and the text that child wrote to its standard error.
    // Why:      A deleted working folder is held by a process of its own,
    //           and the child's standard error is where a person reads the sentence for this state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const heard = theSameTestInAChild(180_000, []);
    // ```
    let heard: String = the_same_test_in_a_child(Duration::from_secs(180), &[]);
    // What:     `the_what_to_do_part_of_a_missing_working_folder` is the sentence for this state,
    //           built from the folder the child removed.
    // Why:      The child's standard error has to carry that sentence with the folder's own name in it,
    //           or the state was answered as another state's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(heard.includes('the-working-folder-that-is-gone'));
    // ```
    assert!(
        heard.contains("the-working-folder-that-is-gone"),
        "the sentence names the working folder that is not there: {heard}"
    );
}

/// What:
/// `fn every_arm_a_refused_start_has_prints_its_own_what_to_do_part()` holds the states whose repair no single fixture
/// reaches,
/// one after another,
/// and reads the second line each of them prints.
/// Why:
/// The arms are the whole point of the second part:
/// a state that printed another state's repair would send a person to a command that changes nothing,
/// and only one control that names every arm can show that no arm fell through to another.
/// The states a fixture reaches at the boundary are controlled in `tests/shim.rs`,
/// and this control holds the ones it cannot:
/// a program that went between the lookup and the check,
/// a file this account may not open,
/// a compiled program whose first line cannot be read,
/// and a fault no arm names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('every arm prints its own what to do part', () => { ... });
/// ```
#[test]
fn every_arm_a_refused_start_has_prints_its_own_what_to_do_part() {
    // What:     `scratch()` is this control's own folder, which the states below are built in and beside.
    // Why:      A file this control makes and reads must not be one another control made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch();
    // ```
    let folder: tempfile::TempDir = scratch();

    // What:     A path in that folder that nothing was written at, which stands for the program the lookup chose a
    //           moment before.
    // Why:      `ErrorKind::NotFound` with no file is the arm for a program that went.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gone = path.join(folder.path, 'cargo');
    // ```
    let gone: PathBuf = folder.path().join("cargo");
    let went: String = RefusedStart::RefusedByTheSystem {
        program: &gone,
        error: &Error::from_raw_os_error(NO_SUCH_FILE),
    }
    .printed();
    assert_eq!(
        the_repair_of(&went),
        the_what_to_do_part_of_a_program_that_went(&gone),
        "the arm for a program that went names the two ways to put it back: {went}"
    );

    // What:     The same absent path, answered by the check's own open instead of the kernel's start.
    // Why:      The check's open keeps its error's family, so a file that went reaches its own sentence there too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const byTheCheck = describeRefusedStart(vet(gone, 'cargo').error);
    // ```
    let refusal: VetRefusal = crate::shadow_identity::vet(&gone, std::ffi::OsStr::new("cargo"))
        .err()
        .expect("a path nothing stands at is refused");
    let by_the_check: String = RefusedStart::RefusedByTheCheck {
        program: &gone,
        refusal: &refusal,
    }
    .printed();
    assert_eq!(
        the_repair_of(&by_the_check),
        the_what_to_do_part_of_a_program_that_went_by_the_checks_own_open(),
        "the check's arm for a program that went names the ways to put it back: {by_the_check}"
    );

    // What:     `a_small_compiled_program_naming(loader)` is a small 64-bit little-endian ELF file whose one program
    //           header names `loader` as its interpreter, at a path nothing stands at.
    // Why:      That is the state a compiled program in the arm about a missing loader is in,
    //           and the sentence has to name that loader by the path the file carries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = smallCompiledProgramNaming('/nonexistent-loader-for-the-control/ld.so');
    // ```
    let loader: PathBuf = PathBuf::from("/nonexistent-loader-for-the-control/ld.so");
    // What:     `folder.path().join("cargo-with-a-missing-loader")` is where that small compiled program stands.
    // Why:      The sentence is read for a program the lookup chose,
    //           so the file has to be one a person could point at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = path.join(folder.path, 'cargo-with-a-missing-loader');
    // ```
    let with_missing_loader: PathBuf = folder.path().join("cargo-with-a-missing-loader");
    fs::write(
        &with_missing_loader,
        a_small_compiled_program_naming(&loader),
    )
    .expect("write the small compiled program whose loader is not there");
    fs::set_permissions(
        &with_missing_loader,
        fs::Permissions::from_mode(0o755),
    )
    .expect("make the small compiled program executable");
    let missing_loader: String = RefusedStart::RefusedByTheSystem {
        program: &with_missing_loader,
        error: &Error::from_raw_os_error(NO_SUCH_FILE),
    }
    .printed();
    assert_eq!(
        the_repair_of(&missing_loader),
        the_what_to_do_part_of_a_compiled_program_whose_loader_is_missing(&loader),
        "the arm for a missing loader names the loader the program's own entry carries: {missing_loader}"
    );

    // What:     `std::env::current_exe()` is a compiled program that stands here, with the loader its entry names
    //           standing and this process's working folder standing.
    // Why:      That is the state where nothing the start needs is missing,
    //           and the sentence has to say so instead of naming a loader that is there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = process.execPath; const cwd = process.cwd();
    // ```
    let standing_program: PathBuf =
        std::env::current_exe().expect("this test program's own path");
    let standing_cwd: PathBuf =
        std::env::current_dir().expect("this test program's working folder");
    let all_stand: String = RefusedStart::RefusedByTheSystem {
        program: &standing_program,
        error: &Error::from_raw_os_error(NO_SUCH_FILE),
    }
    .printed();
    assert_eq!(
        the_repair_of(&all_stand),
        the_what_to_do_part_of_a_start_whose_things_all_stand(&standing_program, &standing_cwd),
        "the arm where everything stands says so and that the start failed again: {all_stand}"
    );

    // What:     A program behind a folder whose mode denies the search.
    // Why:      That is the one shape of the check's `Permission denied` a fixture reaches without root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [held, denied] = aFileThisAccountMayNotSearch();
    // ```
    let (held, denied): (tempfile::TempDir, PathBuf) = a_file_this_account_may_not_search();
    // What: whether this account searches the mode-000 folder anyway occupies this control.
    // Why: a run as root does, and the file behind it is then opened instead of refused (issue 7132).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (readFileSync(denied)) skipOrFail('this account may search a folder of mode 0o000...')
    // ```
    if fs::read(&denied).is_ok() {
        fs::set_permissions(
            held.path().join("denied"),
            fs::Permissions::from_mode(0o700),
        )
        .expect("give the folder back its search");
        skip_or_fail(
            "this account may search a folder of mode 0o000, as a test run as root does, so the search cannot be shown denied",
        );
    }
    let unopenable: VetRefusal =
        crate::shadow_identity::vet(&denied, std::ffi::OsStr::new("cargo"))
            .err()
            .expect("a file behind a folder that denies the search is refused");
    let may_not_open: String = RefusedStart::RefusedByTheCheck {
        program: &denied,
        refusal: &unopenable,
    }
    .printed();
    assert_eq!(
        the_repair_of(&may_not_open),
        the_what_to_do_part_of_a_file_this_account_may_not_open(),
        "the check's arm for a file this account may not open names both denials: {may_not_open}"
    );
    // What:     `fs::set_permissions(held.path().join("denied"), ..)` gives the folder back the search this control
    //           took from it, so the scratch folder can be swept when it goes.
    // Why:      A folder of mode `0o000` is one this test could not remove afterwards, and a build directory that keeps
    //           one is a leak the next run inherits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(join(held.path, 'denied'), 0o700);
    // ```
    fs::set_permissions(
        held.path().join("denied"),
        fs::Permissions::from_mode(0o700),
    )
    .expect("give the folder back its search");

    // What:     A file the shadow may run and may not read, holding a first line that names no interpreter.
    // Why:      The kernel answers `ENOENT` and the print cannot read the line that would say which file is
    //           missing, which is the arm about the mode.
    //           The file is a stand-in for a compiled program: this control needs only a first line that names no
    //           interpreter, and no claim about real behaviour rests on it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unreadable = path.join(folder.path, 'unreadable-cargo'); writeFileSync(unreadable, 'a stand-in for a compiled program\n'); chmodSync(unreadable, 0o111);
    // ```
    let unreadable: PathBuf = folder.path().join("unreadable-cargo");
    fs::write(&unreadable, "a stand-in for a compiled program\n")
        .expect("write the program this account may not read");
    fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o111))
        .expect("give it a mode this account may run and not read");
    // What: whether this account reads the mode-0o111 file anyway occupies this control.
    // Why: a run as root does, and the line is then built for a file the loader could read (issue 7132).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (readFileSync(unreadable)) skipOrFail('this account may read a file of mode 0o111...')
    // ```
    if fs::read(&unreadable).is_ok() {
        fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o600))
            .expect("give the file back its read");
        skip_or_fail(
            "this account may read a file of mode 0o111, as a test run as root does, so the arm for a file this account may not read cannot be shown here",
        );
    }
    let may_not_read: String = RefusedStart::RefusedByTheSystem {
        program: &unreadable,
        error: &Error::from_raw_os_error(NO_SUCH_FILE),
    }
    .printed();
    assert_eq!(
        the_repair_of(&may_not_read),
        the_what_to_do_part_of_a_file_this_program_may_not_read(&unreadable),
        "the arm for a file this account may not read names the mode that lets the next line name what is missing: {may_not_read}"
    );

    // What:     A file the kernel answers `Permission denied` for, which is a mode and nothing else.
    // Why:      The arm names the four things that can deny a start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deniedStart = { kind: 'the system refused', program: gone, error: permissionDenied() };
    // ```
    let denied_start: String = RefusedStart::RefusedByTheSystem {
        program: &gone,
        error: &Error::from_raw_os_error(PERMISSION_DENIED),
    }
    .printed();
    assert_eq!(
        the_repair_of(&denied_start),
        the_what_to_do_part_of_a_mode_that_denies_the_start(&gone),
        "the arm for a start this account may not make names every denial and its repair: {denied_start}"
    );

    // What:     A file another process holds open for writing, which the kernel answers `Text file busy` for.
    // Why:      The arm is a wait, and the sentence says so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const busy = { kind: 'the system refused', program: gone, error: new Error('Text file busy') };
    // ```
    let busy: String = RefusedStart::RefusedByTheSystem {
        program: &gone,
        error: &Error::from_raw_os_error(EXECUTABLE_FILE_BUSY),
    }
    .printed();
    assert_eq!(
        the_repair_of(&busy),
        the_what_to_do_part_of_a_writer_that_holds_the_file_open(&gone),
        "the arm for a file held open for writing says to wait for that write: {busy}"
    );

    // What:     A file the kernel does not recognise as a program, which no arm of this crate names.
    // Why:      The arm keeps the system's own words and sends the reader to them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const other = { kind: 'the system refused', program: gone, error: new Error('Exec format error') };
    // ```
    let other: String = RefusedStart::RefusedByTheSystem {
        program: &gone,
        error: &Error::from_raw_os_error(EXEC_FORMAT_ERROR),
    }
    .printed();
    assert_eq!(
        the_repair_of(&other),
        the_what_to_do_part_of_a_fault_no_arm_names(),
        "the arm for an answer no arm names keeps the system's words: {other}"
    );

    // What:     A fault with no number behind it at all.
    // Why:      The arm must not depend on a family the error does not have.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const noFamily = { kind: 'the system refused', program: gone, error: new Error('a fault no arm names') };
    // ```
    let no_family: String = RefusedStart::RefusedByTheSystem {
        program: &gone,
        error: &Error::from(ErrorKind::Other),
    }
    .printed();
    assert_eq!(
        the_repair_of(&no_family),
        the_what_to_do_part_of_a_fault_no_arm_names(),
        "a fault with no family reaches the arm it shares with the other unnamed answers: {no_family}"
    );
}

/// `everyAnswerOfTheSystemPrintsTheProgramTheRepairAndTheExitStatus` reads the three lines printed for each answer the
/// kernel gives a start it refused.
/// Why:
/// The system names no program,
/// so the first line has to carry the path the lookup chose,
/// and every one of these answers ends the shadow with the same status,
/// which the last line explains.
#[test]
fn every_answer_of_the_system_prints_the_program_the_repair_and_the_exit_status() {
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
            THE_PARTS_OF_A_REFUSED_START,
            "a refused start prints its three parts: {printed}"
        );
        assert_eq!(
            lines[0],
            format!(
                "cargo-shadow: could not start {}: {error}",
                program.display()
            ),
            "the first line names the program the lookup chose and the system's own words: {printed}"
        );
        assert!(
            lines[1].starts_with(WHAT_TO_DO_LEAD),
            "the second line begins with the words that mark the repair: {printed}"
        );
        assert_eq!(
            lines[2],
            the_status_part_the_crate_prints(),
            "the third line says what the exit status means: {printed}"
        );
    }
}

/// `theSiteCallPrintsTheTextAndAnswersTheStatusItExplains` reads the two calls the sites make.
/// Why:
/// A site prints the text and returns the number as one decision,
/// so a control that read the text alone would pass on a site that ended with another number,
/// and a script would then act on a status nothing explained.
#[test]
fn the_site_call_prints_the_text_and_answers_the_status_it_explains() {
    // What:     `std::env::current_exe()` is a program the check recognizes as a shadow, because it carries this
    //           crate's identity text, which is one of the two shapes the check's refusal comes in and needs no
    //           fixture of its own.
    // Why:      `refused_by_the_check` is given that refusal itself now, not a sentence, and this is the refusal a
    //           control has without making a file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runningImage: string = process.execPath;
    // const refusal: VetRefusal = vet(runningImage, 'cargo').error;
    // ```
    let running_image: PathBuf = std::env::current_exe().expect("this test program's own path");
    let refusal: VetRefusal =
        crate::shadow_identity::vet(&running_image, std::ffi::OsStr::new("cargo"))
            .err()
            .expect("the running image is refused");
    // What:     `refused_by_the_check` prints the whole text for a start the check refused and answers its status.
    // Why:      Three of the sites call it, and each returns what it answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(refusedByTheCheck(runningImage, refusal), EXEC_FAILED_EXIT_CODE);
    // ```
    assert_eq!(
        crate::refused_start::refused_by_the_check(&running_image, &refusal),
        EXEC_FAILED_EXIT_CODE,
        "the check's arm answers the status its last line explains"
    );
    let folder: tempfile::TempDir = scratch();
    let program: PathBuf = folder.path().join("cargo");
    let error: Error = Error::from_raw_os_error(NO_SUCH_FILE);
    // What:     `refused_by_the_system` prints the whole text for a start the kernel refused and answers its status.
    // Why:      The start sites call it, and the same number has to come back.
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

/// `theTwoCallsPrintTheTextOnStandardError` reads what the two calls the sites make wrote to standard error,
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
        // refusedByTheCheck(process.execPath, vet(process.execPath, 'cargo').error); refusedByTheSystem('cargo', new Error('ENOENT'));
        // ```
        let running_image: PathBuf = std::env::current_exe().expect("this test program's own path");
        let refusal: VetRefusal =
            crate::shadow_identity::vet(&running_image, std::ffi::OsStr::new("cargo"))
                .err()
                .expect("the running image is refused");
        crate::refused_start::refused_by_the_check(&running_image, &refusal);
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
        THE_PARTS_OF_A_REFUSED_START * 2,
        "two refused starts print six lines: {heard}"
    );
    assert!(
        lines[0].starts_with("cargo-shadow: ")
            && lines[0].contains("is or leads to")
            && lines[0].contains("a shadow, so it was not started"),
        "the check's cause is printed, and it names what the check found: {heard}"
    );
    assert_eq!(
        lines[1],
        format!(
            "{WHAT_TO_DO_LEAD}{}",
            the_what_to_do_part_of_a_shadow_on_path()
        ),
        "the check's arm prints the repair for a shadow on PATH: {heard}"
    );
    assert_eq!(
        lines[2],
        the_status_part_the_crate_prints(),
        "the check's arm prints the status part: {heard}"
    );
    assert!(
        lines[3].starts_with("cargo-shadow: could not start ")
            && lines[3].ends_with("No such file or directory (os error 2)"),
        "the system's cause names the program and keeps the kernel's words: {heard}"
    );
    // What:     `program_text` is the path between the cause line's own lead and its closing words.
    // Why:      The child's scratch folder is its own,
    //           so the path the second line names is read out of the first line the child printed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = lines[3].slice('cargo-shadow: could not start '.length, -': No such file or directory (os error 2)'.length);
    // ```
    let program_text: &str = lines[3]
        .strip_prefix("cargo-shadow: could not start ")
        .and_then(|rest| {
            return rest.strip_suffix(": No such file or directory (os error 2)");
        })
        .expect("the cause line names the program it could not start");
    assert_eq!(
        lines[4],
        format!(
            "{WHAT_TO_DO_LEAD}{}",
            the_what_to_do_part_of_a_program_that_went(&PathBuf::from(program_text))
        ),
        "the system's arm prints the repair for a file that went: {heard}"
    );
    assert_eq!(
        lines[5],
        the_status_part_the_crate_prints(),
        "the system's arm prints the status part: {heard}"
    );
}

/// What:
/// `the_spawn_paths_check_refusal_prints_as_the_checks_refusal_and_names_the_path_once` reads what a start hands back
/// when its check refuses the program the lookup chose,
/// and the line the spawn path prints from it.
/// Why:
/// The spawn path turned the check's answer into a system error and printed it as the kernel's refusal,
/// which named the path twice and offered a repair the state does not have
/// (`package/cargo-shadow/cli/doc/second-pass-read-of-0.1.5-alpha.37-and-alpha.38-of-2026-12-07.md`,
/// L-1:
/// `cargo-shadow: could not start <P>: <P> cannot be opened (...)`).
/// No fixture holds the instant a path is swapped open,
/// so the refusal is read from the start itself,
/// on a path that is gone.
#[test]
fn the_spawn_paths_check_refusal_prints_as_the_checks_refusal_and_names_the_path_once() {
    let folder: tempfile::TempDir = scratch();
    // What:     A path in this control's own folder that nothing was written at.
    // Why:      The check's open is what fails, which is the refusal shape this control is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program: string = path.join(folder.path, 'cargo');
    // ```
    let program: PathBuf = folder.path().join("cargo");
    // What:     `crate::shim::run_program(&program, &[], None)` is the spawn path's own start, with no arguments and no
    //           guard value, and `.expect_err(..)` keeps the failure it hands back.
    // Why:      That failure is the value the spawn path prints, so what it carries is the state a person meets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error: Error = expectError(runProgram(program, [], undefined));
    // ```
    let error: Error = crate::shim::run_program(&program, &[], None)
        .expect_err("a path nothing stands at is refused before it is started");
    // What:     `crate::refused_start::refused_by_the_system(&program, &error)` prints the whole text the spawn path
    //           prints for this failure and answers the status.
    // Why:      The spawn path's site is that call, so reading it here reads exactly what a person meets.
    //           Its text goes to this process's standard error, which the assertions below do not read: the shape and
    //           the words are read from the print the same call builds, in the control after this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(refusedByTheSystem(program, error), EXEC_FAILED_EXIT_CODE);
    // ```
    assert_eq!(
        crate::refused_start::refused_by_the_system(&program, &error),
        EXEC_FAILED_EXIT_CODE,
        "the spawn path's site answers the status its last line explains"
    );
    // What:     The text that call printed, built again from the same failure, and the path's own spelling counted in it.
    // Why:      The path must stand once: the check's sentence already names it, and the system's shape adds a second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const printed = error.cause instanceof VetRefusal ? printed({ kind: 'the check refused', program, refusal: error.cause }) : printed({ kind: 'the system refused', program, error });
    // assert(countOf(printed, program) === 1);
    // ```
    let printed: String =
        match crate::refused_start::the_start_a_system_error_carries(&program, &error) {
            RefusedStart::RefusedByTheCheck {
                program: chosen,
                refusal,
            } => RefusedStart::RefusedByTheCheck {
                program: chosen,
                refusal,
            }
            .printed(),
            RefusedStart::RefusedByTheSystem {
                program: chosen,
                error: failure,
            } => RefusedStart::RefusedByTheSystem {
                program: chosen,
                error: failure,
            }
            .printed(),
        };
    assert_eq!(
        printed.matches(&program.display().to_string()).count(),
        1,
        "a check's refusal names the path once, and the kernel's shape says it twice: {printed}"
    );
    assert!(
        !printed.contains("could not start "),
        "the check's refusal prints as the check's own state, not as the kernel's: {printed}"
    );
}

/// What:
/// `a_file_the_check_cannot_open_either_way_names_the_program_once_and_keeps_both_answers` reads the whole print of a
/// start whose check was denied on both of its opens.
/// Why:
/// The check's arm prints the program the lookup chose in front of the check's own words,
/// so a path inside those words would say the same file twice in one line (issue 6764).
/// The fixture is the only state that reaches the arm,
/// so the control reads the words the check itself builds rather than a text written here.
#[test]
fn a_file_the_check_cannot_open_either_way_names_the_program_once_and_keeps_both_answers() {
    let folder: tempfile::TempDir = scratch();
    let made: Option<AFileNothingMayOpen> = a_file_nothing_may_open(&folder);
    let fixture: AFileNothingMayOpen = match made {
        Some(present) => present,
        None => {
            eprintln!(
                "a file the check cannot open either way: not run, this account reads a file through a folder that denies the search"
            );
            return;
        }
    };
    let program: &Path = &fixture.program;

    // What:     `vet(program, OsStr::new("cargo"))` is the check the start makes, and `.err().expect(..)` takes the
    //           refusal out of the answer and ends the control if the check accepted the program.
    // Why:      The print under test is built from that refusal, so none of its words are written out here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refusal: VetRefusal = expectError(vet(program, 'cargo'));
    // ```
    let refusal: VetRefusal = vet(program, OsStr::new("cargo"))
        .err()
        .expect("both of the check's opens are refused");
    // What:     `RefusedStart::RefusedByTheCheck { program, refusal }` is the shape the spawn path prints when its
    //           check refused the program, and `.printed()` is the whole text a person reads for it.
    // Why:      That shape and that call are what the start sites use, so the control reads the same words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const printed: string = { kind: 'the check refused', program, refusal }.printed();
    // ```
    let printed: String = RefusedStart::RefusedByTheCheck {
        program,
        refusal: &refusal,
    }
    .printed();
    let lines: Vec<&str> = printed.lines().collect();

    // What:     the expected first line, built from the program's path and the answer each open of the check gives,
    //           with `Permission denied (os error 13)` being the system's own text for `EACCES`.
    // Why:      A word for word expectation is what catches a path printed twice, since a `contains` check passes on
    //           the duplicated line as well (issue 6764).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = `cargo-shadow: the check could not open ${program}: the file cannot be opened either way (Permission denied (os error 13); by path only: Permission denied (os error 13))`;
    // ```
    let first: String = format!(
        "cargo-shadow: the check could not open {}: the file cannot be opened either way (Permission denied (os error 13); by path only: Permission denied (os error 13))",
        program.display()
    );
    assert_eq!(
        lines.first().copied(),
        Some(first.as_str()),
        "the check's arm names the program once and keeps both answers: {printed}"
    );
    // What:     `.matches(spelled.as_str()).count()` counts the program's path in the whole print, which has to be one.
    // Why:      The repair part for a denied file is a sentence about modes and names no path, so a second occurrence
    //           would be the check's own words naming the file the cause already names.
    let spelled: String = program.display().to_string();
    assert_eq!(
        printed.matches(spelled.as_str()).count(),
        1,
        "the print names the program once: {printed}"
    );
    assert_eq!(
        printed.matches("Permission denied").count(),
        2,
        "the print keeps the answer of the open as a file and the answer of the open by path only: {printed}"
    );
}

/// What:
/// `a_start_where_everything_stands_says_so_and_failed_again` reads the repair line for a start whose program,
/// loader and working folder all stand.
/// Why:
/// The old sentence named a loader that was there;
/// the repair has to say that all three stand and the start failed again.
#[test]
fn a_start_where_everything_stands_says_so_and_failed_again() {
    let program: PathBuf = std::env::current_exe().expect("this test program's own path");
    let cwd: PathBuf = std::env::current_dir().expect("this test program's working folder");
    let printed: String = RefusedStart::RefusedByTheSystem {
        program: &program,
        error: &Error::from_raw_os_error(NO_SUCH_FILE),
    }
    .printed();
    assert_eq!(
        the_repair_of(&printed),
        the_what_to_do_part_of_a_start_whose_things_all_stand(&program, &cwd),
        "the arm where everything stands says so and that the start failed again: {printed}"
    );
}
