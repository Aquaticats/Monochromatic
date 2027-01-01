//! A channel's name,
//! where its file is and what the file holds,
//! Linux only.

/// An owned path.
/// What:
///     `Path` is a borrowed view of a path and `PathBuf` one the value owns.
/// Why:
///     The file's path is made from the data folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Imports what the program says about a channel.
use crate::what_every_system_shares::notice::Channel;

/// What:
///     `EVENT` is the name of the one event of a channel's file.
///     `&str` is a borrowed text,
///     here one built into the program.
/// Why:
///     Plasma keeps a notification of a name in the history only when the name's file
///     has an event beside its `Global` group (seen on Plasma 6.8.4).
///     Which event it is does not matter:
///     the desktop does not read per-event settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EVENT = 'notification';
/// ```
const EVENT: &str = "notification";

/// What:
///     Whether `name` may be the name of a channel:
///     ASCII letters,
///     digits,
///     `.`,
///     `-` and `_`,
///     beginning with a letter or a digit.
///     `bool` is TypeScript's `boolean`.
/// Why:
///     The name becomes a file name,
///     a group of a configuration file and a part of a signal.
///     Anything else could leave the folder or break one of them,
///     and a list of what is allowed cannot forget a character as a list of what is not can.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const usableName = (name: string): boolean => /^[a-z0-9][a-z0-9._-]*$/i.test(name);
/// ```
pub(super) fn usable_name(name: &str) -> bool {
    // What:     `.chars().next()` gives the first character or nothing, and `let Some(first) = .. else`
    //           leaves the function when there is none.
    // Why:      An empty name names no file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (name.length === 0) return false;
    // ```
    let Some(first) = name.chars().next() else {
        return false;
    };
    // What:     `.all(..)` is TypeScript's `.every(..)`; `is_allowed_in_a_name` is passed by its name.
    // Why:      As the comment above says; the first character rules out a hidden file and an option.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return /[a-z0-9]/i.test(first) && [...name].every(isAllowedInAName);
    // ```
    return first.is_ascii_alphanumeric() && name.chars().all(is_allowed_in_a_name);
}

/// What:
///     `char` is one whole character (TypeScript has no type of its own for it).
/// Why:
///     The one test `usable_name` asks of every character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAllowedInAName = (character: string) => /[a-z0-9._-]/i.test(character);
/// ```
fn is_allowed_in_a_name(character: char) -> bool {
    // `||` is "or".
    return character.is_ascii_alphanumeric()
        || character == '.'
        || character == '-'
        || character == '_';
}

/// What:
///     The path of the file of the channel `name` under the data folder `data`.
///     `&Path` borrows a path and the answer is one the caller owns.
/// Why:
///     Plasma and System Settings look in `knotifications6` for `<name>.notifyrc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const channelFile = (data: string, name: string) => join(data, 'knotifications6', `${name}.notifyrc`);
/// ```
pub(super) fn channel_file(
    data: &Path,
    name: &str,
) -> PathBuf {
    // `format!` fills the name into the text.
    return data
        .join("knotifications6")
        .join(format!("{name}.notifyrc"));
}

/// What:
///     What the file of `channel` holds.
///     `String` is a text the caller owns.
/// Why:
///     The `Global` group gives the channel its entry in System Settings,
///     and the event group makes Plasma keep its notifications in the history.
///     The file is written again whenever this text differs from what is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function contents(channel: Channel): string
/// ```
pub(super) fn contents(channel: &Channel) -> String {
    let title: String = as_a_value(&channel.title);
    let description: String = as_a_value(&channel.description);
    let icon: String = as_a_value(&channel.icon);
    // What:     `format!` is a template string; `\n` is a line break, and `\` at the end of a line
    //           goes on with the text on the next one without the spaces before it.
    // Why:      This is the form of the file a real Plasma took.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `[Global]\nName=${title}\n...`;
    // ```
    return format!(
        "[Global]\nName={title}\nComment={description}\nIconName={icon}\n\n\
         [Event/{EVENT}]\nName={title}\nComment={description}\nAction=Popup\n"
    );
}

/// What:
///     `text` written as the value of a key in a KDE configuration file,
///     so that KDE reads back exactly `text`.
///     The escapes are those KConfig's own writer makes
///     (`KConfigIniBackend::stringToPrintable` of KConfig 6.33.0,
///     `src/core/kconfigini.cpp`):
///     a backslash,
///     a line break,
///     a tab and a carriage return by their two characters,
///     a space at either end as `\s` because the reader trims the line,
///     and every other control character by its number.
///     `[`,
///     `]`,
///     `=`,
///     `#`,
///     `$` and characters that are not ASCII stand for themselves in a value.
/// Why:
///     A title written as it is could end its line and start a group of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function asAValue(text: string): string
/// ```
fn as_a_value(text: &str) -> String {
    // What:     `String::with_capacity(n)` is an empty text with room for `n` bytes set aside;
    //           `mut` allows adding to it.
    // Why:      The result is built one piece at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let made = '';
    // ```
    let mut made = String::with_capacity(text.len());
    // What:     `.char_indices()` gives each whole character with the byte it begins at.
    //           `(position, character)` takes the two apart.
    // Why:      One pass, and the two ends of the text have to be known.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [position, character] of [...text].entries()) {}
    // ```
    for (position, character) in text.char_indices() {
        // What:     `match` picks the first branch that fits. `' ' if ..` fits a space only when
        //           the condition holds, `'\u{0}'..='\u{1f}'` is a range of characters and `|` is "or".
        //           `push_str` adds a text and `push` one character. A space is one byte, so
        //           `position + 1` is the end when it is the last one.
        // Why:      This is the whole encoding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (character) { case '\\': made += '\\\\'; break; /* ... */ default: made += character; }
        // ```
        match character {
            ' ' if position == 0 || position + 1 == text.len() => made.push_str("\\s"),
            '\\' => made.push_str("\\\\"),
            '\n' => made.push_str("\\n"),
            '\t' => made.push_str("\\t"),
            '\r' => made.push_str("\\r"),
            '\u{0}'..='\u{1f}' | '\u{7f}' => {
                // `u32::from` gives the character's number, and `{:02x}` writes it as two hex digits.
                made.push_str(&format!("\\x{:02x}", u32::from(character)));
            }
            other => made.push(other),
        }
    }
    return made;
}
