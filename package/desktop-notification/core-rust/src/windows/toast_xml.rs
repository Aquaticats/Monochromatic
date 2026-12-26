//! The XML a toast is made of,
//! and what its presses say.
//! Everything that comes from outside the program (a file name in a title or a body) goes through `encode`,
//! so no name can end a text early or add an element.

/// What:
///     `Write` is the standard library's trait (an interface) that lets `write!` add text to a `String`;
///     `as _` brings its methods in without a name.
/// Why:
///     The XML is put together piece by piece.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `text += ...`.
/// ```
use std::fmt::Write as _;

/// What:
///     `Notice` is one notification's words and settings,
///     the same on every system.
/// Why:
///     Its texts and buttons become the toast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Notice } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Notice;

/// What:
///     `Sound` says whether a notification may make a sound.
/// Why:
///     A silent notice gets a silent audio element.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Sound } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Sound;

/// What:
///     `&str` is a borrowed view of text built into the program (its sibling `String` is an owned text).
///     This is what a press on a button reports,
///     before the button's key.
/// Why:
///     A button and the body of a toast report through one text,
///     and this tells them apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUTTON_PREFIX = 'button:';
/// ```
const BUTTON_PREFIX: &str = "button:";

/// What:
///     The URI scheme the body of every Windows toast opens.
///     It is registered for the current person under `HKCU\Software\Classes`,
///     and its command starts the player with no argument taken from the address.
/// Why:
///     A click on the body then is a plain later start,
///     which Windows lets take the foreground.
///     Only the scheme name is shared with the registration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const TOAST_BODY_SCHEME = 'monochromatic-music-player';
/// ```
pub const TOAST_BODY_SCHEME: &str = "monochromatic-music-player";

/// What:
///     The one address a toast's body launches.
///     It is a constant and nothing in it is read:
///     any page or program can call a scheme,
///     so it does no more than bring the player to the front.
/// Why:
///     A start for this scheme opens no songs and plays nothing,
///     whatever words follow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const TOAST_BODY_ADDRESS = 'monochromatic-music-player:bring-to-front';
/// ```
pub const TOAST_BODY_ADDRESS: &str = "monochromatic-music-player:bring-to-front";

/// What:
///     `names_toast_body_scheme` says whether `argument` starts with the toast click scheme,
///     ignoring ASCII case,
///     surrounding whitespace and surrounding quotes.
///     Anything after the colon is ignored with the address.
/// Why:
///     Any page or program can call the scheme with extra words,
///     and such a start may do no more than bring the player to the front.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesToastBodyScheme = (argument: string): boolean =>
///   argument.replaceAll('"', '').split(':')[0].toLowerCase() === TOAST_BODY_SCHEME;
/// ```
pub fn names_toast_body_scheme(argument: &str) -> bool {
    let bare = argument.trim().trim_matches('"');
    let Some((scheme, _)) = bare.split_once(':') else {
        return false;
    };
    return scheme.eq_ignore_ascii_case(TOAST_BODY_SCHEME);
}

/// What ends a text that was shortened.
const CUT_MARK: char = '…';

/// What:
///     The binding name of a progress bar's fill,
///     a number from 0 to 1.
///     `pub` lets other files of the crate,
///     or other programs using it,
///     call this;
///     without it the item is private to its file.
/// Why:
///     Another file of this folder gives the bar its values under this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export
/// ```
pub const PROGRESS_VALUE: &str = "progressValue";

/// The binding name of the line under a progress bar.
pub const PROGRESS_STATUS: &str = "progressStatus";

/// What:
///     `encode` writes `text` so that XML reads it back as text,
///     both between tags and inside a quoted attribute.
///     The five characters XML gives a meaning are written as entities,
///     line breaks and tabs as numbers (an attribute would turn them into spaces),
///     and characters that XML 1.0 forbids at all (most control characters,
///     U+FFFE and U+FFFF) are left out,
///     because Windows refuses the whole toast over one of them.
///     `&str` in and `String` out:
///     the input is only read,
///     the result is new.
/// Why:
///     A file name may hold any of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const encode = (text: string): string => [...text].map(encodeCharacter).join('');
/// ```
pub fn encode(text: &str) -> String {
    // What:
    //     `&str` is a borrowed view of a text; its sibling `String` owns its text.
    // Why:
    //     The input is only read and the result is new.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // string
    // ```
    let mut made = String::with_capacity(text.len());
    // What:
    //     `for x in list` runs the block once for each item.
    // Why:
    //     Each character is encoded on its own, so an emoji is never cut in two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const x of list) {}
    // ```
    for character in text.chars() {
        // What:
        //     `match` picks one branch by the case or the value; every possibility must have one, and `_` stands for all the others.
        // Why:
        //     The characters XML gives a meaning are written as entities.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (value) { ... }
        // ```
        match character {
            '&' => made.push_str("&amp;"),
            '<' => made.push_str("&lt;"),
            '>' => made.push_str("&gt;"),
            '"' => made.push_str("&quot;"),
            '\'' => made.push_str("&apos;"),
            '\t' => made.push_str("&#9;"),
            '\n' => made.push_str("&#10;"),
            '\r' => made.push_str("&#13;"),
            // `a | b` matches either; `..=` is a range that includes its end.
            '\u{0}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}' => {}
            // `other` is every other character.
            other => made.push(other),
        }
    }
    // What:
    //     `return` hands a value back to the caller and ends the function.
    // Why:
    //     The encoded text goes back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value;
    // ```
    return made;
}

/// What:
///     `shortened` is `text` cut to `limit` characters,
///     ending in an ellipsis when something was cut.
///     `usize` is the unsigned size type lengths are counted in (not `u32`,
///     which would need a cast).
/// Why:
///     Windows refuses a toast that is too large,
///     and the caller then asks again with less.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shortened = (text: string, limit: number): string => ...
/// ```
fn shortened(
    text: &str,
    limit: usize,
) -> String {
    // `.nth(limit)` is the first character past the limit, when there is one.
    if text.chars().nth(limit).is_none() {
        // What:
        //     `.to_string()` copies a borrowed text (`&str`) into an owned one (`String`), which may be kept.
        // Why:
        //     The caller owns the result whether or not it was cut.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const owned = `${text}`;
        // ```
        return text.to_string();
    }
    // `.take(n)` keeps the first n; `.collect()` joins them into a `String`.
    let mut kept: String = text.chars().take(limit).collect();
    kept.push(CUT_MARK);
    return kept;
}

/// The character count of the longer of a notice's two texts,
/// the first limit a refused toast is cut from.
pub fn longest_text(notice: &Notice) -> usize {
    // `.count()` counts characters; `.max` picks the larger number.
    return notice
        .title
        .chars()
        .count()
        .max(notice.body.chars().count());
}

/// What:
///     Add the buttons,
///     each as an `action` that reports its key.
///     `&mut String` lends the XML to be added to.
///     `<'a>` names how long a borrowed value stays valid,
///     so the compiler can check that the result does not outlive it.
/// Why:
///     The keys and labels are borrowed only while the buttons are written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: garbage collection keeps it alive.
/// ```
fn add_buttons<'a>(
    xml: &mut String,
    // `impl Iterator` is "anything that hands out pairs one by one".
    buttons: impl Iterator<Item = (&'a str, &'a str)>,
) {
    // What:
    //     `Vec<T>` is a growable list; `Vec::new()` and `vec![..]` build one. Its sibling `&[T]` only borrows a list.
    // Why:
    //     The actions are gathered first, so a toast without buttons gets no element.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // T[]
    // ```
    let mut actions = String::new();
    // `(key, label)` takes the pair apart.
    for (key, label) in buttons {
        // What:
        //     `write!` adds formatted text to the end of a `String`; `let _ =` drops its answer, which cannot be a failure here.
        // Why:
        //     Each button becomes one element.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // text += `...`;
        // ```
        let _ = write!(
            actions,
            "<action content=\"{}\" arguments=\"{BUTTON_PREFIX}{}\" activationType=\"background\"/>",
            encode(label),
            encode(key),
        );
    }
    if !actions.is_empty() {
        let _ = write!(xml, "<actions>{actions}</actions>");
    }
}

/// What:
///     `notice_xml` is the toast of one notification.
///     `with_buttons` is false when nothing would hear a press.
///     `text_limit` cuts both texts,
///     `None` leaves them whole;
///     `Option<usize>` is "a number or nothing".
/// Why:
///     The one place where an app's words become XML.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noticeXml(notice: Notice, withButtons: boolean, textLimit?: number): string
/// ```
pub fn notice_xml(
    notice: &Notice,
    with_buttons: bool,
    // What:
    //     `Option<T>` is a value of type `T` or nothing; `Some(...)` is the case with a value.
    // Why:
    //     No limit on the first try, a number after Windows refused the toast.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // T | undefined
    // ```
    text_limit: Option<usize>,
) -> String {
    // What:
    //     `.unwrap_or(x)` takes the value out of an `Option`, or `x` when there is none.
    // Why:
    //     No limit means the largest length there is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // value ?? x
    // ```
    let limit = text_limit.unwrap_or(usize::MAX);
    // What:
    //     `format!` builds a `String` from a pattern whose `{}` places are filled in; the `!` marks a macro, code written out while the program is built.
    // Why:
    //     The toast starts with its title.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `text ${value}`
    // ```
    let mut xml = format!(
        "<toast launch=\"{TOAST_BODY_ADDRESS}\" activationType=\"protocol\"><visual><binding template=\"ToastGeneric\"><text>{}</text>",
        // What:
        //     `&value` lends the value to the call without giving it away; `&mut value` lends it so it can be changed.
        // Why:
        //     The notice stays with the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // Built in: TS passes objects by reference.
        // ```
        encode(&shortened(&notice.title, limit)),
    );
    if !notice.body.is_empty() {
        let _ = write!(
            xml,
            "<text>{}</text>",
            encode(&shortened(&notice.body, limit))
        );
    }
    xml.push_str("</binding></visual>");
    if notice.sound == Sound::Silent {
        xml.push_str("<audio silent=\"true\"/>");
    }
    if with_buttons {
        // `.iter().map(...)` turns each button into its pair while it is read.
        add_buttons(
            // What:
            //     `&value` lends the value to the call without giving it away; `&mut value` lends it so it can be changed.
            // Why:
            //     The XML is added to in place.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // Built in: TS passes objects by reference.
            // ```
            &mut xml,
            // What:
            //     `|input| ...` is a function written in place; `move` before it makes it take the variables it uses with it instead of borrowing them.
            // Why:
            //     Each button becomes the pair that is written.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // (input) => ...
            // ```
            notice
                .buttons
                .iter()
                .map(|button| return (button.key.as_str(), button.label.as_str())),
        );
    }
    xml.push_str("</toast>");
    return xml;
}

/// The toast of a job's progress:
/// the title,
/// a bar whose values are bound to the data the toast is given,
/// at most one button,
/// and no sound.
pub fn progress_xml(
    title: &str,
    // `Option<(&str, &str)>` is "a key and a label, or no button".
    button: Option<(&str, &str)>,
) -> String {
    // `{{` writes one brace: the toast's own binding syntax is `{name}`.
    let mut xml = format!(
        "<toast launch=\"{TOAST_BODY_ADDRESS}\" activationType=\"protocol\"><visual><binding template=\"ToastGeneric\"><text>{}</text>\
         <progress value=\"{{{PROGRESS_VALUE}}}\" status=\"{{{PROGRESS_STATUS}}}\"/></binding></visual>",
        encode(title),
    );
    // `.into_iter()` hands out the one pair, or none.
    add_buttons(&mut xml, button.into_iter());
    xml.push_str("<audio silent=\"true\"/>");
    xml.push_str("</toast>");
    return xml;
}

/// What:
///     `pressed_key` is the key of the button a press reports,
///     `None` for a click on the body or anything else.
///     `&'a str` borrows from the reported text.
/// Why:
///     Only a button calls the app.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pressedKey = (args: string): string | undefined => ...
/// ```
pub fn pressed_key(arguments: &str) -> Option<&str> {
    return arguments.strip_prefix(BUTTON_PREFIX);
}

/// What:
///     Tests of the encoding and of the XML.
///     `#[cfg(test)]` compiles the next item only for tests;
///     `#[path]` names the file the module is read from.
/// Why:
///     The tests see private names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // progress.test.ts beside progress.ts
/// ```
#[cfg(test)]
#[path = "toast_xml_tests.rs"]
mod tests;
