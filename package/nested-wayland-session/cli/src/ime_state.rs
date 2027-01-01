//! What the compositor knows about the input method's composition and popup.
//!
//! The text-input-v3 requests from the hosted program and the input-method-v2 requests
//!  from fcitx are observed as they pass through the protocol handlers;
//!  the candidate window's surface is remembered when fcitx creates it.
//!  This lets a test read the unfinished text,
//!  the committed text,
//!  the caret rectangle
//!  and the candidate window's place as numbers without reading a screenshot.

/// Smithay geometry,
/// renderer state and input-method popup types.
use smithay::{
    backend::renderer::utils::RendererSurfaceStateUserData,
    utils::{
        Logical,
        Rectangle,
        Size,
    },
    wayland::input_method::PopupSurface,
};

/// Read the logical size of the candidate popup's current surface.
///
/// What:
///      `fn popup_logical_size(popup: &PopupSurface) -> Option<Size<i32, Logical>>`.
///  Borrows the popup surface's renderer state and returns its logical size,
///  or `None` before the client has committed a buffer.
/// Why:
///       Both placement and the `ime` answer need the same popup size figure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function popupLogicalSize(popup): Size | undefined {
///   return popup.rendererState?.surfaceSize();
/// }
/// ```
pub fn popup_logical_size(popup: &PopupSurface) -> Option<Size<i32, Logical>> {
    let surface = popup.wl_surface().clone();
    return smithay::wayland::compositor::with_states(&surface, |states| {
        let data = states
            .data_map
            .get::<RendererSurfaceStateUserData>()?;
        let guard = data
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        return guard.surface_size();
    });
}

/// The observed composition state of one session.
///
/// What:
///      `pub struct ImeState { ... }`.
///  `ready` is true once an input method created its `zwp_input_method_v2` object;
///  `preedit` is the unfinished text and `last_committed` the newest committed text.
///  `caret` is the client's last reported cursor rectangle in surface coordinates,
///  and `popup` is the candidate window's surface while fcitx keeps one.
/// Why:
///       The control `ime` command reports these fields;
///  tests assert composition and candidate placement without decoding pixels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ImeState = { ready: boolean; enabled: boolean; preedit: string; lastCommitted: string; committed: string; caret?: Rect; popup?: PopupSurface };
/// ```
#[derive(Default)]
pub struct ImeState {
    /// Whether fcitx created its input method object and can receive text input.
    pub ready: bool,
    /// Whether fcitx holds the seat's keyboard grab for input method key events.
    pub keyboard_grabbed: bool,
    /// Keys sent before the input method grabbed the keyboard,
    ///  as `(evdev code, pressed)` in arrival order.
    pub pending_keys: Vec<(u32, bool)>,
    /// Whether the focused client currently has text-input enabled.
    pub enabled: bool,
    /// The unfinished text the input method last set.
    pub preedit: String,
    /// The newest non-empty text the input method committed.
    pub last_committed: String,
    /// All non-empty text committed in this session,
    /// in order.
    pub committed: String,
    /// The caret rectangle the client reported,
    /// in surface-local logical pixels.
    pub caret: Option<Rectangle<i32, Logical>>,
    /// The candidate window surface fcitx created,
    /// while it exists.
    pub popup: Option<PopupSurface>,
}

/// Record a client's cursor rectangle and enable/disable transitions.
impl ImeState {
    /// A new text input enable starts a fresh composition.
    pub fn text_input_enabled(&mut self) {
        self.enabled = true;
        self.preedit.clear();
    }

    /// Disabling text input clears the unfinished composition.
    pub fn text_input_disabled(&mut self) {
        self.enabled = false;
        self.preedit.clear();
    }

    /// Remember the caret rectangle the focused client sent.
    pub fn set_caret(
        &mut self,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) {
        self.caret = Some(Rectangle::new((x, y).into(), (width, height).into()));
    }

    /// Record the input method's latest preedit text.
    pub fn set_preedit(
        &mut self,
        text: &str,
    ) {
        self.preedit = text.to_string();
    }

    /// Record a committed string from the input method.
    pub fn commit(
        &mut self,
        text: &str,
    ) {
        if !text.is_empty() {
            self.last_committed = text.to_string();
            self.committed.push_str(text);
        }
        self.preedit.clear();
    }
}
