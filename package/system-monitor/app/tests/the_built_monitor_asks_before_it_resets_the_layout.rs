//! What:
//!     Starts the built `monochromatic-system-monitor` in the repository's nested compositor,
//!     hides a graph,
//!     asks for a reset of the layout in the menu,
//!     says no and then yes,
//!     and looks into the settings file each time.
//! Why:
//!     One wrong click must not undo an evening of arranging,
//!     and only a run with a window shows that the question is there and that both answers do what they say.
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

/// What the settings file says before the names of the graphs that are not on the page.
const HIDDEN: &str = "\"hidden\": [";

/// What stands behind each name of a list.
const END_OF_A_NAME: &str = "\",";

/// What:
///     How often the up key is pressed in the open menu until `Reset layout…` is chosen.
///     The settings,
///     freezing and the hints are below it.
const STEPS_FROM_THE_END_OF_THE_MENU: usize = 4;

/// Presses keys one after the other.
fn press(
    session: &headless::Session,
    keys: &[&str],
) {
    for key in keys {
        assert_eq!(session.ask(&format!("key {key}")), "ok", "{key}");
        // A menu and a dialog need a moment before they take the next key.
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

/// What:
///     How long nothing may change in the settings file until it counts as settled.
///     The program saves once a second.
const LONGER_THAN_A_SAVE: std::time::Duration = std::time::Duration::from_secs(2);

/// What:
///     Counts again and again until two counts in a row are the same.
/// Why:
///     The keys that hide a graph are pressed until the file shows one,
///     so on a slow computer more of them are still on their way by then.
fn settled(count: impl Fn() -> usize) -> usize {
    let mut last: usize = count();
    loop {
        std::thread::sleep(LONGER_THAN_A_SAVE);
        let now: usize = count();
        if now == last {
            return now;
        }
        last = now;
    }
}

/// Opens the question whether the layout is to be reset.
fn ask_for_a_reset(session: &headless::Session) {
    press(session, &["f10"]);
    press(session, &["up"; STEPS_FROM_THE_END_OF_THE_MENU]);
    press(session, &["return"]);
}

/// `#[ignore = "..."]` leaves the test out of an ordinary run and says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skip('a reset is asked about first', () => ...);
/// ```
#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
fn a_reset_is_asked_about_first() {
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "system-monitor-reset");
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
    // How many graphs the file has that are not on the page.
    let hidden = || -> usize {
        let text: String = std::fs::read_to_string(&settings).unwrap_or_default();
        // `split_once` cuts at the first place and is `None` for a file without such a list.
        let Some((_before, rest)) = text.split_once(HIDDEN) else {
            return 0;
        };
        let list: &str = rest.split(']').next().unwrap_or_default();
        return list.matches(END_OF_A_NAME).count();
    };
    session.wait_until("window of the system monitor", |current| {
        return current
            .windows()
            .contains("app-id=monochromatic.system-monitor ");
    });
    session.wait_until("hidden graph in the settings file", |current| {
        press(current, &["home", "delete"]);
        return hidden() > 0;
    });
    let before: usize = settled(hidden);
    // Escape means no.
    ask_for_a_reset(&session);
    press(&session, &["escape"]);
    assert_eq!(settled(hidden), before, "the first answer was no");
    // The keyboard starts at the button that changes nothing, and Tab goes to the other one.
    ask_for_a_reset(&session);
    press(&session, &["tab", "return"]);
    session.wait_until("graphs that are all back", |_current| {
        return hidden() < before;
    });
    assert_eq!(session.ask("close 0"), "ok", "{}", session.logs());
    let log: String = session.wait_for_end();
    assert_eq!(
        headless::lines_reporting_a_failure(&log),
        Vec::<&str>::new(),
        "lines reporting a failure in:\n{log}"
    );
}
