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
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "sticky-first-window");
    let start_folder: std::path::PathBuf = folder.path.join("start-folder");
    std::fs::create_dir_all(start_folder.join("a-folder")).expect("make the fixture's folder");
    std::fs::write(start_folder.join("a-file.txt"), "fixture\n").expect("write the fixture's file");
    let mut compositor: headless::CompositorForTimedStarts =
        headless::CompositorForTimedStarts::open(&folder);
    let program: headless::TimedProgram = headless::TimedProgram {
        path: env!("CARGO_BIN_EXE_monochromatic-file-manager-gtk-sticky").into(),
        arguments: Vec::new(),
        environment: vec![
            ("FM_STICKY_START_DIR".to_owned(), start_folder.into()),
            ("GDK_BACKEND".to_owned(), "wayland".into()),
        ],
    };
    let mut control: headless::TimedProgram = headless::smallest_gtk_window(&folder);
    control
        .environment
        .push(("GDK_BACKEND".to_owned(), "wayland".into()));

    headless::expect_first_window_within_times_of(
        "the sticky file manager",
        &mut compositor,
        &program,
        &control,
        MOST_TIMES,
    );
}
