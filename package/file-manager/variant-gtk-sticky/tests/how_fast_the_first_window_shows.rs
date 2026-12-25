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

    // MEASUREMENT ONLY: replaced by the bound once the spread is known.
    let wev: headless::TimedProgram = headless::TimedProgram {
        path: std::path::PathBuf::from("wev"),
        arguments: Vec::new(),
        environment: Vec::new(),
    };
    for (what, first, second) in [
        ("against the control", &program, &control),
        ("against itself", &program, &program),
        ("control against itself", &control, &control),
        ("wev against itself", &wev, &wev),
    ] {
        let comparison: headless::Comparison = headless::compare_in_turns(
            |side| match side {
                headless::Side::Subject => return compositor.time_to_first_window(first),
                headless::Side::Control => return compositor.time_to_first_window(second),
            },
            0.0,
        );
        println!(
            "{}",
            headless::report_line(&format!("sticky file manager: {what}"), &comparison)
        );
    }
}
