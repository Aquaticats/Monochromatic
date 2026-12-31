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
/// `use i_slint_backend_winit::Backend` brings Slint's winit backend,
/// built explicitly so the software-renderer choice is fixed before the first window exists.
/// Why:
/// the player pins the renderer from `SLINT_BACKEND` itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Backend } from "slint-winit-backend";
/// ```
use i_slint_backend_winit::Backend;
/// Import the platform identity whose app id the window carries.
use music_player::identity::app_id;
/// Import the startup step the backend build reports a failure under.
use music_player::startup_failure::StartupStep;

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
    // const collection = slint.fontique012.sharedCollection();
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
pub(super) fn install_explicit_backend() -> Result<()> {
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
    //           hook is the only thing dropped, and only for that test-only run.
    if std::env::var_os("SLINT_MCP_PORT").is_none() {
        // What:     `let mut builder = Backend::builder();`.
        //           `Backend::builder()` starts a backend builder. `mut` marks the
        //           binding MUTABLE because a later line may reassign `builder`.
        // Why:      `mut` is needed because the software-renderer branch reassigns it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let builder = Backend.builder();
        // ```
        let mut builder = Backend::builder();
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
        // Slint 1.19.1 asks Windows for one fallback family for every Han character and gets a
        // Japanese one (slint-ui/slint#14829); parley 0.12.0 through 0.14.0 still carry that fault
        // (fontique src/backend/dwrite.rs). Remove this call and the `unstable-fontique-013`
        // feature once a parley release after 0.14.0, or the Slint release carrying it, includes
        // parley PR #689.
        #[cfg(windows)]
        add_installed_chinese_fonts_to_han_fallback();
    }
    return Ok(());
}
