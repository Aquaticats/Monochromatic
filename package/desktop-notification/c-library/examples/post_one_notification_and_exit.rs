//! What:
//!     A small program that posts one notification and ends.
//! Why:
//!     It is what a program in another language would start for each notification,
//!     which is the way the loaded library replaces.
//!     The speed test of the TypeScript package takes turns between the two.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! Poster.session(identity).post(notice);
//! ```

/// What:
///     `Poster` is the crate's line to the notification server.
/// Why:
///     It posts the one notification.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Poster } from 'monochromatic-desktop-notification';
/// ```
use monochromatic_desktop_notification::Poster;
/// What:
///     Who the app is,
///     one notification,
///     and the choices inside it.
/// Why:
///     The poster wants all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type AppIdentity, type Notice } from 'monochromatic-desktop-notification';
/// ```
use monochromatic_desktop_notification::notice::{
    AfterPress,
    AppIdentity,
    Lifetime,
    Notice,
    Sound,
    Urgency,
};

/// The whole program.
fn main() {
    // What:     `std::env::var_os` gives a variable of the environment or nothing.
    //           `.expect(..)` ends the program when there is none.
    // Why:      Without this variable the crate finds the person's session bus by itself,
    //           and a program for tests must never post there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env.DBUS_SESSION_BUS_ADDRESS === undefined) throw new Error('...');
    // ```
    std::env::var_os("DBUS_SESSION_BUS_ADDRESS")
        .expect("DBUS_SESSION_BUS_ADDRESS names the private bus of a test");
    // `String::new()` is an empty owned text and `None` the empty case of `Option`.
    let identity: AppIdentity = AppIdentity {
        windows_toast_body_scheme: None,
        bundle_identifier: String::new(),
        windows_app_user_model_id: String::new(),
        icon_file: None,
        desktop_entry: String::new(),
        // `.to_string()` makes an owned copy of a built-in text.
        app_name: "speed test".to_string(),
        app_icon: String::new(),
    };
    let notice: Notice = Notice {
        title: "title".to_string(),
        body: "body".to_string(),
        urgency: Urgency::Normal,
        channel: None,
        sound: Sound::Allowed,
        lifetime: Lifetime::GoesByItself,
        // `Vec::new()` is an empty list.
        buttons: Vec::new(),
        after_press: AfterPress::Goes,
    };
    // `&notice` lends the notice; `.expect(..)` ends the program with a failure when it was not shown.
    Poster::session(identity)
        .post(&notice, None)
        .expect("the notification is shown");
}
