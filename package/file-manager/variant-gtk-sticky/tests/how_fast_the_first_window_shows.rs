//! Times how soon the built sticky file manager shows its first window,
//! in turns with the smallest GTK 4 window in the same compositor.
//!
//! Run through `pants --no-pantsd export-codegen //package/file-manager/variant-gtk-sticky:test.wayland`.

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
///     On 2026-12-25 on GitHub's runner (run 51753276083) the sticky file manager took 1.28 times the smallest
///     GTK 4 window (107.1 ms against 83.6 ms),
///     the program against itself 1.00 and the control against itself 1.02.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES = 1.65;
/// ```
const MOST_TIMES: f64 = 1.65;

#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
fn the_sticky_file_manager_shows_its_first_window_about_as_soon_as_the_smallest_gtk_window() {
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
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "sticky-first-window");
    // What:     `.join` appends a name to a path; `std::path::PathBuf` is an owned path (its sibling `&Path` is a
    //           borrowed view). `std::fs::create_dir_all` makes a folder and every missing parent, `std::fs::write`
    //           writes a file, and `.expect` stops the test with that text when either failed.
    // Why:      The program lists a folder with one folder and one file in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(join(startFolder, 'a-folder'), { recursive: true });
    // writeFileSync(join(startFolder, 'a-file.txt'), 'fixture\n');
    // ```
    let start_folder: std::path::PathBuf = folder.path.join("start-folder");
    std::fs::create_dir_all(start_folder.join("a-folder")).expect("make the fixture's folder");
    std::fs::write(start_folder.join("a-file.txt"), "fixture\n").expect("write the fixture's file");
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
    // Why:      The program under test, listing the fixture folder, on Wayland only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = { path: builtProgram, arguments: [], environment: [['FM_STICKY_START_DIR', startFolder], ['GDK_BACKEND', 'wayland']] };
    // ```
    let program: headless::TimedProgram = headless::TimedProgram {
        path: env!("CARGO_BIN_EXE_monochromatic-file-manager-gtk-sticky").into(),
        arguments: Vec::new(),
        environment: vec![
            ("FM_STICKY_START_DIR".to_owned(), start_folder.into()),
            ("GDK_BACKEND".to_owned(), "wayland".into()),
        ],
    };
    // What:     `headless::smallest_gtk_window` answers how to start the smallest GTK 4 window;
    //           `.environment.push` adds a variable to its list.
    // Why:      The control opens a window of the same toolkit, with the same variables, and does nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const control = headless.smallestWindow(folder);
    // control.environment.push(['GDK_BACKEND', 'wayland']);
    // ```
    let mut control: headless::TimedProgram = headless::smallest_gtk_window(&folder);
    control
        .environment
        .push(("GDK_BACKEND".to_owned(), "wayland".into()));

    // What:     `&mut compositor` lends it so that the function called may change it; `&program` lends it to read.
    // Why:      Takes turns between the two and fails when the program's fastest first window is over the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectFirstWindowWithinTimesOf('the sticky file manager', compositor, program, control, MOST_TIMES);
    // ```
    headless::expect_first_window_within_times_of(
        "the sticky file manager",
        &mut compositor,
        &program,
        &control,
        MOST_TIMES,
    );
}
