#![cfg(target_os = "linux")]
//! What:
//! A newly opened music-player window in a hidden KWin session of 1280 by 800 pixels
//! must not be taller or wider than the free area the compositor gives it.
//! Why:
//! The issue 7354 run had a display scale of 150 %,
//! so a window asking for 600 logical units in height opened 900 pixels tall
//! and its lower play-order controls lay below the screen edge.
//! The test is ignored in an ordinary run because it needs `kwin_wayland`;
//! run it with
//! `cargo nextest run --test a_new_window_fits_the_screen --run-ignored ignored-only`
//! from this package's folder.

/// The hidden KWin session helper.
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::kwin_for_a_test::{
    HiddenKwin,
    STEP_LIMIT,
    ended_in_time,
};
/// The Wayland message records read from the player's own log.
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::messages_of_wayland_debug::message_of;
/// The record of one new window followed through those messages.
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::window_seen_in_messages::new_window_in;
/// Creating the log file the player writes its messages to.
use std::fs::File;
/// Dropping the player's standard output so only its messages are kept.
use std::process::Stdio;
/// How long to let a first frame settle before the window's final size is read.
use std::time::Duration;

/// The KWin settings the other hidden-KWin tests use,
/// so the new window takes the keyboard and no test depends on a focus race.
const KWIN_CONFIGURATION: &str = "[Windows]\nFocusStealingPreventionLevel=4\n";

/// The display scale of the issue's run:
/// 150 %,
/// written the way Slint reads its scale override.
const SCALE_AT_150_PERCENT: &str = "1.5";

/// The width the desktop player asks for on a roomy screen,
/// from `ui/app_window.slint`'s preferred width.
const PREFERRED_WIDTH_UNITS: u32 = 480;

/// The height the desktop player asks for on a roomy screen,
/// from `ui/app_window.slint`'s preferred height.
const PREFERRED_HEIGHT_UNITS: u32 = 600;

/// The display scale of a roomy screen for the control run.
const SCALE_AT_100_PERCENT: &str = "1";

/// How long a window's first frame is left to settle after it appeared,
/// so a resize the toolkit asks for right after the first commit is seen.
const SETTLE_TIME: Duration = Duration::from_millis(300);

/// How long one wait between two reads of the player's log lasts.
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// A window size in physical pixels and the compositor's bounds in the same units.
type MeasuredWindow = ((u32, u32), (u32, u32));

/// What:
///     Reads the messages of the player's log,
///     follows its first window,
///     and answers the last committed frame size with the last `configure_bounds`
///     the compositor sent for the window's toplevel.
///     `None` means the log has no window or no frame or no bounds yet.
/// Why:
///     The frame is what the person sees;
///     the compositor's bounds are the free area it offers,
///     title bar included.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function measuredWindow(log: string): { frame: [number, number]; bounds: [number, number] } | undefined;
/// ```
fn measured_window(log: &str) -> Option<MeasuredWindow> {
    let messages: Vec<_> = log.lines().filter_map(message_of).collect();
    let window = new_window_in(&messages)?;
    let frame = *window.frame_sizes.last()?;
    let bounds = messages
        .iter()
        .filter(|message| message.kind == "xdg_toplevel" && message.name == "configure_bounds")
        .filter_map(|message| {
            return Some((
                message.arguments.first()?.parse::<u32>().ok()?,
                message.arguments.get(1)?.parse::<u32>().ok()?,
            ));
        })
        .last()?;
    return Some((frame, bounds));
}

/// What:
///     Starts the player in a fresh hidden KWin session at `scale_factor`,
///     waits for its first frame and for the settle time,
///     and answers the log path and the measured window.
///     `name` names the session folder,
///     and `scale_factor` is Slint's scale override text.
/// Why:
///     The two runs differ only in the display scale,
///     so one measures the reported small screen and one the unchanged roomy screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowAtScale(name: string, scaleFactor: string): { log: string; measured: MeasuredWindow };
/// ```
fn window_at_scale(
    name: &str,
    scale_factor: &str,
) -> (String, MeasuredWindow) {
    let session = HiddenKwin::start(env!("CARGO_TARGET_TMPDIR"), name, KWIN_CONFIGURATION);
    let log_path = session.test_folder().join("player.log");
    let errors = File::create(&log_path).expect("make the player's log");
    let mut command = session.command(env!("CARGO_BIN_EXE_music-player"));
    command
        .env("WAYLAND_DEBUG", "1")
        .env("SLINT_BACKEND", "software")
        .env("SLINT_SCALE_FACTOR", scale_factor)
        .stdout(Stdio::null())
        .stderr(errors);
    let mut player = command.spawn().expect("start the music player");
    let began = std::time::Instant::now();
    loop {
        let log = std::fs::read_to_string(&log_path).unwrap_or_default();
        let messages: Vec<_> = log.lines().filter_map(message_of).collect();
        if new_window_in(&messages)
            .is_some_and(|window| return window.first_frame_shown.is_some())
        {
            break;
        }
        if let Some(status) = player.try_wait().expect("ask whether the player ended") {
            panic!(
                "the player ended ({status:?}) before its window was shown; it wrote:\n{log}"
            );
        }
        assert!(
            began.elapsed() < STEP_LIMIT,
            "the player's window was not shown within {STEP_LIMIT:?}; it wrote:\n{log}"
        );
        std::thread::sleep(POLL_INTERVAL);
    }
    std::thread::sleep(SETTLE_TIME);
    let log = std::fs::read_to_string(&log_path).unwrap_or_default();
    let measured = measured_window(&log)
        .expect("the player committed a frame and the compositor sent configure_bounds");
    let _ = player.kill();
    let _ = ended_in_time(player, "music-player");
    return (log, measured);
}

/// What:
///     Opens the player in a 1280 by 800 display at 150 % and checks the settled window fits
///     the free area the compositor offers,
///     including the title bar.
/// Why:
///     Issue 7354's reported window was 720 by 900 pixels;
///     the 900 pixels were taller than the 800-pixel display.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the window fits at 150 percent', () => {
///   const { measured } = windowAtScale('window-fits-at-150-percent', '1.5');
///   assert(measured.frame[0] <= measured.bounds[0] && measured.frame[1] <= measured.bounds[1]);
/// });
/// ```
#[test]
#[ignore = "needs kwin_wayland; run with --run-ignored ignored-only"]
fn a_new_window_fits_the_screen_at_150_percent() {
    let (log, (frame, bounds)) =
        window_at_scale("window-fits-at-150-percent", SCALE_AT_150_PERCENT);
    assert!(
        frame.0 <= bounds.0 && frame.1 <= bounds.1,
        "the window's committed frame {frame:?} did not fit the compositor's free area {bounds:?}; the player wrote:\n{log}"
    );
}

/// What:
///     Opens the player on a roomy screen at 100 % and checks it still asks for its preferred size.
/// Why:
///     The fit must not shrink a window where the preferred size already fits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the window keeps its preferred size on a roomy screen', () => {
///   const { measured } = windowAtScale('window-keeps-preferred-size', '1');
///   assert(measured.frame[0] === 480 && measured.frame[1] === 600);
/// });
/// ```
#[test]
#[ignore = "needs kwin_wayland; run with --run-ignored ignored-only"]
fn a_new_window_keeps_its_preferred_size_on_a_roomy_screen() {
    let (log, (frame, _bounds)) =
        window_at_scale("window-keeps-preferred-size", SCALE_AT_100_PERCENT);
    assert_eq!(
        frame,
        (PREFERRED_WIDTH_UNITS, PREFERRED_HEIGHT_UNITS),
        "the window did not keep its preferred size on a roomy screen; the player wrote:\n{log}"
    );
}
