//! The unit tests of the line a refused start prints:
//! what the system's own answer for a program that could not be opened says,
//! and what the sentence about a shadow says.
//! The test program itself links this crate,
//! so it carries the identity and is the shadow-shaped fixture.
//! Every state here is one no fixture can hold open for a run of the built binary:
//! a candidate swapped for a shadow or removed between the search and the check,
//! a folder whose search bit denies the check's own open,
//! and a system answer this crate has no sentence of its own for,
//! such as `EMFILE`,
//! with the one real `ENOEXEC` held at the boundary instead
//! (`tests/what_a_refused_start_says.rs`).
//! A run of the built binary meets the first two as status `127` instead:
//! the search passes over a path where nothing stands,
//! a folder,
//! a file this account may not execute,
//! and a file that is or leads to a shadow (issue 6754,
//! issue 6752),
//! so the check only ever sees a candidate the search handed on,
//! and the refusal needs the instant between the two that a test cannot hold open.
//! Each sentence is read here from the function that builds it,
//! on a refusal or a system error built for the state.

/// Imports the borrowed operating-system text type,
/// which carries the name a tool is started under
/// (its sibling `String` only holds valid UTF-8).
use std::ffi::OsStr;
/// Imports the file-system module,
/// which writes the fixture scripts these controls start.
/// Why:
/// Both controls are about a file the kernel refuses to start,
/// so each test makes the file itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;
/// Imports the trait that adds `from_mode` to a set of permissions,
/// which is how a fixture gets its execute bits.
/// Why:
/// A script only starts when a user may run it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // chmodSync(path, 0o755).
/// ```
use std::os::unix::fs::PermissionsExt;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the line a start's own failure is given,
/// which chooses its sentence by the error's kind and by what the program holds.
use crate::refused_start::describe_failed_start;
/// Imports the line under test.
use crate::refused_start::describe_refused_start;
/// Imports the shape a failed start carries,
/// and the call that builds the three parts from it.
/// Why:
/// `run_program` answers one shape or the other,
/// and that call is how the check's message stays apart from the system's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StartRefusal, describeStartRefusal } from './refused_start';
/// ```
use crate::refused_start::{
    StartRefusal,
    describe_start_refusal,
};
/// Imports the folder a test states for the name its start is made in,
/// and the call that states it.
use crate::shadow_identity::start_name_directory::{
    RootChoice,
    use_root_for_test,
};
/// Imports the two shapes a refusal comes in,
/// and the check that answers with one.
use crate::shadow_identity::{
    VetRefusal,
    vet,
};
/// Imports the fixture that makes both of the check's opens fail,
/// and the guard that gives the folder its search bit back.
/// Why:
/// A folder that denies the search is the only state in which the open by path only is denied as well,
/// so the arm about a file this account may not open is reached from a real refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AFileNothingMayOpen, aFileNothingMayOpen } from './shadow_identity_tests';
/// ```
use crate::shadow_identity_tests::{
    AFileNothingMayOpen,
    a_file_nothing_may_open,
};
/// Imports the start of a tool the check accepted,
/// which answers the system's own error for a file it could not start.
use crate::shim::run_program;
/// Imports the scratch directories.
use crate::test_scratch::scratch;

/// What:
/// `const THE_PARTS_OF_A_REFUSED_START: usize = 3;` is how many lines a refused start prints:
/// the cause,
/// what to do,
/// and what the exit status means
/// (`usize` is the unsigned integer wide enough to hold a count on this platform;
/// the siblings `u32` and `u16` hold three too,
/// and `usize` is what a list's length answers).
/// Why:
/// Every control in this file that reads a message reads those three parts,
/// and a message with one of them missing is the defect issue 6755 names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PARTS_OF_A_REFUSED_START = 3;
/// ```
const THE_PARTS_OF_A_REFUSED_START: usize = 3;

/// What:
/// `fn parts_of(message: &str) -> Vec<String>` splits one message into its lines,
/// in order.
/// Why:
/// The three parts are three lines,
/// and a control reads each part by its position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const partsOf = (message: string): string[] => { const parts: string[] = []; for (const line of message.split('\n')) if (line !== '') parts.push(line); return parts; };
/// ```
fn parts_of(message: &str) -> Vec<String> {
    // What:     `Vec::new()` starts an empty growable list of text, which the loop fills one line at a time.
    // Why:      The lines are read by position, so a trailing newline must not add an empty part.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts: string[] = [];
    // ```
    let mut parts: Vec<String> = Vec::new();
    for line in message.lines() {
        // What:     `.to_string()` copies the borrowed line into text this list owns.
        // Why:      The message is built here and its lines are read after it is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // parts.push(line);
        // ```
        parts.push(line.to_string());
    }
    // What:     `parts` is this call's answer.
    // Why:      The caller reads the three parts by position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parts;
    // ```
    return parts;
}

/// The running test program,
/// which carries the identity because it links this crate.
fn test_program() -> PathBuf {
    return std::env::current_exe().expect("the test program's own path");
}

/// What:
/// `a_refused_start_that_is_a_shadow_says_which_shadow_it_found` reads the three parts a start refused for a shadow
/// prints.
/// Why:
/// This control stands in for its state:
/// the search passes over a candidate that is or leads to a shadow,
/// so only a swap between that search and the check reaches this arm,
/// and a fixture cannot hold that instant open.
/// The sentence is read from the function that builds it,
/// on a refusal the check itself answered for the test program.
#[test]
fn a_refused_start_that_is_a_shadow_says_which_shadow_it_found() {
    let shadow: PathBuf = test_program();
    let refusal = vet(&shadow, OsStr::new("pnpm"))
        .err()
        .expect("the test program is a shadow");
    // What:     `describe_refused_start(&shadow, &refusal)` builds the message from the refusal itself, so the arm is
    //           chosen by the shape the check answered with, never by a text that lost it.
    // Why:      A shadow's sentence is not the system's words, and only the refusal says which of the two it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = describeRefusedStart(shadow, refusal);
    // ```
    let line: String = describe_refused_start(&shadow, &refusal);

    // What:     The line names the program once, the shadow the file is, and that it was not started.
    // Why:      A person reading it must be able to tell a shadow from a program fault without the source.
    assert!(line.starts_with("pnpm-shadow: could not start "), "{line}");
    assert!(line.contains(&shadow.display().to_string()), "{line}");
    assert!(line.contains("is or leads to"), "{line}");
    assert!(line.contains("a shadow"), "{line}");
    assert!(line.contains("so it was not started"), "{line}");
    // What:     The second part says what to do about a program on `PATH` that is or leads to a shadow, and the third
    //           says what the status means (issue 6755).
    // Why:      A person who meets this arm has a `PATH` to change, and the system's kind names no repair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain('pnpm-shadow: what to do: put the real `pnpm` before the shadows on PATH');
    // expect(line).toContain('pnpm-shadow: exit status: ');
    // ```
    assert!(
        line.contains("pnpm-shadow: what to do: put the real `pnpm` before the shadows on PATH"),
        "the message does not say what to do about the shadow on PATH: {line}"
    );
    assert!(
        line.contains("pnpm-shadow: exit status: "),
        "the message does not say what its exit status means: {line}"
    );
    assert!(
        line.contains("nothing of pnpm ran"),
        "the message does not say that pnpm never ran: {line}"
    );
}

#[test]
fn a_refused_start_that_could_not_be_opened_keeps_the_systems_own_answer_and_its_kind() {
    let folder: tempfile::TempDir = scratch();
    let missing: PathBuf = folder.path().join("no-such-pnpm");
    let refusal = vet(&missing, OsStr::new("pnpm"))
        .err()
        .expect("a missing program is refused");

    // What:     `VetRefusal::NotOpened { error }` is the arm for a program the system would not open; the match
    //           borrows the error out of the refusal, so the refusal itself is still there for the message below.
    // Why:      The test reads the system's error itself rather than a text that lost it, and the message is built from
    //           the whole refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error: Error = refusal.kind === 'not-opened' ? refusal.error : panic(refusal.sentence);
    // ```
    let error: &std::io::Error = match &refusal {
        VetRefusal::NotOpened {
            error,
        } => error,
        VetRefusal::LeadsToShadow {
            sentence,
        } => panic!("a missing program is not a shadow: {sentence}"),
    };
    // What:     `error.kind()` is the system's own classification, and `NotFound` is the one a program that is gone
    //           answers.
    // Why:      A caller chooses a message or a retry by it; a text with no kind cannot be told from any other refusal.
    assert_eq!(std::io::ErrorKind::NotFound, error.kind());
    // What:     The message names the program and the system's words, so the reader knows which file and what
    //           happened.
    // Why:      No fixture reaches this arm: the search passes over a path where nothing stands and ends at status 127
    //           with the entry it passed over, so only a file the search found and that went before this open reaches
    //           the sentence, which is the instant an install or an upgrade replacing it opens and no fixture can hold
    //           open.
    let line: String = describe_refused_start(&missing, &refusal);
    let parts: Vec<String> = parts_of(&line);
    assert_eq!(parts.len(), THE_PARTS_OF_A_REFUSED_START, "{line}");
    assert_eq!(
        parts[0],
        format!(
            "pnpm-shadow: could not start {}: No such file or directory (os error 2)",
            missing.display()
        ),
        "{line}"
    );
    // What:     The second part says the path was found a moment ago and how the command goes on, and the third says
    //           what the status means (issue 6755).
    // Why:      This control stands in for a race: the search found the path and the check then found nothing, which a
    //           fixture cannot hold open, so the sentence is read from the function that builds it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parts[1]).toContain('the search found this path a moment ago');
    // expect(parts[2]).toContain('nothing of pnpm ran');
    // ```
    assert!(
        parts.get(1).is_some_and(|part| {
            return part.contains("the search found this path a moment ago");
        }),
        "the message does not say what to do about a program that went: {line}"
    );
    assert!(
        parts.get(2).is_some_and(|part| {
            return part.contains("nothing of pnpm ran");
        }),
        "the message does not say what its exit status means: {line}"
    );
}

#[test]
fn a_failed_start_of_a_script_whose_interpreter_is_missing_says_the_file_is_there() {
    let folder: tempfile::TempDir = scratch();
    let script: PathBuf = folder.path().join("pnpm");
    // What:     The fixture of issue 6753: a script whose first line names an interpreter nothing answers on, with its
    //           execute bits set, so the start is refused for the interpreter and not for the file.
    // Why:      The line under test has to tell this state apart from a program that is really gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.writeFileSync(script, '#!/nonexistent/interpreter\necho it ran\n');
    // fs.chmodSync(script, 0o755);
    // ```
    fs::write(&script, "#!/nonexistent/interpreter\necho it ran\n")
        .expect("write the fixture script");
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).expect("make it executable");

    // What:     `run_program(&script, &[], None)` is the crate's own start of a chosen tool; `.expect_err(...)` takes
    //           what it answered out of it and fails the test if the start succeeded, and the `match` then takes the
    //           system's own error out of the shape a failed start carries.
    // Why:      The error is the kernel's own answer, so the message under test is given the kind and the text a real
    //           start gives it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refused: StartRefusal = expectError(runProgram(script, [], undefined));
    // const error: Error = refused.kind === 'the system refused' ? refused.error : panic(refused);
    // ```
    let refused: StartRefusal =
        run_program(&script, &[], None).expect_err("the interpreter is not there");
    let error: std::io::Error = match refused {
        StartRefusal::RefusedByTheSystem {
            error,
        } => error,
        StartRefusal::RefusedByTheCheck {
            refusal: check_refusal,
        } => {
            panic!("the check refused a program it accepted: {check_refusal:?}");
        }
    };
    // What:     `error.kind()` is the family the start failed with, and `NotFound` is the one `execve` answers for a
    // missing interpreter as well as for a missing file.
    // Why:      The whole defect rests on that one kind covering two states.
    assert_eq!(std::io::ErrorKind::NotFound, error.kind());

    let line: String = describe_failed_start(&script, &error);

    // What:     The line names the script, says it exists and is executable, quotes its first line, and says what
    //           repairs it.
    // Why:      Issue 6753: a person told the file does not exist has no repair in front of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain('the file exists and is executable');
    // expect(line).toContain('#!/nonexistent/interpreter');
    // expect(line).not.toContain('No such file or directory');
    // ```
    assert!(
        line.starts_with(&format!(
            "pnpm-shadow: could not start {}: ",
            script.display()
        )),
        "{line}"
    );
    assert!(line.contains("the file exists and is executable"), "{line}");
    assert!(line.contains("#!/nonexistent/interpreter"), "{line}");
    assert!(
        line.contains("name an interpreter that is there on that line"),
        "{line}"
    );
    assert!(!line.contains("No such file or directory"), "{line}");
}

#[test]
fn a_program_that_is_really_gone_still_reads_as_a_program_that_is_gone() {
    let folder: tempfile::TempDir = scratch();
    let missing: PathBuf = folder.path().join("no-such-pnpm");
    let refusal = vet(&missing, OsStr::new("pnpm"))
        .err()
        .expect("a missing program is refused");

    // What:     `VetRefusal::NotOpened { error }` is the arm for a program the system would not open.
    // Why:      The test reads the system's error itself, kind and text together, rather than a text that lost them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error: Error = refusal.kind === 'not-opened' ? refusal.error : panic(refusal.sentence);
    // ```
    let error: std::io::Error = match refusal {
        VetRefusal::NotOpened {
            error,
        } => error,
        VetRefusal::LeadsToShadow {
            sentence,
        } => panic!("a missing program is not a shadow: {sentence}"),
    };
    // What:     `error.kind()` is the system's own classification, and `NotFound` is the one a gone program answers.
    // Why:      The new sentence is chosen by that kind, so this control has to know which one it holds.
    assert_eq!(std::io::ErrorKind::NotFound, error.kind());
    // What:     `describe_failed_start(&missing, &error)` is the message a start's own failure is given.
    // Why:      This is the control against renaming every failure: a program that is really gone keeps the system's
    // sentence, and the message about an interpreter must not swallow it.
    let line: String = describe_failed_start(&missing, &error);
    let parts: Vec<String> = parts_of(&line);
    assert_eq!(parts.len(), THE_PARTS_OF_A_REFUSED_START, "{line}");
    assert_eq!(
        parts[0],
        format!(
            "pnpm-shadow: could not start {}: No such file or directory (os error 2)",
            missing.display()
        ),
        "{line}"
    );
    // What:     The second part says how the command goes on and the third says what the status means (issue 6755).
    // Why:      This control stands in for a race: the search found the path and the start then found nothing, which a
    //           fixture cannot hold open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parts[1]).toContain('the search found this path a moment ago');
    // expect(parts[1]).toContain('install the real `pnpm` again');
    // expect(parts[2]).toContain('nothing of pnpm ran');
    // ```
    assert!(
        parts[1].contains("the search found this path a moment ago"),
        "the message does not say what to do about a program that went: {line}"
    );
    assert!(
        parts[1].contains("install the real `pnpm` again"),
        "the message does not name the repair of a missing program: {line}"
    );
    assert!(
        parts[2].contains("nothing of pnpm ran"),
        "the message does not say what its exit status means: {line}"
    );
}

/// What:
/// `a_file_this_account_may_not_open_names_the_program_once_and_keeps_both_answers` reads the three parts a start the
/// check refused to open prints,
/// for the state where both of the check's opens were denied.
/// Why:
/// Both of the check's opens fail when a folder on the way denies the search,
/// which the search cannot reach a candidate behind but a test can make,
/// so this control runs against the arm the check really answers with rather than against a text written here.
/// The first part is expected word for word:
/// it names the program once,
/// as the prefix's own path,
/// and it keeps both of the system's answers (issue 6764).
#[test]
fn a_file_this_account_may_not_open_names_the_program_once_and_keeps_both_answers() {
    let folder: tempfile::TempDir = scratch();
    let made: Option<AFileNothingMayOpen> = a_file_nothing_may_open(&folder);
    let fixture: AFileNothingMayOpen = match made {
        Some(present) => present,
        None => {
            eprintln!(
                "a file this account may not open: not run, this account reads a file through a folder that denies the search"
            );
            return;
        }
    };
    let program: &Path = &fixture.program;

    // What:     `vet(program, OsStr::new("pnpm"))` is the check the start makes, and `.err().expect(...)` takes the
    //           refusal out of the answer it gives and ends the control if the check accepted the program.
    // Why:      The refusal is what the message is built from, so nothing about the text is written out here.
    let refusal: VetRefusal = vet(program, OsStr::new("pnpm"))
        .err()
        .expect("both of the check's opens are refused");

    let line: String = describe_refused_start(program, &refusal);
    let parts: Vec<String> = parts_of(&line);
    assert_eq!(parts.len(), THE_PARTS_OF_A_REFUSED_START, "{line}");
    // What:     the expected first part, built from the program's path and the answer each open of the check gives,
    //           with `Permission denied (os error 13)` being the system's own text for `EACCES`.
    // Why:      A word for word expectation is the only reading that catches a path printed twice: a `contains` check
    //           passes on the duplicated line as well (issue 6764).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = `pnpm-shadow: could not start ${program}: the file cannot be opened either way (Permission denied (os error 13); by path only: Permission denied (os error 13))`;
    // ```
    let first: String = format!(
        "pnpm-shadow: could not start {}: the file cannot be opened either way (Permission denied (os error 13); by path only: Permission denied (os error 13))",
        program.display()
    );
    assert_eq!(
        parts[0], first,
        "the first part names the program once and keeps both answers: {line}"
    );
    assert!(
        parts[1].contains("ls -ld"),
        "the second part does not say how the denying folder is found: {line}"
    );
    assert!(
        parts[2].contains("nothing of pnpm ran"),
        "the message does not say what its exit status means: {line}"
    );
}

/// What:
/// `a_stand_in_for_a_fault_no_arm_names_keeps_the_systems_words_and_says_to_repair_what_it_names` reads the three
/// parts printed for a system answer this crate has no arm of its own for,
/// from both the check's open and the start.
/// Why:
/// This control stands in for those states:
/// a shortage of open files and an input/output error are the answers the issue names as unreachable from a fixture,
/// so the sentences are read from the functions that build them.
/// The number is the system's `EMFILE`,
/// and nothing here claims what a real run of that shortage prints beyond what the system's own text says.
#[test]
fn a_stand_in_for_a_fault_no_arm_names_keeps_the_systems_words_and_says_to_repair_what_it_names() {
    let program: &Path = Path::new("/nonexistent-folder/pnpm");
    // What:     `std::io::Error::from_raw_os_error(libc::EMFILE)` builds the system's own answer for a shortage of open
    //           files, kind and text together, which is the answer this crate has no arm for.
    // Why:      The arm is chosen by that kind, and the message prints that text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error = Object.assign(new Error('Too many open files (os error 24)'), { code: 'EMFILE' });
    // ```
    let error: std::io::Error = std::io::Error::from_raw_os_error(libc::EMFILE);

    let at_the_start: String = describe_failed_start(program, &error);
    let start_parts: Vec<String> = parts_of(&at_the_start);
    assert_eq!(
        start_parts.len(),
        THE_PARTS_OF_A_REFUSED_START,
        "{at_the_start}"
    );
    assert!(
        start_parts[0].contains("Too many open files"),
        "the first part does not keep the system's words: {at_the_start}"
    );
    assert!(
        start_parts[1].contains("read the system's answer above"),
        "the second part does not say which evidence the repair rests on: {at_the_start}"
    );
    assert!(
        start_parts[2].contains("nothing of pnpm ran"),
        "the message does not say what its exit status means: {at_the_start}"
    );

    // What:     The same system answer through the check's own open, as the refusal the check would answer with.
    // Why:      A descriptor shortage reaches the check and the start alike, and both must keep the system's words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const atTheOpen = describeRefusedStart(program, { kind: 'not-opened', error: emfile() });
    // ```
    let at_the_open: String = describe_refused_start(
        program,
        &VetRefusal::NotOpened {
            error: std::io::Error::from_raw_os_error(libc::EMFILE),
        },
    );
    let open_parts: Vec<String> = parts_of(&at_the_open);
    assert_eq!(
        open_parts.len(),
        THE_PARTS_OF_A_REFUSED_START,
        "{at_the_open}"
    );
    assert!(
        open_parts[0].contains("Too many open files"),
        "the first part does not keep the system's words: {at_the_open}"
    );
    assert!(
        open_parts[1].contains("read the system's answer above"),
        "the second part does not say which evidence the repair rests on: {at_the_open}"
    );
}

/// What:
/// `a_start_the_check_refused_and_a_start_the_system_refused_are_told_apart` reads what a failed start answers in each
/// of the two shapes,
/// and the three parts each shape is given.
/// Why:
/// `run_program` answers one shape or the other,
/// and a caller that printed the check's refusal through the sentence for a program fault would offer a repair the
/// state does not have:
/// the shape is what keeps a shadow's message away from the arm written for a kernel answer.
#[test]
fn a_start_the_check_refused_and_a_start_the_system_refused_are_told_apart() {
    let shadow: PathBuf = test_program();
    let refusal = vet(&shadow, OsStr::new("pnpm"))
        .err()
        .expect("the test program is a shadow");
    // What:     `describe_refused_start(&shadow, &refusal)` is the message the check's shape has to produce, built
    //           before the refusal is moved into the value.
    // Why:      The control compares what the value prints with the text built here, rather than trusting that one was
    //           built from the other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = describeRefusedStart(shadow, refusal);
    // ```
    let expected: String = describe_refused_start(&shadow, &refusal);
    // What:     `StartRefusal::RefusedByTheCheck(refusal)` is the shape `run_program` answers for a program the check
    //           refused.
    // Why:      That is the value a caller prints through, so the control reads the path a real start takes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const carried: StartRefusal = { kind: 'the check refused', refusal };
    // ```
    let carried: StartRefusal = StartRefusal::RefusedByTheCheck {
        refusal,
    };
    assert_eq!(
        describe_start_refusal(&shadow, &carried),
        expected,
        "the check's shape is not printed with the message built for it"
    );
    // What:     `std::io::Error::from_raw_os_error(libc::EACCES)` is a system answer with its kind, which is the other
    //           shape a start hands back.
    // Why:      The system's answer must reach the sentence for a program fault, and never the check's message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const systemAnswer: StartRefusal = { kind: 'the system refused', error: permissionDenied() };
    // ```
    let system_answer: StartRefusal = StartRefusal::RefusedByTheSystem {
        error: std::io::Error::from_raw_os_error(libc::EACCES),
    };
    let printed: String = describe_start_refusal(&shadow, &system_answer);
    assert!(
        printed.contains("this account may not run the file"),
        "the system's answer did not reach the sentence for a denied start: {printed}"
    );
    assert!(
        !printed.contains("is or leads to"),
        "a system answer was printed as the check's own refusal: {printed}"
    );
}

#[test]
fn a_program_the_check_accepts_is_started_and_prints_no_line() {
    let real: &Path = Path::new("/usr/bin/true");
    // What: `folder` keeps the scratch directory alive for the whole test, so the folder the start's name is made
    // in stays and the start does not fall back to the descriptor path.
    // Why: dropping it would take its parent away, and `usable_root` passes over a folder whose parent is gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch();
    // useRootForTest({ kind: 'use', folder: join(folder.path, 'start-names') });
    // ```
    let folder = scratch();
    use_root_for_test(Some(RootChoice::Use(folder.path().join("start-names"))));

    // What:     `is_ok()` is the check's "nothing refused".
    // Why:      The line is only for a refusal; a program the check accepts is started and prints nothing of this.
    assert!(
        vet(real, OsStr::new("pnpm")).is_ok(),
        "a real program was refused"
    );
    // What: this thread states no folder again, so no later test of it is told a folder by this one.
    // Why: the choice is this thread's, and a test that reuses the thread must state its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useRootForTest(undefined);
    // ```
    use_root_for_test(None);
}
