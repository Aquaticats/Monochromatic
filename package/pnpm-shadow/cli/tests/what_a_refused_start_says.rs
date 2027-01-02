//! What:
//! The controls of issue 6755 at the boundary a person meets:
//! a start the kernel refused is reported in three parts,
//! what happened,
//! what to do next,
//! and what the exit status means,
//! and every repair the second part names is one this test then carries out.
//! Why:
//! Every refused start used to end in one line carrying the system's own words and nothing else,
//! so a person whose command stopped was told what the kernel answered and nothing to do about it
//! (`AGENTS.md` tag `DGT`).
//! Every test here starts the built binary in a world of its own,
//! so it holds the bytes a person reads and the status a caller gets,
//! not a function that builds them.
//! The states whose sentence no fixture can reach are held by unit tests beside the sentence
//! (`src/refused_start_tests.rs`),
//! each named as a stand-in for its state.
//! Which arms a fixture reaches,
//! and which it cannot:
//! this file reaches the busy file at both start sites (the exec site and the child site),
//! a script whose interpreter this account may not run at both sites,
//! an executable the kernel will not start at both sites,
//! and a program this shadow may not read at the exec site;
//! `tests/the_line_when_the_interpreter_is_missing.rs` reaches the missing interpreter at both sites and the missing
//! loader at the exec site.
//! No fixture reaches a candidate swapped between the search and the check
//! (a shadow,
//! or a file that went),
//! a folder whose search bit denies the check's own open,
//! or a fault injected into a call,
//! such as `EMFILE`:
//! the search runs before the check,
//! and a path where nothing stands,
//! a folder,
//! a file this account may not execute and a file that is or leads to a shadow are all passed over there,
//! so a run of those states ends at `127`,
//! with the block that names whatever the search passed over,
//! and prints no refusal at all.
//! The executable the kernel will not start is reached at both start sites:
//! either site reads the kernel's `Exec format error` and prints the arm for a system answer this crate has no sentence
//! of its own for.
//! That was the child site's answer alone until issue 6759,
//! because the exec site handed the program to the C library's search,
//! which runs a file the kernel answers `ENOEXEC` for with `/bin/sh`
//! (measured 2026-12-10;
//! the exec site now reaches `execve` itself,
//! `src/shim.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what-a-refused-start-says.ts
//! test('a pnpm held open for writing says what to do and what status 126 means', () => { ... });
//! test('a pnpm whose interpreter this account may not run says what to check', () => { ... });
//! test('a pnpm this shadow may not read says how to make the next line name what is missing', () => { ... });
//! ```

use monochromatic_empty_home as _;

/// Includes the world builder from its own file in this test's folder.
#[path = "what_a_refused_start_says/world.rs"]
mod world;

/// Imports the world builder and the builders of the programs these controls start.
use crate::world::{
    AVanishedShadow,
    PASS_THROUGH_ARGUMENTS,
    RUNNABLE_BUT_UNREADABLE_MODE,
    RUNNABLE_MODE,
    STAND_IN_EXIT_CODE,
    STAND_IN_MARKER,
    START_ARGUMENTS,
    TOOL,
    VERSION_ARGUMENT,
    World,
    a_folder_holding,
    a_program_named,
    a_program_the_kernel_will_not_start,
    a_program_whose_loader_is_missing,
    a_script_naming,
    a_shadow_that_vanished_behind_its_name,
    a_stand_in_for_the_real_tool,
    an_interpreter_this_account_may_not_run,
    make_world,
    run,
    stderr_of,
    stdout_of,
    the_path_of,
};
/// Imports the exit code the shadow answers for a program it found and could not start,
/// so an expectation and the code cannot disagree.
use pnpm_shadow::constants::{
    EXEC_FAILED_EXIT_CODE,
    SHADOWED_NAME,
};
/// The path lookup and the built program's versioned identity.
use pnpm_shadow::own_identity;
use pnpm_shadow::shadow_identity::shadow_behind;
/// Imports the file-system module,
/// which opens the program a test holds open for writing and reads the mode of another.
/// Why:
/// Two of the states here are the mode of a file and one is a file another process is writing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;
/// Imports the helper that sets a file's mode,
/// which is the repair two of these controls carry out.
/// Why:
/// A remedy this shadow prints is only true when running it makes the same command work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // chmodSync(path, 0o755).
/// ```
use std::os::unix::fs::PermissionsExt;
/// Imports the borrowed and owned path types.
/// Why:
/// The subject of every control is a run's three streams and its status,
/// and the program each part names is a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: Node uses one string type for both.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Imports the capture type of a finished child.
/// Why:
/// The helper below takes one run's answer apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Output is SpawnSyncReturns in Node.
/// ```
use std::process::Output;

/// What:
/// `const THE_PARTS_OF_A_REFUSED_START: usize = 3;` is how many lines a refused start prints:
/// the cause,
/// what to do,
/// and what the exit status means
/// (`usize` is the unsigned integer wide enough to hold a count on this platform;
/// the siblings `u32` and `u16` would hold three too,
/// and `usize` is what a list's length answers).
/// Why:
/// A control that read only the first line would pass with the other two missing,
/// which is the whole defect of issue 6755.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PARTS_OF_A_REFUSED_START = 3;
/// ```
const THE_PARTS_OF_A_REFUSED_START: usize = 3;

/// What:
/// `const CAUSE_PREFIX: &str = "pnpm-shadow: could not start ";` is the first part's beginning.
/// Why:
/// Every refused start keeps the shape it had:
/// one line naming the program the search chose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CAUSE_PREFIX = 'pnpm-shadow: could not start ';
/// ```
const CAUSE_PREFIX: &str = "pnpm-shadow: could not start ";

/// What:
/// `const REMEDY_PREFIX: &str = "pnpm-shadow: what to do: ";` is the second part's beginning.
/// Why:
/// It is the shape `chromapm` prints for the same event
/// (`package/chromapm/cli/src/toolchain/launcher/starting_it.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REMEDY_PREFIX = 'pnpm-shadow: what to do: ';
/// ```
const REMEDY_PREFIX: &str = "pnpm-shadow: what to do: ";

/// What:
/// `const STATUS_PREFIX: &str = "pnpm-shadow: exit status: ";` is the third part's beginning.
/// Why:
/// A person reading a stopped command has to learn what the number they see means,
/// and the third part is the only place it is said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATUS_PREFIX = 'pnpm-shadow: exit status: ';
/// ```
const STATUS_PREFIX: &str = "pnpm-shadow: exit status: ";

/// What:
/// `const NOTHING_RAN: &str = "nothing of pnpm ran";` is the promise the third part makes,
/// in the words the crate prints.
/// Why:
/// The control reads that promise as text,
/// so a change of its words fails here rather than passing silently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOTHING_RAN = 'nothing of pnpm ran';
/// ```
const NOTHING_RAN: &str = "nothing of pnpm ran";

/// What:
/// `fn parts_of(stderr: &str) -> Vec<String>` splits one run's standard error into its lines,
/// in order.
/// Why:
/// A refused start prints its three parts as three lines,
/// and every control below reads them by position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const partsOf = (stderr: string): string[] => { const parts: string[] = []; for (const line of stderr.split('\n')) if (line !== '') parts.push(line); return parts; };
/// ```
fn parts_of(stderr: &str) -> Vec<String> {
    // What:     `Vec::new()` starts an empty growable list of text, which the loop fills one line at a time.
    // Why:      The lines are read by position, so an empty last line must not shift them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts: string[] = [];
    // ```
    let mut parts: Vec<String> = Vec::new();
    for line in stderr.lines() {
        // What:     `.to_string()` copies the borrowed line into text this list owns.
        // Why:      The lines outlive the borrowed `stderr` at the call sites that answer them.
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

/// What:
/// `fn the_three_parts(program: &Path, stderr: &str) -> Vec<String>` takes one refusal apart and fails
/// unless it holds exactly the three parts,
/// each with its own beginning,
/// the first of them naming `program`.
/// Why:
/// Every control below reads the same three parts,
/// so the shape is checked once and each test then reads only the words its arm owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theThreeParts = (program: string, stderr: string): string[] => {
///   const parts = stderr.split('\n').filter((line) => line !== '');
///   expect(parts).toHaveLength(3);
///   expect(parts[0].startsWith(`pnpm-shadow: could not start ${program}: `)).toBe(true);
///   ...
///   return parts;
/// };
/// ```
fn the_three_parts(
    program: &Path,
    stderr: &str,
) -> Vec<String> {
    let parts: Vec<String> = parts_of(stderr);
    // What:     `assert_eq!(parts.len(), THE_PARTS_OF_A_REFUSED_START, ...)` fails the test when the run printed
    //           another number of lines, and shows the whole standard error when it does.
    // Why:      A missing part is the defect this issue names, so the count is the first thing each control reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parts).toHaveLength(THE_PARTS_OF_A_REFUSED_START);
    // ```
    assert_eq!(
        parts.len(),
        THE_PARTS_OF_A_REFUSED_START,
        "the refused start did not print its three parts: {stderr}"
    );
    let first: String = format!("{CAUSE_PREFIX}{}: ", program.display());
    assert!(
        parts[0].starts_with(&first),
        "the first part does not begin with `{first}`: {stderr}"
    );
    assert!(
        parts[1].starts_with(REMEDY_PREFIX),
        "the second part does not begin with `{REMEDY_PREFIX}`: {stderr}"
    );
    assert!(
        parts[2].starts_with(STATUS_PREFIX),
        "the third part does not begin with `{STATUS_PREFIX}`: {stderr}"
    );
    assert!(
        parts[2].contains(NOTHING_RAN),
        "the third part does not say that pnpm never ran: {stderr}"
    );
    // What:     `u32::to_string` of the constant is the number the third part has to carry.
    // Why:      A person reads that number and compares it with `$?`, so it is read from the constant the code exits
    //           with rather than from a literal here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parts[2]).toContain(String(EXEC_FAILED_EXIT_CODE));
    // ```
    let status_text: String = EXEC_FAILED_EXIT_CODE.to_string();
    assert!(
        parts[2].contains(&status_text),
        "the third part does not name the status {status_text}: {stderr}"
    );
    // What:     `parts` is this call's answer; it is moved out here because nothing below reads it.
    // Why:      Each test then reads the words its own arm owns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parts;
    // ```
    return parts;
}

#[test]
fn a_pnpm_held_open_for_writing_is_told_to_let_the_write_end_and_that_the_start_never_ran() {
    let world: World = make_world();
    let entry: PathBuf = a_folder_holding("entry-held-open", &world.root);
    let program: PathBuf = a_stand_in_for_the_real_tool(&entry);
    let mut path: Vec<PathBuf> = the_path_of(&world);
    path.push(entry);
    // What:     `fs::OpenOptions::new().write(true).open(&program)` opens the program for writing and keeps the open
    //           file in `writer`, which is what another process writing it looks like to the kernel.
    // Why:      The kernel refuses to start a file that is open for writing, and the sentence a person reads for that
    //           state has to say so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const writer = fs.openSync(program, 'r+');
    // ```
    let writer: fs::File = fs::OpenOptions::new()
        .write(true)
        .open(&program)
        .expect("hold the program open for writing");

    // What:     The loop runs both start sites: the one that replaces the shadow with the tool, and the one that starts
    //           it as a child.
    // Why:      A control over one of them would pass with the other left carrying the system's words alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const arguments of START_ARGUMENTS) { ... }
    // ```
    for arguments in START_ARGUMENTS {
        let output: Output = run(&world, &path, arguments);
        let stderr: String = stderr_of(&output);
        let parts: Vec<String> = the_three_parts(&program, &stderr);

        // What:     `Some(EXEC_FAILED_EXIT_CODE)` is the status a shell answers for a program it found and could not
        //           start (126), and the third part says what that number means.
        // Why:      The number and the sentence have to agree, and the caller sees only the number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(output.status).toBe(EXEC_FAILED_EXIT_CODE);
        // ```
        assert_eq!(
            output.status.code(),
            Some(EXEC_FAILED_EXIT_CODE),
            "{stderr}"
        );
        assert!(
            parts[0].contains("Text file busy (os error 26)"),
            "the first part does not carry the system's own answer: {stderr}"
        );
        assert!(
            parts[0].contains("open for writing"),
            "the first part does not say what the refusal proves: {stderr}"
        );
        assert!(
            parts[1].contains("wait for the write"),
            "the second part does not say to let the write end: {stderr}"
        );
        assert!(
            parts[1].contains("run the command again"),
            "the second part does not say how the command goes on: {stderr}"
        );
        assert!(
            !stdout_of(&output).contains(STAND_IN_MARKER),
            "the real tool ran although the kernel refused the start: {}",
            stdout_of(&output)
        );
    }

    // What:     `.drop(writer)` ends this test's own write, which is the repair the second part names.
    // Why:      A remedy is only true when carrying it out makes the same command work, and this is that run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.closeSync(writer);
    // ```
    drop(writer);
    let after_the_write: Output = run(&world, &path, PASS_THROUGH_ARGUMENTS);
    let after_stderr: String = stderr_of(&after_the_write);
    // What:     `Some(STAND_IN_EXIT_CODE)` and the stand-in's own line say the program itself ran.
    // Why:      That is what a person following the sentence has to see.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(afterTheWrite.status).toBe(STAND_IN_EXIT_CODE);
    // expect(afterTheWrite.stdout).toContain(STAND_IN_MARKER);
    // ```
    assert_eq!(
        after_the_write.status.code(),
        Some(STAND_IN_EXIT_CODE),
        "{after_stderr}"
    );
    assert!(
        stdout_of(&after_the_write).contains(STAND_IN_MARKER),
        "the program did not run once the write ended: {}",
        stdout_of(&after_the_write)
    );
    assert!(
        after_stderr.is_empty(),
        "a working start met a line meant for a refused one: {after_stderr}"
    );
}

#[test]
fn a_pnpm_whose_interpreter_this_account_may_not_run_is_told_what_to_check_and_the_repair_works() {
    let world: World = make_world();
    let interpreter: PathBuf = an_interpreter_this_account_may_not_run(&world.root);
    let entry: PathBuf = a_folder_holding("entry-denied", &world.root);
    let program: PathBuf = a_program_named(
        &entry,
        &a_script_naming(&format!("#!{}", interpreter.display())),
        RUNNABLE_MODE,
    );
    let mut path: Vec<PathBuf> = the_path_of(&world);
    path.push(entry);

    for arguments in START_ARGUMENTS {
        let output: Output = run(&world, &path, arguments);
        let stderr: String = stderr_of(&output);
        let parts: Vec<String> = the_three_parts(&program, &stderr);

        assert_eq!(
            output.status.code(),
            Some(EXEC_FAILED_EXIT_CODE),
            "{stderr}"
        );
        assert!(
            parts[0].contains("Permission denied (os error 13)"),
            "the first part does not carry the system's own answer: {stderr}"
        );
        // What:     The second part has to name the two files a `Permission denied` can be about, and the repair for
        //           each, because the system's answer names neither.
        // Why:      The state here is a mode, and the sentence is the whole of what a person has to go on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(parts[1]).toContain('chmod u+x');
        // expect(parts[1]).toContain('the interpreter its first line names');
        // expect(parts[1]).toContain('noexec');
        // ```
        assert!(
            parts[1].contains("chmod u+x"),
            "the second part does not name the repair of a mode: {stderr}"
        );
        assert!(
            parts[1].contains("the interpreter its first line names"),
            "the second part does not name the interpreter of a script: {stderr}"
        );
        assert!(
            parts[1].contains("noexec"),
            "the second part does not name the file system that refuses every program: {stderr}"
        );
    }

    // What:     `fs::set_permissions(&interpreter, ...RUNNABLE_MODE)` is the repair carried out on the file this
    //           state's denial is about.
    // Why:      A remedy is only true when running it makes the same command work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(interpreter, RUNNABLE_MODE);
    // ```
    fs::set_permissions(&interpreter, fs::Permissions::from_mode(RUNNABLE_MODE))
        .expect("give the interpreter its runnable mode");
    let after_the_repair: Output = run(&world, &path, PASS_THROUGH_ARGUMENTS);
    let after_stderr: String = stderr_of(&after_the_repair);
    // What:     The interpreter's own line on standard output says the program this account may now run is the one the
    //           first line named.
    // Why:      The start that failed now happens, which is the whole claim of the second part.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(afterTheRepair.status).toBe(0);
    // expect(afterTheRepair.stdout).toContain(INTERPRETER_MARKER);
    // ```
    assert_eq!(after_the_repair.status.code(), Some(0), "{after_stderr}");
    assert!(
        stdout_of(&after_the_repair).contains("interpreter-ran"),
        "the interpreter the first line names did not run: {}",
        stdout_of(&after_the_repair)
    );
    assert!(
        after_stderr.is_empty(),
        "a working start met a line meant for a refused one: {after_stderr}"
    );
}

#[test]
fn a_pnpm_this_shadow_may_not_read_is_told_how_the_next_line_names_what_is_missing() {
    let world: World = make_world();
    let entry: PathBuf = a_folder_holding("entry-unreadable", &world.root);
    let program: PathBuf = a_program_whose_loader_is_missing(&entry, RUNNABLE_BUT_UNREADABLE_MODE);
    let mut path: Vec<PathBuf> = the_path_of(&world);
    path.push(entry);

    let output: Output = run(&world, &path, PASS_THROUGH_ARGUMENTS);
    let stderr: String = stderr_of(&output);
    let parts: Vec<String> = the_three_parts(&program, &stderr);

    assert_eq!(
        output.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "{stderr}"
    );
    assert!(
        parts[0].contains("what it needs cannot be named"),
        "the first part does not say what the shadow could not do: {stderr}"
    );
    assert!(
        parts[0].contains("reading its first line answered Permission denied (os error 13)"),
        "the first part does not carry the read's own answer: {stderr}"
    );
    // What:     The second part names the mode repair first and the install second, because the mode alone only lets the
    //           next line name the missing file.
    // Why:      A sentence that offered `chmod u+r` as the whole repair would send a person to a mode that leaves the
    //           command failing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parts[1]).toContain('chmod u+r');
    // expect(parts[1]).toContain('install the real `pnpm` again');
    // ```
    assert!(
        parts[1].contains("chmod u+r"),
        "the second part does not name the mode that lets the hint be read: {stderr}"
    );
    assert!(
        parts[1].contains("install the real `pnpm` again"),
        "the second part does not name the repair of the start itself: {stderr}"
    );

    // What:     `fs::set_permissions(&program, ...RUNNABLE_MODE)` gives the file back its read bit, which the second
    //           part names as the step that lets the line say what is missing.
    // Why:      The sentence promises a better line, and this is the run that has to print it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(program, RUNNABLE_MODE);
    // ```
    fs::set_permissions(&program, fs::Permissions::from_mode(RUNNABLE_MODE))
        .expect("give the program its readable mode");
    let after_the_read: Output = run(&world, &path, PASS_THROUGH_ARGUMENTS);
    let after_stderr: String = stderr_of(&after_the_read);
    assert_eq!(
        after_the_read.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "{after_stderr}"
    );
    assert!(
        after_stderr.contains("the loader it was built to need is not there"),
        "the line does not name the missing file once the program may be read: {after_stderr}"
    );
}

/// What:
/// `fn an_executable_the_kernel_will_not_start_is_told_to_read_the_systems_answer()` reaches the arm for a system
/// answer this crate has no sentence of its own for,
/// through the built binary at the child site:
/// the `pnpm` on `PATH` is a file this account may read and run whose bytes are no program,
/// and the kernel answers `Exec format error`.
/// Why:
/// The arm was held only by a unit test with a `EMFILE` built by hand,
/// and a fixture reaches a real `ENOEXEC` without a mount and without a fault injected into a call,
/// so the words a person reads for it had no control at the boundary.
/// The status and the three parts are read here,
/// and the second part is the one that says which evidence the repair rests on.
#[test]
fn an_executable_the_kernel_will_not_start_is_told_to_read_the_systems_answer() {
    let world: World = make_world();
    let entry: PathBuf = a_folder_holding("entry-no-program", &world.root);
    let program: PathBuf = a_program_the_kernel_will_not_start(&entry);
    let mut path: Vec<PathBuf> = the_path_of(&world);
    path.push(entry);

    let output: Output = run(&world, &path, &[VERSION_ARGUMENT]);
    let stderr: String = stderr_of(&output);
    let parts: Vec<String> = the_three_parts(&program, &stderr);

    assert_eq!(
        output.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "{stderr}"
    );
    // What:     The first part keeps the kernel's own words for `ENOEXEC`, which name neither a mode nor a folder.
    // Why:      The arm has no cause of its own, so the system's answer is the whole evidence a person has.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parts[0]).toContain('Exec format error (os error 8)');
    // ```
    assert!(
        parts[0].contains("Exec format error (os error 8)"),
        "the first part does not carry the system's own answer: {stderr}"
    );
    // What:     The second part sends the reader to that answer and names the file system the program stands on.
    // Why:      This arm's repair cannot be more specific than the answer it rests on, and the path is what a person
    //           inspects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parts[1]).toContain("read the system's answer above");
    // expect(parts[1]).toContain(program);
    // ```
    assert!(
        parts[1].contains("read the system's answer above"),
        "the second part does not say which evidence the repair rests on: {stderr}"
    );
    assert!(
        parts[1].contains(&program.display().to_string()),
        "the second part does not name the program it is about: {stderr}"
    );
    assert!(
        !stdout_of(&output).contains(STAND_IN_MARKER),
        "the real tool ran although the kernel refused the start: {}",
        stdout_of(&output)
    );
}

/// What:
/// `fn the_pass_through_site_reports_an_executable_the_kernel_will_not_start()` runs the same file at the start site
/// that replaces the shadow with pnpm,
/// and reads the same three parts the child site prints.
/// Why:
/// The site used to hand the program to the C library's search,
/// which runs a file the kernel answers `ENOEXEC` for with `/bin/sh`,
/// so a person read the shell's own line and the shadow's status was never the one for a start it could not make
/// (measured 2026-12-10).
/// Issue 6759 decided both sites refuse such a file the same way,
/// with the kernel's `Exec format error` and status `126`,
/// so this control is what holds the start site that takes the shadow's process away.
#[test]
fn the_pass_through_site_reports_an_executable_the_kernel_will_not_start() {
    let world: World = make_world();
    let entry: PathBuf = a_folder_holding("entry-no-program", &world.root);
    let program: PathBuf = a_program_the_kernel_will_not_start(&entry);
    let mut path: Vec<PathBuf> = the_path_of(&world);
    path.push(entry);

    let output: Output = run(&world, &path, PASS_THROUGH_ARGUMENTS);
    let stderr: String = stderr_of(&output);
    let parts: Vec<String> = the_three_parts(&program, &stderr);

    assert_eq!(
        output.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "{stderr}"
    );
    // What:     The first part keeps the kernel's own words for `ENOEXEC`, which name neither a mode nor a folder.
    // Why:      The start site now reaches `execve`, so that answer returns to the shadow instead of becoming a shell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parts[0]).toContain('Exec format error (os error 8)');
    // ```
    assert!(
        parts[0].contains("Exec format error (os error 8)"),
        "the first part does not carry the system's own answer: {stderr}"
    );
    // What:     The second part is the arm for an answer this crate has no sentence of its own for, and it sends the
    //           reader to that answer and names the program.
    // Why:      Both sites now print this sentence, so a person reading either one is sent to the same evidence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parts[1]).toContain("read the system's answer above");
    // expect(parts[1]).toContain(program);
    // ```
    assert!(
        parts[1].contains("read the system's answer above"),
        "the second part does not say which evidence the repair rests on: {stderr}"
    );
    assert!(
        parts[1].contains(&program.display().to_string()),
        "the second part does not name the program it is about: {stderr}"
    );
    assert!(
        !stdout_of(&output).contains(STAND_IN_MARKER),
        "the real tool ran although the kernel refused the start: {}",
        stdout_of(&output)
    );
}

/// Check the same refusal in the pass-through and captured-output commands.
/// No timing window is needed between searching PATH and opening the candidate.
#[test]
fn a_pnpm_that_is_a_shadow_behind_a_name_that_is_gone_is_refused_at_both_start_sites() {
    let world: World = make_world();
    let vanished: AVanishedShadow = a_shadow_that_vanished_behind_its_name(&world);
    let program: PathBuf = vanished.entry.join(TOOL);
    assert!(
        shadow_behind(&program).is_none(),
        "the search resolves this candidate, so it would pass it over and this control cannot reach its state: {}",
        program.display()
    );
    assert!(
        program.is_file(),
        "the system describes no file at the candidate, so this control cannot reach its state: {}",
        program.display()
    );
    let mut path: Vec<PathBuf> = the_path_of(&world);
    path.push(vanished.entry.clone());
    // Keep the full first reply so the other start site must report identical words.
    let mut said: Option<String> = None;
    for arguments in START_ARGUMENTS {
        let output: Output = run(&world, &path, arguments);
        let stderr: String = stderr_of(&output);
        let parts: Vec<String> = the_three_parts(&program, &stderr);
        assert_eq!(
            output.status.code(),
            Some(EXEC_FAILED_EXIT_CODE),
            "{stderr}"
        );
        // Count only in the cause. The repair may legitimately name the program again.
        assert_eq!(
            parts[0].matches(&program.display().to_string()).count(),
            1,
            "{stderr}"
        );
        let cause: String = format!(
            "the program is or leads to {}, a shadow, so it was not started",
            own_identity()
        );
        assert!(
            parts[0].contains(&cause),
            "the first part does not say the file is a shadow that was not started: {stderr}"
        );
        let before_the_shadows: String =
            format!("put the real `{SHADOWED_NAME}` before the shadows on PATH");
        assert!(
            parts[1].contains(&before_the_shadows),
            "the second part does not say to put the real tool first: {stderr}"
        );
        assert!(
            parts[1].contains("remove the program on PATH that is or leads to a shadow"),
            "the second part does not say to remove the shadow: {stderr}"
        );
        assert!(
            stdout_of(&output).is_empty(),
            "the program printed although the start was refused: {}",
            stdout_of(&output)
        );
        if said.is_none() {
            said = Some(stderr.clone());
        } else {
            assert_eq!(
                Some(&stderr),
                said.as_ref(),
                "the two start sites printed different text for the same state"
            );
        }
    }
}
