//! Hands a new window the permission to take the keyboard focus that the desktop gave for the request it answers.
//!
//! On Linux the permission is an activation token,
//! and winit,
//! the windowing library under Slint,
//! sends it to the desktop when it makes a window.
//! Slint reads a token from the program's environment for the picker on its own,
//! which the client started with that token;
//! a long-running server removes the token it was started with and gives each window its own
//! through the winit backend's window-settings hook.

/// A value several owners read and change in one thread.
/// What:
///     `RefCell` holds a value that can be changed through a shared reference;
///     it checks while the program runs that no two borrows collide.
///     Its sibling `Cell` swaps whole values only.
/// Why:
///     Slint keeps the hook that reads the permission,
///     and this program changes it before each window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `const box = { value: undefined }`.
/// ```
use std::cell::RefCell;
/// A borrowed piece of the operating system's text.
/// What:
///     `OsStr` is text which need not be valid Unicode.
///     Its siblings are `str` and the owned `OsString`.
/// Why:
///     The permission arrives as such text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsStr;
/// Share a value within one thread.
/// What:
///     `Rc` is a counted reference:
///     each clone points at the same value.
///     Its sibling `Arc` can also be shared between threads.
/// Why:
///     The hook and this file hold the same box.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: every object is a shared reference.
/// ```
use std::rc::Rc;

/// Slint's winit backend,
/// built directly so its window-settings hook can run.
/// What:
///     `Backend` is Slint's windowing system built on winit.
///     The sibling `slint::BackendSelector` picks it without a hook.
/// Why:
///     The hook that puts each window's token into its settings belongs to this backend,
///     and `slint::winit_030` would need `unstable-winit-030`,
/// which also turns X11 on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Backend } from 'i-slint-backend-winit';
/// ```
use i_slint_backend_winit::Backend;
/// Put a token into a window's settings.
/// What:
///     `WindowAttributesExtStartupNotify` is winit's trait that gives window settings `with_activation_token`.
///     `i_slint_backend_winit::winit` is the copy of winit that Slint's backend uses.
/// Why:
///     The settings are where winit looks when it makes the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BrowserWindow } from 'electron';
/// ```
use i_slint_backend_winit::winit::platform::startup_notify::WindowAttributesExtStartupNotify;
/// Forget the token the program was started with.
/// What:
///     `reset_activation_token_env` removes winit's two token variables from this program's environment.
/// Why:
///     Slint would otherwise give the first window the token of whoever started the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `delete process.env.XDG_ACTIVATION_TOKEN`.
/// ```
use i_slint_backend_winit::winit::platform::startup_notify::reset_activation_token_env;
/// An activation token.
/// What:
///     `ActivationToken` is winit's type around the token's text.
/// Why:
///     The window settings take this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ActivationToken = string & { readonly brand: 'ActivationToken' };
/// ```
use i_slint_backend_winit::winit::window::ActivationToken;
/// The settings of a window that is about to be made.
/// What:
///     `WindowAttributes` holds title,
///     size,
///     token and the rest until winit creates the window.
/// Why:
///     The backend hands them to a hook that may add to them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BrowserWindowConstructorOptions } from 'electron';
/// ```
use i_slint_backend_winit::winit::window::WindowAttributes;

/// What:
///     The permission the next window gets,
///     in a box this file and Slint's hook both hold.
///     `Rc<RefCell<Option<ActivationToken>>>` is a shared box holding "a token or nothing".
/// Why:
///     Slint asks the hook for the settings while a window is being made,
///     with no way to pass a value along.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FocusPermissions = { next: { value: ActivationToken | undefined } };
/// ```
pub struct FocusPermissions {
    /// The token of the window being made,
    /// or nothing outside that.
    next: Rc<RefCell<Option<ActivationToken>>>,
}

/// What:
///     Removes the permission this process was given when it was started.
/// Why:
///     A server's windows take the permissions of their requests.
/// Gotcha:
///     It changes the environment,
///     so it runs before the program starts any thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function ignorePermissionGivenToThisProcess(): void;
/// ```
pub fn ignore_permission_given_to_this_process() {
    reset_activation_token_env();
}

/// What:
///     Sets up the windowing system for this program with a hook that gives each window the permission in the box.
///     `Result<FocusPermissions, slint::PlatformError>` is "the handle,
///     or why the windowing system could not be set up".
/// Why:
///     This must happen before the first window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function selectWindowSystem(): FocusPermissions;
/// ```
pub fn select_window_system() -> Result<FocusPermissions, slint::PlatformError> {
    // What:     `i_slint_core::font_collection::prefetch()` starts a background thread that reads the system's
    //           fonts into Slint's collection and returns a guard; `let _prefetch` keeps that guard alive until
    //           `set_platform` below takes the collection. `_` at the start of the name tells Rust the value is
    //           never read, not that it is dropped at once.
    // Why:      `slint::BackendSelector` starts this prefetch before it builds the winit backend;
    //           building `Backend::builder()` directly skips it, and then `set_platform` reads every font on the
    //           thread that opens the window. Holding the guard makes that discovery overlap the backend build
    //           as it did before, so the first link costs no more main-thread processor time than before.
    // Gotcha:   `let _ = ...` drops the guard at once and discards the prefetched collection, so the main
    //           thread discovers the fonts again; the binding must stay named until `set_platform` takes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefetch = iSlintCore.fontCollection.prefetch();
    // ```
    let _prefetch = i_slint_core::font_collection::prefetch();
    // What:     `Rc::new(RefCell::new(None))` makes the shared box, holding nothing; `None` is the "nothing"
    //           case of `Option`.
    // Why:      See the record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const next = { value: undefined };
    // ```
    let next: Rc<RefCell<Option<ActivationToken>>> = Rc::new(RefCell::new(None));
    // `Rc::clone(&next)` is a second reference to the same box, for the hook to keep.
    let next_for_hook = Rc::clone(&next);
    // What:     `Backend::builder()` begins the winit backend; `.with_window_attributes_hook(...)` registers
    //           a closure that runs for each window before it is made. `move |attributes| ...` is an arrow
    //           function that takes over `next_for_hook`; `.borrow_mut().take()` empties the box and answers what
    //           it held. `.build()?` makes the backend or returns the failure at once.
    // Why:      The hook runs for every window Slint makes, and one permission is for one window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = Backend.builder().withWindowAttributesHook((attributes) => withPermission(attributes, nextForHook.value)).build();
    // ```
    let backend = Backend::builder()
        .with_window_attributes_hook(move |attributes| {
            return with_permission(attributes, next_for_hook.borrow_mut().take());
        })
        .build()?;
    // What:     `Box::new(backend)` puts the backend on the heap behind an owning pointer;
    //           `slint::platform::set_platform(...)` installs it before the first window; `.map_err(...)` turns
    //           an `AlreadySet` failure into Slint's platform error.
    // Why:      The windows Slint makes then use this backend and its hook.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // slint.platform.setPlatform(backend);
    // ```
    slint::platform::set_platform(Box::new(backend))
        .map_err(slint::PlatformError::SetPlatformError)?;
    // What:     `Ok(...)` is the success case of `Result`.
    // Why:      The caller makes its windows through this handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { next };
    // ```
    return Ok(FocusPermissions {
        next,
    });
}

/// What:
///     Adds `token` to a window's settings,
///     or leaves them as they are.
/// Why:
///     The hook's work,
///     on its own so a test can see it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withPermission(attributes: WindowAttributes, token?: ActivationToken): WindowAttributes;
/// ```
fn with_permission(
    attributes: WindowAttributes,
    token: Option<ActivationToken>,
) -> WindowAttributes {
    // What:     `match` on the `Option`: `Some(given)` is "there is one", `None` is "nothing".
    // Why:      Without a token the settings pass unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return token === undefined ? attributes : { ...attributes, activationToken: token };
    // ```
    match token {
        Some(given) => return attributes.with_activation_token(given),
        None => return attributes,
    }
}

/// What:
///     The token a request's permission text holds,
///     or nothing for empty text and text that is not UTF-8.
/// Why:
///     A token is text of the Wayland protocol,
///     which is always UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tokenFrom(permission: string): ActivationToken | undefined;
/// ```
fn token_from(permission: &OsStr) -> Option<ActivationToken> {
    // What:     `.to_str()?` views the text as UTF-8 or leaves with "nothing"; `.is_empty()` asks whether it is
    //           empty; `.to_owned()` copies it into owned text the token keeps.
    // Why:      See above.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return permission === '' ? undefined : permission;
    // ```
    let text = permission.to_str()?;
    if text.is_empty() {
        return None;
    }
    // `Some(...)` is "there is a value"; `from_raw` wraps the text.
    return Some(ActivationToken::from_raw(text.to_owned()));
}

/// Making windows with a permission.
impl FocusPermissions {
    /// What:
    ///     Runs `make`,
    ///     which makes and shows one window,
    ///     with that window allowed to take the focus by `permission`.
    ///     `<Made>` is a type parameter,
    ///     as `<T>` in TS;
    ///     `impl FnOnce() -> Made` is any function or closure that takes nothing and is called once.
    ///     `(Made, bool)` is a pair:
    ///     what `make` answered,
    ///     and whether a window took the permission.
    /// Why:
    ///     The permission stands in the box only while this one window is made.
    ///     The second answer shows that the windowing system asked for it then;
    ///     the desktop may still refuse the focus.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// makeWindow<Made>(permission: string, make: () => Made): [Made, boolean]
    /// ```
    pub fn make_window<Made>(
        &self,
        permission: &OsStr,
        make: impl FnOnce() -> Made,
    ) -> (Made, bool) {
        // `token_from` reads the text; `.is_some()` is true when it holds a token.
        let token = token_from(permission);
        let given = token.is_some();
        // What:     `*self.next.borrow_mut() = token` borrows the box to change it; `*` writes into what the borrow
        //           points at. The borrow ends with the statement.
        // Why:      `make` below reads the box through the hook, which needs it not to be borrowed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.next.value = token;
        // ```
        *self.next.borrow_mut() = token;
        let made = make();
        // What:     `.take()` empties the box; `.is_none()` is true when the hook had emptied it already.
        // Why:      A window made later gets no permission it was not given.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const taken = given && this.next.value === undefined; this.next.value = undefined;
        // ```
        let taken = self.next.borrow_mut().take().is_none() && given;
        return (made, taken);
    }
}

/// The tests of this file stand beside it.
#[cfg(test)]
#[path = "focus_permission_through_winit_on_linux_tests.rs"]
mod focus_permission_through_winit_on_linux_tests;
