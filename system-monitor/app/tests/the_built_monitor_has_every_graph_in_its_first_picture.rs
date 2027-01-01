//! What:
//!     Starts the built `monochromatic-system-monitor` in the repository's nested compositor
//!     and reads in its log how many graphs the window had before it was drawn for the first time.
//! Why:
//!     A launch is over when the graphs are there and not when an empty window is.
//!     They are there from the first picture on,
//!     because the program reads while the graphics card is still being opened.
//!     A time in milliseconds would only tell how busy the test computer is,
//!     so the program's own work is compared with a wait it cannot shorten,
//!     the one for the driver of the graphics card.
//!
//! Run through `pants --no-pantsd export-codegen //package/system-monitor/app:test.wayland`,
//! which builds the program and the compositor first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the launch of the built program', () => { ... });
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
///     `Duration` is a length of time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A `number` of milliseconds.
/// ```
use std::time::Duration;

/// What the log says when the driver of the graphics card is ready.
const CARD_IS_OPEN: &str = "the graphics card is open";

/// What the log says when the window is ready to be drawn.
const LAID_OUT: &str = "the window is laid out";

/// What:
///     How many launches are looked at.
///     The quickest counts,
///     because another program can hold up any single one but hardly all of them.
const LAUNCHES: usize = 5;

/// What the log of one launch says.
struct Launch {
    /// How long the driver took.
    card: Duration,
    /// How long everything took until the window could be drawn.
    laid_out: Duration,
    /// How many graphs the window had by then.
    graphs: usize,
}

/// The value behind a name in the line of the log with this message.
fn value_in<'a>(
    log: &'a str,
    message: &str,
    name: &str,
) -> Option<&'a str> {
    for line in log.lines() {
        if line.contains(message) {
            // `?` ends the function with `None` when the line has no such name.
            let (_before, rest) = line.split_once(name)?;
            return rest.split_whitespace().next();
        }
    }
    return None;
}

/// A length of time as the log writes it,
/// like `26.9ms` or `1.2s`.
fn duration_of(text: &str) -> Option<Duration> {
    // The longer unit comes first, because `26.9ms` ends with `s` too.
    for (unit, seconds) in [("ms", 0.001), ("µs", 0.000_001), ("s", 1.0)] {
        if let Some(number) = text.strip_suffix(unit) {
            let count: f64 = number.parse().ok()?;
            return Some(Duration::from_secs_f64(count * seconds));
        }
    }
    return None;
}

/// What a log says about the launch,
/// or `None` while the launch is not over.
fn launch_in(log: &str) -> Option<Launch> {
    return Some(Launch {
        card: duration_of(value_in(log, CARD_IS_OPEN, "after=")?)?,
        laid_out: duration_of(value_in(log, LAID_OUT, "after=")?)?,
        graphs: value_in(log, LAID_OUT, "graphs=")?.parse().ok()?,
    });
}

/// Starts the program,
/// waits for its window and closes it.
/// The tests of this file run at the same time,
/// so each one names a folder of its own.
fn launch_once(folder_name: &str) -> Launch {
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), folder_name);
    let mut session: headless::Session = headless::start(
        &folder,
        env!("CARGO_BIN_EXE_monochromatic-system-monitor"),
        &[
            // Slint refuses a driver that draws on the processor unless it is told to take it.
            ("SLINT_WGPU_CPU", "1".as_ref()),
            ("RUST_LOG", "system_monitor_app=debug".as_ref()),
            // Without colours the names in the log stand right before their values.
            ("NO_COLOR", "1".as_ref()),
        ],
    );
    let mut launch: Option<Launch> = None;
    session.wait_until("window that is laid out", |current| {
        launch = launch_in(&current.logs());
        return launch.is_some();
    });
    session.wait_until("window of the system monitor", |current| {
        return current
            .windows()
            .contains("app-id=monochromatic.system-monitor ");
    });
    assert_eq!(session.ask("close 0"), "ok", "{}", session.logs());
    session.wait_for_end();
    return launch.expect("the wait ended with a launch");
}

/// `#[ignore = "..."]` leaves the test out of an ordinary run and says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skip('the first picture has every graph', () => ...);
/// ```
#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
fn the_first_picture_has_every_graph() {
    // Every computer has a processor, a load and a memory, and each thread has a graph.
    let least: usize = std::thread::available_parallelism()
        .expect("the number of threads")
        .get();
    let graphs: usize = launch_once("system-monitor-first-picture").graphs;
    assert!(
        graphs > least,
        "{graphs} graphs on a computer with {least} threads"
    );
}

/// What:
///     Making the window and all graphs takes less time than the driver of the graphics card.
/// Why:
///     With a layout that worked out the place of every graph once for each graph,
///     it took more than twice as long as the driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skip('the graphs take less time than the driver', () => ...);
/// ```
#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
fn the_graphs_take_less_time_than_the_driver() {
    // `MAX` is longer than any launch, so the first one is always quicker.
    let mut quickest: Duration = Duration::MAX;
    let mut card: Duration = Duration::ZERO;
    for _launch in 0..LAUNCHES {
        let launch: Launch = launch_once("system-monitor-launch-time");
        // Never below zero, as the card is open before the window is made.
        let own_work: Duration = launch.laid_out.saturating_sub(launch.card);
        // `println!` is shown when the test fails, or when it is run with `--no-capture`.
        println!("driver {:?}, own work {own_work:?}", launch.card);
        if own_work < quickest {
            quickest = own_work;
            card = launch.card;
        }
    }
    assert!(
        quickest < card,
        "the graphs took {quickest:?} and the driver {card:?}"
    );
}
