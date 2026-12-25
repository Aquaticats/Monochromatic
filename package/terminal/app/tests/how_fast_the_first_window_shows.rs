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

#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
fn the_terminal_shows_its_first_window_about_as_soon_as_the_smallest_slint_window() {
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "terminal-first-window");
    let shell: std::path::PathBuf = folder.path.join("shell-that-waits");
    std::fs::write(&shell, "#!/bin/sh\nread -r line\n").expect("write the fixture shell");
    std::fs::set_permissions(&shell, std::os::unix::fs::PermissionsExt::from_mode(0o755))
        .expect("make the fixture shell executable");
    let mut compositor: headless::CompositorForTimedStarts =
        headless::CompositorForTimedStarts::open(&folder);
    let program: headless::TimedProgram = headless::TimedProgram {
        path: env!("CARGO_BIN_EXE_monochromatic-terminal").into(),
        arguments: Vec::new(),
        environment: vec![("SHELL".to_owned(), shell.into())],
    };
    let control: headless::TimedProgram = headless::smallest_slint_window(&folder);

    // MEASUREMENT ONLY: replaced by the bound once the spread is known.
    for (what, first, second) in [
        ("against the control", &program, &control),
        ("against itself", &program, &program),
        ("control against itself", &control, &control),
    ] {
        let mut turns: headless::TurnsSoFar = headless::TurnsSoFar::new(0.0);
        while let Some(side) = turns.next_side() {
            let timed: &headless::TimedProgram = match side {
                headless::Side::Subject => first,
                headless::Side::Control => second,
            };
            turns.record(side, compositor.time_to_first_window(timed));
        }
        println!(
            "{}",
            headless::report_line(&format!("terminal: {what}"), &turns.comparison())
        );
    }
}
