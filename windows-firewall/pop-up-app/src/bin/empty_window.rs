//! What:
//!     The empty Slint window the pop-up's speed test times in turns with the pop-up.
//! Why:
//!     It starts Slint with the same renderer,
//!     window attributes and size and shows nothing,
//!     so the comparison measures what the pop-up adds over a bare window.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // if windows: select backend, show empty window, wait until closed.
//! ```

//! What:
//!     `windows_subsystem = "windows"` makes the program a GUI-subsystem executable,
//!     like `wfwc-popup`,
//!     so neither pays for a console window.
//! Why:
//!     Both sides of the speed test are started the same way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Windows metadata: windows subsystem.
//! ```
#![cfg_attr(windows, windows_subsystem = "windows")]

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///     On systems other than Windows the control does nothing.
/// Why:
///     Slint is a Windows-only dependency of this crate,
///     and the speed test runs only on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void {}
/// ```
#[cfg(not(windows))]
fn main() {}

/// What:
///     On Windows this module holds the code Slint's compiler generated from `ui/empty-window.slint`.
/// Why:
///     The generated `EmptyWindow` component is included at this point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // generated component module
/// ```
#[cfg(windows)]
#[allow(
    clippy::implicit_return,
    clippy::shadow_reuse,
    clippy::shadow_same,
    clippy::shadow_unrelated
)]
mod slint_generated {
    // What: Include the generated empty-window code.
    // Why: The build script writes it beside the pop-up markup's generated code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // include!("empty_window.rs");
    // ```
    include!(concat!(env!("OUT_DIR"), "/empty_window.rs"));
}

/// Import the generated empty window component.
/// What:
///     `crate::slint_generated::EmptyWindow` is the compiled markup window.
/// Why:
///     The program creates and shows this one component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EmptyWindow } from './slint_generated';
/// ```
#[cfg(windows)]
use crate::slint_generated::EmptyWindow;

/// Import Slint's backend selector and component-handle trait.
/// What:
///     `BackendSelector` installs the winit backend with the never-active window hook,
///     `ComponentHandle` shows the component and asks its window for callbacks,
///     and `CloseRequestResponse` chooses how a close request finishes.
/// Why:
///     The window attributes and backend match those of the pop-up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BackendSelector, CloseRequestResponse, ComponentHandle } from 'slint';
/// ```
#[cfg(windows)]
use slint::{
    BackendSelector,
    CloseRequestResponse,
    ComponentHandle,
};

/// Import the winit window attributes extension trait.
/// What:
///     `WindowAttributesExtWindows` sets the never-active and skip-taskbar attributes
///     on the window before it is created.
/// Why:
///     The control is started with the same window attributes as the pop-up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowAttributesExtWindows } from 'slint/winit_030/winit/platform/windows';
/// ```
#[cfg(windows)]
use slint::winit_030::winit::platform::windows::WindowAttributesExtWindows;

/// What:
///     `fn main()` selects the same Slint backend and window attributes as the pop-up,
///     shows one empty window,
///     and runs its event loop until the test closes it.
/// Why:
///     The speed test times this window's start against the pop-up's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void
/// ```
#[cfg(windows)]
fn main() {
    // What: Install Slint's winit backend with the same never-active window hook.
    // Why: The window opens in the same way as the pop-up's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const selector = BackendSelector.new().withWinitWindowAttributesHook(
    //   attributes => attributes.withActive(false).withSkipTaskbar(true),
    // );
    // ```
    let selector = BackendSelector::new().with_winit_window_attributes_hook(|attributes| {
        // What: Keep the window inactive and out of the taskbar.
        // Why: This is the pop-up's own window hook.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return attributes.withActive(false).withSkipTaskbar(true);
        // ```
        return attributes.with_active(false).with_skip_taskbar(true);
    });
    // What: Select the backend and report a failure on standard error.
    // Why: Without a backend no window can open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (selector.select() !== ok) { console.error(error); process.exit(1); }
    // ```
    if let Err(error) = selector.select() {
        // What: Turn the backend failure into text.
        // Why: The test shows the program's standard error when it fails.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const detail = String(error);
        // ```
        let detail = error.to_string();
        eprintln!("wfwc-empty-window: cannot start the Slint backend: {detail}");
        std::process::exit(1);
    }
    // What: Create the empty component.
    // Why: It is the window the test waits for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const empty = EmptyWindow.new();
    // ```
    let empty = match EmptyWindow::new() {
        // What: Keep the created component.
        // Why: Its title and callbacks are set next.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Ok(value) => value
        // ```
        Ok(value) => value,
        // What: Report the creation failure and exit.
        // Why: No window exists to time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Err(error) => { console.error(error); process.exit(1); }
        // ```
        Err(error) => {
            // What: Turn the creation failure into text.
            // Why: The test shows standard error on a failed turn.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const detail = String(error);
            // ```
            let detail = error.to_string();
            eprintln!("wfwc-empty-window: cannot create the empty window: {detail}");
            std::process::exit(1);
        }
    };
    // What: Give the window a title carrying this process's number.
    // Why: The test finds this process's window by its own title.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const title = `wfwc-empty ${process.pid}`;
    // ```
    let process_number = std::process::id();
    let window_title = format!("wfwc-empty {process_number}");
    empty.set_window_title(window_title.into());
    // What: End the event loop when the test closes the window.
    // Why: The test closes each window after reading its processor cycles.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // empty.window().onCloseRequested(() => { quitEventLoop(); return 'hide'; });
    // ```
    empty.window().on_close_requested(|| {
        // What: Stop the loop so the process can exit.
        // Why: The test waits for a successful exit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (quitEventLoop() !== ok) { console.error(error); }
        // ```
        if let Err(error) = slint::quit_event_loop() {
            // What: Turn the loop-stop failure into text.
            // Why: It prints to standard error so a failed test shows it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const detail = String(error);
            // ```
            let detail = error.to_string();
            eprintln!("wfwc-empty-window: cannot stop the event loop: {detail}");
        }
        // What: Let Slint finish hiding the window.
        // Why: The close request comes from the test's WM_CLOSE.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'hide';
        // ```
        return CloseRequestResponse::HideWindow;
    });
    // What: Show the empty window.
    // Why: The test times from process start until this window appears.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (empty.show() !== ok) { console.error(error); process.exit(1); }
    // ```
    if let Err(error) = empty.show() {
        // What: Turn the show failure into text.
        // Why: The test shows standard error on a failed turn.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const detail = String(error);
        // ```
        let detail = error.to_string();
        eprintln!("wfwc-empty-window: cannot show the empty window: {detail}");
        std::process::exit(1);
    }
    // What: Run the event loop until the test closes the window.
    // Why: The window must stay on screen until the test has read its processor cycles.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (runEventLoopUntilQuit() !== ok) { console.error(error); process.exit(1); }
    // ```
    if let Err(error) = slint::run_event_loop_until_quit() {
        // What: Turn the event-loop failure into text.
        // Why: The test shows standard error on a failed turn.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const detail = String(error);
        // ```
        let detail = error.to_string();
        eprintln!("wfwc-empty-window: the event loop failed: {detail}");
        std::process::exit(1);
    }
}
