//! Starts a built program inside the repository's nested Wayland compositor for a test,
//! as a desktop would start it,
//! and waits for what it does.
//!
//! The window tests of the terminal and of the file managers use this crate,
//! and the boundary tests of the browser selector and of the sticky file manager take its picture of a failed test.
//! The speed tests of the terminal and of the file managers time their first window here.
//!
//! The compositor (`package/nested-wayland-session/cli`) runs with `--headless --gpu software`:
//! it needs no display and no graphics card,
//! and no window appears on any desktop.
//! The program gets a `HOME` and an `XDG_RUNTIME_DIR` of its own,
//! a session bus with a settings portal that only this compositor serves (`--color-scheme light`),
//! and none of the variables of the desktop that runs the test
//! (no `DISPLAY`,
//! no `WAYLAND_DISPLAY`,
//! no `DBUS_SESSION_BUS_ADDRESS`).
//!
//! The program and the compositor are ended and the test's folders are removed when the test ends,
//! whether it passes or fails.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `lines_reporting_a_failure.rs`:
//!   the lines of a log that report a failure.
//! - `evidence_of_a_failed_test.rs`:
//!   what a failed test leaves for a person.
//! - `folders_a_test_gets.rs`:
//!   the folders of one test.
//! - `program_in_a_headless_compositor.rs`:
//!   the program,
//!   from its start to its end.
//! - `how_soon_the_first_window_shows.rs`:
//!   how long a program takes until the compositor lists its window.
//! - `smallest_windows.rs`:
//!   the smallest window of each toolkit,
//!   to time the programs against.
//! - `comparing_first_windows.rs`:
//!   turns of a program and of its toolkit's smallest window,
//!   judged.

// What:     `#![cfg(target_os = "linux")]` compiles the whole crate only for Linux; the `!` makes the
//           attribute apply to the file it stands in, which is the whole crate.
// Why:      The compositor is a Wayland compositor, which only Linux has here.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform !== 'linux') { /* the module is empty */ }
// ```
#![cfg(target_os = "linux")]

/// What a failed test leaves for a person.
mod evidence_of_a_failed_test;
/// What:
///     `mod folders_a_test_gets;` makes the file of that name part of the crate.
///     Without `pub` before it,
///     other crates cannot name the module itself.
/// Why:
///     Only what a `pub use` line names is for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as foldersATestGets from './folders_a_test_gets.ts';
/// ```
mod folders_a_test_gets;
/// The lines of a log that report a failure.
mod lines_reporting_a_failure;
/// The program in its compositor.
mod program_in_a_headless_compositor;

/// Hand the picture of a failed test to a test that starts its compositor itself.
/// What:
///     `PictureWhenItsTestFails` is a value that asks a compositor for a picture when the test holding it fails.
/// Why:
///     The boundary tests of two packages drive their compositor's socket themselves and have no `Session`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { PictureWhenItsTestFails } from './evidence_of_a_failed_test.ts';
/// ```
pub use evidence_of_a_failed_test::PictureWhenItsTestFails;
/// Hand the folders of one test to the test.
/// What:
///     `pub use` imports a name and offers it to whoever uses this crate.
///     `TestFolder` is the record of a test's two folders.
/// Why:
///     A test makes its folders before it starts a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { TestFolder } from './folders_a_test_gets.ts';
/// ```
pub use folders_a_test_gets::TestFolder;
/// Hand the check of a log to the test.
/// What:
///     `lines_reporting_a_failure` picks the lines of a program's log that report a failure.
/// Why:
///     A test expects a start to leave none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { linesReportingAFailure } from './lines_reporting_a_failure.ts';
/// ```
pub use lines_reporting_a_failure::lines_reporting_a_failure;
/// Hand the started program's record to the test.
/// What:
///     `Session` is one started compositor and the program inside it,
///     with the steps a test takes on it.
/// Why:
///     A test names the type of what `start` answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { Session } from './program_in_a_headless_compositor.ts';
/// ```
pub use program_in_a_headless_compositor::Session;
/// Say where this checkout's compositor is built.
/// What:
///     `compositor_of_this_checkout` answers the path of the compositor's release build.
/// Why:
///     A test of this crate asks for it before it starts a compositor itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { compositorOfThisCheckout } from './program_in_a_headless_compositor.ts';
/// ```
pub use program_in_a_headless_compositor::compositor_of_this_checkout;
/// Start a program in this checkout's compositor.
/// What:
///     `start` is the usual way in.
/// Why:
///     The window tests start the program they test with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { start } from './program_in_a_headless_compositor.ts';
/// ```
pub use program_in_a_headless_compositor::start;
/// Start a program in a compositor the test names.
/// What:
///     `start_with_compositor` is `start` with the compositor's path as a value.
/// Why:
///     The test of a compositor that is not built names one that is not there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { startWithCompositor } from './program_in_a_headless_compositor.ts';
/// ```
pub use program_in_a_headless_compositor::start_with_compositor;

/// Turns of a program and its control,
/// judged.
mod comparing_first_windows;
/// What:
///     `mod` makes the file of each name part of the crate.
/// Why:
///     The speed tests of the window programs use them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as howSoonTheFirstWindowShows from './how_soon_the_first_window_shows.ts';
/// ```
mod how_soon_the_first_window_shows;
/// The smallest window of each toolkit.
mod smallest_windows;

/// The comparison of turns and its verdict.
pub use comparing_first_windows::Comparison;
/// Which side a turn is for.
pub use comparing_first_windows::Side;
/// The counted turns before a verdict.
pub use comparing_first_windows::TURNS;
/// The counted turns at most.
pub use comparing_first_windows::TURNS_AT_MOST;
/// The turns of a comparison while they are taken.
pub use comparing_first_windows::TurnsSoFar;
/// The speed test's assertion.
pub use comparing_first_windows::expect_first_window_within_times_of;
/// The line a comparison is written as.
pub use comparing_first_windows::report_line;
/// Hand the timing of a first window to the tests.
/// What:
///     `CompositorForTimedStarts` and `TimedProgram` are what a speed test starts programs with.
/// Why:
///     Each window program's crate has a speed test of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { CompositorForTimedStarts, TimedProgram } from './how_soon_the_first_window_shows.ts';
/// ```
pub use how_soon_the_first_window_shows::CompositorForTimedStarts;
/// The program a test times.
pub use how_soon_the_first_window_shows::TimedProgram;
/// The smallest window of each toolkit.
pub use smallest_windows::smallest_gtk_window;
/// The smallest Qt window.
pub use smallest_windows::smallest_qt_window;
/// The smallest Slint window.
pub use smallest_windows::smallest_slint_window;
