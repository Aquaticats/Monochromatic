//! What:
//!     Chooses how the window is drawn and gives it the name the desktop knows it by.
//! Why:
//!     A desktop finds the icon and the menu entry of a window by its app id,
//!     and that has to be set before the window exists.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const chooseHowToDraw = (): void => { ... };
//! ```

/// The graphics card.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openGraphicsCard } from './gpu_device.ts';
/// ```
use crate::gpu_device::open_graphics_card;
/// What:
///     `BackendSelector` picks what Slint opens windows with.
///     The two `winit` items are the settings of a window that is about to be made
///     and the trait that adds the app id to them.
///     A trait's methods exist only where it is imported.
/// Why:
///     Slint's own choice sets no app id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BackendSelector } from 'slint';
/// import { withName, type WindowAttributes } from 'winit';
/// ```
use slint::{
    BackendSelector,
    winit_030::winit::{
        platform::wayland::WindowAttributesExtWayland,
        window::WindowAttributes,
    },
};

/// The app id.
/// The file `share/applications/monochromatic.system-monitor.desktop` has the same name.
const APP_ID: &str = "monochromatic.system-monitor";

/// Puts the app id on a window that is about to be made.
fn with_app_id(attributes: WindowAttributes) -> WindowAttributes {
    // On Wayland the first name is the app id; X11 uses both.
    return attributes.with_name(APP_ID, APP_ID);
}

/// What:
///     Sets how windows are opened and drawn:
///     with winit,
///     and with FemtoVG on the graphics card.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chooseHowToDraw = (): void => { ... }; // throws when no window can be opened
/// ```
pub fn choose_how_to_draw() -> anyhow::Result<()> {
    BackendSelector::new()
        .backend_name("winit".to_string())
        .renderer_name("femtovg-wgpu".to_string())
        .require_wgpu_30(open_graphics_card()?)
        .with_winit_window_attributes_hook(with_app_id)
        .select()?;
    return Ok(());
}
