//! Times how soon the built terminal shows its first window,
//! in turns with the smallest Slint window in the same compositor.
//!
//! Run through `pants --no-pantsd export-codegen //package/terminal/app:test.wayland`.

#![cfg(target_os = "linux")]

/// The crate that starts a program in a headless compositor and times its first window.
/// What:
///     `use ... as headless;` brings the whole crate in under a shorter name.
///     The crate is `package/nested-wayland-session/starting-a-program-in-a-test-rust`.
/// Why:
///     The window tests of this package start their program the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as headless from '@monochromatic-dev/nested-wayland-session-starting-a-program-in-a-test';
/// ```
use monochromatic_nested_wayland_session_starting_a_program_in_a_test as headless;

/// What:
///     The most the fastest first window may take,
///     as a multiple of the fastest window of the control.
///     `f64` is a 64-bit fraction,
///     as a TS `number` is.
/// Why:
///     On 2026-12-25 on GitHub's runner (run 51762229196) the terminal took 1.53 times the smallest Slint window
///     (101.9 ms against 66.4 ms),
///     the terminal against itself 1.00 and the control against itself 0.99.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES = 2.0;
/// ```
const MOST_TIMES: f64 = 2.0;

#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
fn the_terminal_shows_its_first_window_about_as_soon_as_the_smallest_slint_window() {
    // What:     `headless::TestFolder::new` makes the test's folders and answers a record of them; `let` declares the
    //           local that owns it, and the folders are removed when it goes out of scope. `env!("CARGO_TARGET_TMPDIR")`
    //           is a folder under Cargo's build folder for a test's files, written into the test while it is built;
    //           the `!` marks a macro, code that writes code. `::` walks a path of names, as `.` walks an object.
    // Why:      The fixtures and the logs go there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using folder = headless.TestFolder.create(buildFolderForTests, name);
    // ```
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "terminal-first-window");
    // What:     `.join` appends a name to a path; `std::path::PathBuf` is an owned path (its sibling `&Path` is a
    //           borrowed view). `std::fs::write` writes a text to a file and `set_permissions` with `from_mode(0o755)`
    //           lets it be run (`0o755` is octal). `&shell` lends the path; `.expect` stops the test with that text
    //           when the step failed.
    // Why:      The terminal runs `$SHELL`. This one prints nothing and waits for a line, so no real shell's start is
    //           in the time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(shell, '#!/bin/sh\nread -r line\n', { mode: 0o755 });
    // ```
    let shell: std::path::PathBuf = folder.path.join("shell-that-waits");
    std::fs::write(&shell, "#!/bin/sh\nread -r line\n").expect("write the fixture shell");
    std::fs::set_permissions(&shell, std::os::unix::fs::PermissionsExt::from_mode(0o755))
        .expect("make the fixture shell executable");
    // What:     `let mut` declares a local that may change; `&folder` lends the folder record without giving it up.
    // Why:      The one compositor both programs are started into, one at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const compositor = headless.CompositorForTimedStarts.open(folder);
    // ```
    let mut compositor: headless::CompositorForTimedStarts =
        headless::CompositorForTimedStarts::open(&folder);
    // What:     `headless::TimedProgram { ... }` builds a record of a program's path, arguments and variables.
    //           `env!("CARGO_BIN_EXE_...")` is the path of this package's built program, `.into()` converts a text or
    //           a path into what the field holds, `Vec::new()` is an empty list, `vec![...]` a list written out, and
    //           `.to_owned()` makes an owned copy of a borrowed text.
    // Why:      The program under test, with the fixture as its shell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = { path: builtProgram, arguments: [], environment: [['SHELL', shell]] };
    // ```
    let program: headless::TimedProgram = headless::TimedProgram {
        path: env!("CARGO_BIN_EXE_monochromatic-terminal").into(),
        arguments: Vec::new(),
        environment: vec![("SHELL".to_owned(), shell.into())],
    };
    // What:     `headless::smallest_slint_window` answers how to start the smallest Slint window, run by
    //           `slint-viewer`.
    // Why:      The control opens a window of the same toolkit and does nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const control = headless.smallestSlintWindow(folder);
    // ```
    let control: headless::TimedProgram = headless::smallest_slint_window(&folder);

    // What:     `&mut compositor` lends it so that the function called may change it; `&program` lends it to read.
    // Why:      Takes turns between the two and fails when the program's fastest first window is over the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectFirstWindowWithinTimesOf('the terminal', compositor, program, control, MOST_TIMES);
    // ```
    headless::expect_first_window_within_times_of(
        "the terminal",
        &mut compositor,
        &program,
        &control,
        MOST_TIMES,
    );
}
