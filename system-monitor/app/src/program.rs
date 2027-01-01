//! What:
//!     Opens the window,
//!     reads until it is closed,
//!     and ends.
//! Why:
//!     `main.rs` only starts this,
//!     so everything the program does is in the library.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const run = async (): Promise<void> => { ... };
//! ```

/// The window's own code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { App, Readings } from './generated/app.ts';
/// ```
use crate::generated::{
    App,
    Readings,
};
/// The graphics card.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openGraphicsCard } from './gpu_device.ts';
/// ```
use crate::gpu_device::open_graphics_card;
/// How the window is drawn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chooseHowToDraw } from './launcher.ts';
/// ```
use crate::launcher::choose_how_to_draw;
/// The fonts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { useOwnFonts } from './own_fonts.ts';
/// ```
use crate::own_fonts::use_own_fonts;
/// Reading beside the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EachSecond } from './reading_thread.ts';
/// ```
use crate::reading_thread::EachSecond;
/// The settings file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SettingsFile } from './settings_file.ts';
/// ```
use crate::settings_file::SettingsFile;
/// The readings of one second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Moment } from './what_was_read.ts';
/// ```
use crate::what_was_read::Moment;
/// The window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openWindow } from './window.ts';
/// ```
use crate::window::open_window;
/// What the window works with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Shared } from './window_state.ts';
/// ```
use crate::window_state::Shared;
/// What:
///     Adds what the program was doing to an error.
/// Why:
///     "No adapter found" alone does not help a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `new Error('No window could be opened', { cause })`.
/// ```
use anyhow::Context;
/// The methods every window and every list of rows has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods of `App` and `Array`.
/// ```
use slint::{
    ComponentHandle,
    Model,
};
/// What:
///     `channel` makes a channel between threads and `Sender` is the end one puts something into.
///     `Arc` lets several threads own one value,
///     and `OnceLock` is a place that is filled once.
/// Why:
///     The thread that reads puts its readings in,
///     and the window takes them out.
///     The thread starts before there is a window,
///     and finds it in such a place later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { port1, port2 } = new MessageChannel();
/// let window: App | undefined;
/// ```
use std::{
    sync::{
        Arc,
        OnceLock,
        mpsc::{
            Receiver,
            Sender,
            channel,
        },
    },
    time::{
        Duration,
        Instant,
    },
};
/// What:
///     Chooses which messages of the program are printed,
///     by the environment variable `RUST_LOG`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const level = process.env.RUST_LOG ?? 'warn';
/// ```
use tracing_subscriber::EnvFilter;

/// What a person reads when no window can be opened.
const NO_WINDOW: &str = "Monochromatic System Monitor could not open a window. \
It needs a Wayland desktop and a graphics card with a Vulkan driver";

/// What a person reads when no Wayland desktop is offered.
const NO_WAYLAND: &str = "Monochromatic System Monitor needs a Wayland desktop. \
It cannot open its window on X11 or without one.";

/// What:
///     The longest the window waits for the first look at the readings.
/// Why:
///     A page without graphs that fills a moment later helps nobody,
///     so the window comes with its graphs.
///     The next look is due after a second.
///     One that takes longer is stuck,
///     for example at a network folder that no longer answers,
///     and the window has to open without it.
const LONGEST_WAIT: Duration = Duration::from_secs(1);

/// What:
///     Waits until the first look is over,
///     or until the time is.
///     The answer says whether there was one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waitForTheFirstLook = ({ firstLook, longest }: Args): Promise<boolean> =>
///   Promise.race([firstLook.then(() => true), wait(longest).then(() => false)]);
/// ```
fn wait_for_the_first_look(
    first_look: &Receiver<()>,
    longest: Duration,
) -> bool {
    let is_over: bool = first_look.recv_timeout(longest).is_ok();
    if !is_over {
        tracing::warn!(?longest, "the window opens before the first look is over");
    }
    return is_over;
}

/// Tells the window that readings are waiting for it.
fn take_readings(window: App) {
    window.global::<Readings>().invoke_take_readings();
}

/// What:
///     Where the thread that reads finds the window,
///     once there is one.
type PlaceOfTheWindow = Arc<OnceLock<slint::Weak<App>>>;

/// What:
///     Starts the thread that reads.
///     It begins at once and does not need the window.
/// Why:
///     The first look is over before the window is made,
///     so the first picture has every graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startReading = ({ sender, window }: Args): Worker => ...;
/// ```
fn start_reading(
    sender: Sender<Moment>,
    has_looked: Sender<()>,
    window: PlaceOfTheWindow,
) -> std::io::Result<()> {
    // `Builder` is `thread::spawn` with a name, which a debugger and `top` show.
    std::thread::Builder::new()
        .name("read-each-second".to_string())
        .spawn(move || {
            for moment in EachSecond::default() {
                // Both fail only when the window is gone.
                if sender.send(moment).is_err() {
                    return;
                }
                // Only the first look is waited for. After it nobody listens, which is no fault.
                let _ = has_looked.send(());
                if let Some(weak) = window.get()
                    && weak.upgrade_in_event_loop(take_readings).is_err()
                {
                    return;
                }
            }
        })?;
    return Ok(());
}

/// What:
///     Opens the window,
///     reads until it is closed,
///     and ends.
/// Why:
///     Everything that can go on beside something else does:
///     the first look at the readings and the opening of the graphics card start before anything else.
///     The program's own fonts are there without a wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = async (): Promise<void> => { ... };
/// ```
pub fn run() -> anyhow::Result<()> {
    // What: `var_os` reads one environment variable as an owned OS string, or `None` when it is unset.
    //     `is_some_and` with that closure treats an empty value as unset too.
    // Why: A Wayland desktop offers its display through `WAYLAND_DISPLAY` or `WAYLAND_SOCKET`,
    //     and winit treats neither an absent nor an empty one as a display.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hasWayland =
    //   (process.env.WAYLAND_DISPLAY ?? '') !== '' || (process.env.WAYLAND_SOCKET ?? '') !== '';
    // ```
    let has_wayland_display: bool =
        std::env::var_os("WAYLAND_DISPLAY").is_some_and(|value| return !value.is_empty());
    let has_wayland_socket: bool =
        std::env::var_os("WAYLAND_SOCKET").is_some_and(|value| return !value.is_empty());
    if !has_wayland_display && !has_wayland_socket {
        // What: `bail!` ends this function at once with the error message.
        // Why: The window speaks Wayland alone, so a start without it must say what it needs and end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('Monochromatic System Monitor needs a Wayland desktop. ...');
        // ```
        anyhow::bail!(NO_WAYLAND);
    }
    let began: Instant = Instant::now();
    let filter: EnvFilter = match EnvFilter::try_from_default_env() {
        Ok(asked_for) => asked_for,
        Err(_not_set) => EnvFilter::new("warn"),
    };
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .init();
    let (sender, moments) = channel();
    let (has_looked, first_look) = channel();
    let place: PlaceOfTheWindow = PlaceOfTheWindow::default();
    start_reading(sender, has_looked, Arc::clone(&place))
        .context("The thread that reads could not be started")?;
    let card = std::thread::Builder::new()
        .name("open-graphics-card".to_string())
        .spawn(open_graphics_card)
        .context(NO_WINDOW)?;
    use_own_fonts().context(NO_WINDOW)?;
    let settings: SettingsFile = SettingsFile::of_this_person();
    // `join` waits for the thread and hands on a breakdown of it.
    let opened = match card.join() {
        Ok(answer) => answer.context(NO_WINDOW)?,
        Err(breakdown) => std::panic::resume_unwind(breakdown),
    };
    tracing::debug!(after = ?began.elapsed(), "the graphics card is open");
    choose_how_to_draw(opened).context(NO_WINDOW)?;
    let (app, shared): (App, Shared) = open_window(moments, settings).context(NO_WINDOW)?;
    // From here on the thread calls the window. What it read before is taken right away.
    // `set` fails only when the place is filled already.
    let _ = place.set(app.as_weak());
    wait_for_the_first_look(&first_look, LONGEST_WAIT);
    drop(first_look);
    app.global::<Readings>().invoke_take_readings();
    tracing::debug!(after = ?began.elapsed(), "the window is made");
    app.show().context(NO_WINDOW)?;
    let graphs: usize = shared.borrow().rows.row_count();
    tracing::debug!(after = ?began.elapsed(), graphs, "the window is laid out");
    slint::run_event_loop().context(NO_WINDOW)?;
    app.hide().context(NO_WINDOW)?;
    // What a person changed in the last second is not in the file yet.
    shared.borrow_mut().save();
    return Ok(());
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "program_tests.rs"]
mod tests;
