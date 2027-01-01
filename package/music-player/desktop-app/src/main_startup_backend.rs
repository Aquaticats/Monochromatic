//! The explicit Slint winit backend the entry point installs before the first window.
//!
//! What:
//! `install_explicit_backend` builds Slint's winit backend,
//! stamps the Wayland app id through Slint's own API,
//! honors the software-renderer escape hatch,
//! and leaves Slint's own backend selection alone while `SLINT_MCP_PORT` is set.
//! Why:
//! the backend must become the process platform before the first window exists,
//! and the entry point stays the one place that wires the pieces together.

/// Import the generated window component whose preferred opening size is read.
use crate::AppWindow;
/// Import the startup-failure guard helpers.
use crate::main_startup_failure::{
    finish_step,
    forced_failure,
};
/// What:
/// `use anyhow::Result` brings the success-or-error return type that carries a failed backend build.
/// Why:
/// the step's failure goes through the same path as the other startup steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS throws instead of returning a Result type.
/// ```
use anyhow::Result;
/// What:
/// `use i_slint_backend_winit::{Backend, CustomApplicationHandler, EventResult, WinitWindowAccessor}`
/// brings Slint's winit backend,
/// its application-event hook,
/// the hook's return value,
/// and the accessor for the native window behind a Slint window.
/// Why:
/// the default backend selector gives no hook to fit the first window before Slint shows it,
/// and the native window's clamped size is read once Wayland reports its scale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Backend, CustomApplicationHandler, EventResult, WinitWindowAccessor } from "slint-winit-backend";
/// ```
use i_slint_backend_winit::{
    Backend,
    CustomApplicationHandler,
    EventResult,
    WinitWindowAccessor,
};
/// Import the platform identity whose app id the window carries.
use music_player::identity::app_id;
/// Import the startup step the backend build reports a failure under.
use music_player::startup_failure::StartupStep;
/// Import the platform work-area and fitting rules.
use music_player::window_initial_size;
/// `ComponentHandle` gives `window()` on the generated component.
use slint::ComponentHandle;
/// A value kept in an `Rc` that may be changed.
use std::cell::RefCell;
/// One value with several owners on one thread.
use std::rc::Rc;

/// What:
/// Holds the created window weakly until the event loop's first resume fits its size.
/// Why:
/// the backend is built before the window exists,
/// and the event loop is created before the window is;
/// the startup code fills this slot between the two.
pub(super) struct InitialWindowHandle {
    /// The window once `AppWindow::new()` made it.
    window: Rc<RefCell<Option<slint::Weak<AppWindow>>>>,
}

/// What:
/// The handle's one write:
/// stores the weak window the startup code created,
/// so the first-resume hook can fit it before Slint shows it.
/// Why:
/// the backend exists before the window,
/// and this slot carries the window from the startup code into `app.run()`.
impl InitialWindowHandle {
    /// What:
    /// Stores the weak window for the hook that fits it to the screen.
    /// Why:
    /// the hook runs inside `app.run()`,
    /// after `main` has wired the window.
    pub(super) fn remember(
        &self,
        window: slint::Weak<AppWindow>,
    ) {
        *self.window.borrow_mut() = Some(window);
    }
}

/// What:
/// Fits the first window before Slint creates it and starts the event loop.
/// Why:
/// `Window::set_size` before the window exists marks the size explicit,
/// so Slint's first-show preferred-size resize does not override the compositor's configure bounds;
/// on Windows and macOS the work area here chooses the smaller size directly;
/// on Wayland the compositor's first configure gives the bounds and the clamped physical size is copied into Slint
/// before Slint's timers run.
struct FitWindowToScreenBeforeItIsMade {
    /// The window once created.
    window: Rc<RefCell<Option<slint::Weak<AppWindow>>>>,
    /// Whether the one fit already ran.
    fitted: bool,
    /// Whether winit created the first Wayland window and Slint still needs its compositor-clamped physical size.
    waiting_for_wayland_window_size: bool,
}

/// What:
/// Turns the remembered weak window handle back into a strong `AppWindow` handle,
/// or nothing when the window is already gone.
/// Why:
/// both event-loop hooks hold only the slot,
/// and the window may have closed before a hook runs.
fn upgraded_window(window: &slint::Weak<AppWindow>) -> Option<AppWindow> {
    return window.upgrade();
}

/// What:
/// Reads the native window's surface size in physical pixels.
/// Why:
/// Wayland's compositor clamped winit's first size,
/// and that clamped size is what Slint must copy before its timers run.
fn surface_size_of_winit_window(
    winit_window: &dyn i_slint_backend_winit::winit::window::Window
) -> i_slint_backend_winit::winit::dpi::PhysicalSize<u32> {
    return winit_window.surface_size();
}

/// What:
/// Runs the window fit when the event loop says that windows can be made,
/// and copies Wayland's compositor-clamped physical size into Slint on the first pass after the window exists.
/// Why:
/// the size must be set before Slint creates its inactive windows,
/// and the compositor's scale arrives only once the Wayland window exists.
impl CustomApplicationHandler for FitWindowToScreenBeforeItIsMade {
    /// What:
    /// The first time windows can be made,
    /// reads the preferred opening size from the component,
    /// clamps it where the platform reports the free area,
    /// and sets it as the explicit initial size.
    /// Why:
    /// Slint creates its waiting windows right after this hook,
    /// so it is the last moment to give winit the first size.
    /// winit 0.31 calls `resumed` on phones and in browsers only,
    /// so a fit placed there never runs on a desktop.
    fn can_create_surfaces(
        &mut self,
        event_loop: &dyn i_slint_backend_winit::winit::event_loop::ActiveEventLoop,
    ) -> EventResult {
        if self.fitted {
            return EventResult::Propagate;
        }
        self.fitted = true;
        let Some(app) = self.window.borrow().as_ref().and_then(upgraded_window) else {
            return EventResult::Propagate;
        };
        let preferred_width = app.get_opening_width();
        let preferred_height = app.get_opening_height();
        let primary_monitor = event_loop.primary_monitor();
        let available_pixels = match primary_monitor.as_ref() {
            Some(monitor) => window_initial_size::available_content_pixels(monitor.scale_factor()),
            None => None,
        };
        let slint_scale = match primary_monitor.as_ref() {
            Some(monitor) => window_initial_size::slint_scale_factor(monitor.scale_factor()),
            None => 1.0,
        };
        let fitted = window_initial_size::fitted_size(
            preferred_width,
            preferred_height,
            available_pixels,
            slint_scale,
        );
        tracing::debug!(
            preferred_width,
            preferred_height,
            width = fitted.width,
            height = fitted.height,
            available_pixels = ?available_pixels,
            "setting the first window size"
        );
        if primary_monitor.is_none()
            && let Some(override_scale) = window_initial_size::slint_scale_factor_override()
        {
            let width = (f64::from(fitted.width) * override_scale).round() as u32;
            let height = (f64::from(fitted.height) * override_scale).round() as u32;
            app.window()
                .set_size(slint::PhysicalSize::new(width, height));
        } else {
            if primary_monitor.is_none() {
                self.waiting_for_wayland_window_size = true;
            }
            app.window()
                .set_size(slint::LogicalSize::new(fitted.width, fitted.height));
        }
        return EventResult::Propagate;
    }

    /// What:
    /// On the first event-loop pass after winit created the first Wayland window,
    /// copies the size winit got from the compositor's first configure into Slint.
    /// Why:
    /// Wayland reports the screen's scale only once the window exists,
    /// and Slint keeps the physical size from before that scale until winit delivers its resize event;
    /// Slint's own window-properties update runs first and would ask for the preferred size again,
    /// past the bounds the compositor gave.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // On the next pass, before Slint's timers run:
    /// const size = winitWindow.surfaceSize();
    /// if (size) slintWindow.setSize(size);
    /// ```
    fn new_events(
        &mut self,
        _event_loop: &dyn i_slint_backend_winit::winit::event_loop::ActiveEventLoop,
        _cause: i_slint_backend_winit::winit::event::StartCause,
    ) -> EventResult {
        if self.waiting_for_wayland_window_size
            && let Some(app) = self.window.borrow().as_ref().and_then(upgraded_window)
        {
            // What:
            // `with_winit_window` gives the native window when it exists;
            // its surface size is in physical pixels.
            // Why:
            // The compositor clamped winit's first size to its free area.
            let surface_size = app.window().with_winit_window(surface_size_of_winit_window);
            if let Some(size) = surface_size
                && size.width > 0
                && size.height > 0
            {
                tracing::debug!(
                    width = size.width,
                    height = size.height,
                    "syncing the first window size to the compositor's configure"
                );
                // What:
                // Set the physical size so Slint's cached physical size and window item agree with winit's.
                // Why:
                // Without this, Slint's next window-properties update divides the old physical size by the new
                // scale and asks the compositor for the preferred size again.
                app.window()
                    .set_size(slint::PhysicalSize::new(size.width, size.height));
                self.waiting_for_wayland_window_size = false;
            }
        }
        return EventResult::Propagate;
    }
}

/// What:
/// `put_the_measured_families_first` puts the two families today's SystemUi walk ends with on this
/// computer at the head of the SystemUi generic family.
/// Why:
/// a measurement build needs the families the long system walk reaches for Chinese,
/// Japanese and Arabic before the first row is measured,
/// without a remembered file and without changing what the default order holds behind them.
fn put_the_measured_families_first() {
    // What:
    // `collection` is a clone sharing storage with Slint's collection.
    // Why:
    // `set_generic_families` on it changes what Slint measures and draws with.
    let mut collection = slint::fontique_013::shared_collection();
    // What:
    // `chosen` holds each wanted family identifier the collection has, in wanted order.
    // Why:
    // a name the system lacks is skipped, and only identifiers can be set.
    let mut chosen: Vec<slint::fontique_013::fontique::FamilyId> = Vec::new();
    // What:
    // `for name in [...]` visits the two families today's walk reaches for CJK and Arabic on this computer.
    // Why:
    // Noto Sans CJK KR is the family the current system order first covers Han and Japanese with,
    // and Noto Sans Arabic UI the one it first covers Arabic with.
    for name in ["Noto Sans CJK KR", "Noto Sans Arabic UI"] {
        // What:
        // `collection.family_id(name)` answers the installed family's identifier, if present.
        // Why:
        // only an installed family can be put at the head.
        if let Some(family_id) = collection.family_id(name) {
            chosen.push(family_id);
        }
    }
    // What:
    // `if chosen.is_empty()` returns without touching the generic list.
    // Why:
    // a computer with neither family keeps its current order.
    if chosen.is_empty() {
        return;
    }
    // What:
    // `set_generic_families` replaces Slint's own part of SystemUi with `chosen`;
    // fontique keeps the system list behind it.
    // Why:
    // the chosen families then lead today's system order before the first row is measured.
    collection.set_generic_families(
        slint::fontique_013::fontique::GenericFamily::SystemUi,
        chosen.into_iter(),
    );
}

/// What:
/// `add_installed_chinese_fonts_to_han_fallback` adds the installed Chinese font families to Slint's
/// shared font collection after its existing fallback families for the Han script.
/// Why:
/// Windows gives Slint a Japanese fallback family for every Han character,
/// which lacks simplified Chinese glyphs (slint-ui/slint#14829);
/// adding the installed Chinese families after Slint's own keeps Japanese,
/// Korean and traditional Chinese on their current font,
/// and logs which families were added.
#[cfg_attr(
    not(windows),
    expect(dead_code, reason = "only the Windows startup calls it")
)]
fn add_installed_chinese_fonts_to_han_fallback() {
    // What:
    // `collection` is a clone sharing storage with the collection Slint draws through;
    // `slint::fontique_013::shared_collection()` returns that clone after the platform exists.
    // Why:
    // the fallback change made through the clone is visible to Slint's text drawing and measuring.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const collection = slint.fontique013.sharedCollection();
    // ```
    let mut collection = slint::fontique_013::shared_collection();
    // What:
    // `added` is the list of family names appended to the Han fallback list.
    // Why:
    // the log reports exactly which installed families were added,
    // while an absent family is left out without a message to the person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const added = appendInstalledChineseFallbacks(collection, CHINESE_FONT_FAMILIES);
    // ```
    let added = music_player::slint_han_fallback_fonts::append_installed_chinese_fallbacks(
        &mut collection,
        &music_player::slint_han_fallback_fonts::CHINESE_FONT_FAMILIES,
    );
    // What:
    // `if added.is_empty()` logs that no installed Chinese font was added;
    // otherwise `families = %added.join(", ")` logs the added family names.
    // Why:
    // the log says what was added on every Windows start without showing a message to the person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (added.length === 0) log.info("no installed Chinese font was added");
    // else log.info(`added ${added.join(", ")}`);
    // ```
    if added.is_empty() {
        tracing::info!(
            "no installed Chinese font was added to Slint's fallback for Han characters"
        );
    } else {
        tracing::info!(
            families = %added.join(", "),
            "added the installed Chinese fonts to Slint's fallback for Han characters"
        );
    }
}

/// Install Slint's winit backend explicitly,
/// stamp the Wayland app id through Slint's API,
/// unless `SLINT_MCP_PORT` lets Slint choose the backend itself.
/// What:
/// the explicit backend must exist before the first window locks in the default platform;
/// the guard and software-renderer switch are the ones the entry point always used.
/// Why:
/// KDE attaches taskbar progress to the running window only when the window's app id matches the `.desktop` file,
/// and the embedded MCP server needs Slint's own backend selection.
pub(super) fn install_explicit_backend() -> Result<InitialWindowHandle> {
    let window = Rc::new(RefCell::new(None));
    let handle = InitialWindowHandle {
        window: Rc::clone(&window),
    };
    // What:     Install Slint's winit backend explicitly and stamp the Wayland app id.
    //           This `{ ... }` is a BARE BLOCK
    //           SCOPE: the locals inside (`builder`, `backend`, ...) are dropped at
    //           its closing brace. This MUST happen before the first window is
    //           created (which would lock in the default platform).
    // Why:      KDE attaches taskbar progress to the running window only when the
    //           window's app id matches the `.desktop` file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env.SLINT_MCP_PORT === undefined) {
    //   const backend = winitBackend();
    //   slint.setPlatform(backend);
    //   slint.setXdgAppId(appId());
    // }
    // ```
    //
    // What:     Gate the whole explicit-backend block on `SLINT_MCP_PORT` being UNSET
    //           (`std::env::var_os(...).is_none()`).
    // Why:      Slint 1.17's embedded MCP server (the `slint/mcp` feature activated by
    //           SLINT_MCP_PORT, used by the `mcp` mise task for agent-driven UI
    //           testing) only starts when SLINT ITSELF creates the backend through its
    //           selector (`with_global_context` -> `init_testing_backends` ->
    //           `mcp_server::init`). Calling `set_platform` here would bypass that path,
    //           so the server would never bind AND `SLINT_BACKEND=headless` would be
    //           ignored (a real window would open). When the port is set we therefore
    //           let Slint pick the backend, honoring SLINT_BACKEND; the Wayland app-id
    //           call is the only thing dropped, and only for that test-only run.
    if std::env::var_os("SLINT_MCP_PORT").is_none() {
        // What:
        // `i_slint_core::font_collection::prefetch()` starts Slint's system font collection on a background
        // thread named `slint-font-collection` and returns a guard whose drop discards that pending collection.
        // `let _prefetch` keeps the guard alive until `set_platform` below takes the collection;
        // the leading underscore only says the handle is never read.
        // Why:
        // Slint's backend selector starts this prefetch before building the winit backend,
        // but this program builds `Backend` directly, so without it `set_platform` reads every installed
        // font on the main thread. Starting it here overlaps the font scan with the backend build,
        // and it runs only after `finish_start` returned a player start,
        // so a later start that hands its files to a running player still opens no font.
        // Gotcha:
        // `let _ = i_slint_core::font_collection::prefetch();` drops the guard at once and discards the
        // prefetched collection, leaving the main thread to read every font again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const prefetch = iSlintCore.fontCollection.prefetch();
        // ```
        let _prefetch = i_slint_core::font_collection::prefetch();
        // What:     `let mut builder = Backend::builder().with_custom_application_handler(...)`.
        //           `Backend::builder()` starts a backend builder; `.with_custom_application_handler`
        //           registers the hook that fits the first window. `mut` marks the
        //           binding MUTABLE because a later line may reassign `builder`.
        // Why:      The handler runs before Slint sees each event-loop step; `mut`
        //           is needed because the software-renderer branch reassigns it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let builder = Backend.builder().withCustomApplicationHandler(fitWindow);
        // ```
        let mut builder = Backend::builder().with_custom_application_handler(Box::new(
            FitWindowToScreenBeforeItIsMade {
                window: Rc::clone(&window),
                fitted: false,
                waiting_for_wayland_window_size: false,
            },
        ));
        // What:     `let force_software = match std::env::var("SLINT_BACKEND") { Ok(value) =>
        //           value.contains("software"), Err(_) => false };` is true when the variable names the software
        //           renderer. `var(...)` returns `Result<String, _>`, and an unset variable counts as false.
        // Why:      Honor the run task's software-renderer escape hatch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const forceSoftware = (process.env.SLINT_BACKEND ?? "").includes("software");
        // ```
        let force_software = match std::env::var("SLINT_BACKEND") {
            Ok(value) => value.contains("software"),
            Err(_error) => false,
        };
        // What:     `if force_software { builder = builder.with_renderer_name("software"); }`.
        //           Reassign `builder` (allowed because it is `mut`) to one pinned to
        //           the software renderer by Slint winit's renderer token. This is
        //           `software`, not Cargo's `renderer-software` feature name.
        // Why:      Match the previous behaviour for headless / no-GPU runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (forceSoftware) builder = builder.withRendererName("software");
        // ```
        if force_software {
            builder = builder.with_renderer_name("software");
        }
        // What:     `let backend = builder.build()?;`. `.build()` returns
        //           `Result<Backend, PlatformError>`; the `?` unwraps `Ok` or RETURNS
        //           the `Err` from `main` (e.g. no display server).
        // Why:      Construction can fail if no Wayland display is set on Linux.
        // Gotcha:   `?` on a `Result` propagates the ERROR out of `main`; it is early
        //           return, not optional chaining.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const backend = builder.build(); // throws PlatformError on failure
        // ```
        let built = match forced_failure(StartupStep::WindowSystem) {
            Ok(()) => builder.build(),
            Err(error) => Err(error),
        };
        let backend = finish_step(StartupStep::WindowSystem, built)?;
        // What:     `slint::platform::set_platform(Box::new(backend)).expect("no Slint platform should already be set");`.
        //           `Box::new(backend)` moves the backend onto the heap behind an
        //           owning pointer (the API wants a `Box<dyn Platform>` trait object;
        //           siblings `Rc`/`Arc` would add sharing we do not need).
        //           `set_platform` returns a `Result`; `.expect(msg)` unwraps `Ok` or
        //           PANICS with `msg` on `Err`.
        // Why:      Make it the process platform so the later `AppWindow::new()` uses
        //           this backend and its hook; `.expect` because the only failure is
        //           "a platform was already set", which cannot happen here (first
        //           Slint call).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // slint.setPlatform(backend); // throws if a platform was already set
        // ```
        slint::platform::set_platform(Box::new(backend))
            .expect("no Slint platform should already be set");
        // What:     `slint::set_xdg_app_id(app_id())` stores the Wayland app id and X11
        //           `WM_CLASS` on the platform context before the first window is shown.
        // Why:      KDE matches the window to its `.desktop` file by that id; Slint fills
        //           winit's Wayland `with_name` and X11 name from it when it creates a window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // slint.setXdgAppId(appId()); // throws PlatformError
        // ```
        slint::set_xdg_app_id(app_id())?;
        put_the_measured_families_first();
        // Slint asks Windows for one fallback family for every Han character and gets a
        // Japanese one (slint-ui/slint#14829); parley 0.12.0 through 0.14.0 still carry that fault
        // (fontique src/backend/dwrite.rs). Remove this call and the `unstable-fontique-013`
        // feature once a parley release after 0.14.0, or the Slint release carrying it, includes
        // parley PR #689.
        #[cfg(windows)]
        add_installed_chinese_fonts_to_han_fallback();
    }
    return Ok(handle);
}
