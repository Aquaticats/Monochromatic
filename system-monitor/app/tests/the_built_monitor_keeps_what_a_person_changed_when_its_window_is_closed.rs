//! What:
//!     Starts the built `monochromatic-system-monitor` in the repository's nested compositor,
//!     hides a graph with the keyboard,
//!     closes the window
//!     and expects exit status 0 and the change in the settings file.
//! Why:
//!     The other tests have no window,
//!     so only this one shows that the program draws,
//!     listens and ends.
//!
//! Run through `pants --no-pantsd export-codegen //package/system-monitor/app:test.wayland`,
//! which builds the program and the compositor first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the built program', () => { ... });
//! ```

use monochromatic_empty_home as _;

/// What:
///     The crate that starts a program in a headless compositor,
///     under a shorter name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as headless from '@monochromatic-dev/nested-wayland-session-starting-a-program-in-a-test';
/// ```
use monochromatic_nested_wayland_session_starting_a_program_in_a_test as headless;

/// What:
///     A person opens the program,
///     goes to the first graph with Home,
///     which selects it as in Dolphin,
///     hides it with Delete and closes the window.
///     `#[ignore = "..."]` leaves the test out of an ordinary run and says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(!askedFor)('a hidden graph is in the settings file after the window is closed', () => ...);
/// ```
#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
fn a_hidden_graph_is_in_the_settings_file_after_the_window_is_closed() {
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "system-monitor-closed");
    let settings: std::path::PathBuf = folder
        .home()
        .join(".config/monochromatic-dev/system-monitor/settings.jsonc");
    // `env!("CARGO_BIN_EXE_...")` is the path of this package's built program.
    let mut session: headless::Session = headless::start(
        &folder,
        env!("CARGO_BIN_EXE_monochromatic-system-monitor"),
        // Slint refuses a driver that draws on the processor unless it is told to take it.
        &[("SLINT_WGPU_CPU", "1".as_ref())],
    );
    session.wait_until("window of the system monitor", |current| {
        return current
            .windows()
            .contains("app-id=monochromatic.system-monitor ");
    });
    // The first graphs come with the first reading, and nothing outside tells when that is, so the keys are pressed
    // until they do something.
    session.wait_until("hidden graph in the settings file", |current| {
        for key in ["Home", "Delete"] {
            assert_eq!(current.ask(&format!("key {key}")), "ok");
        }
        return std::fs::read_to_string(&settings)
            .is_ok_and(|text| return text.contains("\"hidden\": ["));
    });
    assert_eq!(
        session.ask("close 0"),
        "ok",
        "the compositor asked the window to close\n{}",
        session.logs()
    );
    // `wait_for_end` requires exit status 0.
    let log: String = session.wait_for_end();
    assert_eq!(
        headless::lines_reporting_a_failure(&log),
        Vec::<&str>::new(),
        "lines reporting a failure in:\n{log}"
    );
}
