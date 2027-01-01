//! What:
//!     Starts the built `wfwc` program with typed words,
//!     then reads its exit status and its two output streams.
//! Why:
//!     The tests inside `src/` call the functions behind the commands.
//!     Only a started program shows what a person or a script gets back.
//!
//!     Every start here changes nothing:
//!     on Windows the words ask for help or are mistyped,
//!     and on other systems the program refuses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('wfwc', () => { /* spawnSync(builtWfwc, words); read status, stdout, stderr */ });
//! ```

use monochromatic_empty_home as _;

/// Import the Windows-only settings of a program start.
/// What:
///     `std` is the library that ships with Rust.
///     `CommandExt` is a trait,
///     which is a set of methods much like a TS interface,
///     and its methods can be called only where the trait is imported.
///     It adds `creation_flags` to `Command`.
///     `#[cfg(windows)]` builds the line on Windows only.
/// Why:
///     The program is started without a visible window there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the `windowsHide` option of `spawnSync`.
/// ```
#[cfg(windows)]
use std::os::windows::process::CommandExt;

/// Import the builder that starts another program.
/// What:
///     `Command` collects a program,
///     its words and its streams,
///     and then starts it.
///     Its sibling `Child` is a program that already runs.
/// Why:
///     The tests start the built program.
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

/// Import the choice of what a program's stream is connected to.
/// What:
///     `Stdio::null()` connects a stream to nothing;
///     its siblings are `piped()` (the test) and `inherit()` (the test's own stream).
/// Why:
///     Nobody answers in a test,
///     so a program that asks reads the end of its input instead of waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The `stdio: ['ignore', 'pipe', 'pipe']` option of `spawnSync`.
/// ```
use std::process::Stdio;

/// What:
///     The status of a start that did what it was asked.
///     `i32` is a whole number that may be negative;
///     `u32` and `i64` are its siblings.
/// Why:
///     `i32` is the type an exit status is reported in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DONE = 0;
/// ```
#[cfg(windows)]
const DONE: i32 = 0;

/// What:
///     The status that means the typed words were not understood.
/// Why:
///     A script tells a mistyped command from one that failed by this number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_UNDERSTOOD = 2;
/// ```
#[cfg(windows)]
const NOT_UNDERSTOOD: i32 = 2;

/// What:
///     The status of a start on a system other than Windows.
///     `#[cfg(not(windows))]` builds the line on those systems only.
/// Why:
///     Only the test of those systems reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WRONG_SYSTEM = 1;
/// ```
#[cfg(not(windows))]
const WRONG_SYSTEM: i32 = 1;

/// What:
///     `fn answer_to(words: &[&str]) -> Output` starts the built program with these words,
///     waits for its end and gives back what it did.
///     `&[&str]` is a borrowed list of borrowed texts;
///     its sibling `Vec<String>` owns the list and the texts.
///     `->` names the type that comes back.
/// Why:
///     Every test starts the program the same way,
///     and the words are only read,
///     so they are borrowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerTo(words: string[]): SpawnSyncReturns<Buffer>;
/// ```
fn answer_to(words: &[&str]) -> Output {
    // What:     `Command::new(...)` begins the description of a program to start.
    //           `env!("CARGO_BIN_EXE_wfwc")` is a macro (the `!` marks one) that pastes in,
    //           while the test is built,
    //           the path of the program Cargo built for this run.
    //           `mut` lets the next lines change `command`.
    // Why:      The test has to start this build and not a `wfwc` that is installed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = { file: builtWfwcPath, options: {} };
    // ```
    let mut command = Command::new(env!("CARGO_BIN_EXE_wfwc"));
    // What:     `args` adds the words and `stdin` connects the input to nothing.
    // Why:      A question then ends at once instead of holding the test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.words = words; command.options.stdio = ['ignore', 'pipe', 'pipe'];
    // ```
    command.args(words).stdin(Stdio::null());
    // What:     `creation_flags` passes Windows a number whose bits are settings.
    //           `CREATE_NO_WINDOW` is the bit for a console nobody sees,
    //           and `.0` takes the number out of the type that wraps it.
    // Why:      Windows gives the program a console of its own then,
    //           which is how other programs start one in the background.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.platform === 'win32') command.options.windowsHide = true;
    // ```
    #[cfg(windows)]
    command.creation_flags(windows::Win32::System::Threading::CREATE_NO_WINDOW.0);
    // What:     `output()` starts the program,
    //           waits for its end and collects both streams.
    //           `.expect("...")` ends the test with this message when it cannot be started.
    // Why:      Every test needs the status and both streams.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return spawnSync(command.file, command.words, command.options);
    // ```
    return command.output().expect("start the built wfwc program");
}

/// What:
///     `fn text_of(bytes: &[u8]) -> String` reads bytes a program wrote as text.
///     `u8` is one byte and `&[u8]` a borrowed run of them.
/// Why:
///     A failed assertion then shows words instead of a list of numbers.
///     The result is an owned `String`,
///     not a borrowed `&str`,
///     so it can be kept and searched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textOf(bytes: Uint8Array): string { return new TextDecoder().decode(bytes); }
/// ```
fn text_of(bytes: &[u8]) -> String {
    // What:     `from_utf8_lossy` reads the bytes as UTF-8 and puts a mark for any that are not,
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
///     `#[test]` marks a function the test runner calls.
///     `--help` prints the commands and ends well.
/// Why:
///     It is the first thing a person or a script tries,
///     and it has to work without the service and without an administrator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('help lists the commands', () => { ... });
/// ```
#[cfg(windows)]
#[test]
fn help_lists_the_commands() {
    // `&["--help"]` lends a list with one word.
    let output = answer_to(&["--help"]);
    // `&output.stdout` lends the bytes the program wrote.
    let shown = text_of(&output.stdout);
    // What:     `assert_eq!` ends the test when the two values differ and shows both.
    //           `code()` is `Some(number)` when the program ended by itself
    //           and `None` when something killed it;
    //           `Some` and `None` stand in for a value and `undefined`.
    // Why:      A script reads this number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.status).toBe(DONE);
    // ```
    assert_eq!(output.status.code(), Some(DONE), "{shown}");
    // `for` over a list written in place checks one command after the other.
    for command in ["wfwc allow", "wfwc block", "wfwc rules", "wfwc doctor"] {
        // `assert!` ends the test when the condition is false and shows the text after it.
        assert!(shown.contains(command), "{command} is missing: {shown}");
    }
    assert_eq!(text_of(&output.stderr), "");
}

/// What:
///     A mistyped command is answered with the nearest one,
///     and that is the last thing `wfwc` says.
/// Why:
///     The program has a console of its own in this test,
///     as after a double click,
///     but nobody can press Enter in it.
///     It must not offer to wait for that,
///     because a program that left the input open would wait with it for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a mistyped command names the nearest one and ends', () => { ... });
/// ```
#[cfg(windows)]
#[test]
fn a_mistyped_command_names_the_nearest_one_and_ends() {
    let output = answer_to(&["blokc", "cargo"]);
    let shown = text_of(&output.stdout);
    assert_eq!(output.status.code(), Some(NOT_UNDERSTOOD), "{shown}");
    // `trim_end` drops the line end, and `ends_with` fails when anything follows the question.
    assert!(shown.trim_end().ends_with("wfwc block cargo ?"), "{shown}");
}

/// What:
///     On a system other than Windows the program says that it needs Windows and reports a failure.
/// Why:
///     A script that starts it there must not take the refusal for a success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('other systems are refused', () => { ... });
/// ```
#[cfg(not(windows))]
#[test]
fn other_systems_are_refused() {
    let output = answer_to(&["--help"]);
    let errors = text_of(&output.stderr);
    // `Some(...)` is the value a program that ended by itself reports; `None` means it was killed.
    assert_eq!(output.status.code(), Some(WRONG_SYSTEM), "{errors}");
    assert_eq!(text_of(&output.stdout), "");
    // `assert!` ends the test when the condition is false and shows the text after it.
    assert!(errors.contains("Windows"), "{errors}");
}
