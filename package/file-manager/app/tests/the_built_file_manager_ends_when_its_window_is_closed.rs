//! Starts the built `monochromatic-file-manager` in the repository's nested compositor on a fixture folder,
//! closes its window
//! and expects exit status 0,
//! with no timer set.
//!
//! Run through `pants --no-pantsd export-codegen //package/file-manager/app:test.wayland`,
//! which builds the file manager and the compositor first.

// What:     `#![cfg(target_os = "linux")]` compiles this whole file only for Linux; the `!` makes the
//           attribute apply to the file it stands in.
// Why:      The compositor is a Wayland compositor, and this package also builds for Windows and macOS.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform !== 'linux') { /* the file is not part of the program */ }
// ```
#![cfg(target_os = "linux")]

/// The crate that starts a program in a headless compositor.
/// What:
///     `use ... as headless;` brings the whole crate in under a shorter name.
///     Its names are then written `headless::start`.
///     The crate is `package/nested-wayland-session/starting-a-program-in-a-test-rust`.
/// Why:
///     The terminal's and the file manager's window tests start a program in the same way,
///     and that way is written once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as headless from '@monochromatic-dev/nested-wayland-session-starting-a-program-in-a-test';
/// ```
use monochromatic_nested_wayland_session_starting_a_program_in_a_test as headless;

/// What:
///     A test that closes the file manager's window as its close button does.
///     `#[test]` marks a function the test runner calls.
///     `#[ignore = "..."]` leaves it out of an ordinary run and says why.
/// Why:
///     Closing the window is how a person ends the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it({ name: 'ends when its window is closed', skip: !askedFor, fn: ... });
/// ```
#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
fn the_file_manager_ends_with_status_0_when_its_window_is_closed() {
    // What:     `headless::TestFolder::new` makes the test's folders and answers a record of them.
    //           `let` declares the local that owns it; the folders are removed when it goes out of scope.
    //           `env!("CARGO_TARGET_TMPDIR")` is a folder under Cargo's build folder for a test's files, written
    //           into the test while it is built; the `!` marks a macro, code that writes code. `::` walks a
    //           path of names, as `.` walks an object.
    // Why:      The test's own files go there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using folder = headless.TestFolder.create(buildFolderForTests, 'file-manager-closed');
    // ```
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "file-manager-closed");
    // `.join` appends one name to a path.
    let start_folder: std::path::PathBuf = folder.path.join("start-folder");
    // What:     `std::fs::create_dir_all` makes a folder and its missing parents.
    //           `.expect(text)` stops the test with that text on failure.
    // Why:      The window lists a folder of the test's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(startFolder, { recursive: true });
    // ```
    std::fs::create_dir_all(&start_folder).expect("make the fixture's folder");
    // What:     `env!("CARGO_BIN_EXE_...")` is the path of this package's built program. `&[...]` lends a list of
    //           names and values, `.as_os_str()` and `.as_ref()` view a path and a text as what an environment
    //           variable holds, and `let mut` allows later change.
    // Why:      `FM_QUIT_MS` is left unset, so only the closed window can end the program.
    //           `GDK_DISABLE=vulkan` keeps GTK from picking a graphics card itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const session = headless.start(folder, builtFileManager, [['FM_START_DIR', startFolder], ['GDK_DISABLE', 'vulkan']]);
    // ```
    let mut session: headless::Session = headless::start(
        &folder,
        env!("CARGO_BIN_EXE_monochromatic-file-manager"),
        &[
            ("FM_START_DIR", start_folder.as_os_str()),
            ("GDK_DISABLE", "vulkan".as_ref()),
        ],
    );
    // What:     `|current| ...` is a function without a name that takes the session, called `current` inside it.
    // Why:      There has to be a window before it can be closed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // session.waitUntil('a window', (current) => current.windows().includes('app-id=dev.monochromatic.FileManager '));
    // ```
    session.wait_until("window of the file manager", |current| {
        return current
            .windows()
            .contains("app-id=dev.monochromatic.FileManager ");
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
