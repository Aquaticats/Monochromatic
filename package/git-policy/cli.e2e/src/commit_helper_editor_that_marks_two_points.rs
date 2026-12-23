//! What:
//!  The scripted message editor that marks two points of a commit's preparation
//!  and can hold at either point.
//! Why:
//!  The wrapper runs the editor while it prepares a commit;
//!  this executable removes comment lines,
//!  trims the message,
//!  appends the optional trailer,
//!  and writes markers at `editor-open` and `editor-written` with hold and release files at both points.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // SCRIPTED_EDITOR_PROGRAM in './hook-program-fixture.ts'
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
///  the scripted editor below reads the token,
///  the marker folder and the trailer flag from this record,
///  so a test can drive it without setting real environment variables.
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
///  `wait_until_released` waits for a release file and fails at its deadline,
///  and `EDITOR_BARRIER_DEADLINE_MILLISECONDS` and `EDITOR_BARRIER_TIMED_OUT` are that deadline and its message.
///  Their sibling `wait_until_released_or_deadline` in the same module returns at its deadline without an error.
/// Why:
///  `mark_point` below writes each of the two points' markers and holds there while the point's hold file exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EDITOR_BARRIER_DEADLINE_MILLISECONDS, EDITOR_BARRIER_TIMED_OUT, barrierElapsedMilliseconds, holdPath, releasePath, waitUntilReleased, writeMarker } from './commit-helper-marker-barrier.ts';
/// ```
use crate::commit_helper_marker_barrier::{
    EDITOR_BARRIER_DEADLINE_MILLISECONDS,
    EDITOR_BARRIER_TIMED_OUT,
    barrier_elapsed_milliseconds,
    hold_path,
    release_path,
    wait_until_released,
    write_marker,
};
/// What:
///  `trim_javascript_whitespace` removes from both ends of a string the whitespace
///  JavaScript's `String.prototype.trim` removes,
///  and it is visible across this crate only.
///  Its sibling `trim_javascript` in the wrapper library also trims the same characters.
/// Why:
///  the scripted editor below trims the message after removing its comment lines,
///  and its text must match what the TypeScript editor wrote to the message file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { trimJavascriptWhitespace } from './seeded-random-number-text.ts';
/// ```
use crate::seeded_random_number_text::trim_javascript_whitespace;
/// What:
///  `fs` is the standard filesystem module,
///  which holds `fs::read` for bytes and `fs::write` for whole text.
///  Its sibling `std::io` holds the `io::Result` type they answer.
/// Why:
///  the scripted editor below reads the message file as bytes,
///  filters its lines,
///  and writes the result back with this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///  `io` is the standard input/output module,
///  which holds `io::Result` for fallible file work and `io::Error` with its error kinds.
///  Its sibling `std::fs` holds the read and write functions the editor uses.
/// Why:
///  the two editor entry points below answer `io::Result`,
///  and the missing message file earns an `io::Error` of kind `InvalidInput`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error('scripted editor needs the message file path as its first argument');
/// ```
use std::io;
/// What:
///  `Path` is a borrowed filesystem path slice and `PathBuf` is an owned,
///  growable path.
///  Their sibling `String` is plain text with no path rules.
/// Why:
///  the entry points take the message file as a borrowed `Path`,
///  and the resolved marker folder,
///  message path and point files are owned `PathBuf` values.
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
///  `run_scripted_editor` below captures one `Instant` at start and turns the elapsed time into milliseconds,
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
///  The first point the scripted editor marks before rewriting the message.
/// Why:
///  Scenarios hold a commit at this point before its message is changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// point('editor-open');
/// ```
pub const EDITOR_OPEN_POINT: &str = "editor-open";

/// What:
///  The second point the scripted editor marks after rewriting the message.
/// Why:
///  Scenarios hold a commit at this point after its message was changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// point('editor-written');
/// ```
pub const EDITOR_WRITTEN_POINT: &str = "editor-written";

/// What:
///  The trailer the scripted editor appends when trailer mode is enabled.
/// Why:
///  Landed messages must carry `E2E-Editor-Checked: yes` exactly when enabled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '\n\nE2E-Editor-Checked: yes'
/// ```
pub const EDITOR_TRAILER: &str = "\n\nE2E-Editor-Checked: yes";

/// What:
///  Run the scripted editor with the system clock and standard sleeps.
/// Why:
///  The executable uses the process clock;
///  tests with an injected clock call the sibling entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the top-level script of SCRIPTED_EDITOR_PROGRAM
/// ```
pub fn run_scripted_editor(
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
    return run_scripted_editor_with_clock(
        message_file,
        environment,
        &mut now_milliseconds,
        &mut sleep,
    );
}

/// What:
///  Run the scripted editor with a supplied elapsed-time source and sleep.
/// Why:
///  The barrier deadline must be testable without a real two-minute wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // SCRIPTED_EDITOR_PROGRAM body with Date.now and pause injected
/// ```
pub fn run_scripted_editor_with_clock(
    message_file: Option<&Path>,
    environment: &HelperEnvironment,
    now_milliseconds: &mut dyn FnMut() -> u64,
    sleep: &mut dyn FnMut(Duration),
) -> io::Result<()> {
    let token: String = environment.token_or_untokened();
    let marker_directory: &Path = environment.marker_directory_or_error()?;
    let markers: PathBuf = environment.resolve_against_current_directory(marker_directory);
    mark_point(
        &markers,
        &token,
        EDITOR_OPEN_POINT,
        now_milliseconds,
        sleep,
    )?;
    let Some(resolved_message_file) = message_file else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "scripted editor needs the message file path as its first argument",
        ));
    };
    let message_path: PathBuf =
        environment.resolve_against_current_directory(resolved_message_file);
    let bytes: Vec<u8> = fs::read(&message_path)?;
    let text: String = String::from_utf8_lossy(&bytes).into_owned();
    let filtered: Vec<&str> = text
        .split('\n')
        .filter(|line| return !line.starts_with('#'))
        .collect();
    let joined: String = filtered.join("\n");
    let message: &str = trim_javascript_whitespace(&joined);
    let trailer: &str = if environment.editor_trailer_enabled() {
        EDITOR_TRAILER
    } else {
        ""
    };
    fs::write(&message_path, format!("{message}{trailer}\n"))?;
    mark_point(
        &markers,
        &token,
        EDITOR_WRITTEN_POINT,
        now_milliseconds,
        sleep,
    )?;
    return Ok(());
}

/// What:
///  Mark one point and hold there while its hold file exists.
/// Why:
///  Each point writes its marker,
///  then waits for its release if a scenario created the hold file before the editor reached the point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const point = (name) => {
///   fs.writeFileSync(path.join(markers, token + '.' + name), '');
///   if (!fs.existsSync(path.join(markers, token + '.' + name + '.hold'))) return;
///   const release = path.join(markers, token + '.' + name + '.release');
///   const deadline = Date.now() + 120000;
///   while (!fs.existsSync(release)) {
///     if (Date.now() > deadline) { process.stderr.write('e2e editor barrier timed out\n'); process.exit(1); }
///     pause(10);
///   }
/// };
/// ```
fn mark_point(
    markers: &Path,
    token: &str,
    point: &str,
    now_milliseconds: &mut dyn FnMut() -> u64,
    sleep: &mut dyn FnMut(Duration),
) -> io::Result<()> {
    write_marker(markers, token, point)?;
    let hold: PathBuf = hold_path(markers, token, point);
    if !hold.exists() {
        return Ok(());
    }
    let release: PathBuf = release_path(markers, token, point);
    wait_until_released(
        &release,
        EDITOR_BARRIER_DEADLINE_MILLISECONDS,
        EDITOR_BARRIER_TIMED_OUT,
        now_milliseconds,
        sleep,
    )?;
    return Ok(());
}
