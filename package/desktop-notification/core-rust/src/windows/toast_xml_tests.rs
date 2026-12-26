//! What comes from a file name must stay text:
//! each hostile name is encoded and the XML keeps its shape.

/// What:
///     `encode` writes a text so that XML reads it back as text.
/// Why:
///     Its output is compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { encode } from './toast_xml';
/// ```
use super::encode;

/// What:
///     `longest_text` counts a notice's longer text.
/// Why:
///     The cut starts from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { longestText } from './toast_xml';
/// ```
use super::longest_text;

/// What:
///     `notice_xml` writes the XML of one notification.
/// Why:
///     Its XML is searched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { noticeXml } from './toast_xml';
/// ```
use super::notice_xml;

/// What:
///     `pressed_key` reads the button's key out of what a press reports.
/// Why:
///     What it reads is compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pressedKey } from './toast_xml';
/// ```
use super::pressed_key;

/// What:
///     `progress_xml` writes the XML of a job's progress toast.
/// Why:
///     The progress toast is searched too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { progressXml } from './toast_xml';
/// ```
use super::progress_xml;

/// What:
///     `names_toast_body_scheme` recognizes the toast click scheme in an argument.
/// Why:
///     Extra words after the scheme are ignored with the address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { namesToastBodyScheme } from './toast_xml';
/// ```
use super::names_toast_body_scheme;
use super::{
    TOAST_BODY_ADDRESS,
    TOAST_BODY_SCHEME,
};

/// What:
///     `AfterPress` says whether a press leaves the notification up.
/// Why:
///     A notice needs one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AfterPress } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::AfterPress;

/// What:
///     `Button` is one button:
///     the key a press reports and the words on it.
/// Why:
///     Hostile words go on a button too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Button } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Button;

/// What:
///     `Lifetime` says how long a notification stays.
/// Why:
///     A notice needs one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Lifetime } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Lifetime;

/// What:
///     `Notice` is one notification's words and settings,
///     the same on every system.
/// Why:
///     The tests build their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Notice } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Notice;

/// What:
///     `Sound` says whether a notification may make a sound.
/// Why:
///     Silence is one of the cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Sound } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Sound;

/// What:
///     `Urgency` says how much a notification asks for attention.
/// Why:
///     A notice needs one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Urgency } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Urgency;

/// What:
///     A notice with these texts and no button.
///     `fn name(input: Type) -> Type` declares a function;
///     the type after `->` is what it hands back.
/// Why:
///     Most tests differ only in the texts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function name(input: Type): Type
/// ```
fn notice(
    title: &str,
    body: &str,
) -> Notice {
    return Notice {
        title: title.to_string(),
        body: body.to_string(),
        urgency: Urgency::Normal,
        channel: None,
        sound: Sound::Allowed,
        lifetime: Lifetime::GoesByItself,
        // What:
        //     `Vec<T>` is a growable list; `Vec::new()` and `vec![..]` build one. Its sibling `&[T]` only borrows a list.
        // Why:
        //     No button unless a test adds one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // T[]
        // ```
        buttons: Vec::new(),
        after_press: AfterPress::Goes,
    };
}

/// What:
///     `#[test]` marks a function the test runner calls;
///     the test fails when it panics.
/// Why:
///     A hostile name must stay text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('name', () => {});
/// ```
#[test]
fn quotes_brackets_and_ampersands_are_entities() {
    // What:
    //     `assert_eq!(a, b)` fails the test when the two differ; `assert!(x)` when `x` is false.
    // Why:
    //     Each test reads what came out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(a).toEqual(b);
    // ```
    assert_eq!(
        encode("a \"b\" 'c' <d> & &amp;"),
        "a &quot;b&quot; &apos;c&apos; &lt;d&gt; &amp; &amp;amp;"
    );
}

#[test]
fn control_characters_xml_forbids_are_left_out_and_line_breaks_stay() {
    assert_eq!(
        encode("a\u{0}\u{1}\u{8}\u{b}\u{c}\u{1b}\u{1f}\u{fffe}\u{ffff}b\tc\nd\re"),
        "ab&#9;c&#10;d&#13;e"
    );
}

#[test]
fn emoji_and_right_to_left_text_pass_unchanged() {
    let text = "👩‍👩‍👧 שלום مرحبا \u{202e}3pm.exe";
    assert_eq!(encode(text), text);
}

#[test]
fn a_hostile_name_adds_no_element_and_ends_no_attribute() {
    let hostile = "</text><audio src=\"x\"/><text>\"><action arguments=\"button:evil";
    let mut with_button = notice(hostile, hostile);
    // What:
    //     `Vec<T>` is a growable list; `Vec::new()` and `vec![..]` build one. Its sibling `&[T]` only borrows a list.
    // Why:
    //     One button with hostile words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // T[]
    // ```
    with_button.buttons = vec![Button {
        key: hostile.to_string(),
        label: hostile.to_string(),
    }];
    let xml = notice_xml(&with_button, true, None);
    assert_eq!(xml.matches("<text>").count(), 2, "{xml}");
    assert_eq!(xml.matches("<action ").count(), 1, "{xml}");
    assert_eq!(xml.matches("<audio").count(), 0, "{xml}");
    let bar = progress_xml(hostile, Some((hostile, hostile)));
    assert_eq!(bar.matches("<text>").count(), 1, "{bar}");
    assert_eq!(bar.matches("<action ").count(), 1, "{bar}");
}

#[test]
fn a_cut_keeps_whole_characters_and_is_marked() {
    let long = notice("ééééé", "👍👍👍👍👍👍");
    assert_eq!(longest_text(&long), 6);
    let xml = notice_xml(&long, false, Some(3));
    // What:
    //     `assert_eq!(a, b)` fails the test when the two differ; `assert!(x)` when `x` is false.
    // Why:
    //     The shortened texts are looked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(a).toEqual(b);
    // ```
    assert!(
        xml.contains("<text>ééé…</text><text>👍👍👍…</text>"),
        "{xml}"
    );
    let whole = notice_xml(&long, false, Some(longest_text(&long)));
    assert!(!whole.contains('…'), "{whole}");
}

#[test]
fn silence_an_empty_body_and_unheard_buttons_are_written_as_asked() {
    let mut plain = notice("title", "");
    plain.buttons = vec![Button {
        key: "k".to_string(),
        label: "l".to_string(),
    }];
    let unheard = notice_xml(&plain, false, None);
    assert_eq!(unheard.matches("<text>").count(), 1, "{unheard}");
    assert!(!unheard.contains("<audio"), "{unheard}");
    assert!(!unheard.contains("<action"), "{unheard}");
    plain.sound = Sound::Silent;
    let heard = notice_xml(&plain, true, None);
    assert!(heard.contains("<audio silent=\"true\"/>"), "{heard}");
    assert!(heard.contains("activationType=\"background\""), "{heard}");
}

#[test]
fn only_a_button_reports_a_key() {
    assert_eq!(pressed_key("button:pause"), Some("pause"));
    assert_eq!(pressed_key("body"), None);
    assert_eq!(pressed_key(""), None);
}

#[test]
fn every_body_opens_the_one_protocol_address_and_buttons_stay_background() {
    let mut with_button = notice("title", "body");
    with_button.buttons = vec![Button {
        key: "learn".to_string(),
        label: "Learn more".to_string(),
    }];
    let plain = notice_xml(&with_button, true, None);
    assert_eq!(
        plain
            .matches(&format!(
                "<toast launch=\"{TOAST_BODY_ADDRESS}\" activationType=\"protocol\">"
            ))
            .count(),
        1,
        "{plain}"
    );
    assert!(plain.contains("activationType=\"background\""), "{plain}");
    let progress = progress_xml("title", Some(("pause", "Pause")));
    assert_eq!(
        progress
            .matches(&format!(
                "<toast launch=\"{TOAST_BODY_ADDRESS}\" activationType=\"protocol\">"
            ))
            .count(),
        1,
        "{progress}"
    );
    assert!(
        progress.contains("activationType=\"background\""),
        "{progress}"
    );
}

#[test]
fn the_scheme_is_recognized_with_any_words_after_it() {
    assert!(names_toast_body_scheme(TOAST_BODY_ADDRESS));
    assert!(names_toast_body_scheme(&format!(
        "{TOAST_BODY_SCHEME}:anything at all"
    )));
    assert!(names_toast_body_scheme(&format!(
        "  \"{}\"",
        TOAST_BODY_SCHEME.to_uppercase()
    )));
    assert!(!names_toast_body_scheme("C:\\music\\song.flac"));
    assert!(!names_toast_body_scheme("--start-playing"));
}
