//! What:
//!     `wfwc-popup` is the one-question window the wfwc service starts for a refused program.
//! Why:
//!     It reads one JSON question from standard input,
//!     shows the pop-up if it runs on Windows,
//!     and writes one JSON answer line on standard output with an exit code that says whether an answer exists.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // main(): read stdin line -> show window -> write stdout line -> exit code
//! ```

#![cfg_attr(windows, windows_subsystem = "windows")]
#![deny(unsafe_op_in_unsafe_fn)]
// What: Allow unused pure-logic items on platforms without the window.
// Why: Linux compiles those modules only for their tests; Windows is their only production caller.
//
// In TS you'd write (pseudocode):
// ```ts
// // allow unused exports when building the test-only platform
// ```
#![cfg_attr(not(windows), allow(dead_code))]

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///     `mod answer;` declares the answer value types and JSON writer.
/// Why:
///     The state machine and the output step share one answer shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as answer from './answer';
/// ```
#[cfg(any(windows, test))]
mod answer;

/// What:
///     `mod click_guard;` declares the pure readiness check for Allow and Block clicks.
/// Why:
///     The window must ignore early clicks and pointers placed by another program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as click_guard from './click_guard';
/// ```
#[cfg(any(windows, test))]
mod click_guard;

/// What:
///     `mod display_text;` declares text cleaning and the fixed visible sentences.
/// Why:
///     Stranger-supplied names and paths must be made safe before display.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as display_text from './display_text';
/// ```
#[cfg(any(windows, test))]
mod display_text;

/// What:
///     `mod input_source;` declares Windows' click-origin classification and its non-Windows stub.
/// Why:
///     The state machine needs to know whether a click was HARDWARE.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as input_source from './input_source';
/// ```
#[cfg(any(windows, test))]
mod input_source;

/// What:
///     `mod layout;` declares the shared logical geometry and list placement math.
/// Why:
///     The Slint markup and the Win32 placement code must agree on positions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as layout from './layout';
/// ```
#[cfg(any(windows, test))]
mod layout;

/// What:
///     `mod pointer_rest;` declares one button's pointer-rest record and its event rules.
/// Why:
///     Linux tests prove pointer arrival,
///     leaving,
///     lists,
///     touch,
///     pen and program moves before the Windows window uses them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as pointer_rest from './pointer_rest';
/// ```
#[cfg(any(windows, test))]
mod pointer_rest;

/// What:
///     `mod prompt_state;` declares the pure window state machine.
/// Why:
///     Linux tests prove defaults,
///     countdown,
///     choices and answers without a window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as prompt_state from './prompt_state';
/// ```
#[cfg(any(windows, test))]
mod prompt_state;

/// What:
///     `mod question;` declares the question JSON parser and validator.
/// Why:
///     Malformed input must fail before a window opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as question from './question';
/// ```
mod question;

/// What:
///     `mod app_error;` is gated to Windows because only the window setup fails.
/// Why:
///     The error type keeps window start-up failures as a standard Rust error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as app_error from './app_error';
/// ```
#[cfg(windows)]
mod app_error;

/// What:
///     `mod window_placement;` is gated to Windows because it calls User32.
/// Why:
///     It applies the never-activate style,
///     topmost order and screen-corner placement that only Windows provides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as window_placement from './window_placement';
/// ```
#[cfg(windows)]
mod window_placement;

/// What:
///     `mod system_theme;` is gated to Windows because it reads the Windows registry theme setting.
/// Why:
///     The pop-up follows Windows' light or dark app theme.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as system_theme from './system_theme';
/// ```
#[cfg(windows)]
mod system_theme;

/// What:
///     `mod app;` is gated to Windows because it drives the Slint window there.
/// Why:
///     Linux builds only need the pure logic and its tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as app from './app';
/// ```
#[cfg(windows)]
mod app;

/// Import the shared question parser used by the input step.
/// What:
///     `crate::question::parse_line` reads one JSON line into a `Question`.
/// Why:
///     `main` reads the one JSON line from standard input through this parser,
///     so valid and invalid input follow the same checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parse_line } from './question';
/// ```
use crate::question::parse_line;

/// Import the question type held between input and window steps.
/// What:
///     `crate::question::Question` is the typed one-question value.
/// Why:
///     The Windows app receives this type,
/// and the non-Windows build discards it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Question } from './question';
/// ```
use crate::question::Question;

/// Import the read and platform refusal words from rule core.
/// What:
///     `wfwc_rule_core::pop_up_text` holds the read and platform refusal sentences
///     and the `stderr_line` helper that wraps them for standard error.
/// Why:
///     `main` reports a failed stdin read,
///     a failed answer write and a non-Windows run with these shared sentences,
///     so the program's one-line errors keep the owner's wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as popUpText from 'wfwc-rule-core/pop-up-text';
/// ```
use wfwc_rule_core::pop_up_text;

/// Import the answer type for the writer signature on Windows.
/// What:
///     `crate::answer::Answer` is the typed answer to print.
/// Why:
///     The Windows output step serializes the whole answer value with the shared module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Answer } from './answer';
/// ```
#[cfg(windows)]
use crate::answer::Answer;

/// Import `BufRead` for reading one line from standard input.
/// What:
///     `std::io::BufRead::read_line` appends one input line to a String.
/// Why:
///     `main` reads exactly one line of JSON from standard input,
///     so `read_line` is the input call it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // stdin.readLine()
/// ```
use std::io::BufRead;

/// Import `Write` for writing and flushing the answer line.
/// What:
///     `std::io::Write` provides `writeln!` and `flush` for standard output.
/// Why:
///     `write_answer` writes one line to standard output and flushes it,
///     so the service receives the complete answer before the process exits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // stdout.write(text); stdout.flush();
/// ```
#[cfg(windows)]
use std::io::Write;

/// What:
///     `const EXIT_ANSWER: i32` is the exit code used when an answer was printed.
/// Why:
///     The exit code tells the service whether an answer exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXIT_ANSWER = 0;
/// ```
#[cfg(windows)]
const EXIT_ANSWER: i32 = 0;

/// What:
///     `const EXIT_WINDOW_FAILED: i32` is the exit code used when the question parsed but the window could not start.
/// Why:
///     The service can tell a failed window from malformed input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXIT_WINDOW_FAILED = 1;
/// ```
const EXIT_WINDOW_FAILED: i32 = 1;

/// What:
///     `const EXIT_BAD_QUESTION: i32` is the exit code used when standard input did not hold a valid question.
/// Why:
///     The service can distinguish bad input from a display failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXIT_BAD_QUESTION = 2;
/// ```
const EXIT_BAD_QUESTION: i32 = 2;

/// What:
///     `fn read_error_message(error: std::io::Error) -> String` phrases a failed
///     standard input read for the service log.
/// Why:
///     Passing a named function to `map_err` keeps the read call clear of a closure that captures nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readErrorMessage(error: Error): string { return `cannot read standard input: ${error.message}`; }
/// ```
fn read_error_message(error: std::io::Error) -> String {
    // What: Build the sentence with the platform read failure.
    // Why: The service log then says which read failed and why.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot read standard input: ${error.message}`;
    // ```
    let detail = error.to_string();
    return pop_up_text::standard_input_read_error(&detail);
}

/// What:
///     `fn question_error_message(error: QuestionError) -> String` turns a
///     malformed-input error into the plain message main prints.
/// Why:
///     Passing a named function to `map_err` keeps the parse call clear of a closure that captures nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function questionErrorMessage(error: Error): string { return String(error); }
/// ```
fn question_error_message(error: crate::question::QuestionError) -> String {
    // What: Convert the question error into its displayed text.
    // Why: Main prints this message before exiting with the bad-question code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return error.toString();
    // ```
    return error.to_string();
}

/// What:
///     `fn read_question() -> Result<Question, String>` reads the first line of standard input and parses it.
/// Why:
///     Standard input is the only channel carrying the question,
///     and one line is the whole protocol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readQuestion(): Question
/// ```
fn read_question() -> Result<Question, String> {
    // What: Hold the one line of input text.
    // Why: The parser needs the line as a complete string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let line = '';
    // ```
    let mut line = String::new();
    // What: Lock standard input and read one line into the buffer.
    // Why: Reading one line leaves any further bytes untouched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = process.stdin.readLine(line);
    // ```
    let mut input = std::io::stdin().lock();
    // What: Read the line and turn a read error into a failure message.
    // Why: A closed or broken standard input cannot supply a question.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = input.readLine(line);
    // ```
    let count = input.read_line(&mut line).map_err(read_error_message);
    // What: Fail when standard input was empty.
    // Why: The parser would only report an empty question, which is clearer here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (count === 0) throw new Error('standard input is empty');
    // ```
    match count {
        // What: A read line is passed to the shared parser.
        // Why: Parsing and validation live in the question module.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Ok(_) => parse_line(line)
        // ```
        Ok(_) => return parse_line(&line).map_err(question_error_message),
        // What: A read error is returned as a plain message.
        // Why: The caller prints it to standard error and exits with no answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Err(message) => Err(message)
        // ```
        Err(message) => return Err(message),
    }
}

/// What:
///     `fn write_answer(answer: &Answer) -> bool` prints one JSON line to standard output and flushes it.
/// Why:
///     The answer must reach the service before the process exits,
///     and a failed write means no answer was delivered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAnswer(answer: Answer): boolean
/// ```
#[cfg(windows)]
fn write_answer(answer: &Answer) -> bool {
    // What: Serialize the answer into compact JSON text.
    // Why: The service parses one compact line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = toJson(answer);
    // ```
    let text = match crate::answer::to_json(answer) {
        // What: Keep the serialized answer text.
        // Why: Standard output receives this one compact line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Ok(value) => value
        // ```
        Ok(value) => value,
        // What: Report a serialization failure on standard error.
        // Why: A failed answer write must not panic the service.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Err(message) => { console.error(popUpText.stderrLine(message)); return false; }
        // ```
        Err(message) => {
            // What: Prefix the failure with the pop-up program name.
            // Why: The service log shows which program failed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const line = popUpText.stderrLine(message);
            // ```
            let line = pop_up_text::stderr_line(&message);
            // What: Print the failure line.
            // Why: The exit code alone does not say why no answer was written.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(line);
            // ```
            eprintln!("{line}");
            // What: Report that no answer reached standard output.
            // Why: The caller returns the window-failed exit code.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return false;
            // ```
            return false;
        }
    };
    // What: Lock standard output for the one line.
    // Why: Locking avoids interleaving with any other write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdout = process.stdout;
    // ```
    let mut stdout = std::io::stdout().lock();
    // What: Write the text followed by a newline.
    // Why: One line of JSON ends with the line ending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = stdout.write(text + '\n');
    // ```
    let written = writeln!(stdout, "{text}");
    // What: Fail when writing the line failed.
    // Why: Without the line there is no answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!written) return false;
    // ```
    if written.is_err() {
        // What: Report that no answer reached standard output.
        // Why: The exit code will say there is no answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }
    // What: Flush standard output before returning.
    // Why: The pipe reader must see the line before the process exits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return stdout.flush();
    // ```
    return stdout.flush().is_ok();
}

/// What:
///     `fn run() -> i32` performs the input,
///     window and output steps and returns the process exit code.
/// Why:
///     Keeping the flow in one function keeps main a thin wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(): number
/// ```
fn run() -> i32 {
    // What: Read and parse the one question line.
    // Why: A bad question must exit before any window appears.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const question = readQuestion();
    // ```
    let question = match read_question() {
        // What: Keep a valid question for the platform step.
        // Why: Both the Windows app and the non-Windows stub need a value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Ok(value) => value
        // ```
        Ok(value) => value,
        // What: Report a bad question on standard error and exit with no answer.
        // Why: Standard output stays empty for invalid input.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Err(message) => { console.error(message); return 2; }
        // ```
        Err(message) => {
            // What: Print the parse failure to standard error.
            // Why: The service log can show why the question was refused.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(message);
            // ```
            let line = pop_up_text::stderr_line(&message);
            eprintln!("{line}");
            // What: Return the bad-question exit code.
            // Why: Nonzero tells the service no answer line exists.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return EXIT_BAD_QUESTION;
            // ```
            return EXIT_BAD_QUESTION;
        }
    };
    // What: Hand the valid question to the platform-specific runner.
    // Why: Windows shows the window while Linux answers with a refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return runPlatform(question);
    // ```
    return run_platform(question);
}

/// What:
///     `fn run_platform(question: Question) -> i32` runs the pop-up window and writes its answer on Windows.
/// Why:
///     Gating the whole platform step keeps the shared input and exit codes in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runPlatform(question: Question): number
/// ```
#[cfg(windows)]
fn run_platform(question: Question) -> i32 {
    // What: Start the window and wait for its one answer.
    // Why: Closing, clicking or the countdown all finish this call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answerResult = runPopup(question);
    // ```
    let answer_result = app::run_popup(question);
    // What: Handle window failure or the produced answer.
    // Why: A failed window prints no answer line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (answerResult.ok) { ... } else { ... }
    // ```
    match answer_result {
        // What: Print the answer and return the answer exit code.
        // Why: The service reads the successful answer line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Ok(answer) => { return writeAnswer(answer) ? 0 : 1; }
        // ```
        Ok(answer) => {
            // What: Write the answer line and remember whether it succeeded.
            // Why: A broken pipe means no answer was delivered.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const wrote = writeAnswer(answer);
            // ```
            let wrote = write_answer(&answer);
            // What: Return the answer code only when the line was written.
            // Why: The exit code says whether there is an answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return wrote ? EXIT_ANSWER : EXIT_WINDOW_FAILED;
            // ```
            if wrote {
                // What: Return the documented success code.
                // Why: Standard output holds the answer line.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return 0;
                // ```
                return EXIT_ANSWER;
            }
            // What: Return the failure code for a failed write.
            // Why: No answer reached the service.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 1;
            // ```
            return EXIT_WINDOW_FAILED;
        }
        // What: Report a window start-up failure on standard error.
        // Why: The service gets no answer line and a distinct exit code.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Err(error) => { console.error(error); return 1; }
        // ```
        Err(error) => {
            // What: Print the window failure message.
            // Why: The service log can show the cause.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(error);
            // ```
            let text = error.to_string();
            let line = pop_up_text::stderr_line(&text);
            eprintln!("{line}");
            // What: Return the window-failed exit code.
            // Why: Standard output stays empty.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return EXIT_WINDOW_FAILED;
            // ```
            return EXIT_WINDOW_FAILED;
        }
    }
}

/// What:
///     `fn run_platform(_question: Question) -> i32` refuses on non-Windows.
/// Why:
///     The window and its input-source check exist only on Windows,
///     while Linux builds run the pure-logic tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runPlatform(question: Question): number
/// ```
#[cfg(not(windows))]
fn run_platform(_question: Question) -> i32 {
    // What: Explain why no window can be shown.
    // Why: A caller on Linux learns the window is Windows-only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.error('the pop-up window only runs on Windows');
    // ```
    let line = pop_up_text::stderr_line(pop_up_text::windows_only_message());
    eprintln!("{line}");
    // What: Return the window-failed exit code.
    // Why: No answer line is printed on this platform.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 1;
    // ```
    return EXIT_WINDOW_FAILED;
}

/// What:
///     `fn main()` calls `run` and exits with its code.
/// Why:
///     A Rust program's return value from main is limited,
///     and the exit code is part of the protocol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(run());
/// ```
fn main() {
    // What: Run the full input-window-output flow.
    // Why: It returns the exit code that tells whether an answer exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const code = run();
    // ```
    let code = run();
    // What: Exit the process with that code.
    // Why: The service checks the exit status after reading the answer line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exit(code);
    // ```
    std::process::exit(code);
}
