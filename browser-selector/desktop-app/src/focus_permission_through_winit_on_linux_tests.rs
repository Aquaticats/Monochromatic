//! Tests that a request's permission reaches the settings of a window,
//! and that no permission leaves them alone.
//! The nested compositor of the other tests has no activation protocol,
//! so these tests are the only place the hand-over is seen.

/// The functions under test,
/// from the file this one belongs to.
/// What:
///     `super::` starts a path at the module that declares this one.
/// Why:
///     The tests call them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tokenFrom } from './focus_permission_through_winit_on_linux.ts';
/// ```
use super::token_from;
/// The hook's work.
/// What:
///     `with_permission` adds a token to window settings.
/// Why:
///     The first test calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { withPermission } from './focus_permission_through_winit_on_linux.ts';
/// ```
use super::with_permission;
/// The settings of a window.
/// What:
///     `WindowAttributes` of winit,
///     the windowing library of Slint's winit backend.
/// Why:
///     The tests look into them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BrowserWindowConstructorOptions } from 'electron';
/// ```
use i_slint_backend_winit::winit::window::WindowAttributes;
/// Text of the operating system.
/// What:
///     `OsStr` is borrowed operating system text.
/// Why:
///     The permission is passed as such.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsStr;

/// What:
///     A permission text ends up in the settings,
///     and empty text does not.
///     `#[test]` marks a test.
/// Why:
///     Winit keeps the token in a field only its printed form shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a permission reaches the settings', () => { });
/// ```
#[test]
fn a_permission_reaches_the_window_settings() {
    // What:     `OsStr::new` views fixed text as operating system text. `default()` gives empty settings.
    //           `format!("{settings:?}")` prints a value in its debugging form; the `!` marks a macro, code that
    //           writes code. `assert!(condition)` fails the test when the condition is false.
    // Why:      The token must appear.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.ok(JSON.stringify(withPermission({}, tokenFrom('token-of-this-request'))).includes('token-of-this-request'));
    // ```
    let settings = with_permission(
        WindowAttributes::default(),
        token_from(OsStr::new("token-of-this-request")),
    );
    assert!(format!("{settings:?}").contains("token-of-this-request"));
}

/// Empty text is no permission,
/// so the settings stay as they were.
#[test]
fn empty_text_is_no_permission() {
    // `.is_none()` is true for the "nothing" case of an `Option`.
    assert!(token_from(OsStr::new("")).is_none());
    let settings = with_permission(WindowAttributes::default(), None);
    assert!(format!("{settings:?}").contains("activation_token: None"));
}
