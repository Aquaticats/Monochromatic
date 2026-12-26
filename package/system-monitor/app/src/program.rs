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
/// How the window is drawn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chooseHowToDraw } from './launcher.ts';
/// ```
use crate::launcher::choose_how_to_draw;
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
/// The methods every window has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods of `App`.
/// ```
use slint::ComponentHandle;
/// What:
///     A channel between threads.
/// Why:
///     The thread that reads puts its readings in,
///     and the window takes them out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { port1, port2 } = new MessageChannel();
/// ```
use std::sync::mpsc::channel;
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
It needs a desktop that runs Wayland or X11 and a graphics card with a Vulkan driver";

/// Tells the window that readings are waiting for it.
fn take_readings(window: App) {
    window.global::<Readings>().invoke_take_readings();
}

/// What:
///     Opens the window,
///     reads until it is closed,
///     and ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = async (): Promise<void> => { ... };
/// ```
pub fn run() -> anyhow::Result<()> {
    let filter: EnvFilter = match EnvFilter::try_from_default_env() {
        Ok(asked_for) => asked_for,
        Err(_not_set) => EnvFilter::new("warn"),
    };
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .init();
    choose_how_to_draw().context(NO_WINDOW)?;
    let (sender, moments) = channel();
    let (app, shared): (App, Shared) =
        open_window(moments, SettingsFile::of_this_person()).context(NO_WINDOW)?;
    let weak = app.as_weak();
    // `Builder` is `thread::spawn` with a name, which a debugger and `top` show.
    std::thread::Builder::new()
        .name("read-each-second".to_string())
        .spawn(move || {
            for moment in EachSecond::default() {
                // Both fail only when the window is gone.
                if sender.send(moment).is_err()
                    || weak.upgrade_in_event_loop(take_readings).is_err()
                {
                    return;
                }
            }
        })
        .context("The thread that reads could not be started")?;
    app.run().context(NO_WINDOW)?;
    // What a person changed in the last second is not in the file yet.
    shared.borrow_mut().save();
    return Ok(());
}
