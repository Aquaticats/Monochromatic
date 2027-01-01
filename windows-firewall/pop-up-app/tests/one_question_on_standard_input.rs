//! What:
//!     Starts the built `wfwc-popup` program the way the wfwc service does:
//!     one line on standard input,
//!     then its exit status and its two output streams.
//! Why:
//!     The tests inside `src/` call the question parser.
//!     Only a started program shows the exit status the service reads.
//!
//!     A valid question opens a window on Windows,
//!     so the test that expects the program to refuse such a question is built for other systems only.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('wfwc-popup', () => { /* spawnSync with `input`; read status, stdout, stderr */ });
//! ```

use monochromatic_empty_home as _;

/// Import the file system calls.
/// What:
///     `std` is the library that ships with Rust,
///     and `fs` is its module of file system calls
///     (a module is a named group of items).
///     `::` steps from a group into what it holds.
/// Why:
///     The program is given a home folder of the test's own,
///     which has to exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// Import the trait that writes bytes into a pipe.
/// What:
///     A trait is a set of methods a type can have,
///     much like a TS interface,
///     and its methods can be called only where the trait is imported.
///     `Write` is the trait with `write_all`;
///     its sibling `Read` takes bytes out.
/// Why:
///     The test writes the question into the program's standard input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `child.stdin.write(text)`.
/// ```
use std::io::Write;

/// Import the type of a borrowed file system path.
/// What:
///     `Path` is a view of a path that someone else owns.
///     Its sibling `PathBuf` owns its text and can grow.
/// Why:
///     Cargo's scratch folder arrives as text and the home folder is built below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::Path;

/// Import the builder that starts another program.
/// What:
///     `Command` collects a program,
///     its variables,
///     its working folder and its streams,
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
///     `Stdio::piped()` connects a stream to the test through a pipe;
///     its siblings are `inherit()` (the test's own stream) and `null()` (nothing).
/// Why:
///     The test writes the input and reads both outputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The `stdio: 'pipe'` option of `spawnSync`.
/// ```
use std::process::Stdio;

/// Import the sentences the pop-up prints.
/// What:
///     `wfwc_rule_core` is the library of this project that holds every sentence a person reads,
///     and `pop_up_text` is its module for the pop-up.
/// Why:
///     The tests compare the program's refusal with the sentence the program itself uses,
///     so a reworded sentence does not fail them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as popUpText from 'wfwc-rule-core/pop-up-text';
/// ```
use wfwc_rule_core::pop_up_text;

/// What:
///     A question as `to_json_line` in `package/windows-firewall/service-app/src/popup_question.rs` writes it:
///     one compact JSON object with these members.
///     The program name,
///     the path and the address are made up.
///     `r#"..."#` is a raw string,
///     in which quotes and backslashes stand for themselves,
///     and `&str` is borrowed text;
///     its sibling `String` owns its text.
/// Why:
///     The tests send this question as it is,
///     and once with a member added.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUESTION = String.raw`{"name":"updater.exe", ...}`;
/// ```
const QUESTION: &str = r#"{"name":"updater.exe","path":"C:\\Tools\\updater.exe","signer":null,"connection":{"protocol":"tcp","port":443,"address":"203.0.113.7"}}"#;

/// What:
///     The status that means standard input did not hold a question,
///     as the README states it.
///     `i32` is a whole number that may be negative;
///     `u32` and `i64` are its siblings.
/// Why:
///     `i32` is the type an exit status is reported in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BAD_QUESTION = 2;
/// ```
const BAD_QUESTION: i32 = 2;

/// What:
///     The status that means the window could not start,
///     as the README states it.
///     `#[cfg(not(windows))]` builds the line on systems other than Windows only.
/// Why:
///     Only the test of those systems reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOW_FAILED = 1;
/// ```
#[cfg(not(windows))]
const WINDOW_FAILED: i32 = 1;

/// What:
///     `fn answer_to(input: &str) -> Output` starts the built program,
///     writes `input` to its standard input,
///     closes it,
///     waits for the end and gives back what the program did.
///     `&str` lends the text;
///     `->` names the type that comes back.
/// Why:
///     Every test starts the program here,
///     cut off from this machine's settings the same way.
///     The text is only read,
///     so it is borrowed and not an owned `String`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerTo(input: string): SpawnSyncReturns<Buffer>;
/// ```
fn answer_to(input: &str) -> Output {
    // What:     `env!("CARGO_TARGET_TMPDIR")` is a macro (the `!` marks one) that pastes in,
    //           while the test is built,
    //           the scratch folder Cargo keeps for tests under its build folder.
    //           `Path::new` reads that text as a path and `join` builds a path below it.
    // Why:      The program gets a home folder that is not a person's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = join(buildScratch, 'wfwc-popup-home');
    // ```
    let home = Path::new(env!("CARGO_TARGET_TMPDIR")).join("wfwc-popup-home");
    // What:     `create_dir_all` makes the folder if it is not there,
    //           `&home` lends the path,
    //           and `.expect("...")` ends the test with this message when it fails.
    // Why:      The program is started inside it, and two tests may make it at the same time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(home, { recursive: true });
    // ```
    fs::create_dir_all(&home).expect("make the home folder");
    // What:     `Command::new(...)` begins the description of a program to start.
    //           `env!("CARGO_BIN_EXE_wfwc-popup")` is the path of the program Cargo built for this run.
    //           `env_clear` drops every inherited variable (no display,
    //           no session bus),
    //           `env` sets one,
    //           `current_dir` sets the working folder,
    //           the three `Stdio::piped()` calls make pipes,
    //           and `spawn()` starts the program without waiting for it.
    //           `mut` lets the next lines change `child`.
    // Why:      The test has to write the input while the program runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(builtProgramPath, [], { env: { HOME: home }, cwd: home, stdio: 'pipe' });
    // ```
    let mut child = Command::new(env!("CARGO_BIN_EXE_wfwc-popup"))
        .env_clear()
        .env("HOME", &home)
        .current_dir(&home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start the built wfwc-popup program");
    // What:     `child.stdin.take()` moves the input pipe out of `child`;
    //           `write_all` writes every byte and `as_bytes()` lends the text as bytes.
    //           Nothing keeps the pipe,
    //           so it is closed where the statement ends.
    // Why:      The program sees the end of its input,
    //           as it does when the service closes the pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.stdin.end(input);
    // ```
    child
        .stdin
        .take()
        .expect("a pipe to standard input")
        .write_all(input.as_bytes())
        .expect("write to the program's standard input");
    // What:     `wait_with_output()` waits for the end and collects both streams.
    // Why:      Every test needs the status and both streams.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await outputOf(child);
    // ```
    return child
        .wait_with_output()
        .expect("wait for wfwc-popup to end");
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
///     The inputs are a line that is not JSON,
///     the question with a member the program does not know,
///     and no input at all.
/// Why:
///     Each has to end with the status for a bad question,
///     print nothing the service would read as an answer,
///     and say on standard error what was wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a line that is no question', () => {});
/// ```
#[test]
fn a_line_that_is_no_question_is_refused_with_the_bad_question_status() {
    // What:     `replacen('{', ..., 1)` copies the question with the first `{` replaced,
    //           which puts one more member in front.
    //           The result is a new, owned `String`.
    // Why:      The only difference from a good question is the unknown member.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const withUnknownMember = QUESTION.replace('{', '{"waiting":1,');
    // ```
    let with_unknown_member = QUESTION.replacen('{', r#"{"waiting":1,"#, 1);
    // What:     `for (input, said) in [...]` takes each pair apart:
    //           what is sent,
    //           and how the refusal has to begin.
    //           `&with_unknown_member` lends the owned text.
    //           `to_string()` makes an owned copy of a fixed sentence,
    //           so that the three entries have one type.
    // Why:      Each input is refused for its own reason, and the test expects that reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [input, said] of [['this is not a question\n', popUpText.invalidQuestionMessage('')] /* */]) {}
    // ```
    for (input, said) in [
        (
            "this is not a question\n",
            pop_up_text::invalid_question_message(""),
        ),
        (
            &with_unknown_member,
            pop_up_text::invalid_question_message("unknown field `waiting`"),
        ),
        ("", pop_up_text::empty_question_message().to_string()),
    ] {
        let output = answer_to(input);
        // `&output.stderr` lends the bytes to be read as text.
        let errors = text_of(&output.stderr);
        // What:     `assert_eq!` ends the test when its two sides differ.
        //           `Some(BAD_QUESTION)` is "there is a status, and it is that one":
        //           `code()` gives `None` for a program that a signal ended.
        //           `"{input}: {errors}"` is shown on failure.
        // Why:      The service tells a bad question from a window that failed by this status.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert.equal(output.status, BAD_QUESTION, `${input}: ${errors}`);
        // ```
        assert_eq!(
            output.status.code(),
            Some(BAD_QUESTION),
            "{input}: {errors}"
        );
        // `&output.stdout`: nothing that the service could take for an answer.
        assert_eq!(text_of(&output.stdout), "", "{input}");
        // What:     `stderr_line` puts the program's name in front,
        //           `&said` lends the sentence to it,
        //           `starts_with` looks at the front of the text,
        //           and `assert!` ends the test when that is false.
        // Why:      The message has to say what was wrong with the input.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert.ok(errors.startsWith(popUpText.stderrLine(said)), errors);
        // ```
        assert!(
            errors.starts_with(&pop_up_text::stderr_line(&said)),
            "{input}: {errors}"
        );
    }
}

/// What:
///     A good question on a system without the window.
///     `#[cfg(not(windows))]` leaves this test out of a Windows build.
/// Why:
///     The program has to say that it runs on Windows only and give no answer.
///     On Windows the same question opens a window,
///     which no test may do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it.skipIf(process.platform === 'win32')('answers that it runs on Windows only', () => {});
/// ```
#[cfg(not(windows))]
#[test]
fn a_question_is_answered_with_windows_only_on_other_systems() {
    // What:     `format!` builds an owned `String` from a pattern,
    //           here the question followed by a line ending,
    //           and `&` lends it to the helper.
    // Why:      The service ends its line this way, and the program gets the same.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = answerTo(`${QUESTION}\n`);
    // ```
    let output = answer_to(&format!("{QUESTION}\n"));
    // `&output.stderr` lends the bytes to be read as text.
    let errors = text_of(&output.stderr);
    // `Some(...)`: there is a status, and it is that of a window that could not start.
    assert_eq!(output.status.code(), Some(WINDOW_FAILED), "{errors}");
    // `&output.stdout`: no answer line.
    assert_eq!(text_of(&output.stdout), "");
    // `format!` adds the line ending to the sentence with the program's name in front.
    assert_eq!(
        errors,
        format!(
            "{}\n",
            pop_up_text::stderr_line(pop_up_text::windows_only_message())
        )
    );
}
