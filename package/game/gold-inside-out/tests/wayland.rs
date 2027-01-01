//! What:
//!     What a listener meets when the game starts on Linux with no Wayland desktop,
//!     even though an X11 display is offered.
//! Why:
//!     The game speaks Wayland alone,
//!     so it must say so plainly and fail instead of looking for X11.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('starting without Wayland', () => { ... });
//! ```

/// What:
///     `Command` describes and starts another program with chosen environment variables,
///     capturing its output and exit status.
///     Its siblings in `std` are `Child` for a program already started,
///     and `Output` for the captured result.
/// Why:
///     The test runs the real game executable,
///     so it checks the sentence and the failing status a listener gets,
///     not a function behind them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
///     `starts_without_wayland_and_says_it_needs_one` starts the game with `DISPLAY` set to an X11 server
///     and with neither `WAYLAND_DISPLAY` nor `WAYLAND_SOCKET`,
///     then checks that it fails and tells the listener it needs a Wayland desktop.
/// Why:
///     A listener on a non-Wayland Linux session needs a clear answer instead of a window-library panic,
///     and an offered X11 server must not be taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('starts without Wayland and says it needs one', () => {
///   const out = spawnSync(game, [], { env: { ...process.env, DISPLAY: ':99' } });
///   expect(out.status).not.toBe(0);
///   expect(out.stderr).toContain('Wayland desktop');
/// });
/// ```
#[test]
fn starts_without_wayland_and_says_it_needs_one() {
    // What: `Command::new(...)` describes the game binary that cargo built for this test;
    //       `.env_remove(...)` and `.env(...)` change only what this child receives;
    //       `.output()` runs it and waits for its output.
    // Why: We offer an X11 server while hiding every Wayland variable, as on an X11-only desktop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out = spawnSync(game, [], { env: { ...process.env, DISPLAY: ':99' } });
    // ```
    let out = Command::new(env!("CARGO_BIN_EXE_gold-inside-out"))
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .env("DISPLAY", ":99")
        .output()
        .expect("the game can be started");
    // What: `String::from_utf8_lossy(&out.stderr)` borrows the captured bytes and turns them into text,
    //       replacing any invalid UTF-8 rather than failing, because `&out.stderr` is borrowed and stays owned by `out`.
    // Why: The assertions read the sentence the listener sees on standard error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stderr = out.stderr.toString('utf8');
    // ```
    let stderr = String::from_utf8_lossy(&out.stderr);
    // What: `out.status.success()` is true when the child ended with exit code zero.
    // Why: The game must end with a failing status where it cannot open a window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(!out.status.success(), stderr);
    // ```
    assert!(
        !out.status.success(),
        "the game ended successfully: {stderr}"
    );
    // What: `stderr.contains("panicked")` searches the text for the word Rust prints before a crash.
    // Why: A panic is not the plain explanation a listener needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(!stderr.includes('panicked'), stderr);
    // ```
    assert!(
        !stderr.contains("panicked"),
        "the game panicked instead of explaining: {stderr}"
    );
    // What: `stderr.contains("Wayland desktop")` searches for the words naming what the game needs.
    // Why: The listener must be told plainly that a Wayland desktop is required.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(stderr.includes('Wayland desktop'), stderr);
    // ```
    assert!(
        stderr.contains("Wayland desktop"),
        "the game did not say it needs a Wayland desktop: {stderr}"
    );
}
