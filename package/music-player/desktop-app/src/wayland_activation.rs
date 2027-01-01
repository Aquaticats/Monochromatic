//! Raising a standing winit window on Wayland through xdg_activation_v1.
//!
//! winit takes an activation token only while it creates a window,
//! and its `focus_window()` does nothing on Wayland.
//! This opens a second Wayland client connection on winit's own display,
//! names winit's surface by its raw handle,
//! binds `xdg_activation_v1` and sends `activate(token, surface)`.

/// Import winit's re-export of the raw window handle types.
/// What:
///     `HasDisplayHandle` and `HasWindowHandle` are traits that hand out the platform's display and window pointers;
///     `RawDisplayHandle` and `RawWindowHandle` are enums of every platform's pair.
///     They come from winit's re-export of `raw-window-handle` 0.6,
///     the sibling of the older handle versions that winit also re-exports.
/// Why:
///     The Wayland connection needs the display pointer and the surface pointer
///     that winit already owns for this window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle } from 'winit';
/// ```
use i_slint_backend_winit::winit::raw_window_handle::{
    HasDisplayHandle,
    HasWindowHandle,
    RawDisplayHandle,
    RawWindowHandle,
};
/// Import winit's window trait.
/// What:
///     `Window` is the trait every winit window implements on the window system.
///     The sibling `AppWindow` is Slint's window that wraps it.
/// Why:
///     The functions are handed winit's window as `&dyn Window` to read its display and surface handles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Window } from 'winit';
/// ```
use i_slint_backend_winit::winit::window::Window;
/// Import the Wayland backend that borrows winit's foreign display.
/// What:
///     `Backend` is the protocol transport of the `wayland-backend` crate;
///     its `from_foreign_display` constructor wraps a display owned by another library.
///     `ObjectId` names an object on that connection by its protocol interface and pointer.
///     The sibling backend is the pure-Rust client without foreign-display access.
/// Why:
///     winit owns the Wayland display for the life of the event loop,
///     so this second connection must not create or close it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Backend, ObjectId } from 'wayland-backend';
/// ```
use wayland_backend::client::{
    Backend,
    ObjectId,
};
/// Import the Wayland client protocol helpers.
/// What:
///     `Connection` is one client connection to a compositor;
///     `Dispatch` receives those events;
///     `Proxy` is implemented by every protocol object;
///     `QueueHandle` names the queue events go to;
///     `registry_queue_init` binds the registry and collects the compositor's globals.
///     The sibling `wayland_server` crate is the compositor side.
/// Why:
///     Binding `xdg_activation_v1` is one registry round trip,
///     and the protocol objects need a queue and dispatch handler to compile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Connection, EventQueue, Proxy } from 'wayland-client';
/// import { registryQueueInit } from 'wayland-client/globals';
/// ```
use wayland_client::{
    Connection,
    Dispatch,
    Proxy,
    QueueHandle,
    globals::{
        GlobalListContents,
        registry_queue_init,
    },
    protocol::{
        wl_registry::WlRegistry,
        wl_surface::WlSurface,
    },
};
/// Import the generated xdg_activation_token_v1 client object and its done event.
/// What:
///     `XdgActivationTokenV1` is the token request object;
///     its `done` event carries the token text back from the compositor;
///     `Event` is that event enum,
/// named `TokenEvent` here.
///     The sibling activation global is in `xdg_activation_v1` in the same crate.
/// Why:
///     the request is created,
/// named and committed on the activation global,
///     and its done event is the only answer the compositor sends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { XdgActivationTokenV1, Event as TokenEvent } from 'wayland-protocols/xdg-activation';
/// ```
use wayland_protocols::xdg::activation::v1::client::xdg_activation_token_v1::{
    Event as TokenEvent,
    XdgActivationTokenV1,
};
/// Import the generated client protocol for asking the compositor to activate a surface.
/// What:
///     `XdgActivationV1` is the `xdg_activation_v1` global;
///     its `activate(token, surface)` request tells the compositor that a valid token
///     asks for `surface` to come to the front.
///     The sibling staging protocols of `wayland-protocols` live beside it in the same crate.
/// Why:
///     This request is the one thing winit does not send for a standing window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { XdgActivationV1 } from 'wayland-protocols/xdg-activation';
/// ```
use wayland_protocols::xdg::activation::v1::client::xdg_activation_v1::XdgActivationV1;

/// The handler of events on the connection that only binds `xdg_activation_v1`.
///
/// What:
///     `struct QueueState;` is an empty type,
///     a unit struct with no fields.
/// Why:
///     `wayland-client` demands a `Dispatch` implementation for the registry and activation objects,
///     and this connection needs no state in its event loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class QueueState {}
/// ```
struct QueueState {
    /// The token of a pending request,
    /// once the compositor's done event arrived.
    token: Option<String>,
}

/// Handle registry events by ignoring them.
/// What:
///     `impl Dispatch<WlRegistry, GlobalListContents> for QueueState` implements the
///     `Dispatch` trait (a set of methods,
/// like a TS interface) for the registry object;
///     `event` is the one method and does nothing.
/// Why:
///     `registry_queue_init` only needs the globals list,
/// which lives in the user data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The generic wayland-client callback API is a Rust trait; the empty handler ignores events.
/// ```
impl Dispatch<WlRegistry, GlobalListContents> for QueueState {
    /// Ignore one registry event.
    /// What:
    ///     `fn event(...)` is the trait's callback;
    /// every parameter is ignored,
    ///     so it returns nothing.
    /// Why:
    ///     The bound global comes from `registry_queue_init`'s `GlobalList`,
    /// not from events.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// onRegistryEvent(): void {}
    /// ```
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: <WlRegistry as Proxy>::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

/// Handle activation events by ignoring them.
/// What:
///     `impl Dispatch<XdgActivationV1, ()> for QueueState` implements the trait for the activation global;
/// `()` is the empty Rust tuple,
/// the unit type.
/// Why:
///     `activate` has no answer event,
/// and the connection is flushed and dropped after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The activation object sends no events this call reads.
/// ```
impl Dispatch<XdgActivationV1, ()> for QueueState {
    /// Ignore one activation event.
    /// What:
    ///     `fn event(...)` is the trait's callback with every parameter ignored.
    /// Why:
    ///     The compositor answers by focusing the window,
    /// not by a protocol event.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// onActivationEvent(): void {}
    /// ```
    fn event(
        _: &mut Self,
        _: &XdgActivationV1,
        _: <XdgActivationV1 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

/// Keeps the activation token from the compositor's done event.
impl Dispatch<XdgActivationTokenV1, ()> for QueueState {
    /// Stores the token of the one done event.
    fn event(
        state: &mut Self,
        _: &XdgActivationTokenV1,
        event: TokenEvent,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let TokenEvent::Done {
            token,
        } = event
        {
            state.token = Some(token);
        }
    }
}

/// Ask the compositor to raise `window` with `token`.
///
/// What:
///     `pub(crate) fn activate_standing_window(window: &Window, token: &str) -> Result<(), Box<dyn std::error::Error>>`
///     opens a Wayland connection on winit's display,
///     binds `xdg_activation_v1`,
///     sends `activate(token, winit's surface)` and flushes.
///     `&Window` lends winit's window;
///     `&str` lends the activation token text;
///     `Result<(), Box<dyn std::error::Error>>` is either success with no value or whichever error a step failed with;
///     `Box<dyn ...>` holds an error of any type behind one pointer,
///     and `?` puts it there by itself.
/// Why:
///     winit offers no call to activate an existing window,
///     and a new connection leaves winit's connection and event loop untouched.
///     A failure means the caller should ask for attention instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function activateStandingWindow(window: Window, token: string): void
/// ```
pub(crate) fn activate_standing_window(
    window: &dyn Window,
    token: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    // What:     `let (RawDisplayHandle::Wayland(display), RawWindowHandle::Wayland(handle)) = ...`
    //           pattern-matches two raw handle enums into their Wayland variants.
    // Why:      `Backend::from_foreign_display` and `ObjectId::from_ptr` take the Wayland pointers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rawDisplay = window.displayHandle();
    // const rawWindow = window.windowHandle();
    // if (rawDisplay.type !== 'wayland' || rawWindow.type !== 'wayland') throw new Error('not Wayland');
    // ```
    let (RawDisplayHandle::Wayland(display), RawWindowHandle::Wayland(handle)) = (
        // What:     `window.display_handle()` hands the display handle; `.as_raw()` views it as the raw enum.
        // Why:      The Wayland display pointer is the first field of the pair.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // window.displayHandle().asRaw();
        // ```
        window.display_handle()?.as_raw(),
        // What:     `window.window_handle()` hands the window handle; `.as_raw()` views it as the raw enum.
        // Why:      The Wayland surface pointer is the second field of the pair.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // window.windowHandle().asRaw();
        // ```
        window.window_handle()?.as_raw(),
    ) else {
        // What:     `return Err("window is not on Wayland".into());` leaves with an error made of that text.
        // Why:      macOS and other non-Wayland windows have other raw handles and another raise path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('window is not on Wayland');
        // ```
        return Err("window is not on Wayland".into());
    };

    // What:     `unsafe { Backend::from_foreign_display(display.display.as_ptr().cast()) }` builds a
    //           Wayland backend from winit's display pointer; `.cast()` changes the pointer's pointee type.
    // Why:      winit owns the display; this backend borrows it and never closes it.
    // Gotcha:   The call is unsafe because the pointer must stay valid and owned elsewhere.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = Backend.fromForeignDisplay(display.display);
    // ```
    let backend = unsafe { Backend::from_foreign_display(display.display.as_ptr().cast()) };
    // What:     `Connection::from_backend(backend)` wraps the backend in a client connection.
    // Why:      Protocol objects and the registry queue take a `Connection`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const connection = Connection.fromBackend(backend);
    // ```
    let connection = Connection::from_backend(backend);
    // What:     `registry_queue_init::<QueueState>(&connection)` does the registry round trip
    //           and answers the globals list and an event queue; `?` leaves with its error.
    // Why:      Binding a global needs the globals list that only this initialisation reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { globals, queue } = registryQueueInit(connection);
    // ```
    let (globals, queue) = registry_queue_init::<QueueState>(&connection)?;
    // What:     `queue.handle()` borrows the queue's handle.
    // Why:      `globals.bind` needs the queue handle that receives the new object's events.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = queue.handle();
    // ```
    let queue_handle = queue.handle();
    // What:     `globals.bind::<XdgActivationV1, _, _>(&queue_handle, 1..=1, ())` binds version 1
    //           of the activation global; `?` leaves with the error "no such global".
    // Why:      A compositor without `xdg_activation_v1` cannot raise the window this way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const activation = globals.bind(XdgActivationV1, 1, 1);
    // ```
    let activation = globals.bind::<XdgActivationV1, _, _>(&queue_handle, 1..=1, ())?;

    // What:     `unsafe { ObjectId::from_ptr(WlSurface::interface(), handle.surface.as_ptr().cast()) }`
    //           names the existing one-wayland-object identity of winit's surface from its pointer.
    // Why:      winit's surface lives on the same display, so this connection can address it without creating one.
    // Gotcha:   The call is unsafe because the pointer must be a live object of that interface.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const id = ObjectId.fromPtr(WlSurface.interface, handle.surface);
    // ```
    let id = unsafe { ObjectId::from_ptr(WlSurface::interface(), handle.surface.as_ptr().cast()) }?;
    // What:     `WlSurface::from_id(&connection, id)` wraps that id into a `wl_surface` proxy.
    // Why:      `activate` takes a proxy surface.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const surface = WlSurface.fromId(connection, id);
    // ```
    let surface = WlSurface::from_id(&connection, id)?;

    // What:     `activation.activate(token.to_string(), &surface)` sends the activation request.
    //           `.to_string()` copies the borrowed token into the owned string the protocol takes;
    //           `&surface` lends the surface proxy.
    // Why:      This is the call that raises the standing window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // activation.activate(token, surface);
    // ```
    activation.activate(token.to_string(), &surface);
    // What:     `connection.flush()` writes queued requests to the compositor; `?` leaves with its error.
    // Why:      The request reaches the compositor only after a flush.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // connection.flush();
    // ```
    connection.flush()?;
    return Ok(());
}

/// Asks the compositor for an activation token naming `window` as the requesting surface.
/// What:
///     `activation_token` creates a token request,
///     sets the window's surface,
///     commits it,
///     and waits for the compositor's done event.
/// Why:
///     passing the token on to the file manager lets its window come to the front on Wayland.
///     A compositor without `xdg_activation_v1` or a window not on Wayland answers `None`.
pub(crate) fn activation_token(window: &dyn Window) -> Option<String> {
    let (RawDisplayHandle::Wayland(display), RawWindowHandle::Wayland(handle)) = (
        window.display_handle().ok()?.as_raw(),
        window.window_handle().ok()?.as_raw(),
    ) else {
        return None;
    };
    let backend = unsafe { Backend::from_foreign_display(display.display.as_ptr().cast()) };
    let connection = Connection::from_backend(backend);
    let (globals, mut queue) = registry_queue_init::<QueueState>(&connection).ok()?;
    let queue_handle = queue.handle();
    let activation = globals
        .bind::<XdgActivationV1, _, _>(&queue_handle, 1..=1, ())
        .ok()?;
    let id = unsafe { ObjectId::from_ptr(WlSurface::interface(), handle.surface.as_ptr().cast()) }
        .ok()?;
    let surface = WlSurface::from_id(&connection, id).ok()?;
    let request = activation.get_activation_token(&queue_handle, ());
    request.set_surface(&surface);
    request.commit();
    let mut state = QueueState {
        token: None,
    };
    queue.roundtrip(&mut state).ok()?;
    request.destroy();
    activation.destroy();
    let _ = connection.flush();
    return state.token.and_then(non_blank_token);
}

/// What:
///     `non_blank_token` keeps `token` when it holds visible text and answers `None` when blank.
/// Why:
///     a compositor without activation answers an empty token,
///     which the file manager would read as no token at all.
fn non_blank_token(token: String) -> Option<String> {
    if token.trim().is_empty() {
        return None;
    }
    return Some(token);
}
