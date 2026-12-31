//! What:
//!     Starts the built `wfwc-svc` program with a word it does not know,
//!     then reads its exit status and its two output streams.
//! Why:
//!     The tests inside `src/` call the functions behind the service.
//!     Only a started program shows the exit status that `wfwc` and a script read.
//!
//!     An unknown word is the one start that changes nothing on Windows:
//!     it installs,
//!     starts and removes no service.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // test('wfwc-svc', () => { /* spawnSync(builtService, ['no-such-word']); read status and streams */ });
//! ```

use monochromatic_empty_home as _;

/// Import the builder that starts another program.
/// What:
///     `std` is the library that ships with Rust.
///     `Command` collects a program,
///     its words and its streams,
///     and then starts it.
///     Its sibling `Child` is a program that already runs.
/// Why:
///     The test starts the built program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the choice of what a program's stream is connected to.
/// What:
///     `Stdio::null()` connects a stream to nothing;
///     its siblings are `piped()` (the test) and `inherit()` (the test's own stream).
/// Why:
///     Nobody answers in a test,
///     so the program must not wait for the test's own input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The `stdio: ['ignore', 'pipe', 'pipe']` option of `spawnSync`.
/// ```
use std::process::Stdio;

/// What:
///     A word that is none of the commands of `wfwc-svc`.
///     `&str` is borrowed text;
///     its sibling `String` owns its text.
/// Why:
///     The refusal has to repeat it,
///     so the test sends it and looks for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNKNOWN_WORD = 'no-such-word';
/// ```
const UNKNOWN_WORD: &str = "no-such-word";

/// What:
///     The status of a start that was refused.
///     `i32` is a whole number that may be negative;
///     `u32` and `i64` are its siblings.
/// Why:
///     `i32` is the type an exit status is reported in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REFUSED = 1;
/// ```
const REFUSED: i32 = 1;

/// What:
///     What the refusal has to name:
///     the unknown word on Windows,
///     and Windows itself on every other system.
///     `cfg!(windows)` is a macro (the `!` marks one) that is `true` in a build for Windows.
///     `if` gives a value here,
///     like `? :` in TS.
/// Why:
///     Whoever reads the refusal has to see what to change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAMED_IN_THE_REFUSAL = process.platform === 'win32' ? UNKNOWN_WORD : 'Windows';
/// ```
const NAMED_IN_THE_REFUSAL: &str = if cfg!(windows) {
    UNKNOWN_WORD
} else {
    "Windows"
};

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
///     The program refuses the word,
///     says why on standard error and reports a failure.
/// Why:
///     A refusal that reported success would look like a service that was installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an unknown word is refused with a failure', () => { ... });
/// ```
#[test]
fn an_unknown_word_is_refused_with_a_failure() {
    // What:     `Command::new(...)` begins the description of a program to start.
    //           `env!("CARGO_BIN_EXE_wfwc-svc")` pastes in,
    //           while the test is built,
    //           the path of the program Cargo built for this run.
    //           `arg` adds the word,
    //           `stdin` connects the input to nothing,
    //           and `output()` starts the program,
    //           waits for its end and collects both streams.
    //           `.expect("...")` ends the test with this message when it cannot be started.
    // Why:      The test has to start this build and not a service program that is installed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = spawnSync(builtServicePath, [UNKNOWN_WORD], { stdio: ['ignore', 'pipe', 'pipe'] });
    // ```
    let output = Command::new(env!("CARGO_BIN_EXE_wfwc-svc"))
        .arg(UNKNOWN_WORD)
        .stdin(Stdio::null())
        .output()
        .expect("start the built wfwc-svc program");
    // `&output.stderr` lends the bytes the program wrote.
    let errors = text_of(&output.stderr);
    // What:     `assert_eq!` ends the test when the two values differ and shows both.
    //           `code()` is `Some(number)` when the program ended by itself
    //           and `None` when something killed it;
    //           `Some` and `None` stand in for a value and `undefined`.
    // Why:      `wfwc` and scripts read this number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.status).toBe(REFUSED);
    // ```
    assert_eq!(output.status.code(), Some(REFUSED), "{errors}");
    assert_eq!(text_of(&output.stdout), "");
    // `assert!` ends the test when the condition is false and shows the text after it.
    assert!(errors.contains(NAMED_IN_THE_REFUSAL), "{errors}");
}
