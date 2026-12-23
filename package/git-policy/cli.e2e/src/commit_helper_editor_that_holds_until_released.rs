//! What:
//!  The holding editor program the concurrent suite makes a commit open.
//! Why:
//!  Git runs this executable while preparing a commit;
//!  it writes a `<token>.editor` marker,
//!  waits until its release file appears or its maximum wait elapses,
//!  and then writes the scripted message to the message file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // HOLDING_EDITOR_PROGRAM in './hook-program-fixture.ts'
//! ```

/// What:
///  `HelperEnvironment` is the snapshot of environment values one helper invocation reads:
///  the token,
///  the marker and log folders,
///  the Git index and work tree,
///  the hook mode,
///  the editor trailer and maximum wait,
///  and the current directory.
///  Its sibling `HelperEnvironment::from_process` reads those values from this process.
/// Why:
///  `run_holding_editor_with_clock` below reads the token,
///  the marker folder and the maximum wait word from this record,
///  so a test can drive the editor without setting real environment variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HelperEnvironment } from './commit-helper-program-environment.ts';
/// ```
use crate::commit_helper_program_environment::HelperEnvironment;
/// What:
///  `write_marker` writes an empty marker file,
///  `release_path` and `hold_path` name a point's release and hold files,
///  `barrier_elapsed_milliseconds` reads the milliseconds since a monotonic start,
///  and `wait_until_released_or_deadline` waits for a release file without an error.
///  Their sibling `wait_until_released` in the same module fails at its deadline instead of returning.
/// Why:
///  the holding editor below writes its one marker and then waits for the release file or its maximum wait,
///  so a scenario can hold Git's editor call open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { barrierElapsedMilliseconds, releasePath, waitUntilReleasedOrDeadline, writeMarker } from './commit-helper-marker-barrier.ts';
/// ```
use crate::commit_helper_marker_barrier::{
    barrier_elapsed_milliseconds,
    release_path,
    wait_until_released_or_deadline,
    write_marker,
};
/// What:
///  `trim_javascript_whitespace` removes from both ends of a string the whitespace
///  JavaScript's `String.prototype.trim` removes,
///  and it is visible across this crate only.
///  Its sibling `trim_javascript` in the wrapper library also trims the same characters.
/// Why:
///  `javascript_number` below trims the maximum wait word the way `Number(text)` does
///  before it reads a number from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { trimJavascriptWhitespace } from './seeded-random-number-text.ts';
/// ```
use crate::seeded_random_number_text::trim_javascript_whitespace;
/// What:
///  `io` is the standard input/output module,
///  which holds `io::Result` for fallible file work and `io::Error` with its error kinds.
///  Its sibling `std::fs` holds the read and write functions the helper uses.
/// Why:
///  the two editor entry points below answer `io::Result`,
///  and the missing message file earns an `io::Error` of kind `InvalidInput`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::io;
/// What:
///  `Path` is a borrowed filesystem path slice and `PathBuf` is an owned,
///  growable path.
///  Their sibling `String` is plain text with no path rules.
/// Why:
///  the entry points take the message file as a borrowed `Path`,
///  and the resolved marker folder and message path are owned `PathBuf` values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve, type Path } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `Instant` is a moment on the monotonic clock that only moves forward,
///  and `Duration` is a span of time a thread can sleep for.
///  Their sibling `SystemTime` is the wall clock,
///  which a clock change can step backwards.
/// Why:
///  `run_holding_editor` below captures one `Instant` at start and turns the elapsed time into milliseconds,
///  and the sleeps are `Duration` values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // performance.now() is monotonic; Date.now() is a wall clock.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///  The marker point word the holding editor writes on start.
/// Why:
///  Scenarios wait for `<token>.editor` before they release the editor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// token + '.editor'
/// ```
pub const HOLDING_EDITOR_MARKER_POINT: &str = "editor";

/// What:
///  The format of the message the holding editor writes.
/// Why:
///  The editor replaces the message file with this one line naming its token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'e2e editor commit [' + token + ']\n'
/// ```
pub fn holding_editor_message(token: &str) -> String {
    return format!("e2e editor commit [{token}]\n");
}

/// What:
///  Parse the holding editor maximum wait spelling the way `Number(text)` does.
/// Why:
///  The TypeScript uses `Number(process.env.E2E_EDITOR_MAX_MS || '60000')`;
///  a missing,
///  empty,
///  invalid or negative value yields an immediate write,
///  and a positive value waits for that many milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(text)
/// ```
fn javascript_number(text: &str) -> f64 {
    let trimmed: &str = trim_javascript_whitespace(text);
    if trimmed.is_empty() {
        return 0.0;
    }
    match trimmed {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        "NaN" => return f64::NAN,
        _ => {}
    }
    let radix_prefixed: Option<(&str, u32)> = trimmed
        .strip_prefix("0x")
        .or_else(|| return trimmed.strip_prefix("0X"))
        .map(|digits| return (digits, 16))
        .or_else(|| {
            return trimmed
                .strip_prefix("0b")
                .or_else(|| return trimmed.strip_prefix("0B"))
                .map(|digits| return (digits, 2))
        })
        .or_else(|| {
            return trimmed
                .strip_prefix("0o")
                .or_else(|| return trimmed.strip_prefix("0O"))
                .map(|digits| return (digits, 8))
        });
    if let Some((digits, radix)) = radix_prefixed {
        return match u128::from_str_radix(digits, radix) {
            Ok(value) => value as f64,
            Err(_) => f64::NAN,
        };
    }
    return trimmed.parse::<f64>().unwrap_or(f64::NAN);
}

/// What:
///  Run the holding editor with the system clock and standard sleeps.
/// Why:
///  The executable uses the process clock;
///  tests with an injected clock call the sibling entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the top-level script of HOLDING_EDITOR_PROGRAM
/// ```
pub fn run_holding_editor(
    message_file: Option<&Path>,
    environment: &HelperEnvironment,
) -> io::Result<()> {
    let start: Instant = Instant::now();
    let mut now_milliseconds = || {
        return barrier_elapsed_milliseconds(start);
    };
    let mut sleep = |duration: Duration| {
        return std::thread::sleep(duration);
    };
    return run_holding_editor_with_clock(
        message_file,
        environment,
        &mut now_milliseconds,
        &mut sleep,
    );
}

/// What:
///  Run the holding editor with a supplied elapsed-time source and sleep.
/// Why:
///  The maximum wait must be testable without a real minute-long wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // HOLDING_EDITOR_PROGRAM body with Date.now and pause injected
/// ```
pub fn run_holding_editor_with_clock(
    message_file: Option<&Path>,
    environment: &HelperEnvironment,
    now_milliseconds: &mut dyn FnMut() -> u64,
    sleep: &mut dyn FnMut(Duration),
) -> io::Result<()> {
    let token: String = environment.token_or_untokened();
    let marker_directory: &Path = environment.marker_directory_or_error()?;
    let markers: PathBuf = environment.resolve_against_current_directory(marker_directory);
    write_marker(&markers, &token, HOLDING_EDITOR_MARKER_POINT)?;
    let release: PathBuf = release_path(&markers, &token, HOLDING_EDITOR_MARKER_POINT);
    let maximum_word: String = environment.editor_max_milliseconds_word();
    let maximum_milliseconds: f64 = javascript_number(&maximum_word);
    wait_until_released_or_deadline(
        &release,
        maximum_milliseconds,
        now_milliseconds,
        sleep,
    );
    let Some(resolved_message_file) = message_file else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "holding editor needs the message file path as its first argument",
        ));
    };
    let message_path: PathBuf =
        environment.resolve_against_current_directory(resolved_message_file);
    std::fs::write(message_path, holding_editor_message(&token))?;
    return Ok(());
}
