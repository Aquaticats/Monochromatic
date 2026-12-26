//! The `platform_data` dictionary of the `org.freedesktop.Application` methods.
//!
//! The freedesktop desktop-entry specification names two keys of this string-to-variant dictionary:
//!
//! - `desktop-startup-id`:
//!   the value the caller would have put in `DESKTOP_STARTUP_ID`;
//! - `activation-token`:
//!   the value the caller would have put in `XDG_ACTIVATION_TOKEN`,
//!   as the XDG Activation protocol for Wayland describes.
//!
//! A start puts its own environment's token into the dictionary it sends,
//! and a holder reads the token out of one it receives,
//! preferring `activation-token` and falling back to `desktop-startup-id`.
//! The start also sends `start-playing` when it asks the folder to play at once.

/// Imports the key-value map type.
/// What:
///     `HashMap` is an unordered map from keys to values,
///     the sibling of the sorted `BTreeMap`.
/// Why:
///     A D-Bus `a{sv}` dictionary is a map by string key,
///     whose order carries no meaning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HashMap<K, V> = Map<K, V>;
/// ```
use std::collections::HashMap;

/// Imports the owned variant type of a received dictionary's values.
/// What:
///     `OwnedVariant` is one D-Bus value of any type that owns its data,
///     the sibling of the borrowed `Variant<'a>`.
/// Why:
///     A received `a{sv}` dictionary is deserialized as owned values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnedVariant = string | number | boolean | unknown[];
/// ```
use zbus::OwnedVariant;
/// Imports the dynamic value type and names it `Variant`.
/// What:
///     `zbus::Variant` is a D-Bus value of any type,
///     the enum of `Str`,
/// `Bool`,
/// `U32` and the rest.
/// Why:
///     A sent dictionary's values are variants built from strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Variant = string | boolean | number;
/// ```
use zbus::Variant;

/// What:
///     `ACTIVATION_TOKEN` is the platform-data key for the XDG Activation token.
/// Why:
///     The desktop-entry specification names it,
///     and a caller in GNOME or KDE fills it from `XDG_ACTIVATION_TOKEN`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACTIVATION_TOKEN = 'activation-token';
/// ```
pub(crate) const ACTIVATION_TOKEN: &str = "activation-token";

/// What:
///     `DESKTOP_STARTUP_ID` is the platform-data key for the startup-notification id.
/// Why:
///     Older callers and the specification fill it from `DESKTOP_STARTUP_ID`,
///     and a token there is kept when no activation token came.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DESKTOP_STARTUP_ID = 'desktop-startup-id';
/// ```
pub(crate) const DESKTOP_STARTUP_ID: &str = "desktop-startup-id";

/// What:
///     `XDG_TOKEN_VARIABLE` is the environment variable a Wayland compositor puts the token in.
/// Why:
///     The start passes its own token from this variable into the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const XDG_TOKEN_VARIABLE = 'XDG_ACTIVATION_TOKEN';
/// ```
const XDG_TOKEN_VARIABLE: &str = "XDG_ACTIVATION_TOKEN";

/// What:
///     `STARTUP_ID_VARIABLE` is the environment variable of the older startup-notification scheme.
/// Why:
///     The start passes it too,
///     in the key the specification gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STARTUP_ID_VARIABLE = 'DESKTOP_STARTUP_ID';
/// ```
const STARTUP_ID_VARIABLE: &str = "DESKTOP_STARTUP_ID";

/// What:
///     `START_PLAYING` is the platform-data key for a start's `--start-playing` flag.
/// Why:
///     The desktop-entry specification lets platform data carry keys of the caller's own,
///     and this one carries the flag to the running player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const START_PLAYING = 'start-playing';
/// ```
pub(crate) const START_PLAYING: &str = "start-playing";

/// What:
///     `string_value` reads one platform-data entry as text.
///     `'a` is a lifetime:
///     the returned text borrows from `platform`.
/// Why:
///     The dictionary is untrusted input;
///     a value of another type counts as absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stringValue = (platform: Map<string, unknown>, key: string): string | undefined =>
///   typeof platform.get(key) === 'string' ? platform.get(key) : undefined;
/// ```
fn string_value<'a>(
    platform: &'a HashMap<String, OwnedVariant>,
    key: &str,
) -> Option<&'a Variant<'static>> {
    // What:     `platform.get(key)?` borrows the entry, or leaves with `None`;
    //           the type annotation makes the owned value a borrowed `Variant`.
    // Why:      The match below reads its variant case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = platform.get(key);
    // if (value === undefined) return undefined;
    // ```
    let value: &'a Variant<'static> = platform.get(key)?;
    return Some(value);
}

/// What:
///     `token_of` reads the activation token out of a received `platform_data` dictionary.
/// Why:
///     The program gets the caller's token and can bring its window to the front later;
///     nothing here uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tokenOf(platform: Map<string, unknown>): string | undefined {
///   const token = stringValue(platform, ACTIVATION_TOKEN) ?? stringValue(platform, DESKTOP_STARTUP_ID);
///   return token;
/// }
/// ```
pub(crate) fn token_of(platform: &HashMap<String, OwnedVariant>) -> Option<String> {
    // What:     `ACTIVATION_TOKEN` then `DESKTOP_STARTUP_ID` are tried in that order.
    // Why:      A caller may send either or both;
    //           the Wayland token is the one to keep when both came.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const key of [ACTIVATION_TOKEN, DESKTOP_STARTUP_ID]) {
    //   const value = stringValue(platform, key);
    //   if (value !== undefined && value.kind === 'string') return value.text;
    // }
    // return undefined;
    // ```
    for key in [ACTIVATION_TOKEN, DESKTOP_STARTUP_ID] {
        // What:     `if let` takes the text of a variant that holds one;
        //           every other type or a missing key falls through.
        // Why:      A `desktop-startup-id` or `activation-token` of another type is no token.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = stringValue(platform, key);
        // if (value?.kind === 'string') return value.text;
        // ```
        if let Some(Variant::Str(text)) = string_value(platform, key) {
            return Some(text.to_string());
        }
    }
    // What:     `None` says the dictionary held no token of either key.
    // Why:      A start need not forward a token;
    //           a caller without one sends an empty dictionary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///     `start_playing_of` reads the `start-playing` flag out of a received `platform_data` dictionary.
/// Why:
///     The running player plays the opened folder at once when the later start asked for it;
///     an absent key or another type means no request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startPlayingOf(platform: Map<string, unknown>): boolean {
///   return platform.get(START_PLAYING) === true;
/// }
/// ```
pub(crate) fn start_playing_of(platform: &HashMap<String, OwnedVariant>) -> bool {
    // What:     `platform.get(START_PLAYING)` borrows the entry if the key is present;
    //           `Some(variant)` or `None` is matched in one step because a missing key means false.
    //           `&**variant` reaches the `Variant` inside the owned wrapper.
    // Why:      Most calls carry no flag and need no entry in the dictionary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = platform.get(START_PLAYING);
    // ```
    // What:     `match` takes the true out of a boolean variant and treats every other value as false.
    // Why:      A caller cannot make the player start playing with a value of another type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value?.kind === 'boolean' && value.value === true;
    // ```
    return match platform.get(START_PLAYING) {
        Some(variant) => match &**variant {
            Variant::Bool(flag) => *flag,
            _ => false,
        },
        None => false,
    };
}

/// What:
///     `from_environment` builds the `platform_data` dictionary a start sends,
///     with the token this process was given under each key it has
///     and `start-playing` when `start_playing` is true.
/// Why:
///     The file manager puts the token in the environment of the process it starts;
///     the running holder then reads it from the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fromEnvironment(startPlaying: boolean): Map<string, Variant> {
///   const data = new Map<string, Variant>();
///   const token = process.env.XDG_ACTIVATION_TOKEN;
///   if (token) data.set(ACTIVATION_TOKEN, token);
///   const startup = process.env.DESKTOP_STARTUP_ID;
///   if (startup) data.set(DESKTOP_STARTUP_ID, startup);
///   if (startPlaying) data.set(START_PLAYING, true);
///   return data;
/// }
/// ```
pub(crate) fn from_environment(start_playing: bool) -> HashMap<&'static str, Variant<'static>> {
    // What:     `HashMap<&'static str, Variant<'static>>` holds at most three entries;
    //           the keys are the specification's names and the values own their text or flag.
    // Why:      The dictionary outlives the environment reads and is serialized into the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const data = new Map<string, Variant>();
    // ```
    let mut data: HashMap<&'static str, Variant<'static>> = HashMap::new();
    // What:     `std::env::var` gives the token when the variable is set and is text;
    //           `if let Ok` skips a missing or non-UTF-8 value.
    // Why:      A process started by hand has no token and the dictionary stays empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const token = process.env.XDG_ACTIVATION_TOKEN;
    // if (token) data.set(ACTIVATION_TOKEN, token);
    // ```
    if let Ok(token) = std::env::var(XDG_TOKEN_VARIABLE)
        && !token.is_empty()
    {
        data.insert(ACTIVATION_TOKEN, Variant::from(token));
    }
    // The same for the older startup-notification id.
    if let Ok(startup) = std::env::var(STARTUP_ID_VARIABLE)
        && !startup.is_empty()
    {
        data.insert(DESKTOP_STARTUP_ID, Variant::from(startup));
    }
    // What:     `if start_playing` adds the flag only when it is true.
    // Why:      An absent key means false to the holder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (startPlaying) data.set(START_PLAYING, true);
    // ```
    if start_playing {
        data.insert(START_PLAYING, Variant::from(true));
    }
    // What:     `data` is the built dictionary.
    // Why:      The caller puts it in the `Open` call's body.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return data;
    // ```
    return data;
}
