//! The hints of one `Notify` call:
//! the named extras a notification server reads beside the title and the text,
//! Linux only.

/// Imports the map type that carries notification hints.
use std::collections::HashMap;

/// Imports the variant type a hint's value travels in.
use zbus::Variant;

/// Imports whether a text may be the name of a channel.
use crate::linux::channel_file::usable_name;

/// Imports what the app says of itself and of one notification.
use crate::what_every_system_shares::notice::{
    AfterPress,
    AppIdentity,
    Notice,
    Sound,
    Urgency,
};

/// What:
///     `hints` builds the map from a hint's name to its value.
///     `<'a>` names a lifetime:
///     the map borrows texts from `identity` and `notice` and lives no longer than either.
///     `&'static str` is a text built into the program,
///     here each hint's name.
///     `pub(super)` lets the rest of the Linux module call it and nothing outside.
/// Why:
///     The call sends the texts without copying them first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hints(identity: AppIdentity, notice: Notice, actions: boolean): Map<string, unknown>
/// ```
pub(super) fn hints<'a>(
    identity: &'a AppIdentity,
    notice: &'a Notice,
    actions: bool,
) -> HashMap<&'static str, Variant<'a>> {
    // What:
    //     `match` is a value here: one arm for each case of the urgency.
    //     `u8` is a whole number from 0 to 255 (its sibling `u32` is wider).
    // Why:
    //     These are the bytes the specification gives the levels, and it wants a byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const urgency = { low: 0, normal: 1, critical: 2 }[notice.urgency];
    // ```
    let urgency: u8 = match notice.urgency {
        Urgency::Low => 0,
        Urgency::Normal => 1,
        Urgency::Critical => 2,
    };
    // What:
    //     `HashMap::from([...])` makes a map from pairs; `mut` allows adding to it.
    //     `Variant::U8(x)` and `Variant::from(text)` wrap a value with its D-Bus type.
    //     `.as_str()` lends the text inside an owned `String`.
    // Why:
    //     These two hints go with every notification.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const made = new Map<string, unknown>([["urgency", urgency], ["desktop-entry", identity.desktopEntry]]);
    // ```
    let mut made: HashMap<&'static str, Variant<'a>> = HashMap::from([
        ("urgency", Variant::U8(urgency)),
        (
            "desktop-entry",
            Variant::from(identity.desktop_entry.as_str()),
        ),
    ]);
    // What:
    //     `.as_ref()` looks at what is inside the `Option<Channel>` without taking it:
    //     the result is `Some` with a borrowed `&Channel`, or `None`.
    //     `if let Some(channel)` runs the block only when there is one.
    // Why:
    //     A notification without a channel carries no such hint;
    //     Plasma reads this one as the name of the `<name>.notifyrc` file whose switches apply.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (notice.channel !== undefined) made.set("x-kde-appname", notice.channel.name);
    // ```
    // `&&` after `if let` adds a condition: a name that is refused is not sent either.
    if let Some(channel) = notice.channel.as_ref()
        && usable_name(&channel.name)
    {
        made.insert("x-kde-appname", Variant::from(channel.name.as_str()));
    }
    if notice.sound == Sound::Silent {
        made.insert("suppress-sound", Variant::Bool(true));
    }
    if notice.after_press == AfterPress::Stays && actions {
        // A resident notification stays after its button was pressed.
        made.insert("resident", Variant::Bool(true));
    }
    return made;
}
