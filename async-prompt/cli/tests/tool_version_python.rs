#![cfg(unix)]

//! What:
//! Tests what the Python version reader returns against Starship 1.28.0's rules:
//! the `python`,
//! `python3` and `python2` fallback order,
//! stdout and stderr output handling,
//! a failing command's fallback,
//! and the virtual environment name from `VIRTUAL_ENV` and `pyvenv.cfg`.
//! Why:
//! Every command is a stand-in under a disposable folder and every environment is a snapshot,
//! so no test reads this machine's real Python or home.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/tool_version_python.test.ts
//! ```

use monochromatic_empty_home as _;

mod tool_version_fixtures;

/// Import the function under test and its answer type.
/// What:
/// `read_python_tool_version` returns the version and virtual environment values,
/// and `PythonToolVersion` holds them.
/// Why:
/// Every test here calls that one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PythonToolVersion, readPythonToolVersion } from '../src/reading_the_tool_versions_of_rust_python_and_java/reading_the_python_version.ts';
/// ```
use async_prompt::reading_the_tool_versions_of_rust_python_and_java::reading_the_python_version::{
    PythonToolVersion,
    read_python_tool_version,
};

/// Import the command runner.
/// What:
/// `ToolCommands` starts every stand-in command as a child its caller can end.
/// Why:
/// The Python reader takes one of these around its commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ToolCommands } from '../src/reading_the_tool_versions_of_rust_python_and_java/running_a_tool_command.ts';
/// ```
use async_prompt::reading_the_tool_versions_of_rust_python_and_java::running_a_tool_command::ToolCommands;

/// Import the environment snapshot type.
/// What:
/// `MachineThePromptRunsOn` holds the snapshot's variables and file-tree root.
/// Why:
/// Virtual-environment tests give a snapshot with `VIRTUAL_ENV`,
/// and command tests give one with `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from '@monochromatic-dev/async-prompt/reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use async_prompt::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// Import the Unix byte text conversion.
/// What:
/// `OsStringExt::from_vec` builds an `OsString` from raw bytes.
/// Why:
/// One test gives `VIRTUAL_ENV` a value that is not UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node strings cannot hold invalid UTF-8.
/// ```
use std::os::unix::ffi::OsStringExt;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path and `PathBuf` an owned one.
/// Why:
/// Fixture helpers return owned paths and the reader takes borrowed ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the shared fixtures.
/// What:
/// The helpers make disposable folders,
/// stand-in programs,
/// snapshots and shell-quoted text.
/// Why:
/// Each test builds its own fixture and never touches this machine's real environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scratch, ... } from './tool_version_fixtures/mod.ts';
/// ```
use crate::tool_version_fixtures::{
    DisposableFolder,
    answer_channel,
    machine_in,
    read_file,
    scratch,
    shell_quote,
    wait_for_answer,
    wait_for_file,
};

/// Import the atomic reference-counted pointer.
/// What:
/// `Arc` shares the command runner between this thread and a reader thread.
/// Why:
/// The early-end test ends the runner from the main thread while the reader waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Both tasks close over the same object without any special wrapper.
/// ```
use std::sync::Arc;

/// Import the duration type.
/// What:
/// `Duration` is a length of time.
/// Why:
/// The early-end test bounds both its marker wait and its answer wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineMs = 10_000;
/// ```
use std::time::Duration;

/// The longest the early-end test waits for its marker or answer.
const EARLY_END_DEADLINE: Duration = Duration::from_secs(10);

/// What:
/// Builds a script body that appends its program name to a fixture log and prints a Python version.
/// Why:
/// The fallback tests record which commands ran beside the chosen version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recorder(name: string, logPath: string, output: string): string {
///   return `printf '${name}\\n' >> '${logPath}'\n${output}`;
/// }
/// ```
fn recorder_body(
    name: &str,
    log_path: &Path,
    output: &str,
) -> String {
    // `shell_quote` quotes the log path as one shell word.
    let log_text: String = shell_quote(log_path.to_str().expect("log path is UTF-8"));
    // What:
    // `format!` builds a script that appends the name with shell redirection and prints the output.
    // Why:
    // Each stand-in records its run and answers with the test's stated text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `printf '${name}\\n' >> ${logText}\n${output}`;
    // ```
    return format!("printf '{name}\\n' >> {log_text}\n{output}");
}

/// What:
/// Reads Python's values with a fixture snapshot and no virtual environment.
/// Why:
/// Command tests share this one call shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPythonWith(fixture: DisposableFolder, work: string, extra: [string, string][]): PythonToolVersion { ... }
/// ```
fn read_python_with(
    fixture: &DisposableFolder,
    work: &Path,
    extra_variables: &[(&str, &str)],
) -> PythonToolVersion {
    // `bin_folder` is the fixture's stand-in folder.
    let bin_folder: PathBuf = fixture.path().join("bin");
    // The machine snapshot's PATH points only at that folder.
    let machine: MachineThePromptRunsOn = fixture.machine_with_path(&bin_folder, extra_variables);
    // `ToolCommands::from_machine` copies the snapshot for each child.
    let commands: ToolCommands = ToolCommands::from_machine(&machine);
    return read_python_tool_version(work, &machine, &commands);
}

/// The first command that succeeds supplies the version,
/// and later commands do not run.
#[test]
fn the_first_successful_command_supplies_the_version() {
    let fixture: DisposableFolder = scratch("python-first-success");
    let work: PathBuf = fixture.dir("work");
    let log: PathBuf = fixture.path().join("commands.log");
    fixture.write_program(
        "bin/python",
        &recorder_body("python", &log, "printf 'Python 3.14.10\\n'\n"),
    );
    fixture.write_program(
        "bin/python3",
        &recorder_body("python3", &log, "printf 'Python 3.13.0\\n'\n"),
    );
    let answer: PythonToolVersion = read_python_with(&fixture, &work, &[]);
    assert_eq!(answer.version, Some(String::from("v3.14.10")));
    assert_eq!(answer.virtual_environment, None);
    assert_eq!(read_file(&log), "python\n");
}

/// A missing `python` falls through to `python3`,
/// and a missing `python3` to `python2`.
#[test]
fn missing_commands_fall_through_in_order() {
    let fixture: DisposableFolder = scratch("python-fallthrough");
    let work: PathBuf = fixture.dir("work");
    let log: PathBuf = fixture.path().join("commands.log");
    fixture.write_program(
        "bin/python3",
        &recorder_body("python3", &log, "printf 'Python 3.12.1\\n'\n"),
    );
    let with_python3: PythonToolVersion = read_python_with(&fixture, &work, &[]);
    assert_eq!(with_python3.version, Some(String::from("v3.12.1")));

    fixture.write_program("bin/python3", &recorder_body("python3", &log, "exit 1\n"));
    fixture.write_program(
        "bin/python2",
        &recorder_body("python2", &log, "printf 'Python 2.7.17\\n'\n"),
    );
    let only_python2: PythonToolVersion = read_python_with(&fixture, &work, &[]);
    assert_eq!(only_python2.version, Some(String::from("v2.7.17")));
    assert_eq!(
        read_file(&log),
        "python3\npython3\npython2\n",
        "each run tries the present commands in order"
    );
}

/// A command that exits with a failing status falls through to the next command.
#[test]
fn a_failing_command_falls_through() {
    let fixture: DisposableFolder = scratch("python-failing-fallthrough");
    let work: PathBuf = fixture.dir("work");
    let log: PathBuf = fixture.path().join("commands.log");
    fixture.write_program(
        "bin/python",
        &recorder_body("python", &log, "printf 'Python 1.0.0\\n'\nexit 1\n"),
    );
    fixture.write_program(
        "bin/python3",
        &recorder_body("python3", &log, "printf 'Python 3.2.1\\n'\n"),
    );
    let answer: PythonToolVersion = read_python_with(&fixture, &work, &[]);
    assert_eq!(answer.version, Some(String::from("v3.2.1")));
    assert_eq!(read_file(&log), "python\npython3\n");
}

/// Standard error is used when standard output is empty,
/// and standard output wins when it is non-empty.
#[test]
fn stderr_is_used_only_when_stdout_is_empty() {
    let fixture: DisposableFolder = scratch("python-streams");
    let work: PathBuf = fixture.dir("work");
    fixture.write_program("bin/python", "printf 'Python 3.1.4\\n' >&2\n");
    let from_stderr: PythonToolVersion = read_python_with(&fixture, &work, &[]);
    assert_eq!(from_stderr.version, Some(String::from("v3.1.4")));

    fixture.write_program(
        "bin/python",
        "printf 'garbage\\n'\nprintf 'Python 3.1.4\\n' >&2\n",
    );
    let stdout_wins: PythonToolVersion = read_python_with(&fixture, &work, &[]);
    assert_eq!(stdout_wins.version, None);
}

/// A successful command whose output has no second word gives no version and does not fall through.
#[test]
fn a_malformed_successful_output_does_not_try_the_next_command() {
    let fixture: DisposableFolder = scratch("python-malformed");
    let work: PathBuf = fixture.dir("work");
    let log: PathBuf = fixture.path().join("commands.log");
    fixture.write_program(
        "bin/python",
        &recorder_body("python", &log, "printf 'Python\\n'\n"),
    );
    fixture.write_program(
        "bin/python3",
        &recorder_body("python3", &log, "printf 'Python 3.3.3\\n'\n"),
    );
    let answer: PythonToolVersion = read_python_with(&fixture, &work, &[]);
    assert_eq!(answer.version, None);
    assert_eq!(read_file(&log), "python\n");
}

/// Non-UTF-8 output counts as a failed run,
/// so the next command is tried.
#[test]
fn non_utf8_output_falls_through_to_the_next_command() {
    let fixture: DisposableFolder = scratch("python-invalid-utf8");
    let work: PathBuf = fixture.dir("work");
    let log: PathBuf = fixture.path().join("commands.log");
    fixture.write_program(
        "bin/python",
        &recorder_body("python", &log, "printf '\\377'\n"),
    );
    fixture.write_program(
        "bin/python3",
        &recorder_body("python3", &log, "printf 'Python 3.4.5\\n'\n"),
    );
    let answer: PythonToolVersion = read_python_with(&fixture, &work, &[]);
    assert_eq!(answer.version, Some(String::from("v3.4.5")));
    assert_eq!(read_file(&log), "python\npython3\n");
}

/// Every command failing leaves the version absent.
#[test]
fn all_commands_failing_gives_no_version() {
    let fixture: DisposableFolder = scratch("python-all-fail");
    let work: PathBuf = fixture.dir("work");
    fixture.write_program("bin/python", "exit 1\n");
    fixture.write_program("bin/python3", "exit 2\n");
    fixture.write_program("bin/python2", "exit 3\n");
    let answer: PythonToolVersion = read_python_with(&fixture, &work, &[]);
    assert_eq!(answer, PythonToolVersion::default());
}

/// The child sees the snapshot's variables and not this process's real home.
#[test]
fn python_commands_see_the_snapshot_environment() {
    let fixture: DisposableFolder = scratch("python-snapshot-env");
    let work: PathBuf = fixture.dir("work");
    fixture.write_program(
        "bin/python",
        "if [ \"$FIXTURE_MARKER\" != expected ]; then printf 'missing marker\\n' >&2; exit 1; fi\nif [ \"${HOME:-unset}\" != unset ]; then printf 'inherited home\\n' >&2; exit 1; fi\nprintf 'Python 3.11.2\\n'\n",
    );
    let answer: PythonToolVersion =
        read_python_with(&fixture, &work, &[("FIXTURE_MARKER", "expected")]);
    assert_eq!(answer.version, Some(String::from("v3.11.2")));
}

/// An unset `VIRTUAL_ENV` gives no virtual environment.
#[test]
fn an_unset_virtual_env_gives_no_virtual_environment() {
    let fixture: DisposableFolder = scratch("python-no-venv");
    let work: PathBuf = fixture.dir("work");
    let answer: PythonToolVersion = read_python_with(&fixture, &work, &[]);
    assert_eq!(answer.virtual_environment, None);
}

/// Without `pyvenv.cfg`,
/// the virtual environment's own folder name is shown.
#[test]
fn the_virtual_environment_folder_name_is_the_fallback() {
    let fixture: DisposableFolder = scratch("python-venv-folder-name");
    let work: PathBuf = fixture.dir("work");
    let venv: PathBuf = fixture.dir("my_venv");
    let venv_text: String = venv.to_str().expect("venv path is UTF-8").to_owned();
    let answer: PythonToolVersion =
        read_python_with(&fixture, &work, &[("VIRTUAL_ENV", &venv_text)]);
    assert_eq!(answer.virtual_environment, Some(String::from("my_venv")));
    assert_eq!(answer.version, None);
}

/// A `pyvenv.cfg` prompt key supplies the name,
/// with quotes parsed and parentheses trimmed from its ends.
#[test]
fn a_pyvenv_prompt_key_supplies_the_virtual_environment_name() {
    let fixture: DisposableFolder = scratch("python-venv-prompt");
    let work: PathBuf = fixture.dir("work");
    let venv: PathBuf = fixture.dir("venv-with-prompt");
    fixture.write(
        "venv-with-prompt/pyvenv.cfg",
        "home = /usr/bin\nprompt = 'foo'\nversion = 3.14.10\n",
    );
    let venv_text: String = venv.to_str().expect("venv path is UTF-8").to_owned();
    let quoted: PythonToolVersion =
        read_python_with(&fixture, &work, &[("VIRTUAL_ENV", &venv_text)]);
    assert_eq!(quoted.virtual_environment, Some(String::from("foo")));

    fixture.write(
        "venv-with-prompt/pyvenv.cfg",
        "home = /usr/bin\nprompt = '(bar)'\n",
    );
    let parenthesized: PythonToolVersion =
        read_python_with(&fixture, &work, &[("VIRTUAL_ENV", &venv_text)]);
    assert_eq!(parenthesized.virtual_environment, Some(String::from("bar")));

    fixture.write(
        "venv-with-prompt/pyvenv.cfg",
        "home = /usr/bin\nprompt = (baz)\n",
    );
    let bare_parentheses: PythonToolVersion =
        read_python_with(&fixture, &work, &[("VIRTUAL_ENV", &venv_text)]);
    assert_eq!(
        bare_parentheses.virtual_environment,
        Some(String::from("baz"))
    );
}

/// A backslash in a `pyvenv.cfg` prompt is kept literally because Starship uses the noescape reader.
#[test]
fn a_pyvenv_prompt_keeps_backslashes_without_interpreting_them() {
    let fixture: DisposableFolder = scratch("python-venv-backslash");
    let work: PathBuf = fixture.dir("work");
    let venv: PathBuf = fixture.dir("venv");
    fixture.write("venv/pyvenv.cfg", "home = something\nprompt = foo\\nbar\n");
    let venv_text: String = venv.to_str().expect("venv path is UTF-8").to_owned();
    let answer: PythonToolVersion =
        read_python_with(&fixture, &work, &[("VIRTUAL_ENV", &venv_text)]);
    assert_eq!(
        answer.virtual_environment,
        Some(String::from("foo\\nbar")),
        "the two characters backslash and n stay in the name"
    );
}

/// A `pyvenv.cfg` that cannot be parsed falls back to the folder name.
#[test]
fn an_unparseable_pyvenv_cfg_falls_back_to_the_folder_name() {
    let fixture: DisposableFolder = scratch("python-venv-unparseable");
    let work: PathBuf = fixture.dir("work");
    let venv: PathBuf = fixture.dir("fallback_venv");
    fixture.write("fallback_venv/pyvenv.cfg", "= broken\n");
    let venv_text: String = venv.to_str().expect("venv path is UTF-8").to_owned();
    let answer: PythonToolVersion =
        read_python_with(&fixture, &work, &[("VIRTUAL_ENV", &venv_text)]);
    assert_eq!(
        answer.virtual_environment,
        Some(String::from("fallback_venv"))
    );
}

/// A relative `VIRTUAL_ENV` is read under the working folder.
#[test]
fn a_relative_virtual_env_is_read_under_the_working_folder() {
    let fixture: DisposableFolder = scratch("python-relative-venv");
    let work: PathBuf = fixture.dir("work");
    fixture.write("work/myvenv/pyvenv.cfg", "prompt = relative-name\n");
    let answer: PythonToolVersion = read_python_with(&fixture, &work, &[("VIRTUAL_ENV", "myvenv")]);
    assert_eq!(
        answer.virtual_environment,
        Some(String::from("relative-name"))
    );
}

/// A `VIRTUAL_ENV` value that is not UTF-8 counts as unset.
#[test]
fn a_non_utf8_virtual_env_counts_as_unset() {
    let fixture: DisposableFolder = scratch("python-non-utf8-venv");
    let work: PathBuf = fixture.dir("work");
    let bin: PathBuf = fixture.dir("bin");
    let path_text: String = bin.to_str().expect("bin path is UTF-8").to_owned();
    let mut machine: MachineThePromptRunsOn = machine_in(fixture.path(), &[("PATH", &path_text)]);
    machine.environment.insert(
        std::ffi::OsString::from("VIRTUAL_ENV"),
        std::ffi::OsString::from_vec(vec![0xff]),
    );
    let commands: ToolCommands = ToolCommands::from_machine(&machine);
    let answer: PythonToolVersion = read_python_tool_version(&work, &machine, &commands);
    assert_eq!(answer.virtual_environment, None);
}

/// A Python command that prints a version and then sleeps gives no version when the caller ends it.
#[test]
fn an_ended_python_command_gives_no_version_even_after_printing() {
    let fixture: DisposableFolder = scratch("python-ended-early");
    let work: PathBuf = fixture.dir("work");
    let bin: PathBuf = fixture.dir("bin");
    let ready: PathBuf = fixture.path().join("ready");
    let ready_text: String = shell_quote(ready.to_str().expect("ready path is UTF-8"));
    fixture.write_program(
        "bin/python",
        &format!("printf 'Python 3.99.0\\n'\nprintf started > {ready_text}\nexec /bin/sleep 30\n"),
    );
    fixture.write_program("bin/python3", "printf 'Python 3.13.0\\n'\n");
    let bin_text: String = bin.to_str().expect("bin path is UTF-8").to_owned();
    let machine: MachineThePromptRunsOn = machine_in(fixture.path(), &[("PATH", &bin_text)]);
    let commands: Arc<ToolCommands> = Arc::new(ToolCommands::from_machine(&machine));
    let (sender, receiver) = answer_channel::<PythonToolVersion>();
    let thread_commands: Arc<ToolCommands> = Arc::clone(&commands);
    let thread_work: PathBuf = work.clone();
    let reader = std::thread::spawn(move || {
        let answer: PythonToolVersion =
            read_python_tool_version(&thread_work, &machine, &thread_commands);
        sender.send(answer).ok();
    });
    assert!(
        wait_for_file(&ready, EARLY_END_DEADLINE),
        "the slow Python command writes its marker before sleeping"
    );
    commands.end_all();
    let answer: PythonToolVersion = wait_for_answer(&receiver, EARLY_END_DEADLINE);
    assert_eq!(answer.version, None);
    assert_eq!(answer.virtual_environment, None);
    reader.join().expect("reader thread ends");
}

/// Both values are returned together when a version and a virtual environment exist.
#[test]
fn the_version_and_virtual_environment_are_returned_together() {
    let fixture: DisposableFolder = scratch("python-both-values");
    let work: PathBuf = fixture.dir("work");
    let bin: PathBuf = fixture.dir("bin");
    let venv: PathBuf = fixture.dir("my_venv");
    fixture.write_program("bin/python", "printf 'Python 3.14.10\\n'\n");
    let venv_text: String = venv.to_str().expect("venv path is UTF-8").to_owned();
    let bin_text: String = bin.to_str().expect("bin path is UTF-8").to_owned();
    let machine: MachineThePromptRunsOn = machine_in(
        fixture.path(),
        &[("PATH", &bin_text), ("VIRTUAL_ENV", &venv_text)],
    );
    let commands: ToolCommands = ToolCommands::from_machine(&machine);
    let answer: PythonToolVersion = read_python_tool_version(&work, &machine, &commands);
    assert_eq!(answer.version, Some(String::from("v3.14.10")));
    assert_eq!(answer.virtual_environment, Some(String::from("my_venv")));
}
