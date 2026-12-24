//! The XML a toast is made of,
//! and what its presses say.
//! Everything that comes from outside the program (a file name in a title or a body)
//! goes through `encode`,
//! so no name can end a text early or add an element.

/// What:
///     `Write` is the standard library's trait (an interface) that lets `write!` add formatted text to a `String`.
///     `as _` brings its methods into scope without a name.
/// Why:
///     The XML is put together piece by piece.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `xml += \`...\``.
/// ```
use std::fmt::Write as _;

/// Imports one notification's words and settings,
/// which become the toast's texts,
/// buttons and audio element.
use crate::what_every_system_shares::notice::{
    Notice,
    Sound,
};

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

/// What a click on the body of a toast reports.
const BODY_ARGUMENTS: &str = "body";

/// What ends a text that was shortened.
const CUT_MARK: char = '…';

/// The binding name of a progress bar's fill,
/// a number from 0 to 1.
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
    // `String::with_capacity` reserves room up front; `.len()` is the byte length.
    let mut made = String::with_capacity(text.len());
    // `.chars()` walks whole characters, so an emoji is never cut in two.
    for character in text.chars() {
        // `match` picks by the character; `'&'` is one character, not a string.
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
    // `return` hands back the owned text.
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
        // `.to_string()` makes an owned copy.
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
    return notice.title.chars().count().max(notice.body.chars().count());
}

/// Add the buttons,
/// each as an `action` that reports its key.
/// `&mut String` lends the XML to be added to.
fn add_buttons<'a>(
    xml: &mut String,
    // `impl Iterator` is "anything that hands out pairs one by one".
    buttons: impl Iterator<Item = (&'a str, &'a str)>,
) {
    let mut actions = String::new();
    // `(key, label)` takes the pair apart.
    for (key, label) in buttons {
        // `write!` into a `String` cannot fail; `let _` drops the result that says so.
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
    text_limit: Option<usize>,
) -> String {
    // `.unwrap_or` takes the number, or the largest one there is when there is none.
    let limit = text_limit.unwrap_or(usize::MAX);
    let mut xml = format!(
        "<toast launch=\"{BODY_ARGUMENTS}\"><visual><binding template=\"ToastGeneric\"><text>{}</text>",
        encode(&shortened(&notice.title, limit)),
    );
    if !notice.body.is_empty() {
        let _ = write!(xml, "<text>{}</text>", encode(&shortened(&notice.body, limit)));
    }
    xml.push_str("</binding></visual>");
    if notice.sound == Sound::Silent {
        xml.push_str("<audio silent=\"true\"/>");
    }
    if with_buttons {
        // `.iter().map(...)` turns each button into its pair while it is read.
        add_buttons(
            &mut xml,
            notice.buttons.iter().map(|button| return (button.key.as_str(), button.label.as_str())),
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
        "<toast launch=\"{BODY_ARGUMENTS}\"><visual><binding template=\"ToastGeneric\"><text>{}</text>\
         <progress value=\"{{{PROGRESS_VALUE}}}\" status=\"{{{PROGRESS_STATUS}}}\"/></binding></visual>\
         <audio silent=\"true\"/>",
        encode(title),
    );
    // `.into_iter()` hands out the one pair, or none.
    add_buttons(&mut xml, button.into_iter());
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

/// Tests of the encoding and of the XML.
#[cfg(test)]
#[path = "toast_xml_tests.rs"]
mod tests;
