//! The unit tests of the line a refused start prints:
//! what the system's own answer for a program that could not be opened says,
//! and what the sentence about a shadow says.
//! The test program itself links this crate,
//! so it carries the identity and is the shadow-shaped fixture.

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
/// Imports the start of a tool the check accepted,
/// which answers the system's own error for a file it could not start.
use crate::shim::run_program;
/// Imports the scratch directories.
use crate::test_scratch::scratch;

/// The running test program,
/// which carries the identity because it links this crate.
fn test_program() -> PathBuf {
    return std::env::current_exe().expect("the test program's own path");
}

#[test]
fn a_refused_start_that_is_a_shadow_says_which_shadow_it_found() {
    let shadow: PathBuf = test_program();
    let refusal = vet(&shadow, OsStr::new("pnpm"))
        .err()
        .expect("the test program is a shadow");
    // What:     `to_string()` is the refusal's one line of text, which is the whole explanation for a shadow.
    // Why:      The line under test is built from it, so the test reads the same words the start prints.
    let cause: String = refusal.to_string();

    let line: String = describe_refused_start(&shadow, &cause);

    // What:     The line names the program once, the shadow the file is, and that it was not started.
    // Why:      A person reading it must be able to tell a shadow from a program fault without the source.
    assert!(line.starts_with("pnpm-shadow: could not start "), "{line}");
    assert!(line.contains(&shadow.display().to_string()), "{line}");
    assert!(line.contains("is or leads to"), "{line}");
    assert!(line.contains("a shadow"), "{line}");
    assert!(line.contains("so it was not started"), "{line}");
}

#[test]
fn a_refused_start_that_could_not_be_opened_keeps_the_systems_own_answer_and_its_kind() {
    let folder: tempfile::TempDir = scratch();
    let missing: PathBuf = folder.path().join("no-such-pnpm");
    let refusal = vet(&missing, OsStr::new("pnpm"))
        .err()
        .expect("a missing program is refused");

    // What:     `VetRefusal::NotOpened { error }` is the arm for a program the system would not open.
    // Why:      The test reads the system's error itself rather than a text that lost it.
    let error: std::io::Error = match refusal {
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
    // What:     The line names the program and the system's words, so the reader knows which file and what happened.
    // Why:      This is the commonest refusal: an install or an upgrade moved the program aside, and the next start
    //           finds nothing.
    let line: String = describe_refused_start(&missing, &error.to_string());
    assert_eq!(
        line,
        format!(
            "pnpm-shadow: could not start {}: No such file or directory (os error 2)",
            missing.display()
        ),
        "{line}"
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
    //           the error out of it and fails the test if the start succeeded.
    // Why:      The error is the kernel's own answer, so the line under test is given the kind and the text a real
    // start gives it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error: Error = expectError(runProgram(script, [], undefined));
    // ```
    let error: std::io::Error =
        run_program(&script, &[], None).expect_err("the interpreter is not there");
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
    // What:     `describe_failed_start(&missing, &error)` is the line a start's own failure is given.
    // Why:      This is the control against renaming every failure: a program that is really gone keeps the system's
    // sentence, and the line about an interpreter must not swallow it.
    let line: String = describe_failed_start(&missing, &error);
    assert_eq!(
        line,
        format!(
            "pnpm-shadow: could not start {}: No such file or directory (os error 2)",
            missing.display()
        ),
        "{line}"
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
