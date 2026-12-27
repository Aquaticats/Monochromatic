//! Starts the built `monochromatic-file-manager-qt` in the repository's nested compositor,
//! sees its window,
//! closes the window
//! and expects exit status 0 with its start line and no line reporting a failure.
//!
//! Run through `pants --no-pantsd export-codegen //package/file-manager/variant-qt:test.wayland`,
//! which builds the file manager and the compositor first.

// What:     `#![cfg(target_os = "linux")]` compiles this whole file only for Linux; the `!` makes the
//           attribute apply to the file it stands in.
// Why:      The compositor is a Wayland compositor, and this package also builds for other systems.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform !== 'linux') { /* the file is not part of the program */ }
// ```
#![cfg(target_os = "linux")]

/// The package's Qt object,
/// compiled into this test as it is compiled into the program.
/// What:
///     `#[path = "..."] mod cxxqt_object;` makes the file of the program's source part of this test too;
///     `mod` declares a module and `#[path]` says which file holds it.
/// Why:
///     The package's build script links the Qt object files into every program Cargo builds here,
///     this test among them,
///     and those files call into this module.
///     Without it the test does not link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import '../src/cxxqt_object.ts';
/// ```
#[path = "../src/cxxqt_object.rs"]
mod cxxqt_object;

/// Link the library that the Qt object files call into.
/// What:
///     `use name as _;` takes a library in without naming anything of it.
/// Why:
///     The same object files call the start-up of `cxx-qt`,
///     which the linker takes only for a library something names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import 'cxx-qt';
/// ```
use cxx_qt as _;
/// Link the library of Qt's types that the Qt object files call into.
/// What:
///     `use name as _;` takes a library in without naming anything of it.
/// Why:
///     As for `cxx_qt`:
///     the object files call the start-up of `cxx-qt-lib`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import 'cxx-qt-lib';
/// ```
use cxx_qt_lib as _;
/// The crate that starts a program in a headless compositor.
/// What:
///     `use ... as headless;` brings the whole crate in under a shorter name.
///     Its names are then written `headless::start`.
///     The crate is `package/nested-wayland-session/starting-a-program-in-a-test-rust`.
/// Why:
///     The window tests of the terminal and of both file managers start a program in the same way,
///     and that way is written once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as headless from '@monochromatic-dev/nested-wayland-session-starting-a-program-in-a-test';
/// ```
use monochromatic_nested_wayland_session_starting_a_program_in_a_test as headless;

/// What:
///     A test that starts the file manager as a user's desktop would and closes its window.
///     `#[test]` marks a function the test runner calls.
///     `#[ignore = "..."]` leaves it out of an ordinary run and says why.
/// Why:
///     A program that no longer opens its window,
///     or does not end when it is closed,
///     fails here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it({ name: 'opens a window and ends when it is closed', skip: !askedFor, fn: ... });
/// ```
#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
fn the_qt_file_manager_opens_a_window_and_ends_with_status_0_when_it_is_closed() {
    // What:     `headless::TestFolder::new` makes the test's folders and answers a record of them.
    //           `let` declares the local that owns it; the folders are removed when it goes out of scope.
    //           `env!("CARGO_TARGET_TMPDIR")` is a folder under Cargo's build folder for a test's files, written
    //           into the test while it is built; the `!` marks a macro, code that writes code. `::` walks a
    //           path of names, as `.` walks an object.
    // Why:      The program's home and logs go there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using folder = headless.TestFolder.create(buildFolderForTests, 'qt-file-manager');
    // ```
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "qt-file-manager");
    // What:     `env!("CARGO_BIN_EXE_...")` is the path of this package's built program. `&[...]` lends a list of
    //           names and values, `.as_ref()` views a text as what an environment variable holds, and
    //           `let mut` allows later change.
    // Why:      `QT_QPA_PLATFORM=wayland` makes Qt fail when it cannot open a Wayland window, where it would
    //           otherwise fall back to another platform.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const session = headless.start(folder, builtFileManager, [['QT_QPA_PLATFORM', 'wayland']]);
    // ```
    let mut session: headless::Session = headless::start(
        &folder,
        env!("CARGO_BIN_EXE_monochromatic-file-manager-qt"),
        &[("QT_QPA_PLATFORM", "wayland".as_ref())],
    );
    // What:     `|current| ...` is a function without a name that takes the session, called `current` inside it.
    // Why:      A window under the program's application id is what a user sees as a started program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // session.waitUntil('a window', (current) => current.windows().includes('app-id=monochromatic-file-manager-qt '));
    // ```
    session.wait_until("window of the Qt file manager", |current| {
        return current
            .windows()
            .contains("app-id=monochromatic-file-manager-qt ");
    });
    // What:     `assert_eq!(left, right, message)` stops the test when the two differ and shows both;
    //           `{}` in the message takes the next argument.
    // Why:      `close 0` asks the first window to close, as its close button does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(session.ask('close 0'), 'ok');
    // ```
    assert_eq!(
        session.ask("close 0"),
        "ok",
        "the compositor asked the window to close\n{}",
        session.logs()
    );
    // What:     `wait_for_end` requires exit status 0 and answers the program's log.
    // Why:      Closing the window ends the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const log = await session.waitForEnd();
    // ```
    let log: String = session.wait_for_end();
    // What:     `assert!(condition, message)` stops the test when the condition is false; `.contains` asks
    //           whether the text holds another, and `{log}` puts the variable of that name in the message.
    // Why:      The line says that the program that ran is the file manager.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(log.includes('file-manager-qt starting'));
    // ```
    assert!(
        log.contains("file-manager-qt starting"),
        "no start line in:\n{log}"
    );
    // What:     `Vec::<&str>::new()` is an empty list of borrowed lines; `::<...>` names the item type.
    // Why:      A start error leaves a line even when the status is 0.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(headless.linesReportingAFailure(log), []);
    // ```
    assert_eq!(
        headless::lines_reporting_a_failure(&log),
        Vec::<&str>::new(),
        "lines reporting a failure in:\n{log}"
    );
}

/// What:
///     The most the fastest first window may take,
///     as a multiple of the fastest window of the control.
///     `f64` is a 64-bit fraction,
///     as a TS `number` is.
/// Why:
///     On 2026-12-25 on GitHub's runner (run 51753276083) the Qt file manager took 1.10 times the smallest Qt
///     Quick window (127.6 ms against 116.4 ms),
///     the program against itself 1.01 and the control against itself 0.97.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES = 1.45;
/// ```
const MOST_TIMES: f64 = 1.45;

/// The Qt file manager's first window,
/// in turns with the smallest Qt Quick window in the same compositor.
#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
fn the_qt_file_manager_shows_its_first_window_about_as_soon_as_the_smallest_qt_window() {
    // A second set of folders, for the timing.
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "qt-first-window");
    // The one compositor both programs are started into, one at a time; `&folder` lends the record.
    let mut compositor: headless::CompositorForTimedStarts =
        headless::CompositorForTimedStarts::open(&folder);
    // The program under test: its path written in while the test is built, no arguments, and Qt held to Wayland.
    // `.into()` converts a text into what the field holds, `.to_owned()` copies a borrowed text.
    let program: headless::TimedProgram = headless::TimedProgram {
        path: env!("CARGO_BIN_EXE_monochromatic-file-manager-qt").into(),
        arguments: Vec::new(),
        environment: vec![("QT_QPA_PLATFORM".to_owned(), "wayland".into())],
    };
    // The smallest Qt Quick window, held to Wayland the same way; `.push` adds to its list.
    let mut control: headless::TimedProgram = headless::smallest_qt_window(&folder);
    control
        .environment
        .push(("QT_QPA_PLATFORM".to_owned(), "wayland".into()));

    // Turns between the two; fails when the program's fastest first window is over the bound.
    headless::expect_first_window_within_times_of(
        "the Qt file manager",
        &mut compositor,
        &program,
        &control,
        MOST_TIMES,
    );
}
