//! Starts the built `monochromatic-terminal` in the repository's nested compositor with a shell of the test's own,
//! sees the shell's output drawn in the window,
//! closes the window and expects exit status 0.
//!
//! Run through `pants --no-pantsd export-codegen //package/terminal/app:test.wayland`,
//! which builds the terminal,
//! stages its libraries and builds the compositor first.

// What:     `#![cfg(target_os = "linux")]` compiles this whole file only for Linux; the `!` makes the
//           attribute apply to the file it stands in.
// Why:      The compositor is a Wayland compositor, which only Linux has here.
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

/// Set a file's permission bits.
/// What:
///     `PermissionsExt` is the Unix addition to `std::fs::Permissions` that builds one from mode bits.
/// Why:
///     The fixture shell has to be executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmod } from 'node:fs/promises';
/// ```
use std::os::unix::fs::PermissionsExt;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns,
///     the sibling of the owned `PathBuf`.
/// Why:
///     The function that looks at a picture only reads where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `const picture: string`.
/// ```
use std::path::Path;

/// What:
///     The background colour of the marker the fixture shell prints,
///     as red,
///     green and blue bytes.
///     `[u8; 3]` is a list of exactly three numbers from 0 to 255;
///     its sibling `Vec<u8>` may hold any number of them.
/// Why:
///     The terminal's own interface uses greys,
///     so a pixel of this colour can only come from the shell's output,
///     and a colour needs no font to be recognised.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKER_COLOUR: readonly [number, number, number] = [255, 0, 255];
/// ```
const MARKER_COLOUR: [u8; 3] = [255, 0, 255];

/// What:
///     How many character cells the marker covers.
///     `usize` is the unsigned whole number Rust counts things in,
///     the sibling of the fixed widths `u32` and `u64`.
/// Why:
///     Counting pixels answers a `usize`,
///     and each cell has at least one pixel of the colour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKER_CELLS = 40;
/// ```
const MARKER_CELLS: usize = 40;

/// What:
///     A test that starts the terminal as a user's desktop would.
///     `#[test]` marks a function the test runner calls.
///     `#[ignore = "..."]` leaves it out of an ordinary run and says why.
/// Why:
///     It needs the compositor's release build and Mesa's software renderer,
///     which the ordinary `test` task does not provide;
///     `test.wayland` runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it({ name: 'starts the shell, shows its output, ends on close', skip: !askedFor, fn: ... });
/// ```
#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
fn the_terminal_runs_the_shell_in_its_window_and_ends_when_the_window_is_closed() {
    // What:     `headless::TestFolder::new` makes the test's folders and answers a record of them.
    //           `let` declares the local that owns it; the folders are removed when it goes out of scope.
    //           `env!("CARGO_TARGET_TMPDIR")` is a folder under Cargo's build folder for a test's files, written
    //           into the test while it is built.
    // Why:      The test's own files go there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using folder = headless.TestFolder.create(buildFolderForTests, 'terminal');
    // ```
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "terminal");
    // What:     `let [red, green, blue] = ...` takes the three items of the list apart into three names.
    // Why:      The terminal escape sequence names each separately.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [red, green, blue] = MARKER_COLOUR;
    // ```
    let [red, green, blue] = MARKER_COLOUR;
    // What:     `format!` builds text from a template; the `!` marks a macro, code that writes code.
    //           `{red}` is the variable of that name. In the template `\\033` stays the four characters
    //           `\033`, which the shell's `printf` reads as the escape character. `%40s` of an empty text
    //           prints 40 spaces, on the colour that `48;2;r;g;b` set.
    // Why:      The shell records that it was started on a terminal and what the terminal told it about
    //           itself, prints the marker, and then waits for input, so the window stays until it is closed.
    //           The wait ends by itself when the terminal goes away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `#!/bin/sh\n...${red};${green};${blue}...`;
    // ```
    let script: String = format!(
        "#!/bin/sh\n\
         [ -t 0 ] && [ -t 1 ] && printf '%s %s\\n' \"$TERM\" \"$COLORTERM\" >\"$HOME/shell-started\"\n\
         printf '\\033[48;2;{red};{green};{blue}m%{MARKER_CELLS}s\\033[0m\\n' ''\n\
         read -r line\n"
    );
    // `.join` appends the file's name to the folder's path.
    let shell: std::path::PathBuf = folder.path.join("shell-that-prints-a-marker");
    // What:     `std::fs::write` writes a whole file and `.expect(text)` stops the test with that text on failure.
    //           `&shell` lends the path.
    // Why:      The terminal starts whatever `SHELL` names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(shell, script);
    // ```
    std::fs::write(&shell, script).expect("write the fixture shell");
    // What:     `from_mode(0o755)` is "owner may write, everyone may read and run"; `0o` starts an octal number.
    // Why:      A file that cannot be run is not a shell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(shell, 0o755);
    // ```
    std::fs::set_permissions(&shell, std::fs::Permissions::from_mode(0o755))
        .expect("make the fixture shell executable");

    // What:     `env!("CARGO_BIN_EXE_...")` is the path of this package's built program, written into the test
    //           while Cargo builds it. `&[("SHELL", shell.as_os_str())]` lends a list of one name and value;
    //           `.as_os_str()` views the path as the text an environment variable holds. `let mut` allows
    //           later change.
    // Why:      The waits below move the session's state on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const session = headless.start(folder, builtTerminal, [['SHELL', shell]]);
    // ```
    let mut session: headless::Session = headless::start(
        &folder,
        env!("CARGO_BIN_EXE_monochromatic-terminal"),
        &[("SHELL", shell.as_os_str())],
    );
    // What:     `|current| ...` is a function without a name that takes the session, called `current` inside it.
    // Why:      The window carries the application id that the `.desktop` file names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // session.waitUntil('a window', (current) => current.windows().includes('app-id=monochromatic.terminal '));
    // ```
    session.wait_until("window of the terminal", |current| {
        return current.windows().contains("app-id=monochromatic.terminal ");
    });
    // Where the pictures of the window go.
    let picture: std::path::PathBuf = folder.path.join("window.png");
    // Look at the window until the marker the shell printed is drawn in it.
    session.wait_until("marker of the shell drawn in the window", |current| {
        return marker_pixels(current, &picture) >= MARKER_CELLS;
    });
    // What:     `assert_eq!(left, right, message)` stops the test when the two differ and shows both.
    //           `read_to_string` reads the file the shell wrote.
    // Why:      The shell has to be on a terminal that says what it can do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(readFileSync(join(home, 'shell-started'), 'utf8'), 'xterm-256color truecolor\n');
    // ```
    assert_eq!(
        std::fs::read_to_string(folder.home().join("shell-started"))
            .expect("the shell was started with a terminal as its input and output"),
        "xterm-256color truecolor\n",
        "what the shell was told about its terminal"
    );

    // `close 0` asks the first window to close, as its close button does.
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

/// What:
///     Takes a picture of the window and counts its pixels of the marker's colour.
///     `&headless::Session` and `&Path` lend both to read.
/// Why:
///     The terminal draws what the shell printed;
///     a picture is the one place to see that it did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markerPixels(session: Session, picture: string): number
/// ```
fn marker_pixels(
    session: &headless::Session,
    picture: &Path,
) -> usize {
    // `session.ask` answers the compositor's reply, `ok` once the file is written.
    assert_eq!(
        session.ask(&format!("screenshot {}", picture.display())),
        "ok",
        "the compositor wrote a picture\n{}",
        session.logs()
    );
    // What:     `image::open(picture)` decodes the file and `.to_rgb8()` lays its pixels out as three bytes each.
    //           `image` is Rust's most used picture library.
    // Why:      The colour is compared byte for byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pixels = PNG.sync.read(readFileSync(picture)).data;
    // ```
    let pixels: image::RgbImage = image::open(picture)
        .expect("read the picture of the window")
        .to_rgb8();
    // What:     `.pixels()` walks them, `.filter(...)` keeps those the closure accepts and `.count()` counts.
    //           `pixel.0` is the three bytes of one pixel.
    // Why:      Where the marker sits does not matter, only that it was drawn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pixels.filter((pixel) => equals(pixel, MARKER_COLOUR)).length;
    // ```
    return pixels
        .pixels()
        .filter(|pixel| return pixel.0 == MARKER_COLOUR)
        .count();
}
