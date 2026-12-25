//! The names the player gives the sound server.
//!
//! A mixer reads them:
//! Plasma labels a stream "<application name> · <media name>"
//! and leaves out a media name that says nothing (`playback`,
//! `audio`,
//! `stream`),
//! and it takes the icon from `application.icon_name`.
//! PipeWire's PulseAudio layer makes that one from `application.icon-name`
//! (`module-protocol-pulse/remap.c`).

/// What:
///      `use pipewire as pw;` imports the Rust binding of the PipeWire library under a short name.
///      It is the binding the PipeWire project keeps.
/// Why:
///       The property keys and the dictionary type come from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pw from "pipewire";
/// ```
use pipewire as pw;

/// What:
///      `PropertiesBox` is an owned key and value dictionary of PipeWire
///      (its sibling `Properties` is a borrowed one).
/// Why:
///       Both functions hand a new dictionary to their caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PropertiesBox = Record<string, string>;
/// ```
use pw::properties::PropertiesBox;

/// What:
///      `properties!` is a macro (the `!`) that builds such a dictionary from `key => value` pairs.
/// Why:
///       It reads as an object literal would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const properties = { key: "value" };
/// ```
use pw::properties::properties;

/// The name of the player,
/// its desktop entry and its icon.
use crate::identity::{
    APP_NAME,
    app_id,
    icon_name,
};

/// What:
///      `of_the_application` is what the connection says about the program.
///      `*pw::keys::APP_NAME` reads the key's text out of the binding's constant.
/// Why:
///       A mixer shows these for the player as a whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ofTheApplication = () => ({ "application.name": APP_NAME, "application.id": appId(), "application.icon-name": iconName() });
/// ```
pub(super) fn of_the_application() -> PropertiesBox {
    return properties! {
        *pw::keys::APP_NAME => APP_NAME,
        *pw::keys::APP_ID => app_id(),
        *pw::keys::APP_ICON_NAME => icon_name(),
    };
}

/// What:
///      `of_the_stream` is what a playback stream says about itself.
///      The node keeps the program's name:
///      without one,
///      PipeWire would name the node after the application,
///      and saved links and the end-to-end suite know it as `music-player`.
/// Why:
///       The PulseAudio layer describes a stream by the stream's own properties,
///       so the application's names stand here as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ofTheStream = () => ({ ...ofTheApplication(), "media.name": "Playback", "node.name": "music-player" });
/// ```
pub(super) fn of_the_stream() -> PropertiesBox {
    return properties! {
        *pw::keys::MEDIA_TYPE => "Audio",
        *pw::keys::MEDIA_CATEGORY => "Playback",
        *pw::keys::MEDIA_ROLE => "Music",
        *pw::keys::MEDIA_NAME => "Playback",
        *pw::keys::NODE_NAME => env!("CARGO_PKG_NAME"),
        *pw::keys::APP_NAME => APP_NAME,
        *pw::keys::APP_ID => app_id(),
        *pw::keys::APP_ICON_NAME => icon_name(),
    };
}
