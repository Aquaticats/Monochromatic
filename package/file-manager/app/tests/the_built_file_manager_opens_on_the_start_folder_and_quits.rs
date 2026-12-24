//! Starts the built `monochromatic-file-manager` in the repository's nested compositor on a fixture folder,
//! sees its window,
//! lets it quit by its own timer
//! and expects exit status 0 with its start and quit lines.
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
///     How long after opening its window the file manager quits by itself,
///     in milliseconds.
///     `u64` is an unsigned whole number of 64 bits,
///     the sibling of `u32` and of `usize`.
/// Why:
///     It is the text given to `FM_QUIT_MS` and the number expected in the quit line,
///     and it leaves time to see the window first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUIT_AFTER_MS = 5000;
/// ```
const QUIT_AFTER_MS: u64 = 5000;

/// What:
///     A test that starts the file manager as a user's desktop would.
///     `#[test]` marks a function the test runner calls.
///     `#[ignore = "..."]` leaves it out of an ordinary run and says why.
/// Why:
///     It needs the compositor's release build and Mesa's software renderer,
///     which the ordinary `test` task does not provide;
///     `test.wayland` runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it({ name: 'opens on the start folder and quits', skip: !askedFor, fn: ... });
/// ```
#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
fn the_file_manager_opens_a_window_on_the_start_folder_and_quits_when_its_timer_ends() {
    // What:     `headless::TestFolder::new` makes the test's folders and answers a record of them.
    //           `let` declares the local that owns it; the folders are removed when it goes out of scope.
    //           `env!("CARGO_TARGET_TMPDIR")` is a folder under Cargo's build folder for a test's files, written
    //           into the test while it is built.
    // Why:      The test's own files go there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using folder = headless.TestFolder.create(buildFolderForTests, 'file-manager');
    // ```
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "file-manager");
    // `.join` appends one name to a path.
    let start_folder: std::path::PathBuf = folder.path.join("start-folder");
    // What:     `std::fs::create_dir_all` makes a folder and its missing parents.
    //           `.expect(text)` stops the test with that text on failure.
    // Why:      The fixture holds one folder and one file for the first pane to list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(join(startFolder, 'a-folder'), { recursive: true });
    // ```
    std::fs::create_dir_all(start_folder.join("a-folder")).expect("make the fixture's folder");
    // `std::fs::write` writes a whole file.
    std::fs::write(start_folder.join("a-file.txt"), "fixture\n").expect("write the fixture's file");
    // What:     `.to_string()` turns the number into owned text.
    // Why:      An environment variable holds text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quitAfter = String(QUIT_AFTER_MS);
    // ```
    let quit_after: String = QUIT_AFTER_MS.to_string();

    // What:     `env!("CARGO_BIN_EXE_...")` is the path of this package's built program, written into the test
    //           while Cargo builds it. `&[...]` lends a list of names and values. `.as_os_str()` and
    //           `.as_ref()` view a path and a text as what an environment variable holds. `let mut` allows
    //           later change. `GDK_DISABLE=vulkan` leaves GTK its OpenGL renderer.
    // Why:      GTK's Vulkan renderer picks a graphics card itself, past the compositor's software setting;
    //           its OpenGL renderer draws with Mesa on the CPU as the compositor asks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const session = headless.start(folder, builtFileManager,
    //   [['FM_START_DIR', startFolder], ['FM_QUIT_MS', quitAfter], ['GDK_DISABLE', 'vulkan']]);
    // ```
    let mut session: headless::Session = headless::start(
        &folder,
        env!("CARGO_BIN_EXE_monochromatic-file-manager"),
        &[
            ("FM_START_DIR", start_folder.as_os_str()),
            ("FM_QUIT_MS", quit_after.as_ref()),
            ("GDK_DISABLE", "vulkan".as_ref()),
        ],
    );
    // What:     `|current| ...` is a function without a name that takes the session, called `current` inside it.
    // Why:      A window drawn under the application id is what a user sees as a started program.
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
    // What:     `wait_for_end` requires exit status 0 and answers the program's log.
    // Why:      The timer ends the program; nothing asks it to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const log = await session.waitForEnd();
    // ```
    let log: String = session.wait_for_end();

    // What:     `for (a, b) in [...]` walks a list of pairs, naming both halves. `format!` builds text from
    //           a template; `{}` takes the next argument and `{QUIT_AFTER_MS}` the constant of that name.
    //           `.display()` is the printable form of a path.
    // Why:      Each line has to say what happened and with what: the start line, the window opened on the
    //           folder `FM_START_DIR` names, and the quit by the `FM_QUIT_MS` timer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [message, detail] of [...]) assert(log.split('\n').some((line) => line.includes(message) && line.includes(detail)));
    // ```
    for (message, detail) in [
        ("monochromatic file manager starting", String::new()),
        (
            "presented top-level window",
            format!("path={}", start_folder.display()),
        ),
        (
            "self-quit timer elapsed, quitting",
            format!("ms={QUIT_AFTER_MS}"),
        ),
    ] {
        // What:     `.lines()` walks the text line by line and `.any(...)` answers whether the closure accepts one.
        //           `&detail` lends the text to search for. `assert!` stops the test when the answer is no.
        // Why:      The message names the missing line and quotes the log.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert(log.split('\n').some(...), `no line "${message}" with "${detail}"`);
        // ```
        assert!(
            log.lines()
                .any(|line| return line.contains(message) && line.contains(&detail)),
            "no line {message:?} with {detail:?} in:\n{log}"
        );
    }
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
