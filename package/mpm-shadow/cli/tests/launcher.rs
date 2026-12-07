//! End-to-end tests of the launcher a tree's exposed link goes through for a repository-published tool,
//! and of the older-lock warning on the toolchain verbs,
//! run against the built `mpm-shadow` binary in disposable directories.
//! Nothing here reads or writes the real `~/.config`,
//! `~/.local` or `~/.cargo`.

use std::fs;
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};
use std::os::unix::process::ExitStatusExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};
/// Imports `Instant`,
/// the point in time a timed start is measured from.
use std::time::{
    Duration,
    Instant,
};

use mpm_shadow::constants::{
    EXEC_FAILED_EXIT_CODE,
    NOT_FOUND_EXIT_CODE,
};
/// Imports the reader that says which interpreter a program names,
/// and its answers,
/// because the fixture's own sentences name the linker it gives the program.
use mpm_shadow::named_interpreter::{
    NamedInterpreter,
    named_interpreter,
};
/// Imports the one sentence that says what a refused start's status means,
/// which the shadow mode and the launcher mode both print,
/// because the controls below assert the launcher's part against it rather than repeating its words.
use mpm_shadow::start_failure::exit_status_sentence;
/// Imports the busy file's terms and budget,
/// which a launcher's retry of a start refused for it is held to.
use mpm_shadow::start_retry::{
    BUSY_FILE_RETRY_BUDGET,
    BUSY_FILE_TERMS,
};
use mpm_shadow::toolchain::launcher::{
    LaunchRecord,
    record_path,
    render_record,
};
use mpm_shadow::toolchain::lock::{
    parse_lock,
    render_lock,
};
use mpm_shadow::toolchain::scope::ScopeKind;

/// The writer of the program files these tests start,
/// shared with the crate's other test binaries.
#[path = "written_programs/through_a_child_process.rs"]
mod through_a_child_process;

/// The holder of a program file a test starts while it is being written,
/// shared with the crate's other test binaries.
#[path = "held_programs/through_a_child_process.rs"]
mod held_programs;

/// The reader of the sentence a refusal's message prints about the tries it made,
/// shared with the crate's other test binaries.
#[path = "retry_lines/read_from_a_message.rs"]
mod retry_lines;

use held_programs::{
    hold_open_for_writing,
    hold_open_until,
};
use through_a_child_process::{
    WithALinkerOfItsOwn,
    assert_compiled,
    copy_program,
    give_a_linker_of_its_own,
    write_program,
};

/// A compiled program that is neither a script nor a shadow.
/// The control below needs a compiled program:
/// a script's first line names an interpreter,
/// so the message names the interpreter instead of the program.
const COMPILED_PROGRAM: &str = "/usr/bin/true";

/// How long the control's stand-in holds the program open for writing.
/// A start under load ends millions of times sooner than this;
/// a start that repeated the refused attempt until the retry budget ran out
/// would still be inside the hold when the stand-in let the file go,
/// so it would replace itself with the program instead of being refused again.
const HELD_FOR: Duration = Duration::from_secs(3);

/// The tool the fixtures install.
const TOOL_ID: &str = "cargo:monochromatic-demo-tool";

/// A shell program standing in for the real binary:
/// prints its arguments and one variable on standard output,
/// a line on standard error,
/// and exits with `TOOL_EXIT` or dies of SIGTERM when `TOOL_KILL` is set.
const REAL_PROGRAM: &str = "#!/bin/sh\nprintf 'out:'\nfor argument in \"$@\"; do printf '[%s]' \"$argument\"; done\nprintf '\\n'\nprintf 'env:%s\\n' \"$TOOL_ENV\"\necho 'err-from-the-tool' >&2\nif [ -n \"$TOOL_KILL\" ]; then kill -TERM $$; fi\nexit ${TOOL_EXIT:-0}\n";

/// The warning text the launcher prints for the given versions,
/// the lock file it read and the program it starts.
fn expected_warning(
    locked: &str,
    used: &str,
    lock_file: &Path,
    started: &Path,
) -> String {
    return format!(
        "mpm-shadow: warning: {TOOL_ID} is locked at {locked} in this tree's lock, {}, but {used} runs, because older repository tools are \
         never kept once a newer one is installed; upgrade this tree's lock with `mpm update {TOOL_ID}` or merge main; starting {}\n",
        lock_file.display(),
        started.display()
    );
}

/// A disposable tree:
/// a toolchain root holding the demo tool at `used`,
/// a lock pinning `locked`,
/// and the launcher for the tool.
struct Tree {
    directory: tempfile::TempDir,
}

impl Tree {
    fn new(
        locked: &str,
        used: &str,
    ) -> Tree {
        let directory =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a fixture root");
        let tree = Tree {
            directory,
        };
        let crate_dir = tree.crate_dir();
        let bin = crate_dir.join(used).join("bin");
        fs::create_dir_all(&bin).expect("make the bin directory");
        // The test starts this program, so a child process writes it (issue 6527).
        write_program(&bin.join("tool"), REAL_PROGRAM.as_bytes());
        symlink(used, crate_dir.join("current")).expect("link current");
        fs::write(
            tree.lock_file(),
            format!("{{\"schemaVersion\":1,\"tools\":{{\"{TOOL_ID}\":{{\"version\":\"{locked}\",\"route\":\"cargo-binstall\"}}}}}}"),
        )
        .expect("write the lock");
        fs::create_dir_all(tree.launcher().parent().expect("a parent"))
            .expect("make the launcher directory");
        // The test starts the launcher, so a child process copies the binary.
        copy_program(
            Path::new(env!("CARGO_BIN_EXE_mpm-shadow")),
            &tree.launcher(),
        );
        let record = LaunchRecord {
            tool_id: TOOL_ID.to_string(),
            lock_file: tree.lock_file(),
            real: crate_dir.join("current").join("bin").join("tool"),
            scope: ScopeKind::Repo,
        };
        fs::write(record_path(&tree.launcher()), render_record(&record)).expect("write the record");
        return tree;
    }

    fn crate_dir(&self) -> PathBuf {
        return self
            .directory
            .path()
            .join("root")
            .join("cargo")
            .join("monochromatic-demo-tool");
    }

    fn lock_file(&self) -> PathBuf {
        return self.directory.path().join("toolchain.lock.json");
    }

    fn launcher(&self) -> PathBuf {
        return self.directory.path().join("launchers").join("tool");
    }

    fn real(&self) -> PathBuf {
        return self.crate_dir().join("current").join("bin").join("tool");
    }
}

/// Runs `program` with the arguments and a marker variable.
fn run(
    program: &Path,
    arguments: &[&str],
    extra: &[(&str, &str)],
) -> Output {
    let mut command = Command::new(program);
    command
        .args(arguments)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("TOOL_ENV", "passed");
    for (name, value) in extra {
        command.env(name, value);
    }
    return command.output().expect("run");
}

/// What:
/// The part a launcher prints after the remedy,
/// in the words the shadow mode prints for the same event,
/// naming the program the launcher tried to start in place of the real `mpm`,
/// with the tool's name in front of it as the launcher puts it in front of every part.
/// Why:
/// The words are one sentence both modes print,
/// so a control that typed them out would pin a second copy of the text and let the two drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theStatusPart(program: string): string {
///   return `mpm-shadow: ${exitStatusSentence(program)}`;
/// }
/// ```
fn the_status_part(program: &Path) -> String {
    let sentence: String = exit_status_sentence(program);
    return format!("mpm-shadow: {sentence}");
}

#[test]
fn an_older_lock_prints_the_warning_on_standard_error_and_leaves_standard_output_byte_identical() {
    let tree = Tree::new("0.4.0", "0.4.4");
    let arguments = ["a b", "--flag=x", "", "$HOME", "tab\there"];
    let direct = run(&tree.real(), &arguments, &[]);
    let launched = run(&tree.launcher(), &arguments, &[]);
    assert_eq!(
        launched.stdout, direct.stdout,
        "standard output is the real program's, byte for byte"
    );
    assert!(!launched.stdout.is_empty());
    let expected_stderr = format!(
        "{}{}",
        expected_warning("0.4.0", "0.4.4", &tree.lock_file(), &tree.real()),
        String::from_utf8_lossy(&direct.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&launched.stderr), expected_stderr);
    assert_eq!(launched.status.code(), Some(0));
}

#[test]
fn a_matching_lock_prints_no_warning_and_passes_everything_through() {
    let tree = Tree::new("0.4.4", "0.4.4");
    let direct = run(&tree.real(), &["x"], &[]);
    let launched = run(&tree.launcher(), &["x"], &[]);
    assert_eq!(launched.stdout, direct.stdout);
    assert_eq!(
        launched.stderr, direct.stderr,
        "no warning when the lock and the install match"
    );
}

#[test]
fn the_exit_code_and_the_environment_pass_through() {
    let tree = Tree::new("0.4.0", "0.4.4");
    let launched = run(
        &tree.launcher(),
        &[],
        &[("TOOL_EXIT", "7"), ("TOOL_ENV", "custom value")],
    );
    assert_eq!(launched.status.code(), Some(7));
    assert!(
        String::from_utf8_lossy(&launched.stdout).contains("env:custom value"),
        "{}",
        String::from_utf8_lossy(&launched.stdout)
    );
}

#[test]
fn a_signal_that_kills_the_real_program_is_the_launchers_own_status() {
    let tree = Tree::new("0.4.4", "0.4.4");
    let launched = run(&tree.launcher(), &[], &[("TOOL_KILL", "1")]);
    assert_eq!(
        launched.status.signal(),
        Some(15),
        "the launcher replaced itself, so the signal is the process's own"
    );
}

#[test]
fn a_missing_real_program_exits_127_naming_it_and_never_writes_standard_output() {
    let tree = Tree::new("0.4.0", "0.4.4");
    fs::remove_file(tree.real()).expect("remove the program");
    let launched = run(&tree.launcher(), &[], &[]);
    assert_eq!(launched.status.code(), Some(NOT_FOUND_EXIT_CODE));
    assert!(launched.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&launched.stderr);
    assert!(
        stderr.contains(&format!(
            "not starting {}: no file exists there",
            tree.real().display()
        )),
        "{stderr}"
    );
    assert!(
        !stderr.contains("os error"),
        "the launcher checked and did not try to start it: {stderr}"
    );
}

#[test]
fn a_real_program_whose_file_is_being_written_is_explained_and_the_same_command_works_after() {
    let tree = Tree::new("0.4.4", "0.4.4");
    let refused: Output = {
        // What:      The holder lives for this block only, so the program's file is being written when the launcher
        //            replaces itself with the program and is no longer being written when the block ends.
        // Why:       The second run below is the cure the message names, so it has to run after this one.
        let _held = hold_open_for_writing(&tree.real());
        run(&tree.launcher(), &["x"], &[])
    };
    let stderr: String = String::from_utf8_lossy(&refused.stderr).to_string();
    assert_eq!(
        refused.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "{stderr}"
    );
    for expected in [
        &format!("could not start {}:", tree.real().display()),
        "the program itself, or the interpreter its first line names (`/bin/sh`)",
        "cannot tell which process holds that file",
        "run the same command again",
        &the_status_part(&tree.real()),
    ] {
        assert!(stderr.contains(expected), "{expected}: {stderr}");
    }
    assert!(
        stderr.contains("what to do:"),
        "the remedy carries its label in launcher mode too: {stderr}"
    );
    assert!(
        !stderr.contains("usual cause"),
        "no measurement shows a usual cause, so the message names none: {stderr}"
    );
    assert!(
        !stderr.contains("by hand"),
        "the advice names a step that shows nothing once the file is closed: {stderr}"
    );
    let after: Output = run(&tree.launcher(), &["x"], &[]);
    assert_eq!(
        after.status.code(),
        Some(0),
        "the same command works once the write is over: {}",
        String::from_utf8_lossy(&after.stderr)
    );
}

/// What:
/// A launcher that replaces itself with a program whose file another process holds open for writing
/// tries again until the busy file's budget runs out,
/// says what it tried,
/// and only then prints the words the released tool printed.
/// Why:
/// `exec` meets the same refusal `spawn` does,
/// and a message that waited without saying so would look like a stall;
/// the launcher cannot report a start that a later try started,
/// since `exec` never returns on success,
/// so this is the only line its retry has.
#[test]
fn a_launcher_tries_a_busy_start_again_until_its_budget_runs_out_and_says_what_it_tried() {
    let tree = Tree::new("0.4.4", "0.4.4");

    let mut holder = hold_open_until(&tree.real(), HELD_FOR);
    let started: Instant = Instant::now();
    let refused: Output = run(&tree.launcher(), &["x"], &[]);
    let elapsed: Duration = started.elapsed();

    let stderr: String = String::from_utf8_lossy(&refused.stderr).to_string();
    assert_eq!(
        refused.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "{stderr}"
    );
    assert!(
        refused.stdout.is_empty(),
        "a failed start writes nothing on standard output: {stderr}"
    );
    // What:     the three figures the message states, in the order its reader answers them.
    // Why:      The message gives the whole wait, then the pauses inside it, and the reader returns each at the place it reads it.
    let (tries, waited, asked): (u32, Duration, Duration) =
        retry_lines::tries_and_wait_the_message_says(&stderr);
    assert!(
        tries > 1,
        "a start refused as busy is tried again, and the message says {tries} try(ies): {stderr}"
    );
    assert!(
        asked >= BUSY_FILE_TERMS.first_pause,
        "the message says its pauses asked for {asked:?}, which is less than one of the busy file's pauses: {stderr}"
    );
    // What:
    // the figure the budget holds,
    // which is the pauses the retry asked for and never the wait they took.
    // Why:
    // A pause promises at least the time it asks for, so a budget stated over the wait would be a different
    // budget; the message has to hand the two apart and this asserts the one the budget is about.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(asked).toBeLessThanOrEqual(BUSY_FILE_RETRY_BUDGET);
    // ```
    assert!(
        asked <= BUSY_FILE_RETRY_BUDGET,
        "the message says its pauses asked for {asked:?}, which is more than the budget {BUSY_FILE_RETRY_BUDGET:?}: {stderr}"
    );
    assert!(
        waited >= asked,
        "the message says {waited:?} passed from the first refusal and {asked:?} of it was the pauses: the wait cannot be shorter than what it holds: {stderr}"
    );
    assert!(
        elapsed >= waited,
        "the run took {elapsed:?} and the message says {waited:?} passed from the first refusal: the words must follow the wait"
    );
    for expected in [
        &format!("could not start {}:", tree.real().display()),
        "Text file busy",
        "the program itself, or the interpreter its first line names (`/bin/sh`)",
        "cannot tell which process holds that file",
        "run the same command again",
        "what to do:",
        &the_status_part(&tree.real()),
    ] {
        assert!(stderr.contains(expected), "{expected}: {stderr}");
    }
    assert_eq!(
        stderr.matches("Text file busy").count(),
        1,
        "the refusal is reported once, not once per try: {stderr}"
    );
    assert!(
        elapsed < HELD_FOR,
        "the start ended {elapsed:?} after it began, and the holder states it keeps the file open for {HELD_FOR:?}: a start that waited for the write to end would end after the hold"
    );
    assert!(
        holder.still_holding(),
        "the start waited for the holder to release the file instead of giving up once its budget ran out"
    );
}

/// What:
/// A launcher whose program is found and cannot be started prints the exit status sentence,
/// and that sentence names the program the launcher could not start,
/// never `mpm`.
/// Why:
/// The launcher starts whatever program its record names,
/// so the file the kernel refused is not `mpm`'s;
/// a sentence naming `mpm` sends a reader to look for a fault in a program this run never touched,
/// and only the shadow mode,
/// whose program is the real `mpm`,
/// has that program to name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refused = runLauncher(); expect(refused.status).toBe(126); expect(refused.stderr).toContain(`not an exit status of ${program}'s own`)
/// ```
#[test]
fn a_launcher_whose_program_is_found_and_cannot_be_started_names_that_program_in_the_exit_status_sentence()
 {
    let tree = Tree::new("0.4.4", "0.4.4");
    // What:     The program this launcher starts, with its execute bit taken away: a file the launcher's own check
    //           passes and the kernel refuses to start (`EACCES`).
    // Why:      That refusal is the one no arm of the launcher's message knew, which is the arm that ends with the
    //           exit status sentence, and this control is what holds the sentence it prints there.
    let program: PathBuf = tree.real();
    let mut permissions: fs::Permissions = fs::metadata(&program)
        .expect("read the program's mode")
        .permissions();
    permissions.set_mode(0o644);
    fs::set_permissions(&program, permissions).expect("take the execute bit away");

    let refused: Output = run(&tree.launcher(), &["x"], &[]);
    let stderr: String = String::from_utf8_lossy(&refused.stderr).to_string();
    assert_eq!(
        refused.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "{stderr}"
    );
    assert!(
        refused.stdout.is_empty(),
        "a failed start writes nothing on standard output: {stderr}"
    );
    // What:     The sentence's one part that changes with the program: the clause saying the number is not a status
    //           of that program's own.
    // Why:      The rest of the sentence is the same in both modes, so a control that typed the whole line out would
    //           pin a second copy of words that belong to `exit_status_sentence`.
    let shown: String = program.display().to_string();
    let expected: Vec<String> = vec![
        format!("could not start {shown}:"),
        String::from("the shell convention for a program that was found but could not be started"),
        format!("not an exit status of {shown}'s own"),
    ];
    for wanted in &expected {
        assert!(stderr.contains(wanted.as_str()), "{wanted}: {stderr}");
    }
    assert!(
        !stderr.contains("an exit status of mpm's own"),
        "the sentence names the program this launcher could not start, not `mpm`: {stderr}"
    );
}

/// What:
/// The dynamic linker the compiled program at `program` names,
/// which the fixture's sentences about it have to repeat exactly.
/// Why:
/// The linker is whatever the program on this machine names,
/// so a test that wrote `/lib64/ld-linux-x86-64.so.2` would be testing this machine instead of the
/// message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linkerOf(program: string): string {
///   const named = namedInterpreter(program);
///   if (named.kind !== 'linker') throw new Error(`${program} names no linker`);
///   return named.linker;
/// }
/// ```
fn linker_of(program: &Path) -> PathBuf {
    return match named_interpreter(program) {
        NamedInterpreter::DynamicLinker {
            linker,
        } => linker,
        other => panic!(
            "{} names no dynamic linker ({other:?}), so this control cannot use it",
            program.display()
        ),
    };
}

/// What:
/// Replaces the tree's tool with a compiled program,
/// which this launcher checks and then starts by its path.
/// Why:
/// The refusal control below needs a compiled program:
/// a `#!/bin/sh` tool's first line names an interpreter,
/// so the message would name the interpreter instead of the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceTheToolWithACompiledProgram(tree: Tree): void {
///   copyProgram(COMPILED_PROGRAM, tree.real());
/// }
/// ```
fn replace_the_tool_with_a_compiled_program(tree: &Tree) {
    // What:     The program is copied by a child process, so this process holds no write descriptor on it.
    // Why:      A descriptor here would be inherited by a child another test thread forks, and that
    //           child's own start would then be refused (issue 6527).
    copy_program(Path::new(COMPILED_PROGRAM), &tree.real());
    assert_compiled(&tree.real());
}

/// What:
/// Replaces the tree's tool with a compiled stand-in whose dynamic linker is a copy of the one that
/// program names,
/// so the test can hold that linker open for writing and then take it away.
/// Why:
/// `execve` answers `ENOENT` and `ETXTBSY` for the interpreter a program names as readily as for the
/// program itself,
/// and a compiled program names that interpreter in its own file,
/// where a script has its first line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceTheToolWithALinkerOfItsOwn(tree: Tree): WithALinkerOfItsOwn {
///   return giveALinkerOfItsOwn(COMPILED_PROGRAM, tree.real());
/// }
/// ```
fn replace_the_tool_with_a_linker_of_its_own(tree: &Tree) -> WithALinkerOfItsOwn {
    return give_a_linker_of_its_own(Path::new(COMPILED_PROGRAM), &tree.real());
}

/// What:
/// A launcher that replaces itself with a compiled program whose file another process holds open for
/// writing is refused once,
/// inside the time the holder states,
/// with the same words the shadow mode prints.
/// Why:
/// `execve` meets the refusal in launcher mode as well,
/// and a launcher that repeated the attempt would still be holding the file when the holder let it go,
/// so it would replace itself with the program instead of being refused again.
#[test]
fn a_refused_start_of_a_compiled_program_is_refused_once_inside_the_hold_with_the_words() {
    let tree = Tree::new("0.4.4", "0.4.4");
    replace_the_tool_with_a_compiled_program(&tree);

    let mut holder = hold_open_until(&tree.real(), HELD_FOR);
    let started: Instant = Instant::now();
    let refused: Output = run(&tree.launcher(), &["x"], &[]);
    let elapsed: Duration = started.elapsed();

    let stderr: String = String::from_utf8_lossy(&refused.stderr).to_string();
    assert_eq!(
        refused.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "{stderr}"
    );
    assert!(refused.stdout.is_empty(), "{stderr}");
    let linker: PathBuf = linker_of(&tree.real());
    for expected in [
        &format!("could not start {}:", tree.real().display()),
        "Text file busy",
        "is open for writing by some other process",
        &format!(
            "the program itself, or its dynamic linker (`{}`), which is the interpreter a compiled program names where a script has its `#!` line",
            linker.display()
        ),
        "cannot tell which process holds that file",
        "run the same command again",
        "the start succeeds as soon as the file is free and whole",
        "writes a whole new copy into place",
        &the_status_part(&tree.real()),
    ] {
        assert!(stderr.contains(expected), "{expected}: {stderr}");
    }
    assert!(
        !stderr.contains("a script's first line or a compiled program's dynamic linker"),
        "the program's own file says which interpreter it names, so both kinds are not claimed: {stderr}"
    );
    assert!(
        stderr.contains("what to do:"),
        "the remedy carries its label in launcher mode too: {stderr}"
    );
    assert!(
        !stderr.contains("usual cause"),
        "no measurement shows a usual cause, so the message names none: {stderr}"
    );
    assert!(
        !stderr.contains("by hand"),
        "the advice names a step that shows nothing once the file is closed: {stderr}"
    );
    assert_eq!(
        stderr.matches("Text file busy").count(),
        1,
        "the refusal is reported once, not once per attempt: {stderr}"
    );
    assert!(
        elapsed < HELD_FOR,
        "the start ended {elapsed:?} after it began, and the holder states it keeps the file open for {HELD_FOR:?}: a start that waited for the write to end would end after the hold"
    );
    assert!(
        holder.still_holding(),
        "the start waited for the holder to release the file instead of giving up at once"
    );
}

/// What:
/// A script whose own first line names an interpreter that is not there is told so by name,
/// with the interpreter as the file to install,
/// and nothing on standard output.
/// Why:
/// `execve` answers `ENOENT` for both files,
/// and the script's own first line says which one the start looked for;
/// a message that keeps both possibilities would send the reader looking for a program that is still
/// there.
#[test]
fn a_script_whose_interpreter_is_gone_is_named_by_that_interpreter_and_one_remedy() {
    let tree = Tree::new("0.4.4", "0.4.4");
    // What:     The control arm: the same script, whose first line names an interpreter that is there,
    //           starts.
    // Why:      A run that never starts a script proves nothing about the start that does not.
    let direct: Output = run(&tree.real(), &["x"], &[]);
    assert_eq!(
        direct.status.code(),
        Some(0),
        "the control arm starts the same script: {}",
        String::from_utf8_lossy(&direct.stderr)
    );
    assert!(
        String::from_utf8_lossy(&direct.stdout).contains("out:[x]"),
        "the control arm's own output reached the caller: {}",
        String::from_utf8_lossy(&direct.stdout)
    );
    // What:     The program stays a file at the launcher's check and names an interpreter that does not
    //           exist.
    // Why:      This is the one way the start's own `No such file or directory` is reached without a
    //           race: `execve` reports a missing program and a missing interpreter with the same
    //           answer.
    write_program(&tree.real(), b"#!/nonexistent/interpreter\n");

    let launched: Output = run(&tree.launcher(), &["x"], &[]);

    let stderr: String = String::from_utf8_lossy(&launched.stderr).to_string();
    assert_eq!(
        launched.status.code(),
        Some(NOT_FOUND_EXIT_CODE),
        "{stderr}"
    );
    assert!(launched.stdout.is_empty(), "{stderr}");
    for expected in [
        &format!("could not start {}:", tree.real().display()),
        "the interpreter its first line names (`/nonexistent/interpreter`) is not there",
        "the program itself was there when this launcher checked the path",
        "install the interpreter its first line names (`/nonexistent/interpreter`) if that is the file that is missing",
        &format!(
            "run `mpm install` in {} to make this tree's links again",
            tree.directory.path().display()
        ),
    ] {
        assert!(stderr.contains(expected), "{expected}: {stderr}");
    }
    assert!(
        !stderr.contains("the program is gone"),
        "the program is there, so the launcher must not say it is gone: {stderr}"
    );
    assert!(
        !stderr.contains("no program named"),
        "the program is there, so the launcher must not say it was not found: {stderr}"
    );
    assert!(
        !stderr.contains("by hand"),
        "a program that cannot start shows nothing when it is run by hand: {stderr}"
    );
}

/// What:
/// A compiled program whose own file names a dynamic linker that a writing process holds open is
/// refused with that linker named,
/// and the same command works once the write is over.
/// Why:
/// The linker is the file a compiled program needs where a script names its `#!` interpreter,
/// and the kernel's own answer names neither file,
/// so only the program's bytes can say which one the message should name.
#[test]
fn a_compiled_programs_linker_being_written_is_named_and_the_same_command_works_after() {
    let tree = Tree::new("0.4.4", "0.4.4");
    let stand_in: WithALinkerOfItsOwn = replace_the_tool_with_a_linker_of_its_own(&tree);
    // What:     The control arm: the same stand-in, with its linker free, starts through the launcher.
    // Why:      Only a program that starts proves the refusals below are about the linker.
    let direct: Output = run(&tree.real(), &["x"], &[]);
    assert_eq!(
        direct.status.code(),
        Some(0),
        "the control arm starts the same program: {}",
        String::from_utf8_lossy(&direct.stderr)
    );
    let started: Output = run(&tree.launcher(), &["x"], &[]);
    assert_eq!(
        started.status.code(),
        Some(0),
        "the launcher starts it too: {}",
        String::from_utf8_lossy(&started.stderr)
    );
    assert_eq!(started.stdout, direct.stdout);

    let refused: Output = {
        // What:      The holder lives for this block only, so the linker is being written when the
        //            launcher replaces itself with the program and is free when the block ends.
        // Why:       The second run below is the cure the message names, so it has to run after this one.
        let _held = hold_open_for_writing(&stand_in.linker);
        run(&tree.launcher(), &["x"], &[])
    };

    let stderr: String = String::from_utf8_lossy(&refused.stderr).to_string();
    assert_eq!(
        refused.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "{stderr}"
    );
    assert!(refused.stdout.is_empty(), "{stderr}");
    for expected in [
        &format!("could not start {}:", stand_in.program.display()),
        "Text file busy",
        "is open for writing by some other process",
        &format!(
            "the program itself, or its dynamic linker (`{}`)",
            stand_in.linker.display()
        ),
        "cannot tell which process holds that file",
        "run the same command again",
        &the_status_part(&stand_in.program),
    ] {
        assert!(stderr.contains(expected), "{expected}: {stderr}");
    }
    assert!(
        !stderr.contains("a script's first line or a compiled program's dynamic linker"),
        "the program's own file names its linker, so both kinds are not claimed: {stderr}"
    );
    let after: Output = run(&tree.launcher(), &["x"], &[]);
    assert_eq!(
        after.status.code(),
        Some(0),
        "the same command works once the write is over: {}",
        String::from_utf8_lossy(&after.stderr)
    );
    assert_eq!(after.stdout, direct.stdout);
}

/// What:
/// A compiled program whose own file names a dynamic linker that is gone is refused with that linker
/// named and the package that provides it,
/// and the same program starts once the linker is back.
/// Why:
/// This is the case a person meets when a tool's own loader is deleted or a system's linker is being
/// replaced,
/// and a message that says the interpreter is named on the program's first line sends the reader to a
/// line a compiled program does not have.
#[test]
fn a_compiled_programs_linker_being_gone_is_named_and_the_program_starts_once_it_is_back() {
    let tree = Tree::new("0.4.4", "0.4.4");
    let stand_in: WithALinkerOfItsOwn = replace_the_tool_with_a_linker_of_its_own(&tree);
    let direct: Output = run(&tree.real(), &["x"], &[]);
    assert_eq!(
        direct.status.code(),
        Some(0),
        "the control arm starts the same program: {}",
        String::from_utf8_lossy(&direct.stderr)
    );
    fs::remove_file(&stand_in.linker).expect("take the linker away");

    let launched: Output = run(&tree.launcher(), &["x"], &[]);

    let stderr: String = String::from_utf8_lossy(&launched.stderr).to_string();
    assert_eq!(
        launched.status.code(),
        Some(NOT_FOUND_EXIT_CODE),
        "{stderr}"
    );
    assert!(launched.stdout.is_empty(), "{stderr}");
    for expected in [
        &format!("could not start {}:", stand_in.program.display()),
        &format!(
            "its dynamic linker (`{}`) is not there",
            stand_in.linker.display()
        ),
        "a compiled program cannot start without it",
        "the program itself was there when this launcher checked the path",
        &format!(
            "install or upgrade the package that provides `{}` if that linker is the file that is missing",
            stand_in.linker.display()
        ),
        &format!(
            "run `mpm install` in {} to make this tree's links again",
            tree.directory.path().display()
        ),
    ] {
        assert!(stderr.contains(expected), "{expected}: {stderr}");
    }
    assert!(
        !stderr.contains("first line"),
        "a compiled program names no interpreter on a first line: {stderr}"
    );
    assert!(
        !stderr.contains("the program is gone"),
        "the program is there, so the launcher must not say it is gone: {stderr}"
    );
    copy_program(&stand_in.linker_it_named, &stand_in.linker);
    let after: Output = run(&tree.launcher(), &["x"], &[]);
    assert_eq!(
        after.status.code(),
        Some(0),
        "the same program starts once its linker is back: {}",
        String::from_utf8_lossy(&after.stderr)
    );
    assert_eq!(after.stdout, direct.stdout);
}

#[test]
fn without_a_record_the_same_binary_is_the_ordinary_command_line_tool() {
    let tree = Tree::new("0.4.0", "0.4.4");
    fs::remove_file(record_path(&tree.launcher())).expect("remove the record");
    let output = run(&tree.launcher(), &["--version"], &[]);
    assert_eq!(output.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&output.stdout).starts_with("mpm-shadow"),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}

/// A home whose identity file names the tree as the repository,
/// with a check program that says the drive is not mounted;
/// returns the home.
fn home_where_the_repository_is_gone(tree: &Tree) -> PathBuf {
    let home = tree.directory.path().join("home-with-identity");
    let identity = home.join(".config/monochromatic-dev/repository-link.json");
    fs::create_dir_all(identity.parent().expect("a parent")).expect("make the config folder");
    fs::write(
        &identity,
        format!(
            "{{\"linkPath\":\"{}\",\"canonicalRoot\":\"/nowhere\",\"phase\":\"after\"}}",
            tree.directory.path().display()
        ),
    )
    .expect("write the identity");
    let check = home.join(".local/share/monochromatic-dev/repository-link/repository-link-check");
    // The check is a program this test starts, so a child process writes it.
    write_program(
        &check,
        b"#!/bin/sh\necho 'the 860 drive is not mounted yet' >&2\nexit 75\n",
    );
    return home;
}

#[test]
fn an_unreadable_lock_under_a_repository_that_is_not_there_names_the_cause_and_still_runs_the_tool()
{
    let tree = Tree::new("0.4.0", "0.4.4");
    fs::remove_file(tree.lock_file()).expect("remove the lock");
    let home = home_where_the_repository_is_gone(&tree);
    let direct = run(&tree.real(), &["x"], &[]);
    let launched = run(
        &tree.launcher(),
        &["x"],
        &[("HOME", home.to_str().expect("a text path"))],
    );
    assert_eq!(
        launched.stdout, direct.stdout,
        "the tool ran and its output is its own"
    );
    assert_eq!(launched.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&launched.stderr);
    let first = stderr.lines().next().unwrap_or_default();
    assert!(first.starts_with("mpm-shadow: warning: "), "{stderr}");
    assert!(
        first.contains("the 860 drive is not mounted yet"),
        "{stderr}"
    );
    assert!(
        first.contains("toolchain.lock.json"),
        "the line names the unreadable file: {stderr}"
    );
}

#[test]
fn an_unreadable_lock_with_no_identity_file_stays_silent_as_before() {
    let tree = Tree::new("0.4.0", "0.4.4");
    fs::remove_file(tree.lock_file()).expect("remove the lock");
    let direct = run(&tree.real(), &["x"], &[]);
    let launched = run(
        &tree.launcher(),
        &["x"],
        &[("HOME", tree.directory.path().to_str().expect("a text path"))],
    );
    assert_eq!(
        launched.stderr, direct.stderr,
        "no line without an identity file"
    );
    assert_eq!(launched.stdout, direct.stdout);
}

/// A tree for the toolchain verbs:
/// a plan and a signed lock pinning the demo tool at `locked`,
/// and a home whose toolchain root holds the tool at `installed`.
struct VerbTree {
    directory: tempfile::TempDir,
}

impl VerbTree {
    fn new(
        locked: &str,
        installed: &str,
    ) -> VerbTree {
        let directory =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a fixture root");
        let work = directory.path().join("work");
        fs::create_dir_all(&work).expect("make the worktree");
        fs::write(
            work.join("toolchain.plan.jsonc"),
            format!(
                "{{ \"schemaVersion\": 1, \"tools\": {{ \"{TOOL_ID}\": {{ \"request\": \"cargo:monochromatic-demo-tool@{locked}\", \"route\": \"cargo-binstall\", \"bins\": [\"tool\"] }} }} }}"
            ),
        )
        .expect("write the plan");
        let unsigned = format!(
            "{{\"schemaVersion\":1,\"tools\":{{\"{TOOL_ID}\":{{\"request\":\"cargo:monochromatic-demo-tool@{locked}\",\"version\":\"{locked}\",\"route\":\"cargo-binstall\",\"bins\":[\"tool\"],\"env\":{{}},\"options\":{{}},\"artifacts\":{{}}}}}}}}"
        );
        let parsed =
            parse_lock(ScopeKind::Repo, &unsigned, "fixture").expect("the fixture lock parses");
        fs::write(work.join("toolchain.lock.json"), render_lock(&parsed.lock))
            .expect("write the lock");
        let root = directory
            .path()
            .join("home")
            .join(".local")
            .join("share")
            .join("monochromatic-dev")
            .join("toolchain")
            .join("cargo")
            .join("monochromatic-demo-tool");
        let version_dir = root.join(installed);
        fs::create_dir_all(version_dir.join("bin")).expect("make the install");
        fs::write(
            version_dir.join(".crates.toml"),
            format!("[v1]\n\"monochromatic-demo-tool {installed} (registry+https://example.invalid/index)\" = [\"tool\"]\n"),
        )
        .expect("write cargo's record");
        symlink(installed, root.join("current")).expect("link current");
        return VerbTree {
            directory,
        };
    }

    fn lock_file(&self) -> PathBuf {
        return self
            .directory
            .path()
            .join("work")
            .join("toolchain.lock.json");
    }

    fn run(
        &self,
        arguments: &[&str],
    ) -> Output {
        return Command::new(env!("CARGO_BIN_EXE_mpm-shadow"))
            .args(arguments)
            .current_dir(self.directory.path().join("work"))
            .env_clear()
            .env("HOME", self.directory.path().join("home"))
            .env("PATH", "/usr/bin:/bin")
            .output()
            .expect("run mpm-shadow");
    }
}

/// The warning the verbs print,
/// with the verb's own prefix.
fn verb_warning(
    verb: &str,
    locked: &str,
    used: &str,
    lock_file: &Path,
) -> String {
    return format!(
        "toolchain {verb}: warning: {TOOL_ID} is locked at {locked} in this tree's lock, {}, but {used} runs, because older repository tools \
         are never kept once a newer one is installed; upgrade this tree's lock with `mpm update {TOOL_ID}` or merge main\n",
        lock_file.display()
    );
}

#[test]
fn lock_check_and_bin_warn_on_standard_error_and_status_in_its_report() {
    let tree = VerbTree::new("0.0.1", "0.0.2");
    let lock = tree.run(&["install", "--lockfile-only", "--frozen-lockfile"]);
    assert_eq!(
        lock.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&lock.stderr)
    );
    assert!(String::from_utf8_lossy(&lock.stdout).contains("digest verified"));
    assert_eq!(
        String::from_utf8_lossy(&lock.stderr),
        verb_warning("install", "0.0.1", "0.0.2", &tree.lock_file())
    );

    let paths = tree.run(&["bin", "--json"]);
    assert_eq!(paths.status.code(), Some(0));
    serde_json::from_slice::<serde_json::Value>(&paths.stdout)
        .expect("standard output stays plain JSON");
    assert_eq!(
        String::from_utf8_lossy(&paths.stderr),
        verb_warning("bin", "0.0.1", "0.0.2", &tree.lock_file())
    );

    let status = tree.run(&["list"]);
    assert_eq!(
        status.status.code(),
        Some(0),
        "an installed-newer repository tool is not drift"
    );
    assert!(
        String::from_utf8_lossy(&status.stdout).contains(&verb_warning(
            "list",
            "0.0.1",
            "0.0.2",
            &tree.lock_file()
        )),
        "{}",
        String::from_utf8_lossy(&status.stdout)
    );
}

/// A tree whose tool is a release archive of this repository:
/// the real program sits in a folder below `current`,
/// and the lock pins the tool by its plain id.
fn archive_tree(
    locked: &str,
    used: &str,
) -> (tempfile::TempDir, PathBuf, PathBuf) {
    let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a fixture root");
    let tool_dir = directory.path().join("root").join("demo-release");
    let folder = tool_dir.join(used).join("release-folder");
    fs::create_dir_all(&folder).expect("make the folder");
    // The test starts this program, so a child process writes it.
    write_program(&folder.join("tool"), REAL_PROGRAM.as_bytes());
    symlink(used, tool_dir.join("current")).expect("link current");
    let lock_file = directory.path().join("toolchain.lock.json");
    fs::write(&lock_file, format!("{{\"schemaVersion\":1,\"tools\":{{\"demo-release\":{{\"version\":\"{locked}\",\"route\":\"archive\"}}}}}}"))
        .expect("write the lock");
    let launcher = directory.path().join("launchers").join("tool");
    fs::create_dir_all(launcher.parent().expect("a parent")).expect("make the launcher directory");
    // The test starts the launcher, so a child process copies the binary.
    copy_program(Path::new(env!("CARGO_BIN_EXE_mpm-shadow")), &launcher);
    let record = LaunchRecord {
        tool_id: "demo-release".to_string(),
        lock_file,
        real: tool_dir.join("current").join("release-folder").join("tool"),
        scope: ScopeKind::Repo,
    };
    fs::write(record_path(&launcher), render_record(&record)).expect("write the record");
    return (directory, launcher, record.real);
}

#[test]
fn a_release_archive_tool_warns_on_every_run_when_the_lock_pins_an_older_version() {
    let (_directory, launcher, real) = archive_tree("0.2.0", "0.2.1");
    let direct = run(&real, &["x"], &[]);
    let launched = run(&launcher, &["x"], &[]);
    assert_eq!(
        launched.stdout, direct.stdout,
        "standard output is the real program's, byte for byte"
    );
    let warning = format!(
        "mpm-shadow: warning: demo-release is locked at 0.2.0 in this tree's lock, {}, but 0.2.1 runs, because older repository tools are \
         never kept once a newer one is installed; upgrade this tree's lock with `mpm update demo-release` or merge main; starting ",
        _directory.path().join("toolchain.lock.json").display()
    );
    assert_eq!(
        String::from_utf8_lossy(&launched.stderr),
        format!(
            "{warning}{}\n{}",
            real.display(),
            String::from_utf8_lossy(&direct.stderr)
        )
    );

    let (_matching_directory, matching_launcher, matching_real) = archive_tree("0.2.1", "0.2.1");
    let quiet = run(&matching_launcher, &["x"], &[]);
    assert_eq!(
        quiet.stderr,
        run(&matching_real, &["x"], &[]).stderr,
        "no warning when the lock and the install match"
    );
}

#[test]
fn the_verbs_stay_silent_when_the_lock_and_the_install_match() {
    let tree = VerbTree::new("0.0.2", "0.0.2");
    for arguments in [
        &["install", "--lockfile-only", "--frozen-lockfile"][..],
        &["bin", "--json"][..],
        &["list"][..],
    ] {
        let output = tree.run(arguments);
        assert_eq!(output.status.code(), Some(0), "{arguments:?}");
        assert!(
            !String::from_utf8_lossy(&output.stderr).contains("warning"),
            "{arguments:?}"
        );
        assert!(
            !String::from_utf8_lossy(&output.stdout).contains("warning"),
            "{arguments:?}"
        );
    }
}

/// A tree whose release archive folder carries the version in its name,
/// as the archives of this repository's tools do (`monochromatic-cargo-shadow-0.1.4-x86_64-unknown-linux-gnu`):
/// the launcher's record was written while `recorded` was the version behind `current`,
/// then `current` moved to `now` and the folder of `recorded` was deleted,
/// which is what installing a newer release in any tree does.
struct MovedArchive {
    directory: tempfile::TempDir,
    tool_dir: PathBuf,
    launcher: PathBuf,
    lock_file: PathBuf,
}

impl MovedArchive {
    fn new(
        locked: &str,
        recorded: &str,
        now: &str,
    ) -> MovedArchive {
        return MovedArchive::in_scope(ScopeKind::Repo, locked, recorded, now);
    }

    fn in_scope(
        scope: ScopeKind,
        locked: &str,
        recorded: &str,
        now: &str,
    ) -> MovedArchive {
        let directory =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a fixture root");
        let tool_dir = directory.path().join("root").join("demo-release");
        let lock_file = directory.path().join("toolchain.lock.json");
        let launcher = directory.path().join("launchers").join("tool");
        let moved = MovedArchive {
            directory,
            tool_dir,
            launcher,
            lock_file,
        };
        moved.install(recorded);
        fs::write(
            &moved.lock_file,
            format!("{{\"schemaVersion\":1,\"tools\":{{\"demo-release\":{{\"version\":\"{locked}\",\"route\":\"archive\"}}}}}}"),
        )
        .expect("write the lock");
        fs::create_dir_all(moved.launcher.parent().expect("a parent"))
            .expect("make the launcher directory");
        // The test starts the launcher, so a child process copies the binary.
        copy_program(Path::new(env!("CARGO_BIN_EXE_mpm-shadow")), &moved.launcher);
        let record = LaunchRecord {
            tool_id: "demo-release".to_string(),
            lock_file: moved.lock_file.clone(),
            real: moved.program_of(recorded),
            scope,
        };
        fs::write(record_path(&moved.launcher), render_record(&record)).expect("write the record");
        moved.install(now);
        fs::remove_dir_all(moved.tool_dir.join(recorded)).expect("remove the recorded version");
        return moved;
    }

    /// The program of `version` through the `current` link,
    /// the way a record names it.
    fn program_of(
        &self,
        version: &str,
    ) -> PathBuf {
        return self
            .tool_dir
            .join("current")
            .join(format!("demo-release-{version}-linux"))
            .join("tool");
    }

    /// Installs `version` and points `current` at it.
    fn install(
        &self,
        version: &str,
    ) {
        let folder = self
            .tool_dir
            .join(version)
            .join(format!("demo-release-{version}-linux"));
        fs::create_dir_all(&folder).expect("make the folder");
        // The test starts this program, so a child process writes it.
        write_program(&folder.join("tool"), REAL_PROGRAM.as_bytes());
        let link = self.tool_dir.join("current");
        let _ = fs::remove_file(&link);
        symlink(version, &link).expect("link current");
    }
}

#[test]
fn a_launcher_whose_recorded_version_was_deleted_runs_the_version_current_names() {
    let moved = MovedArchive::new("0.1.4", "0.1.4", "0.1.5");
    let direct = run(&moved.program_of("0.1.5"), &["a b", "--flag"], &[]);
    let launched = run(&moved.launcher, &["a b", "--flag"], &[]);
    assert_eq!(
        launched.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&launched.stderr)
    );
    assert_eq!(
        launched.stdout, direct.stdout,
        "standard output is the new version's program, byte for byte"
    );
    let warning = format!(
        "mpm-shadow: warning: demo-release is locked at 0.1.4 in this tree's lock, {}, but 0.1.5 runs, because older repository tools are \
         never kept once a newer one is installed; upgrade this tree's lock with `mpm update demo-release` or merge main; starting ",
        moved.lock_file.display()
    );
    let started = moved.program_of("0.1.5");
    assert_eq!(
        String::from_utf8_lossy(&launched.stderr),
        format!(
            "{warning}{}\n{}",
            started.display(),
            String::from_utf8_lossy(&direct.stderr)
        ),
        "the warning names the program under current, not the deleted folder the record named"
    );
    assert!(
        !String::from_utf8_lossy(&launched.stderr).contains("0.1.4-linux"),
        "the deleted folder is never named as the one started"
    );
}

#[test]
fn a_launcher_with_a_stale_record_and_a_matching_lock_prints_nothing_extra() {
    let moved = MovedArchive::new("0.1.5", "0.1.4", "0.1.5");
    let direct = run(&moved.program_of("0.1.5"), &["x"], &[]);
    let launched = run(&moved.launcher, &["x"], &[]);
    assert_eq!(launched.status.code(), Some(0));
    assert_eq!(launched.stdout, direct.stdout);
    assert_eq!(
        launched.stderr, direct.stderr,
        "following current is not a warning when the lock names the version that runs"
    );
}

#[test]
fn a_launcher_that_finds_no_program_under_current_names_both_versions_and_the_one_command() {
    let moved = MovedArchive::new("0.1.4", "0.1.4", "0.1.5");
    fs::remove_file(moved.program_of("0.1.5")).expect("remove the program");
    let launched = run(&moved.launcher, &[], &[]);
    assert_eq!(launched.status.code(), Some(NOT_FOUND_EXIT_CODE));
    assert!(launched.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&launched.stderr);
    let tree = moved
        .lock_file
        .parent()
        .expect("the tree")
        .display()
        .to_string();
    assert!(stderr.contains("not starting"), "{stderr}");
    assert!(
        !stderr.contains("os error"),
        "the launcher checked and did not try to start it: {stderr}"
    );
    assert!(
        stderr.contains("demo-release"),
        "the tool is named: {stderr}"
    );
    assert!(
        stderr.contains("locked at 0.1.4"),
        "the locked version is named: {stderr}"
    );
    assert!(
        stderr.contains("0.1.5"),
        "the version current names is named: {stderr}"
    );
    assert!(
        stderr.contains(&format!("`mpm install` in {tree}")),
        "the one command and where to run it: {stderr}"
    );
    let _ = &moved.directory;
}

/// The machine-global advice names the program that owns the verb:
/// `mpm-shadow`,
/// because the machine-wide `mpm` is the real mpm and refuses `-g`.
#[test]
fn a_global_launchers_missing_program_advice_names_mpm_shadow_because_the_machine_wide_mpm_is_the_real_one()
 {
    let moved = MovedArchive::in_scope(ScopeKind::Global, "0.1.4", "0.1.4", "0.1.5");
    fs::remove_file(moved.program_of("0.1.5")).expect("remove the program");
    let launched = run(&moved.launcher, &[], &[]);
    assert_eq!(launched.status.code(), Some(NOT_FOUND_EXIT_CODE));
    let stderr = String::from_utf8_lossy(&launched.stderr);
    assert!(
        stderr.contains("`mpm-shadow install -g`"),
        "the machine-global links come back from the shadow itself: {stderr}"
    );
    assert!(
        !stderr.contains("`mpm install -g`"),
        "`mpm` is the real mpm outside a worktree: {stderr}"
    );
    let _ = &moved.directory;
}

#[test]
fn a_launcher_rewrites_a_stale_record_to_the_program_it_started_so_a_shadow_behind_it_can_see_where_it_leads()
 {
    let moved = MovedArchive::new("0.1.5", "0.1.4", "0.1.5");
    let launched = run(&moved.launcher, &["x"], &[]);
    assert_eq!(
        launched.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&launched.stderr)
    );
    let text = fs::read_to_string(record_path(&moved.launcher)).expect("the record");
    let record = mpm_shadow::toolchain::launcher::parse_record(&text).expect("a record");
    assert_eq!(
        record.real,
        moved.program_of("0.1.5"),
        "the record names the program that ran"
    );
    assert!(record.real.exists());
    assert_eq!(
        record.lock_file, moved.lock_file,
        "only the program changes"
    );
    assert_eq!(record.tool_id, "demo-release");
    let again = run(&moved.launcher, &["x"], &[]);
    assert_eq!(again.stdout, launched.stdout);
    assert_eq!(
        again.stderr, launched.stderr,
        "a repeat run changes nothing"
    );
}

#[test]
fn a_record_that_cannot_be_rewritten_is_a_warning_and_the_program_still_runs() {
    let moved = MovedArchive::new("0.1.5", "0.1.4", "0.1.5");
    let directory = moved.launcher.parent().expect("a parent").to_path_buf();
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o555))
        .expect("make the launcher directory read-only");
    let direct = run(&moved.program_of("0.1.5"), &["x"], &[]);
    let launched = run(&moved.launcher, &["x"], &[]);
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).expect("restore");
    assert_eq!(launched.status.code(), Some(0));
    assert_eq!(launched.stdout, direct.stdout);
    let stderr = String::from_utf8_lossy(&launched.stderr);
    assert!(
        stderr.contains("could not update the launcher record"),
        "{stderr}"
    );
    assert!(
        stderr.ends_with(&*String::from_utf8_lossy(&direct.stderr)),
        "{stderr}"
    );
}

/// A guard for the machine-global launcher (`~/.local/bin/git` on the owner's machine):
/// a global record whose version folder was deleted runs the program under `current`,
/// names that path and the global upgrade command,
/// and keeps the global scope when it rewrites the record.
/// A launcher binary older than the follow-current rule started the deleted folder and failed;
/// only the named path was red before this change.
#[test]
fn a_global_launcher_whose_recorded_version_was_deleted_names_the_path_it_starts_and_the_global_command()
 {
    let moved = MovedArchive::in_scope(ScopeKind::Global, "0.1.4", "0.1.4", "0.1.5");
    let direct = run(&moved.program_of("0.1.5"), &["x"], &[]);
    let launched = run(&moved.launcher, &["x"], &[]);
    assert_eq!(
        launched.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&launched.stderr)
    );
    assert_eq!(launched.stdout, direct.stdout);
    let warning = format!(
        "mpm-shadow: warning: demo-release is locked at 0.1.4 in this machine's global lock, {}, but 0.1.5 runs, because older repository \
         tools are never kept once a newer one is installed; upgrade the global lock with `mpm-shadow update -g demo-release`; starting ",
        moved.lock_file.display()
    );
    let started = moved.program_of("0.1.5");
    assert_eq!(
        String::from_utf8_lossy(&launched.stderr),
        format!(
            "{warning}{}\n{}",
            started.display(),
            String::from_utf8_lossy(&direct.stderr)
        )
    );
    let record = mpm_shadow::toolchain::launcher::parse_record(
        &fs::read_to_string(record_path(&moved.launcher)).expect("the record"),
    )
    .expect("a record");
    assert_eq!(
        record.real, started,
        "the record names the program that ran"
    );
    assert_eq!(
        record.scope,
        ScopeKind::Global,
        "rewriting the program keeps the scope"
    );
}

#[test]
fn a_launcher_never_prints_the_older_lock_warning_for_a_program_it_does_not_start() {
    let moved = MovedArchive::new("0.1.4", "0.1.4", "0.1.5");
    fs::remove_file(moved.program_of("0.1.5")).expect("remove the program");
    let launched = run(&moved.launcher, &[], &[]);
    let stderr = String::from_utf8_lossy(&launched.stderr);
    assert!(
        !stderr.contains("; starting"),
        "a warning that says starting is printed only when a program starts: {stderr}"
    );
    assert!(!stderr.contains("warning:"), "{stderr}");
}
