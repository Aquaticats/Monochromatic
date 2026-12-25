//! What:
//!     Starts the built `set-max-cpu-temp` program the way a shell starts `setMaxCpuTemp`,
//!     with a home folder and a runtime folder of its own,
//!     and reads its exit status,
//!     its two output streams and the target file it leaves.
//! Why:
//!     The tests inside `src/` call the program's functions.
//!     Only a started program shows what a person at a shell gets,
//!     `main` included.
//!
//!     No test here starts `watch` or `release`:
//!     those two write the frequency limits of the machine they run on.
//!     Every start names its own folder with `--runtime-dir`,
//!     so no test asks for a target under `/run`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('setMaxCpuTemp', () => { /* spawnSync the built program; read status, stdout, stderr */ });
//! ```

/// Import the file system calls.
/// What:
///     `std` is the library that ships with Rust,
///     and `fs` is its module of file system calls.
///     A module is a named group of items,
///     much like one TS file.
///     `::` steps from a group into what it holds.
/// Why:
///     The tests make the folders the program is given
///     and read the target file it leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// Import the type of a borrowed file system path.
/// What:
///     `Path` is a view of a path that someone else owns.
///     Its sibling `PathBuf` owns its text and can grow.
/// Why:
///     The function that starts the program only reads the folders it is given,
///     so it takes the borrowed kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS has no path type: a path is a `string`.
/// ```
use std::path::Path;

/// Import the builder that starts another program.
/// What:
///     `Command` collects a program,
///     its arguments,
///     its variables and its working folder,
///     and then starts it.
///     Its sibling `Child` is a program that already runs.
/// Why:
///     The tests start the built program the way a shell does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the record of a finished program.
/// What:
///     `Output` holds the exit status and the bytes of both output streams.
///     Its sibling `ExitStatus` holds the status alone.
/// Why:
///     Every test reads all three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::Output;

/// What:
///     `const` names a value fixed while the program is built,
///     and `&str` is borrowed text.
///     The sibling `String` owns its text and can change.
/// Why:
///     The temperature the tests ask for is written once,
///     and fixed text needs no owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WANTED_CELSIUS = '80';
/// ```
const WANTED_CELSIUS: &str = "80";

/// What:
///     The status of a start whose arguments were refused.
///     `i32` is a whole number that may be negative;
///     `u32` and `i64` are its siblings.
/// Why:
///     The command line library ends with this status,
///     and `i32` is the type an exit status is reported in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REFUSED_ARGUMENTS = 2;
/// ```
const REFUSED_ARGUMENTS: i32 = 2;

/// What:
///     The status of a start that accepted its arguments and then could not do the work.
/// Why:
///     A shell script tells success from failure by this number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAILED = 1;
/// ```
const FAILED: i32 = 1;

/// What:
///     `fn fresh_folder() -> tempfile::TempDir` makes one disposable folder
///     holding an empty `home` and an empty `runtime` folder.
///     `->` names the type that comes back.
///     `TempDir` is a folder that is deleted when the value holding it goes away;
///     its siblings are `PathBuf` (a name only,
///     nothing is deleted) and `NamedTempFile` (one file).
/// Why:
///     Each test writes its own target and sees nothing that another test or a person left.
///     It has to delete itself,
///     which a `PathBuf` would not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function freshFolder(): { path: string; [Symbol.dispose](): void };
/// ```
fn fresh_folder() -> tempfile::TempDir {
    // What:     `tempfile::tempdir_in(...)` makes a folder with a random name inside the one given.
    //           `tempfile` is a library of disposable files and folders.
    //           `env!("CARGO_TARGET_TMPDIR")` is a macro (the `!` marks one) that pastes in,
    //           while the test is built,
    //           the scratch folder Cargo keeps for tests under its build folder.
    //           `.expect("...")` takes the folder out of the result,
    //           or ends the test with this message.
    // Why:      The folder stays off `/tmp`,
    //           and a machine that cannot make it fails the test instead of passing it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = mkdtempSync(join(buildScratch, 'x-')); // throws on failure
    // ```
    let folder =
        tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a disposable folder");
    // What:     `folder.path()` lends the folder's path,
    //           `.join("home")` builds a new path below it,
    //           and `fs::create_dir` makes that folder.
    // Why:      The program is told that this is the home folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(join(folder.path, 'home'));
    // ```
    fs::create_dir(folder.path().join("home")).expect("make the home folder");
    // The folder the command and the service exchange the target through.
    fs::create_dir(folder.path().join("runtime")).expect("make the runtime folder");
    return folder;
}

/// What:
///     `fn start_program(folder: &Path, runtime: &Path, values: &[&str]) -> Output`
///     starts the built program with `--runtime-dir <runtime>` followed by `values`,
///     waits for its end and gives back what it did.
///     `&` lends a value instead of giving it away.
///     `&[&str]` is a borrowed list of borrowed texts;
///     its siblings are `Vec<String>` (owns everything) and `[&str; 2]` (a length fixed in the type).
/// Why:
///     Every test starts the program here,
///     so every start is cut off from this machine's settings the same way.
///     A borrowed list of any length is enough,
///     because nothing keeps the values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startProgram(folder: string, runtime: string, values: readonly string[]): SpawnSyncReturns<Buffer>;
/// ```
fn start_program(
    folder: &Path,
    runtime: &Path,
    values: &[&str],
) -> Output {
    // What:     `Command::new(...)` begins the description of a program to start.
    //           `env!("CARGO_BIN_EXE_set-max-cpu-temp")` is the path of the program Cargo built for this run.
    //           `mut` lets the next lines change `command`.
    // Why:      The test starts what was just built,
    //           not whatever is installed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = { file: builtProgramPath, args: [], options: {} };
    // ```
    let mut command = Command::new(env!("CARGO_BIN_EXE_set-max-cpu-temp"));
    // What:     `env_clear` drops every variable the test inherited,
    //           `env` sets one,
    //           `current_dir` sets the working folder.
    // Why:      Neither this machine's settings nor the real home folder reaches the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.options = { env: { HOME: join(folder, 'home') }, cwd: folder };
    // ```
    command
        .env_clear()
        .env("HOME", folder.join("home"))
        .current_dir(folder);
    // What:     `arg` adds one argument and `args` adds each entry of a list.
    // Why:      The runtime folder is named on every start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.args.push('--runtime-dir', runtime, ...values);
    // ```
    command.arg("--runtime-dir").arg(runtime).args(values);
    // What:     `output()` starts the program,
    //           waits for its end and collects both streams.
    //           `.expect` ends the test with the program's name when it cannot be started.
    // Why:      Every test needs the status and both streams, so it waits for the end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return spawnSync(command.file, command.args, command.options);
    // ```
    return command
        .output()
        .expect("start the built set-max-cpu-temp program");
}

/// What:
///     `fn text_of(bytes: &[u8]) -> String` reads bytes a program wrote as text.
///     `u8` is one byte and `&[u8]` a borrowed run of them.
///     `String` is owned text;
///     its sibling `&str` is a borrowed view of text.
/// Why:
///     A failed assertion then shows words instead of a list of numbers.
///     The result is owned,
///     so it can be kept and searched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textOf(bytes: Uint8Array): string { return new TextDecoder().decode(bytes); }
/// ```
fn text_of(bytes: &[u8]) -> String {
    // What:     `from_utf8_lossy` reads the bytes as UTF-8 and puts a replacement mark for any that are not,
    //           and `into_owned` makes the result own its text.
    // Why:      A broken byte shows up in the failure message instead of hiding the rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new TextDecoder('utf-8').decode(bytes);
    // ```
    return String::from_utf8_lossy(bytes).into_owned();
}

/// What:
///     `#[test]` marks a function that the test runner calls.
/// Why:
///     Setting a temperature and `off` are the uses the README shows:
///     each ends with status 0,
///     says nothing and leaves its word in the target file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('stores a temperature and off for the service', () => {});
/// ```
#[test]
fn a_temperature_and_off_are_stored_for_the_service() {
    let folder = fresh_folder();
    // `join` builds the path of the runtime folder that `fresh_folder` made.
    let runtime = folder.path().join("runtime");
    // What:     `for value in [...]` runs the body once for each entry of the list.
    // Why:      Both uses the README shows are checked the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const value of [WANTED_CELSIUS, 'off']) {}
    // ```
    for value in [WANTED_CELSIUS, "off"] {
        // `folder.path()`, `&runtime` and `&[value]` lend the folder, the path and a list of one.
        let output = start_program(folder.path(), &runtime, &[value]);
        // What:     `assert_eq!` ends the test when its two sides differ.
        //           `Some(0)` is "there is a status, and it is 0":
        //           `code()` gives `None` for a program that a signal ended.
        //           `"{value}: {}"` is the message shown on failure,
        //           with `{}` filled by the next argument.
        // Why:      A shell script reads this status.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert.equal(output.status, 0, `${value}: ${textOf(output.stderr)}`);
        // ```
        assert_eq!(
            output.status.code(),
            Some(0),
            "{value}: {}",
            text_of(&output.stderr)
        );
        // Success is silent on both streams.
        assert_eq!(text_of(&output.stdout), "", "{value}");
        // The same for `&output.stderr`: nothing on standard error.
        assert_eq!(text_of(&output.stderr), "", "{value}");
        // What:     `fs::read_to_string` reads a whole file as text.
        // Why:      This file is what the running service reads its target from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stored = fs.readFileSync(join(runtime, 'target'), 'utf8');
        // ```
        let stored = fs::read_to_string(runtime.join("target")).expect("read the stored target");
        // `assert_eq!`: the stored word is the one that was asked for.
        assert_eq!(stored, value);
    }
}

/// What:
///     A temperature of zero,
///     and a start with no value at all.
/// Why:
///     Both must fail with a message,
///     and neither may change the target the service is already following.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses zero and a missing value and keeps the stored target', () => {});
/// ```
#[test]
fn zero_and_no_value_are_refused_and_keep_the_stored_target() {
    let folder = fresh_folder();
    // `join` builds the path of the runtime folder.
    let runtime = folder.path().join("runtime");
    // Store a target first, so a refused start has something it could damage.
    let first = start_program(folder.path(), &runtime, &[WANTED_CELSIUS]);
    // `Some(0)`: there is a status, and it is success.
    assert_eq!(first.status.code(), Some(0), "{}", text_of(&first.stderr));

    // `&runtime` and `&["0"]` lend the path and a list of one.
    let zero = start_program(folder.path(), &runtime, &["0"]);
    // `Some(...)`: there is a status, and it is the refusal's.
    assert_eq!(zero.status.code(), Some(REFUSED_ARGUMENTS));
    // `&zero.stdout` and `&zero.stderr` lend the bytes to be read as text.
    assert_eq!(text_of(&zero.stdout), "");
    // `&zero.stderr` lends the message to be read as text.
    let zero_errors = text_of(&zero.stderr);
    // What:     `assert!` ends the test when its condition is false,
    //           and `contains` asks whether the text holds the other text.
    //           `"{zero_errors}"` puts the variable's text into the failure message.
    // Why:      The message has to say what was wrong with the value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.ok(zeroErrors.includes("invalid value '0'"), zeroErrors);
    // ```
    assert!(zero_errors.contains("invalid value '0'"), "{zero_errors}");
    // `assert!`: the program's own reason is in the message.
    assert!(
        zero_errors.contains("expected a positive whole Celsius temperature or off"),
        "{zero_errors}"
    );

    // `&[]` lends an empty list: nothing follows the runtime folder.
    let nothing = start_program(folder.path(), &runtime, &[]);
    // `Some(...)` and `&nothing.stdout`: the same status and the same empty standard output.
    assert_eq!(nothing.status.code(), Some(REFUSED_ARGUMENTS));
    // `&nothing.stdout`: standard output stays empty.
    assert_eq!(text_of(&nothing.stdout), "");
    // `&nothing.stderr` lends the message to be read as text.
    let nothing_errors = text_of(&nothing.stderr);
    // The message says that a value is required and names it.
    assert!(nothing_errors.contains("required"), "{nothing_errors}");
    // `assert!`: the value that is missing is named.
    assert!(nothing_errors.contains("<CELSIUS|off>"), "{nothing_errors}");

    // `read_to_string` and `join`: the target file still holds the first temperature.
    let stored = fs::read_to_string(runtime.join("target")).expect("read the stored target");
    // `assert_eq!`: neither refused start changed the word in the file.
    assert_eq!(stored, WANTED_CELSIUS);
}

/// What:
///     A runtime folder that does not exist,
///     as on a machine where the service was never started.
/// Why:
///     This is the failure that goes through `main`:
///     the program names itself,
///     the folder and what to do,
///     and ends with a failing status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reports a missing runtime folder with what to do', () => {});
/// ```
#[test]
fn a_missing_runtime_folder_is_reported_with_what_to_do() {
    let folder = fresh_folder();
    // `join`: a path below the disposable folder that nothing has made.
    let absent = folder.path().join("never-started");
    // `&absent` and `&[WANTED_CELSIUS]` lend the path and a list of one.
    let output = start_program(folder.path(), &absent, &[WANTED_CELSIUS]);
    // `&output.stderr` lends the message to be read as text.
    let errors = text_of(&output.stderr);
    // `Some(FAILED)`: there is a status, and it is a failure.
    assert_eq!(output.status.code(), Some(FAILED), "{errors}");
    // `&output.stdout`: nothing is on standard output.
    assert_eq!(text_of(&output.stdout), "");
    // What:     `format!` builds an owned `String` from a pattern,
    //           and `absent.display()` makes a path printable.
    // Why:      The message has to name the very folder that was asked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = `setMaxCpuTemp: set target in ${absent}: `;
    // ```
    let start = format!("setMaxCpuTemp: set target in {}: ", absent.display());
    // `&start` lends the text to the comparison.
    assert!(errors.starts_with(&start), "{errors}");
    // `assert!`: the message also says what to do.
    assert!(
        errors.contains("Start set-max-cpu-temp.service"),
        "{errors}"
    );
    // The command leaves making that folder to the service.
    assert!(!absent.exists());
}
