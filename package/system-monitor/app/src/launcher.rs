//! What:
//!     Chooses how the window is drawn and gives it the name the desktop knows it by.
//! Why:
//!     A desktop finds the icon and the menu entry of a window by its app id,
//!     and that has to be set before the window exists.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const chooseHowToDraw = (card: GraphicsCard): void => { ... };
//! ```

/// What:
///     `BackendSelector` picks what Slint opens windows with.
/// Why:
///     Slint's own choice asks for no particular backend,
///     renderer or graphics card.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BackendSelector } from 'slint';
/// ```
use slint::{
    BackendSelector,
    wgpu_30::WGPUConfiguration,
};

/// The app id.
/// The file `share/applications/monochromatic.system-monitor.desktop` has the same name.
const APP_ID: &str = "monochromatic.system-monitor";

/// What:
///     Sets how windows are opened and drawn:
///     with winit,
///     and with FemtoVG on the graphics card.
///     Then gives the window the name the desktop knows it by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chooseHowToDraw = (card: GraphicsCard): void => { ... }; // throws when no window can be opened
/// ```
pub fn choose_how_to_draw(card: WGPUConfiguration) -> anyhow::Result<()> {
    BackendSelector::new()
        .backend_name("winit".to_string())
        .renderer_name("femtovg-wgpu".to_string())
        .require_wgpu_30(card)
        .select()?;
    // What: `set_xdg_app_id` asks Slint to put this name on the window it makes next.
    // Why: The hook that did this through winit belonged to `unstable-winit-030`,
    //     whose feature also turns on Slint's `backend-winit` with X11.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // slint.setXdgAppId(APP_ID);
    // ```
    slint::set_xdg_app_id(APP_ID)?;
    return Ok(());
}
