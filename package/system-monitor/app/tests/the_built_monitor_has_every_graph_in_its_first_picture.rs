//! What:
//!     Starts the built `monochromatic-system-monitor` in the repository's nested compositor
//!     and reads in its log how many graphs the window had before it was drawn for the first time.
//! Why:
//!     A launch is over when the graphs are there and not when an empty window is.
//!     They are there from the first picture on,
//!     because the program reads while the graphics card is still being opened.
//!     A time in milliseconds would only tell how busy the test computer is.
//!
//! Run through `pants --no-pantsd export-codegen //package/system-monitor/app:test.wayland`,
//! which builds the program and the compositor first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the launch of the built program', () => { ... });
//! ```

/// What:
///     The crate that starts a program in a headless compositor,
///     under a shorter name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as headless from '@monochromatic-dev/nested-wayland-session-starting-a-program-in-a-test';
/// ```
use monochromatic_nested_wayland_session_starting_a_program_in_a_test as headless;

/// What the log says when the window is ready to be drawn.
const LAID_OUT: &str = "the window is laid out";

/// The number behind `graphs=` in a line of the log.
fn graphs_in(line: &str) -> Option<usize> {
    let (_before, rest) = line.split_once("graphs=")?;
    return rest.split_whitespace().next()?.parse().ok();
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
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "system-monitor-first-picture");
    let mut session: headless::Session = headless::start(
        &folder,
        env!("CARGO_BIN_EXE_monochromatic-system-monitor"),
        &[
            // Slint refuses a driver that draws on the processor unless it is told to take it.
            ("SLINT_WGPU_CPU", "1".as_ref()),
            ("RUST_LOG", "system_monitor_app=debug".as_ref()),
        ],
    );
    let mut graphs: Option<usize> = None;
    session.wait_until("window that is laid out", |current| {
        for line in current.logs().lines() {
            if line.contains(LAID_OUT) {
                graphs = graphs_in(line);
            }
        }
        return graphs.is_some();
    });
    // Every computer has a processor, a load and a memory, and each thread has a graph.
    let least: usize = std::thread::available_parallelism()
        .expect("the number of threads")
        .get();
    assert!(
        graphs.is_some_and(|count| return count > least),
        "{graphs:?} graphs on a computer with {least} threads\n{}",
        session.logs()
    );
    session.wait_until("window of the system monitor", |current| {
        return current
            .windows()
            .contains("app-id=monochromatic.system-monitor ");
    });
    assert_eq!(session.ask("close 0"), "ok", "{}", session.logs());
    session.wait_for_end();
}
