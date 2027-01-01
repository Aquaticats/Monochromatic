//! Wayland input method protocols:
//!  text-input-v3 for the hosted program,
//!  input-method-v2 for fcitx,
//!  and the virtual keyboard fcitx uses to forward unconsumed keys.
//!
//! The globals are registered only for a session started with `--input-method`,
//!  so a session without the option exposes exactly what it exposed before.
//!  Requests on the text-input and input-method objects are observed on their way to
//!  Smithay's implementation,
//!  which records the caret,
//!  preedit and commit text for `ime`.

/// Smithay input-method and virtual-keyboard protocol states.
use smithay::{
    delegate_virtual_keyboard_manager,
    reexports::wayland_server::{
        Client,
        DataInit,
        Dispatch,
        DisplayHandle,
        backend::ClientId,
        protocol::wl_surface::WlSurface,
    },
    utils::{
        Logical,
        Rectangle,
    },
    wayland::{
        input_method::{
            InputMethodHandler,
            InputMethodManagerState,
            InputMethodUserData,
            PopupSurface,
        },
        text_input::{
            TextInputManagerState,
            TextInputUserData,
        },
        virtual_keyboard::VirtualKeyboardManagerState,
    },
};

/// The protocol request and user-data types the delegates name.
use smithay::reexports::{
    wayland_protocols::wp::text_input::zv3::server::{
        zwp_text_input_manager_v3::ZwpTextInputManagerV3,
        zwp_text_input_v3::{
            self,
            ZwpTextInputV3,
        },
    },
    wayland_protocols_misc::zwp_input_method_v2::server::{
        zwp_input_method_keyboard_grab_v2::ZwpInputMethodKeyboardGrabV2,
        zwp_input_method_manager_v2::{
            self,
            ZwpInputMethodManagerV2,
        },
        zwp_input_method_v2::{
            self,
            ZwpInputMethodV2,
        },
        zwp_input_popup_surface_v2::ZwpInputPopupSurfaceV2,
    },
};

/// The compositor state and its popup manager.
use crate::state::Compositor;

/// The three globals an input method session advertises.
///
/// What:
///      `pub struct InputMethodGlobals { _text_input, _input_method, _virtual_keyboard }`.
///  Kept alive for the session's lifetime.
/// Why:
///       Dropping these states would remove the globals;
///  the underscore names say they are held only for their lifetime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InputMethodGlobals = { textInput: TextInputManagerState; inputMethod: InputMethodManagerState; virtualKeyboard: VirtualKeyboardManagerState };
/// ```
pub struct InputMethodGlobals {
    /// Keeps `zwp_text_input_manager_v3` alive.
    _text_input: TextInputManagerState,
    /// Keeps `zwp_input_method_manager_v2` alive.
    _input_method: InputMethodManagerState,
    /// Keeps `zwp_virtual_keyboard_manager_v1` alive.
    _virtual_keyboard: VirtualKeyboardManagerState,
}

/// Allow every client of this private nested display to bind the protocol.
///
/// What:
///      `fn allow_every_client(_client: &Client) -> bool`.
///  Always true:
///  the display is a single-app private socket.
/// Why:
///       The input method manager and virtual keyboard filters take a client predicate;
///  fcitx's direct launch connects over the same nested socket as the hosted program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const allowEveryClient = (_client: Client) => true;
/// ```
fn allow_every_client(_client: &Client) -> bool {
    return true;
}

/// Register text-input-v3,
/// input-method-v2 and the virtual keyboard for an input method session.
///
/// What:
///      `pub fn new(display: &DisplayHandle) -> Self`.
/// Why:
///       A session with `--input-method` lets toolkits speak text-input-v3
///  and lets fcitx speak input-method-v2 beside them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newInputMethodGlobals(dh) { return { textInput: new TextInputManagerState(dh), inputMethod: new InputMethodManagerState(dh, allowEveryClient), virtualKeyboard: new VirtualKeyboardManagerState(dh, allowEveryClient) }; }
/// ```
pub fn new(display: &DisplayHandle) -> InputMethodGlobals {
    let text_input = TextInputManagerState::new::<Compositor>(display);
    let input_method = InputMethodManagerState::new::<Compositor, _>(display, allow_every_client);
    let virtual_keyboard =
        VirtualKeyboardManagerState::new::<Compositor, _>(display, allow_every_client);
    tracing::info!(
        "input method globals ready: text-input-v3, input-method-v2 and virtual-keyboard"
    );
    return InputMethodGlobals {
        _text_input: text_input,
        _input_method: input_method,
        _virtual_keyboard: virtual_keyboard,
    };
}

/// Register the input method globals once for a session started with `--input-method`.
///
/// What:
///      `impl Compositor { pub fn enable_input_method(&mut self) }`.
/// Why:
///       The globals must exist before fcitx or the hosted program connects,
///  and a session without the option registers none of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function enableInputMethod(compositor) { if (!compositor.globals) compositor.globals = newInputMethodGlobals(compositor.display); }
/// ```
impl Compositor {
    /// Register text-input-v3,
    /// input-method-v2 and virtual-keyboard if not yet done.
    pub fn enable_input_method(&mut self) {
        if self.input_method_globals.is_some() {
            return;
        }
        self.input_method_globals = Some(new(&self.display_handle));
    }
}

/// Observe text-input-v3 requests,
/// then let Smithay handle them.
///
/// What:
///      `impl Dispatch<ZwpTextInputV3, TextInputUserData, Compositor> for Compositor`.
///  Records the caret rectangle and enable state and forwards every request unchanged.
/// Why:
///       The `ime` command reads the caret the focused client reported;
///  Smithay still sends the requests to fcitx and the client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Compositor { onTextInput(request) { observe(request); super.onTextInput(request); } }
/// ```
impl Dispatch<ZwpTextInputV3, TextInputUserData, Compositor> for Compositor {
    /// Handle one client request and forward it to Smithay's text-input state.
    fn request(
        state: &mut Compositor,
        client: &Client,
        resource: &ZwpTextInputV3,
        request: zwp_text_input_v3::Request,
        data: &TextInputUserData,
        dhandle: &DisplayHandle,
        data_init: &mut DataInit<'_, Compositor>,
    ) {
        match &request {
            zwp_text_input_v3::Request::Enable => state.ime.text_input_enabled(),
            zwp_text_input_v3::Request::Disable => state.ime.text_input_disabled(),
            zwp_text_input_v3::Request::SetCursorRectangle {
                x,
                y,
                width,
                height,
            } => state.ime.set_caret(*x, *y, *width, *height),
            _ => {}
        }
        <TextInputManagerState as Dispatch<ZwpTextInputV3, TextInputUserData, Compositor>>::request(
            state, client, resource, request, data, dhandle, data_init,
        );
    }

    /// Forward destruction so Smithay deactivates the input method for a lost client.
    fn destroyed(
        state: &mut Compositor,
        client: ClientId,
        resource: &ZwpTextInputV3,
        data: &TextInputUserData,
    ) {
        <TextInputManagerState as Dispatch<ZwpTextInputV3, TextInputUserData, Compositor>>::destroyed(
            state, client, resource, data,
        );
    }
}

/// Observe an input method's created object,
/// then let Smithay handle its requests.
///
/// What:
///      `impl Dispatch<ZwpInputMethodManagerV2, (), Compositor> for Compositor`.
///  Marks the session's input method ready when fcitx creates `zwp_input_method_v2`.
/// Why:
///       The hosted program is started only after fcitx has its input method object,
///  so its first text-input enable is not discarded for lack of an input method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Compositor { onInputMethodManager(request) { if (request.kind === "getInputMethod") state.ime.ready = true; super.onInputMethodManager(request); } }
/// ```
impl Dispatch<ZwpInputMethodManagerV2, (), Compositor> for Compositor {
    /// Mark readiness and forward the request to Smithay's manager state.
    fn request(
        state: &mut Compositor,
        client: &Client,
        resource: &ZwpInputMethodManagerV2,
        request: zwp_input_method_manager_v2::Request,
        data: &(),
        dhandle: &DisplayHandle,
        data_init: &mut DataInit<'_, Compositor>,
    ) {
        if matches!(
            &request,
            zwp_input_method_manager_v2::Request::GetInputMethod { .. }
        ) {
            state.ime.ready = true;
            tracing::info!(
                "input method client created zwp_input_method_v2; hosted program may start"
            );
        }
        <InputMethodManagerState as Dispatch<ZwpInputMethodManagerV2, (), Compositor>>::request(
            state, client, resource, request, data, dhandle, data_init,
        );
    }
}

/// Observe preedit and commit text from fcitx,
/// then let Smithay send them to the client.
///
/// What:
///      `impl Dispatch<ZwpInputMethodV2, InputMethodUserData<Compositor>, Compositor> for Compositor`.
///  Records set-preedit and commit-string requests before forwarding.
/// Why:
///       The `ime` command reports the unfinished text and the last committed text as numbers,
///  read from what the input method actually sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Compositor { onInputMethod(request) { if (request.kind === "setPreedit") state.ime.preedit = request.text; else if (request.kind === "commitString") state.ime.commit(request.text); super.onInputMethod(request); } }
/// ```
impl Dispatch<ZwpInputMethodV2, InputMethodUserData<Compositor>, Compositor> for Compositor {
    /// Record the text and forward the request to Smithay's input method state.
    fn request(
        state: &mut Compositor,
        client: &Client,
        resource: &ZwpInputMethodV2,
        request: zwp_input_method_v2::Request,
        data: &InputMethodUserData<Compositor>,
        dhandle: &DisplayHandle,
        data_init: &mut DataInit<'_, Compositor>,
    ) {
        match &request {
            zwp_input_method_v2::Request::SetPreeditString {
                text,
                ..
            } => {
                tracing::debug!(text, "input method set preedit text");
                state.ime.set_preedit(text);
            }
            zwp_input_method_v2::Request::CommitString {
                text,
            } => {
                tracing::debug!(text, "input method committed text");
                state.ime.commit(text);
            }
            zwp_input_method_v2::Request::GrabKeyboard {
                ..
            } => {
                tracing::debug!("input method requested the keyboard grab");
            }
            _ => {}
        }
        let grab_requested = matches!(&request, zwp_input_method_v2::Request::GrabKeyboard { .. });
        <InputMethodManagerState as Dispatch<
            ZwpInputMethodV2,
            InputMethodUserData<Compositor>,
            Compositor,
        >>::request(state, client, resource, request, data, dhandle, data_init);
        if grab_requested {
            state.ime.keyboard_grabbed = true;
            crate::input::flush_pending_ime_keys(state);
        }
    }

    /// Forward destruction so Smithay drops the input method instance and leaves text input.
    fn destroyed(
        state: &mut Compositor,
        client: ClientId,
        resource: &ZwpInputMethodV2,
        data: &InputMethodUserData<Compositor>,
    ) {
        state.ime.ready = false;
        state.ime.keyboard_grabbed = false;
        <InputMethodManagerState as Dispatch<
            ZwpInputMethodV2,
            InputMethodUserData<Compositor>,
            Compositor,
        >>::destroyed(state, client, resource, data);
    }
}

// Wire the two remaining input-method objects to Smithay's manager state.
//
// What:
//      Two `delegate_dispatch!` invocations.
// Why:
//       Smithay implements keyboard-grab and popup-surface requests for its manager state;
//  forwarding keeps the protocol handling in the library.
//
// In TS you'd write (pseudocode):
// ```ts
// delegateDispatch(Compositor, ZwpInputMethodKeyboardGrabV2, InputMethodKeyboardUserData, InputMethodManagerState);
// delegateDispatch(Compositor, ZwpInputPopupSurfaceV2, InputMethodPopupSurfaceUserData, InputMethodManagerState);
// ```
smithay::reexports::wayland_server::delegate_dispatch!(Compositor: [
    ZwpInputMethodKeyboardGrabV2: smithay::wayland::input_method::InputMethodKeyboardUserData<Self>
] => InputMethodManagerState);
smithay::reexports::wayland_server::delegate_dispatch!(Compositor: [
    ZwpInputPopupSurfaceV2: smithay::wayland::input_method::InputMethodPopupSurfaceUserData
] => InputMethodManagerState);

// Observe input-method-manager object creation and forward its global binding.
//
// What:
//      `GlobalDispatch` for `zwp_input_method_manager_v2`.
// Why:
//       Binding the global is handled by Smithay's manager state.
//
// In TS you'd write (pseudocode):
// ```ts
// delegateGlobalDispatch(Compositor, ZwpInputMethodManagerV2, InputMethodManagerGlobalData, InputMethodManagerState);
// ```
smithay::reexports::wayland_server::delegate_global_dispatch!(Compositor: [
    ZwpInputMethodManagerV2: smithay::wayland::input_method::InputMethodManagerGlobalData
] => InputMethodManagerState);

// Wire text-input manager binding and requests to Smithay's text-input state.
//
// What:
//      Two delegate invocations for `zwp_text_input_manager_v3`.
// Why:
//       The manager creates the text input objects and needs no extra behaviour here.
//
// In TS you'd write (pseudocode):
// ```ts
// delegateGlobalDispatch(Compositor, ZwpTextInputManagerV3, (), TextInputManagerState);
// delegateDispatch(Compositor, ZwpTextInputManagerV3, (), TextInputManagerState);
// ```
smithay::reexports::wayland_server::delegate_global_dispatch!(Compositor: [
    ZwpTextInputManagerV3: ()
] => TextInputManagerState);
smithay::reexports::wayland_server::delegate_dispatch!(Compositor: [
    ZwpTextInputManagerV3: ()
] => TextInputManagerState);

// Wire the virtual keyboard manager and its objects to Smithay's implementation.
//
// What:
//      `delegate_virtual_keyboard_manager!(Compositor)`.
// Why:
//       Fcitx forwards unconsumed keys through `zwp_virtual_keyboard_v1`;
//  Smithay delivers those key events to the focused keyboard.
//
// In TS you'd write (pseudocode):
// ```ts
// delegateVirtualKeyboardManager(Compositor);
// ```
delegate_virtual_keyboard_manager!(Compositor);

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
