//! Where the candidate window of an input method stands.
//!
//! Smithay tells the compositor when fcitx opens,
//!  moves or closes that window.
//!  This file keeps it beside the caret the hosted program reported.

/// The popup surface,
///  the trait Smithay tells about it through,
///  and the rectangle type of its parent window.
use smithay::{
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{
        Logical,
        Rectangle,
    },
    wayland::input_method::{
        InputMethodHandler,
        PopupSurface,
    },
};

/// The compositor state and its popup manager.
use crate::state::Compositor;

/// Place the candidate popup below the caret like a desktop compositor does.
///
/// What:
///      `impl Compositor { pub fn reposition_ime_popup(&mut self) }`.
///  Reads the popup surface size,
///      the client's caret rectangle and the screen rectangle,
///  then sets the popup's location relative to its parent window.
///  It stands below the caret at the same x,
///  flips above when the below position does not fit,
///  moves left when its right edge would pass the screen,
///  and clamps to the screen when neither side has room,
///  which is what KWin does for a field as tall as its window.
/// Why:
///       The candidate list must never cover the line being typed while there is room beside it,
///  and must stay on screen after caret,
///      size or screen changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repositionImePopup(state) {
///   const popup = state.ime.popup; if (!popup) return;
///   const caret = popup.textInputRectangle();
///   const size = popupLogicalSize(popup); if (!size) return;
///   const screen = outputGeometry(); const origin = popup.parent.location.loc;
///   let x = origin.x + caret.x; if (x + size.w > screen.right) x = screen.right - size.w; if (x < screen.left) x = screen.left;
///   let y = origin.y + caret.y + caret.h;
///   if (y < screen.top || y + size.h > screen.bottom) { const above = origin.y + caret.y - size.h; if (above >= screen.top && above + size.h <= screen.bottom) y = above; }
///   if (y < screen.top) y = screen.top; if (y + size.h > screen.bottom) y = screen.bottom - size.h;
///   popup.setLocation(x - origin.x, y - origin.y);
/// }
/// ```
impl Compositor {
    /// Re-place the remembered candidate surface from the current caret and screen.
    pub fn reposition_ime_popup(&mut self) {
        let Some(popup) = self.ime.popup.as_ref() else {
            return;
        };
        if !popup.alive() {
            return;
        }
        let Some(parent) = popup.get_parent() else {
            return;
        };
        let Some(size) = crate::ime_state::popup_logical_size(popup) else {
            return;
        };
        if size.w <= 0 || size.h <= 0 {
            return;
        }
        let Some(output) = self.space.outputs().next() else {
            return;
        };
        let Some(screen) = self.space.output_geometry(output) else {
            return;
        };
        let caret = popup.text_input_rectangle();
        let parent_origin = parent.location.loc;
        let screen_left = screen.loc.x;
        let screen_top = screen.loc.y;
        let screen_right = screen.loc.x + screen.size.w;
        let screen_bottom = screen.loc.y + screen.size.h;
        let caret_x = parent_origin.x + caret.loc.x;
        let caret_y = parent_origin.y + caret.loc.y;

        let mut x = caret_x;
        if x + size.w > screen_right {
            x = screen_right - size.w;
        }
        if x < screen_left {
            x = screen_left;
        }

        let mut y = caret_y + caret.size.h;
        if y < screen_top || y + size.h > screen_bottom {
            let above = caret_y - size.h;
            if above >= screen_top && above + size.h <= screen_bottom {
                y = above;
            }
        }
        if y < screen_top {
            y = screen_top;
        }
        if y + size.h > screen_bottom {
            y = screen_bottom - size.h;
        }
        popup.set_location((x - parent_origin.x, y - parent_origin.y).into());
    }
}

/// Implement the input method popup lifecycle for the nested compositor.
///
/// What:
///      `impl InputMethodHandler for Compositor`.
///  Tracks the candidate surface in the popup manager so the window's renderer draws it,
///  and answers the parent window's geometry where the popup is placed.
/// Why:
///       The candidate window must appear in a screenshot beside the caret the program reported,
///  never over the line being typed when there is room for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Compositor { newPopup(s) { popups.trackPopup(s); state.ime.popup = s; repositionImePopup(this); } dismissPopup(s) { ... } parentGeometry(parent) { return windowGeometry(parent); } }
/// ```
impl InputMethodHandler for Compositor {
    /// Track a new candidate surface,
    /// remember it for the `ime` answer,
    /// and place it beside the caret.
    fn new_popup(
        &mut self,
        surface: PopupSurface,
    ) {
        let tracked = self
            .popups
            .track_popup(smithay::desktop::PopupKind::InputMethod(surface.clone()));
        if let Err(error) = tracked {
            tracing::warn!(%error, "tracking the input method popup failed");
        }
        self.ime.popup = Some(surface);
        self.reposition_ime_popup();
    }

    /// Remove a dismissed candidate surface from the popup tree and forget it.
    fn dismiss_popup(
        &mut self,
        surface: PopupSurface,
    ) {
        let parent_surface = surface
            .get_parent()
            .map(|parent| return parent.surface.clone());
        if let Some(parent) = parent_surface {
            let _ = smithay::desktop::PopupManager::dismiss_popup(
                &parent,
                &smithay::desktop::PopupKind::InputMethod(surface.clone()),
            );
        }
        let is_current = self
            .ime
            .popup
            .as_ref()
            .is_some_and(|current| return *current == surface);
        if is_current {
            self.ime.popup = None;
        }
    }

    /// Place the candidate again after the client reported a new caret rectangle.
    fn popup_repositioned(
        &mut self,
        _surface: PopupSurface,
    ) {
        self.reposition_ime_popup();
    }

    /// Return the parent window's rectangle on the plane for the popup's placement.
    fn parent_geometry(
        &self,
        parent: &WlSurface,
    ) -> Rectangle<i32, Logical> {
        for window in self.space.elements() {
            if let Some(toplevel) = window.toplevel()
                && toplevel.wl_surface() == parent
            {
                return self.space.element_geometry(window).unwrap_or_default();
            }
        }
        return Rectangle::default();
    }
}
