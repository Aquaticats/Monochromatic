//! A small Slint-only program that installs Slint's platform without opening a window.
//!
//! Each mode is one fresh process;
//! run it in a Wayland session and count the main thread's
//! instructions with `callgrind`:
//!
//! - `builder`:
//!   `i_slint_backend_winit::Backend::builder().build()` then `set_platform`,
//!   as the
//!   Browser Selector server does to keep its window-settings hook without X11.
//! - `builder-prefetch`:
//!   the same,
//!   with `i_slint_core::font_collection::prefetch()` held until
//!   `set_platform` takes the prefetched collection.
//! - `selector`:
//!   `slint::BackendSelector` with `backend_name("winit")`,
//!   which starts the same
//!   prefetch before it builds the backend.

/// The status the process ends with.
use std::process::ExitCode;

/// Runs the mode named by the first argument and exits.
fn main() -> ExitCode {
    // What:     `.nth(1)` takes the first argument after the program's own name; `unwrap_or_else` supplies
    //           `builder` when none is given.
    // Why:      One process runs one mode, so each mode gets a clean font collection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mode = process.argv[2] ?? 'builder';
    // ```
    let mode = std::env::args()
        .nth(1)
        .unwrap_or_else(|| return "builder".to_owned());
    // `match` picks the mode's installer.
    let outcome = match mode.as_str() {
        "builder" => install("builder", false, false),
        "builder-prefetch" => install("builder-prefetch", true, false),
        "selector" => install("selector", false, true),
        other => Err(format!("unknown mode {other}")),
    };
    // `match` on the `Result` prints a failure and picks the exit status.
    match outcome {
        Ok(()) => return ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    }
}

/// Installs Slint's winit backend one way and returns its failure as text.
/// What:
///     `prefetch` asks for Slint's font collection to be built on a background thread and
///     `selector` asks `slint::BackendSelector` to choose the backend itself.
/// Why:
///     The two paths differ only in who starts font discovery and when.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function install(mode: string, prefetch: boolean, selector: boolean): string | undefined;
/// ```
fn install(
    mode: &str,
    prefetch: bool,
    selector: bool,
) -> Result<(), String> {
    // What:     `let prefetch = prefetch.then(|| return i_slint_core::font_collection::prefetch());`
    //           starts Slint's background font discovery only in the prefetch mode; the binding stays alive
    //           until this function ends, after `set_platform` has taken the collection.
    // Why:      Dropping the guard earlier would discard the prefetched collection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefetch = prefetch ? startFontDiscovery() : undefined;
    // ```
    let _prefetch = prefetch.then(|| return i_slint_core::font_collection::prefetch());
    // What:     `if selector { ... }` calls Slint's own backend selector.
    // Why:      `BackendSelector::select` starts the prefetch itself and builds the winit backend.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (selector) return selectBackend('winit');
    // ```
    if selector {
        slint::BackendSelector::new()
            .backend_name("winit".into())
            .select()
            .map_err(|error| return format!("{mode}: {error}"))?;
        return Ok(());
    }
    // What:     `Backend::builder().build()` builds winit without a window-settings hook.
    // Why:      This is the backend-building path the Browser Selector uses without X11.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = Backend.builder().build();
    // ```
    let backend = i_slint_backend_winit::Backend::builder()
        .build()
        .map_err(|error| return format!("{mode}: {error}"))?;
    // What:     `set_platform(Box::new(backend))` installs it and creates Slint's context,
    //           which consumes the prefetched font collection or discovers fonts on this thread.
    // Why:      That consumption is what this probe measures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // slint.platform.setPlatform(backend);
    // ```
    slint::platform::set_platform(Box::new(backend))
        .map_err(|error| return format!("{mode}: {error}"))?;
    // What:     `Ok(())` is the success case.
    // Why:      The caller exits with success after setup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}
