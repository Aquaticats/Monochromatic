//! What:
//! Chooses the content size of a window before its first show,
//! so it never starts taller or wider than the free area of the screen it opens on.
//! Why:
//! The window's preferred size (480 by 600 logical units) becomes 900 pixels tall at a 150 % scale,
//! which is taller than a 1280 by 800 screen and puts the lower controls off the screen (issue 7354).
//! On Wayland the compositor reports the free area,
//! title bar included,
//! only in its first configure;
//! winit enforces those bounds on an initial size the window already has,
//! while Slint's own first-show resize would replace it afterwards.
//! Setting the size explicitly before the window exists stops that resize and keeps the bounds.
//! Once the native window exists,
//! its compositor-clamped physical size is copied into Slint before Slint's timers run,
//! because the screen's scale arrives with that window and Slint would otherwise keep the preferred size at the new scale.
//! On Linux the new window gets its free area from Wayland's first configure alone.
//! On Windows and macOS the work area and decoration needed for the inner size are read in `platform_free_area`.

/// What:
/// `mod platform_free_area;` loads the sibling module that asks each desktop system for the
/// free area of its primary screen and the frame around a new window.
/// Why:
/// the fitting rules below need only that size,
/// and each platform's screen query stays in a file of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as platformFreeArea from "./window_initial_size/platform_free_area";
/// ```
mod platform_free_area;

/// What:
/// The fitted Slint logical size of a new window.
/// Why:
/// The startup hook hands it to `Window::set_size`.
pub struct FittedWindowSize {
    /// Width in Slint logical units.
    pub width: f32,
    /// Height in Slint logical units.
    pub height: f32,
}

/// What:
/// The scale factor Slint uses:
/// its `SLINT_SCALE_FACTOR` override when that names a positive number,
/// otherwise the operating system's scale.
/// Why:
/// The override changes how many physical pixels one Slint logical unit takes,
/// so a work area in pixels must be divided by this factor,
/// not by the OS scale.
pub fn slint_scale_factor(os_scale: f64) -> f64 {
    let override_text = std::env::var("SLINT_SCALE_FACTOR").ok();
    return slint_scale_factor_from_text(os_scale, override_text.as_deref());
}

/// What:
/// Slint's `SLINT_SCALE_FACTOR` override when it names a positive number.
/// Why:
/// On Wayland before the compositor reports its scale,
/// the hook must know whether Slint's scale comes from the override,
/// because the override converts a logical size to physical pixels at window creation.
pub fn slint_scale_factor_override() -> Option<f64> {
    let override_text = std::env::var("SLINT_SCALE_FACTOR").ok();
    let parsed = override_text
        .as_deref()
        .and_then(positive_scale_factor_from_text);
    return parsed;
}

/// What:
/// The positive scale factor `text` names as a number,
/// or nothing when it is not a positive number.
/// Why:
/// Slint ignores an unset,
/// unparseable or non-positive override,
/// so both readers of the variable drop those answers in the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function positiveScaleFactorFromText(text: string): number | undefined {
///   const value = Number.parseFloat(text);
///   return Number.isFinite(value) && value > 0 ? value : undefined;
/// }
/// ```
fn positive_scale_factor_from_text(text: &str) -> Option<f64> {
    let parsed = text.parse::<f32>().ok()?;
    if parsed <= 0.0 {
        return None;
    }
    return Some(f64::from(parsed));
}

/// What:
/// `slint_scale_factor` with the environment text passed in,
/// for tests.
/// Why:
/// Reading the process environment in a test would race with other tests.
fn slint_scale_factor_from_text(
    os_scale: f64,
    override_text: Option<&str>,
) -> f64 {
    let override_scale = override_text.and_then(positive_scale_factor_from_text);
    return override_scale.unwrap_or(os_scale);
}

/// What:
/// Clamps the preferred logical size to the available pixels divided by `slint_scale`.
/// `available_pixels` is `None` when the platform does not report a free area before the window opens;
/// then the preferred size is returned unchanged and the compositor's first configure decides,
/// whose clamped size the startup hook copies into Slint once the native window exists.
/// Why:
/// The rounding is down so the resulting physical size cannot be one pixel past the free area.
pub fn fitted_size(
    preferred_width: f32,
    preferred_height: f32,
    available_pixels: Option<(u32, u32)>,
    slint_scale: f64,
) -> FittedWindowSize {
    let Some((available_width, available_height)) = available_pixels else {
        return FittedWindowSize {
            width: preferred_width,
            height: preferred_height,
        };
    };
    if slint_scale <= 0.0 || available_width == 0 || available_height == 0 {
        return FittedWindowSize {
            width: preferred_width,
            height: preferred_height,
        };
    }
    let max_width = ((f64::from(available_width) / slint_scale).floor() as f32).max(1.0);
    let max_height = ((f64::from(available_height) / slint_scale).floor() as f32).max(1.0);
    return FittedWindowSize {
        width: preferred_width.min(max_width),
        height: preferred_height.min(max_height),
    };
}

/// What:
/// The physical pixel size a window's content may take inside the primary screen's free area,
/// with any title bar or frame removed.
/// Why:
/// The startup hook only needs the size;
/// `os_scale` lets Windows and macOS turn their decorated-frame measurements into physical pixels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { availableContentPixels } from "./window_initial_size/platform_free_area";
/// ```
pub use platform_free_area::available_content_pixels;

/// Tests of the pure fitting and scale rules.
#[cfg(test)]
#[path = "window_initial_size_tests.rs"]
mod tests;
