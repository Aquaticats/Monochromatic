//! What:
//!  The marker files and bounded release waits the hook and editor programs use.
//! Why:
//!  Scenarios pin interleavings by creating `<token>.<point>.hold` and releasing with `<token>.<point>.release`;
//!  the wait must poll at ten milliseconds and reach its deadline with the same
//!  message and exit status as the Node programs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // markers/token.point, markers/token.point.hold, markers/token.point.release
//! // while (!existsSync(release)) { if (Date.now() > deadline) exit(1); pause(10); }
//! ```

/// What:
///  `io` is the standard input/output module,
///  which holds `io::Result` for fallible file work and `io::Error` with its error kinds.
///  Its sibling `std::fs` holds the function that writes a marker file.
/// Why:
///  `write_marker` below answers `io::Result` from the write,
///  and the timed wait returns an `io::Error` of kind `TimedOut`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync, existsSync } from 'node:fs';
/// import { setTimeout } from 'node:timers/promises';
/// ```
use std::io;
/// What:
///  `Path` is a borrowed filesystem path slice and `PathBuf` is an owned,
///  growable path.
///  Their sibling `String` is plain text with no path rules.
/// Why:
///  `marker_path` below takes the markers folder as a borrowed `Path` and answers each marker,
///  hold and release location as an owned `PathBuf`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, type Path } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `Duration` is a span of time a thread can sleep for,
///  and `Instant` is a moment on the monotonic clock that only moves forward.
///  Their sibling `SystemTime` is the wall clock,
///  which a clock change can step backwards.
/// Why:
///  the wait loops below sleep for the poll interval and measure elapsed time from a captured `Instant`,
///  so a wall-clock jump cannot end a barrier wait early or late.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() is a wall clock; performance.now() is monotonic.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///  The hook barrier deadline carried from the TypeScript hook program.
/// Why:
///  The TypeScript program uses `Date.now() + 120000` and records no measurement beside the number;
///  this constant keeps the same deadline and leaves that missing measurement open under rule LQM.
pub const HOOK_BARRIER_DEADLINE_MILLISECONDS: u64 = 120_000;

/// What:
///  The scripted editor barrier deadline carried from the TypeScript editor.
/// Why:
///  The TypeScript program uses `Date.now() + 120000` at both editor points and
///  records no measurement beside the number.
pub const EDITOR_BARRIER_DEADLINE_MILLISECONDS: u64 = 120_000;

/// What:
///  The pause between two looks for a release file.
/// Why:
///  Both Node programs call `pause(10)` or `Atomics.wait(..., 10)` in their loop.
pub const BARRIER_POLL_INTERVAL: Duration = Duration::from_millis(10);

/// What:
///  The hook barrier timeout diagnostic,
///  without a newline.
/// Why:
///  The hook program writes `e2e hook barrier timed out\n` and exits 1.
pub const HOOK_BARRIER_TIMED_OUT: &str = "e2e hook barrier timed out";

/// What:
///  The scripted editor barrier timeout diagnostic,
///  without a newline.
/// Why:
///  The editor program writes `e2e editor barrier timed out\n` and exits 1.
pub const EDITOR_BARRIER_TIMED_OUT: &str = "e2e editor barrier timed out";

/// What:
///  The marker path of one named point for a token.
/// Why:
///  Every marker,
///  hold and release file shares the `<token>.<point>` prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.join(markers, token + '.' + point)
/// ```
pub fn marker_path(
    markers: &Path,
    token: &str,
    point: &str,
) -> PathBuf {
    return markers.join(format!("{token}.{point}"));
}

/// What:
///  The release path of one named point for a token.
/// Why:
///  The release file ends a held wait and sits beside its marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.join(markers, token + '.' + point + '.release')
/// ```
pub fn release_path(
    markers: &Path,
    token: &str,
    point: &str,
) -> PathBuf {
    return markers.join(format!("{token}.{point}.release"));
}

/// What:
///  The hold path of one named point for a token.
/// Why:
///  A scenario holds a program at a point by creating this file before the program reaches the point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.join(markers, token + '.' + point + '.hold')
/// ```
pub fn hold_path(
    markers: &Path,
    token: &str,
    point: &str,
) -> PathBuf {
    return markers.join(format!("{token}.{point}.hold"));
}

/// What:
///  Write an empty marker file.
/// Why:
///  A waiting scenario sees the marker's existence as the point's arrival.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.writeFileSync(path.join(markers, token + '.' + point), '');
/// ```
pub fn write_marker(
    markers: &Path,
    token: &str,
    point: &str,
) -> io::Result<()> {
    return std::fs::write(marker_path(markers, token, point), "");
}

/// What:
///  Milliseconds since a monotonic start.
/// Why:
///  The helper loops compare elapsed times;
///  a monotonic clock keeps a wall-clock jump from ending a wait early or late.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Date.now() - startedAt
/// ```
pub fn barrier_elapsed_milliseconds(start: Instant) -> u64 {
    return u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
}

/// What:
///  Wait while a release file is absent,
///  failing at a deadline with a message.
/// Why:
///  This is the hook and scripted editor loop:
///  check release,
///  then compare the wall time to the deadline,
///  then sleep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = Date.now() + ms;
/// while (!existsSync(release)) {
///   if (Date.now() > deadline) { process.stderr.write(message + '\n'); process.exit(1); }
///   pause(10);
/// }
/// ```
pub fn wait_until_released(
    release: &Path,
    deadline_milliseconds: u64,
    timeout_message: &str,
    now_milliseconds: &mut dyn FnMut() -> u64,
    sleep: &mut dyn FnMut(Duration),
) -> io::Result<()> {
    let current: u64 = now_milliseconds();
    let deadline: u64 = current.saturating_add(deadline_milliseconds);
    while !release.exists() {
        if now_milliseconds() > deadline {
            return Err(io::Error::new(io::ErrorKind::TimedOut, timeout_message));
        }
        sleep(BARRIER_POLL_INTERVAL);
    }
    return Ok(());
}

/// What:
///  Wait until a release file appears or the deadline is reached,
///  without an error.
/// Why:
///  The holding editor stops waiting at its deadline and still writes the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = Date.now() + Number(maxMs);
/// while (!existsSync(release) && Date.now() < deadline) pause(10);
/// ```
pub fn wait_until_released_or_deadline(
    release: &Path,
    maximum_wait_milliseconds: f64,
    now_milliseconds: &mut dyn FnMut() -> u64,
    sleep: &mut dyn FnMut(Duration),
) {
    let deadline: f64 = (now_milliseconds() as f64) + maximum_wait_milliseconds;
    while !release.exists() && ((now_milliseconds() as f64) < deadline) {
        sleep(BARRIER_POLL_INTERVAL);
    }
}
