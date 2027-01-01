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

use monochromatic_empty_home as _;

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

/// What:
///     The speed test of storing a target,
///     in a module of its own so the helpers it shares need no names of the tests above.
/// Why:
///     Storing a target is what every `setMaxCpuTemp <degrees>` runs,
///     and the person at the shell waits for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describe('storing a target is fast', () => {});
/// ```
#[cfg(target_os = "linux")]
mod how_fast_storing_a_target_is {
    /// Import the comparison of two programs that take turns.
    /// What:
    ///     `compare_two_programs` runs a subject and a control that the shared crate
    ///     `package/speed-comparison-in-turns/core-rust` turns against each other,
    ///     and judges the ratio.
    /// Why:
    ///     A busy computer slows both sides,
    /// so the ratio says what the program costs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { compareTwoPrograms } from '@monochromatic-dev/speed-comparison-in-turns';
    /// ```
    use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
        Rounds,
        Side,
        TimeASide,
        compare_two_programs,
    };
    /// Import what the subject is held to.
    /// What:
    ///     `Bounds` holds the figure compared,
    /// the most times allowed and how far the control may differ from itself,
    ///     `Figure` picks the fastest or the middle turn.
    /// Why:
    ///     The limits of this test are its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import type { Bounds, Figure } from '@monochromatic-dev/speed-comparison-in-turns';
    /// ```
    use monochromatic_speed_comparison_in_turns::judging_the_turns::{
        Bounds,
        Figure,
    };
    /// Import borrowed text as the system holds it.
    /// What:
    ///     `OsStr` is a piece of text the operating system may hold as bytes that are no Unicode;
    ///     its sibling `str` is always Unicode and `OsString` owns its text.
    /// Why:
    ///     Command arguments take this form.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in: command arguments are plain strings.
    /// ```
    use std::ffi::OsStr;
    /// Import paths that are lent and owned.
    /// What:
    ///     `Path` only views a path someone else owns;
    ///     its sibling `PathBuf` owns its text and can grow.
    /// Why:
    ///     The timing helper only reads the folder and runtime paths it is given.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in: a path is a plain string.
    /// ```
    use std::path::{
        Path,
        PathBuf,
    };
    /// Import the way to start another program.
    /// What:
    ///     `Command` describes a program,
    /// its arguments and variables and where its streams go;
    ///     `Stdio` says what each stream is,
    /// here nothing.
    /// Why:
    ///     Both sides of the comparison are programs that are started.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { spawnSync } from 'node:child_process';
    /// ```
    use std::process::{
        Command,
        Stdio,
    };
    /// Import a span of time.
    /// What:
    ///     `Duration` is an amount of time with its unit in the type;
    ///     its sibling `Instant` is a moment on a clock.
    /// Why:
    ///     The comparison asks a turn for one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in: a number of milliseconds.
    /// ```
    use std::time::Duration;

    /// Import the fixture folder and the starter the tests above share.
    /// What:
    ///     `fresh_folder` makes a disposable folder holding an empty `home` and `runtime`,
    ///     and `start_program` starts the built program with `--runtime-dir`.
    /// Why:
    ///     The test is cut off from this machine the same way the tests above are.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { freshFolder, startProgram } from './tests';
    /// ```
    use super::{
        WANTED_CELSIUS,
        fresh_folder,
        start_program,
    };

    /// What:
    ///     The program that does nothing,
    ///     which the subject is compared with.
    /// Why:
    ///     A start that does no work is the baseline every turn is measured against.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const TRUE_PROGRAM = '/usr/bin/true';
    /// ```
    const TRUE_PROGRAM: &str = "/usr/bin/true";

    /// What:
    ///     Counted rounds of each program before the first verdict.
    /// Why:
    ///     Thirty turns of a program that stores one byte settles the fastest turn;
    ///     `usize` is the whole number that counts them,
    ///     its siblings being `u32` and `u64`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const TURNS = 30;
    /// ```
    const TURNS: usize = 30;

    /// What:
    ///     Counted rounds of each program before a failing verdict.
    /// Why:
    ///     One busy moment of the computer costs more turns and not a false failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const TURNS_AT_MOST = 90;
    /// ```
    const TURNS_AT_MOST: usize = 90;

    /// What:
    ///     How far the two arms of `true` may differ before the run says nothing.
    /// Why:
    ///     A turn near the fastest is compared,
    ///     which a busy moment barely moves.
    ///     Measured 2026-12-25 (rented Google Cloud machine,
    ///     4 processors,
    ///     with nothing else to do):
    ///     the two arms differed by 0.7 to 4.0 percent over five runs.
    ///     A quarter is about six times the most of those.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const MOST_SPREAD_OF_TRUE = 1.25;
    /// ```
    const MOST_SPREAD_OF_TRUE: f64 = 1.25;

    /// What:
    ///     Most processor time storing a target may take,
    ///     as a multiple of what `true` takes.
    /// Why:
    ///     One and a half times the highest ratio measured on unchanged code,
    ///     rounded up to a hundredth.
    ///     Measured 2026-12-25 (rented Google Cloud machine,
    ///     4 processors,
    ///     with nothing else to do):
    ///     ratios 1.946 to 2.030 over five runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const MOST_TIMES_DOING_NOTHING = 3.05;
    /// ```
    const MOST_TIMES_DOING_NOTHING: f64 = 3.05;

    /// What:
    ///     Starts one program with `stdin` closed and both streams thrown away,
    ///     waits for it to end and answers the processor time it and its waited-for children used.
    /// Why:
    ///     `wait4` reports processor time in microseconds,
    ///     which keeps a run steady on a busy computer;
    ///     the reader gets the whole cost of a program that starts other programs too.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function processorTimeOfATurn(folder: string, program: string, arguments: string[]): number
    /// ```
    fn processor_time_of_a_turn(
        folder: &Path,
        program: &str,
        arguments: &[&OsStr],
    ) -> Duration {
        // What:     `Command::new` names the program, and the calls fill in the folder and arguments.
        // Why:      Each side is started exactly alike.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = new Command(program, arguments, folder);
        // ```
        let mut command = Command::new(program);
        // What:     `env_clear` drops the inherited variables, `env` sets one, `current_dir` sets the working folder,
        //           `args` adds every argument, and `Stdio::null()` throws the streams away.
        // Why:      The program reads no settings of this account and prints nothing while it is timed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.env = { HOME: join(folder, 'home') }; command.cwd = folder;
        // command.stdio = ['ignore', 'ignore', 'ignore'];
        // ```
        command
            .env_clear()
            .env("HOME", folder.join("home"))
            .current_dir(folder)
            .args(arguments)
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        // What:     `.spawn()` starts the program and answers a handle to the running process.
        // Why:      Its process number is what `wait4` waits for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = command.spawn();
        // ```
        let mut child = command.spawn().expect("start the program");
        // What:     `i32::try_from(child.id())` narrows the process number to the signed 32-bit number `wait4` takes;
        //           `i32` is signed, its siblings being the unsigned `u32` and the wider `i64`.
        // Why:      A process number that does not fit cannot be waited for as this call requires.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pid = child.pid;
        // ```
        let pid: i32 = i32::try_from(child.id()).expect("the process number fits a C integer");
        // What:     `status` receives the exit status and `usage` the resource usage;
        //           `unsafe { std::mem::zeroed() }` fills the C record with zero bytes before the call.
        // Why:      `wait4` writes both through pointers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = new Int32Array(1); const usage = {};
        // ```
        let mut status: libc::c_int = 0;
        let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
        // What:     `libc::wait4(pid, &mut status, 0, &mut usage)` waits for the process to end,
        //           reaps it and fills in its resource usage;
        //           `unsafe` marks the call that writes through both pointers.
        // Why:      One call both waits and reports the processor time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const waited = wait4(pid, status, 0, usage);
        // ```
        let waited = unsafe { libc::wait4(pid, &mut status, 0, &mut usage) };
        // What:     `assert_eq!` stops the test unless `wait4` answered the very process number it waited on.
        // Why:      A failed wait would leave the time zero and look fast.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (waited !== pid) throw new Error(`wait4 failed: ${errno}`);
        // ```
        assert_eq!(
            waited,
            pid,
            "wait4 failed: {}",
            std::io::Error::last_os_error()
        );
        // What:     `libc::WIFEXITED(status)` asks whether the program ended normally and
        //           `libc::WEXITSTATUS(status)` reads its exit code, which must be zero.
        // Why:      A program that failed at once would look fast.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!exitedWithZero(status)) throw new Error(`ended with ${status}`);
        // ```
        let succeeded = libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0;
        // `assert!` ends the test with the program's name when it did not succeed.
        assert!(succeeded, "{program} ended with status {status}");
        // What:     `child.wait()` tells the standard library the program was reaped; `wait4` already reaped it.
        // Why:      A spawned child dropped unwaited is the `zombie_processes` lint.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // child.wait();
        // ```
        let _ = child.wait();
        // What:     `ru_utime` and `ru_stime` are the user and kernel processor time as seconds and microseconds;
        //           the casts read them as the unsigned 64-bit `u64` of `Duration`, its narrower siblings being `u32`.
        // Why:      The comparison takes a `Duration`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const seconds = usage.ru_utime.tv_sec + usage.ru_stime.tv_sec;
        // ```
        let seconds: u64 = usage.ru_utime.tv_sec as u64 + usage.ru_stime.tv_sec as u64;
        // The microseconds of both halves, added.
        let microseconds = usage.ru_utime.tv_usec + usage.ru_stime.tv_usec;
        // What:     `u32::try_from(microseconds * 1_000)` turns the sum into nanoseconds,
        //           `u32` being the unsigned 32-bit whole number `Duration` takes for nanoseconds.
        // Why:      `Duration` counts small parts in nanoseconds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const nanoseconds = microseconds * 1000;
        // ```
        let nanoseconds: u32 =
            u32::try_from(microseconds * 1_000).expect("microseconds fit in a u32 of nanoseconds");
        // What:     `Duration::new(seconds, nanoseconds)` builds the span; the tail expression returns it.
        // Why:      It is the turn's time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return seconds * 1e9 + nanoseconds;
        // ```
        return Duration::new(seconds, nanoseconds);
    }

    /// What:
    ///     The two sides that take turns:
    ///     storing a target and `true`.
    /// Why:
    ///     A turn of either side needs the same fixture folder and runtime folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type AStoredTargetAndTrue = { folder: string; runtime: string };
    /// ```
    struct AStoredTargetAndTrue {
        /// The folder holding the empty home the program is given.
        folder: PathBuf,
        /// The folder the target file is stored in.
        runtime: PathBuf,
    }

    /// What:
    ///     `impl TimeASide for AStoredTargetAndTrue` gives the comparison the method it asks for.
    /// Why:
    ///     The subject stores a target and the control does nothing,
    ///     started alike.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// class AStoredTargetAndTrue { time(side: 'subject' | 'control'): number }
    /// ```
    impl TimeASide for AStoredTargetAndTrue {
        fn time(
            &mut self,
            side: Side,
        ) -> Duration {
            // What:     `side == Side::Subject` asks whether this turn is the program under test.
            // Why:      The two sides are different programs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (side === 'subject') { ... }
            // ```
            if side == Side::Subject {
                // What:     A borrowed list of three arguments: the option, the stored folder and the temperature.
                //           `self.runtime.as_os_str()` lends the path as the text the system holds.
                // Why:      The program stores the target where the fixture makes it writable.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const args = ['--runtime-dir', this.runtime, '80'];
                // ```
                let arguments: [&OsStr; 3] = [
                    OsStr::new("--runtime-dir"),
                    self.runtime.as_os_str(),
                    OsStr::new(WANTED_CELSIUS),
                ];
                // What:     `env!("CARGO_BIN_EXE_set-max-cpu-temp")` is the path of the program Cargo built for this run.
                // Why:      The test times the built program, not an installed one.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return processorTimeOfATurn(this.folder, builtProgram, args);
                // ```
                return processor_time_of_a_turn(
                    &self.folder,
                    env!("CARGO_BIN_EXE_set-max-cpu-temp"),
                    &arguments,
                );
            }
            // What:     `&[]` lends an empty argument list.
            // Why:      `true` takes none.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return processorTimeOfATurn(this.folder, '/usr/bin/true', []);
            // ```
            return processor_time_of_a_turn(&self.folder, TRUE_PROGRAM, &[]);
        }
    }

    /// What:
    ///     `#[test]` registers this function as a test;
    ///     it fails when storing a target takes more processor time than the bound allows beside `true`.
    /// Why:
    ///     A slower store is a slower command for the person at the shell.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// test('storing a target costs little beside a program that does nothing', () => {});
    /// ```
    #[test]
    fn storing_a_target_costs_little_beside_a_program_that_does_nothing() {
        // What:     `fresh_folder()` makes the disposable folder with its `home` and `runtime` folders.
        // Why:      No turn reads or writes this account's real folders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = freshFolder();
        // ```
        let folder = fresh_folder();
        // The runtime folder the program stores the target in.
        let runtime = folder.path().join("runtime");
        // What:     `start_program` runs the built program once; `.status.code()` is its exit code.
        // Why:      A test must prove the program does its work before timing it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const once = startProgram(folder.path, runtime, ['80']);
        // ```
        let once = start_program(folder.path(), &runtime, &[WANTED_CELSIUS]);
        // `assert_eq!` stops the test with the program's message unless it ended with status 0.
        assert_eq!(
            once.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&once.stderr)
        );
        // What:     `AStoredTargetAndTrue { ... }` fills the record; `.to_path_buf()` copies the lent folder into an owned path.
        // Why:      The comparison asks the record for turns until the test ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const programs = { folder: folder.path, runtime };
        // ```
        let mut programs = AStoredTargetAndTrue {
            folder: folder.path().to_path_buf(),
            runtime,
        };
        // What:     `compare_two_programs` takes the turns and answers a judgement;
        //           `.expect_within` prints its numbers and stops the test unless within the bound.
        // Why:      Every run leaves the ratio it was judged on in the log.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // compareTwoPrograms(programs, rounds, bounds).expectWithin('storing a target against true');
        // ```
        compare_two_programs(
            &mut programs,
            Rounds {
                warm_up: 0,
                at_least: TURNS,
                at_most: TURNS_AT_MOST,
            },
            Bounds {
                figure: Figure::NearFastest,
                most_times: MOST_TIMES_DOING_NOTHING,
                most_control_spread: MOST_SPREAD_OF_TRUE,
            },
        )
        .expect_within("speed: storing a target against true, processor time");
    }
}
