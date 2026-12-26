//! What:
//!     Reads the one JSON text a caller hands over,
//!     and turns it into what the crate posts.
//! Why:
//!     One text means one argument on the C side.
//!     A field that does not match is a failure with words,
//!     where a list of arguments that does not match can end the process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const request = JSON.stringify({ appName, appIcon, title, body, urgency, channel, stays, sound });
//! // where `channel` is left out or is { name, title, description, icon, startsWithoutPopUp }
//! ```

/// What:
///     `AppIdentity` says who the app is,
///     `Notice` is one notification,
///     and the others are the choices inside a notice.
/// Why:
///     A request becomes exactly these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type AppIdentity, type Notice } from 'monochromatic-desktop-notification';
/// ```
use monochromatic_desktop_notification::notice::{
    AfterPress,
    AppIdentity,
    Channel,
    Lifetime,
    Notice,
    Sound,
    Urgency,
};
/// What:
///     `serde` is the most used Rust library for turning data into types and back.
///     `Deserialize`,
///     written above a type as `#[derive(Deserialize)]`,
///     makes the code that reads that type while the program is built.
/// Why:
///     The fields of the request are written once,
///     and the reader cannot drift from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { object, string } from 'valibot';
/// ```
use serde::Deserialize;

/// What:
///     The urgency a request names.
///     An `enum` is TypeScript's union of names.
///     `#[derive(..)]` writes the reading code,
///     and `rename_all = "lowercase"` reads `Low` from `"low"`.
/// Why:
///     The crate's own `Urgency` cannot be read from text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AskedUrgency = 'low' | 'normal' | 'critical';
/// ```
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum AskedUrgency {
    /// Read from `"low"`.
    Low,
    /// Read from `"normal"`.
    Normal,
    /// Read from `"critical"`.
    Critical,
}

/// The sound a request names,
/// read the way the urgency is.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum AskedSound {
    /// Read from `"allowed"`.
    Allowed,
    /// Read from `"silent"`.
    Silent,
}

/// What:
///     The channel a request names,
///     as the caller's JSON holds it.
///     `bool` is TypeScript's `boolean`.
/// Why:
///     The crate's own `Channel` cannot be read from text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AskedChannel = { name: string; title: string; description: string; icon: string; startsWithoutPopUp: boolean };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AskedChannel {
    /// Which kind it is,
    /// never shown.
    name: String,
    /// The words System Settings lists it by.
    title: String,
    /// The sentence that says what it is for.
    description: String,
    /// The icon name beside the title,
    /// empty for none.
    icon: String,
    /// Whether its notifications start without a pop-up.
    starts_without_pop_up: bool,
}

/// What:
///     One request,
///     as the caller's JSON holds it.
///     `rename_all = "camelCase"` reads `app_name` from `"appName"`,
///     and `deny_unknown_fields` refuses a name this type does not have.
/// Why:
///     A misspelled field is then a failure in words and not a setting silently left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Request = { appName: string; appIcon: string; title: string; body: string;
///   urgency: AskedUrgency; channel?: AskedChannel; stays: boolean; sound: AskedSound; withdrawable?: boolean };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Request {
    /// What:
    ///     `String` is a text this value owns (its sibling `&str` only borrows one).
    /// Why:
    ///     The request outlives the JSON it was read from.
    app_name: String,
    /// An icon name or the path of a picture,
    /// empty for none.
    app_icon: String,
    /// The bold line.
    title: String,
    /// The text under it.
    body: String,
    /// How much it asks for attention.
    urgency: AskedUrgency,
    /// What:
    ///     `Option<AskedChannel>` is "a channel or nothing";
    ///     a request without the field gives nothing.
    /// Why:
    ///     A notification without a channel is allowed.
    channel: Option<AskedChannel>,
    /// Whether it stays until the person dismisses it.
    stays: bool,
    /// Whether it may make a sound.
    sound: AskedSound,
    /// What:
    ///     Whether the caller may take the notification away again.
    ///     `#[serde(default)]` reads a request without this field as `false`.
    /// Why:
    ///     A notification that can be withdrawn is kept until it is,
    ///     so only a caller that will withdraw it asks for that.
    ///     A program built before this field existed leaves it out,
    ///     and is answered as before.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// withdrawable?: boolean;
    /// ```
    #[serde(default)]
    pub(crate) withdrawable: bool,
}

/// What:
///     `text` with a replacement mark for every zero character.
///     Taking `String` and not `&str` means the caller hands its text over.
/// Why:
///     No text on the bus may hold a zero character,
///     and the output of a failed program may hold one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutZeroCharacters = (text: string): string => text.replaceAll('\0', '\uFFFD');
/// ```
fn without_zero_characters(text: String) -> String {
    // `.replace` makes a new text; `'\0'` is the one zero character and `"\u{fffd}"` the replacement mark.
    return text.replace('\0', "\u{fffd}");
}

/// What:
///     The crate's channel of the one a request names,
///     its texts without zero characters.
///     Taking `AskedChannel` and not `&AskedChannel` means the caller hands it over.
/// Why:
///     The texts move into the result instead of being copied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function channelOf(asked: AskedChannel): Channel
/// ```
fn channel_of(asked: AskedChannel) -> Channel {
    return Channel {
        name: without_zero_characters(asked.name),
        title: without_zero_characters(asked.title),
        description: without_zero_characters(asked.description),
        icon: without_zero_characters(asked.icon),
        starts_without_pop_up: asked.starts_without_pop_up,
    };
}

/// What:
///     `impl` gives the type `Request` its methods.
/// Why:
///     The translation is the one thing a request is for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Request { intoIdentityAndNotice(): [AppIdentity, Notice] {} }
/// ```
impl Request {
    /// What:
    ///     `self` without `&` takes the request itself,
    ///     so its texts move into the result instead of being copied.
    ///     `(AppIdentity, Notice)` is a pair.
    /// Why:
    ///     The crate posts a notice through a poster that was told who the app is.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// intoIdentityAndNotice(): [AppIdentity, Notice]
    /// ```
    pub(crate) fn into_identity_and_notice(self) -> (AppIdentity, Notice) {
        // What:     `String::new()` is an empty owned text, and `None` the empty case of `Option`.
        // Why:      Linux shows the app's name and icon. The other fields are for systems this
        //           library was not run on, and for a desktop file the caller does not have.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const identity = { appName, appIcon, desktopEntry: '', bundleIdentifier: '' };
        // ```
        let identity: AppIdentity = AppIdentity {
            windows_toast_body_scheme: None,
            bundle_identifier: String::new(),
            windows_app_user_model_id: String::new(),
            icon_file: None,
            desktop_entry: String::new(),
            app_name: without_zero_characters(self.app_name),
            app_icon: without_zero_characters(self.app_icon),
        };
        // `Notice { .. }` builds the value; each `match` turns a requested name into the crate's case.
        let notice: Notice = Notice {
            title: without_zero_characters(self.title),
            body: without_zero_characters(self.body),
            urgency: match self.urgency {
                AskedUrgency::Low => Urgency::Low,
                AskedUrgency::Normal => Urgency::Normal,
                AskedUrgency::Critical => Urgency::Critical,
            },
            // `.map` changes what is inside an `Option` and leaves `None` alone.
            channel: self.channel.map(channel_of),
            sound: match self.sound {
                AskedSound::Allowed => Sound::Allowed,
                AskedSound::Silent => Sound::Silent,
            },
            lifetime: if self.stays {
                Lifetime::UntilWithdrawn
            } else {
                Lifetime::GoesByItself
            },
            // `Vec::new()` is an empty list: this library offers no buttons.
            buttons: Vec::new(),
            after_press: AfterPress::Goes,
        };
        // The pair of both, handed to the caller.
        return (identity, notice);
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "request_tests.rs"]
mod tests;
