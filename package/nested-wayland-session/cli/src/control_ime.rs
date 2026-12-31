//! The `ime` control command:
//!  reports the composition text,
//!  the committed text,
//!  the caret rectangle and the candidate window's place.

/// The response type the control socket sends.
use crate::protocol::Response;
/// The compositor state.
use crate::state::Compositor;
/// Percent encoding keeps client text on one response line.
use crate::wire_text::encode_text;

/// One logical rectangle formatted as `x,y,w,h`.
///
/// What:
///      `fn format_rectangle(rect: Rectangle<i32, Logical>) -> String`.
/// Why:
///       Caret and candidate are read as numbers by a test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const formatRect = (r: Rect) => `${r.x},${r.y},${r.w},${r.h}`;
/// ```
fn format_rectangle(rect: smithay::utils::Rectangle<i32, smithay::utils::Logical>) -> String {
    return format!(
        "{},{},{},{}",
        rect.loc.x, rect.loc.y, rect.size.w, rect.size.h
    );
}

/// Compute the candidate window's screen rectangle while it exists and has a buffer.
///
/// What:
///      `fn candidate_rectangle(state: &Compositor) -> Option<Rectangle<i32, Logical>>`.
///  Reads the popup's location relative to the parent window and its surface's logical size.
/// Why:
///       Tests assert the candidate is at the caret from numbers,
///      not from pixels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function candidateRect(state): Rect | undefined {
///   const popup = state.ime.popup;
///   if (!popup || !popup.alive()) return undefined;
///   const parent = popup.get_parent();
///   const size = surfaceLogicalSize(popup.wlSurface());
///   if (!parent || !size) return undefined;
///   const loc = popup.location();
///   return { x: parent.location.loc.x + loc.x, y: parent.location.loc.y + loc.y, w: size.w, h: size.h };
/// }
/// ```
fn candidate_rectangle(
    state: &Compositor
) -> Option<smithay::utils::Rectangle<i32, smithay::utils::Logical>> {
    let popup = state.ime.popup.as_ref()?;
    if !popup.alive() {
        return None;
    }
    let parent = popup.get_parent()?;
    let surface = popup.wl_surface().clone();
    let size = smithay::wayland::compositor::with_states(&surface, |states| {
        let data = states
            .data_map
            .get::<smithay::backend::renderer::utils::RendererSurfaceStateUserData>()?;
        let guard = data
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        return guard.surface_size();
    })?;
    let location = popup.location();
    return Some(smithay::utils::Rectangle::new(
        (
            parent.location.loc.x + location.x,
            parent.location.loc.y + location.y,
        )
            .into(),
        size,
    ));
}

/// Answer `ime` with the observed composition and candidate placement.
///
/// What:
///      `pub fn response(state: &Compositor) -> Response`.
///  Answers `err` when no input method option was given;
///  otherwise `ok` with `ready`,
///      `enabled`,
///      `preedit`,
///      `committed`,
///      `last-committed`,
///  `caret` and `candidate` fields in a fixed order.
///  Text is percent-encoded;
///      rectangles are logical `x,y,w,h`.
/// Why:
///       A test can wait for the unfinished text and candidate window and verify
///  where both sit without reading a picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function imeResponse(state): Response { ... }
/// ```
pub fn response(state: &Compositor) -> Response {
    if state.input_method.is_none() {
        return Response::Err(
            "no input method (start with --input-method; use pinyin or launcher-pinyin for Fcitx with Pinyin)"
                .to_string(),
        );
    }
    let ready = if state.ime.ready { "yes" } else { "no" };
    let enabled = if state.ime.enabled { "yes" } else { "no" };
    let preedit = encode_text(&state.ime.preedit);
    let committed = encode_text(&state.ime.committed);
    let last_committed = encode_text(&state.ime.last_committed);
    let caret = match state.ime.caret {
        Some(rect) => format_rectangle(rect),
        None => "none".to_string(),
    };
    let candidate = match candidate_rectangle(state) {
        Some(rect) => format_rectangle(rect),
        None => "none".to_string(),
    };
    return Response::OkWith(format!(
        "ready={ready} enabled={enabled} preedit={preedit} committed={committed} \
         last-committed={last_committed} caret={caret} candidate={candidate}"
    ));
}
