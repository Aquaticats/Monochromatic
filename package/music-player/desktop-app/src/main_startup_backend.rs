//! The explicit Slint winit backend the entry point installs before the first window.
//!
//! What:
//! `install_explicit_backend` builds Slint's winit backend with the window-attributes hook that stamps the
//! Wayland app id,
//! honors the software-renderer escape hatch,
//! and leaves Slint's own backend selection alone while `SLINT_MCP_PORT` is set.
//! Why:
//! the backend must become the process platform before the first window exists,
//! and the entry point stays the one place that wires the pieces together.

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
/// `use i_slint_backend_winit::{Backend, CustomApplicationHandler, EventResult}` brings Slint's winit backend,
/// its application-event hook,
/// and the hook's return value.
/// Why:
/// the default backend selector gives no hook to set the Wayland app id or to fit the first window before Slint shows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Backend, CustomApplicationHandler, EventResult } from "slint-winit-backend";
/// ```
use i_slint_backend_winit::{
    Backend,
    CustomApplicationHandler,
    EventResult,
};
/// Import the launcher module whose app-id hook the backend installs.
use music_player::launcher;
/// Import the startup step the backend build reports a failure under.
use music_player::startup_failure::StartupStep;
/// Import the platform work-area and fitting rules.
use music_player::window_initial_size;
/// Import the generated window component whose preferred opening size is read.
use crate::AppWindow;
/// `ComponentHandle` gives `window()` on the generated component.
use slint::ComponentHandle;
/// One value with several owners on one thread.
use std::rc::Rc;
/// A value kept in an `Rc` that may be changed.
use std::cell::RefCell;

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

impl InitialWindowHandle {
    /// What:
    /// Stores the weak window for the first-resume hook.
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
/// on X11,
/// Windows and macOS the work area here chooses the smaller size directly.
struct FitWindowToScreenOnResume {
    /// The window once created.
    window: Rc<RefCell<Option<slint::Weak<AppWindow>>>>,
    /// Whether the one fit already ran.
    fitted: bool,
}

impl CustomApplicationHandler for FitWindowToScreenOnResume {
    /// What:
    /// On the first resume,
    /// reads the preferred opening size from the component,
    /// clamps it where the platform reports the free area,
    /// and sets it as the explicit initial size.
    /// Why:
    /// the first resume runs before Slint creates its inactive windows,
    /// which is the last moment to give winit the first size.
    fn resumed(
        &mut self,
        event_loop: &i_slint_backend_winit::winit::event_loop::ActiveEventLoop,
    ) -> EventResult {
        if self.fitted {
            return EventResult::Propagate;
        }
        self.fitted = true;
        let Some(app) = self
            .window
            .borrow()
            .as_ref()
            .and_then(|window| return window.upgrade())
        else {
            return EventResult::Propagate;
        };
        let preferred_width = app.get_opening_width();
        let preferred_height = app.get_opening_height();
        let monitor = event_loop.primary_monitor();
        let available_pixels = monitor.as_ref().and_then(|monitor| {
            return window_initial_size::available_content_pixels(monitor.scale_factor());
        });
        let slint_scale = monitor.as_ref().map_or(1.0, |monitor| {
            return window_initial_size::slint_scale_factor(monitor.scale_factor());
        });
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
        if monitor.is_none()
            && let Some(override_scale) = window_initial_size::slint_scale_factor_override()
        {
            let width = (f64::from(fitted.width) * override_scale).round() as u32;
            let height = (f64::from(fitted.height) * override_scale).round() as u32;
            app.window().set_size(slint::PhysicalSize::new(width, height));
        } else {
            app.window()
                .set_size(slint::LogicalSize::new(fitted.width, fitted.height));
        }
        return EventResult::Propagate;
    }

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
    // `slint::fontique_012::shared_collection()` returns that clone after the platform exists.
    // Why:
    // the fallback change made through the clone is visible to Slint's text drawing and measuring.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const collection = slint.fontique012.sharedCollection();
    // ```
    let mut collection = slint::fontique_012::shared_collection();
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
/// with a window-attributes hook that stamps the Wayland app id,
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
    // What:     Install Slint's winit backend explicitly, with a window-attributes
    //           hook that stamps the Wayland app id. This `{ ... }` is a BARE BLOCK
    //           SCOPE: the locals inside (`builder`, `backend`, ...) are dropped at
    //           its closing brace. This MUST happen before the first window is
    //           created (which would lock in the default platform).
    // Why:      KDE attaches taskbar progress to the running window only when the
    //           window's app id matches the `.desktop` file; the default backend
    //           selector offers no hook to set it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env.SLINT_MCP_PORT === undefined) {
    //   const backend = winitBackend({ windowAttributesHook: setWindowAppId });
    //   slint.setPlatform(backend);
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
    //           hook is the only thing dropped, and only for that test-only run.
    if std::env::var_os("SLINT_MCP_PORT").is_none() {
        // What:     `let mut builder = Backend::builder().with_window_attributes_hook(launcher::set_window_app_id);`.
        //           `Backend::builder()` starts a backend builder; `.with_window_attributes_hook(fn)`
        //           registers the app-id hook (passed by name). `mut` marks the
        //           binding MUTABLE because a later line may reassign `builder`.
        // Why:      The hook runs for each window Slint creates (here, the one); `mut`
        //           is needed because the software-renderer branch reassigns it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let builder = Backend.builder().withWindowAttributesHook(setWindowAppId);
        // ```
        let mut builder = Backend::builder()
            .with_window_attributes_hook(launcher::set_window_app_id)
            .with_custom_application_handler(Box::new(FitWindowToScreenOnResume {
                window: Rc::clone(&window),
                fitted: false,
            }));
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
        // Why:      Construction can fail if `WAYLAND_DISPLAY`/`DISPLAY` is unset.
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
        // Slint 1.19.1 asks Windows for one fallback family for every Han character and gets a
        // Japanese one (slint-ui/slint#14829); parley 0.12.0 through 0.14.0 still carry that fault
        // (fontique src/backend/dwrite.rs). Remove this call and the `unstable-fontique-012`
        // feature once a parley release after 0.14.0, or the Slint release carrying it, includes
        // parley PR #689.
        #[cfg(windows)]
        add_installed_chinese_fonts_to_han_fallback();
    }
    return Ok(handle);
}
