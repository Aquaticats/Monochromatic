//! What comes from a file name must stay text:
//! each hostile name is encoded and the XML keeps its shape.

/// Imports what is tested.
use super::{
    encode,
    longest_text,
    notice_xml,
    pressed_key,
    progress_xml,
};
/// Imports what a notice is made of.
use crate::what_every_system_shares::notice::{
    AfterPress,
    Button,
    Lifetime,
    Notice,
    Sound,
    Urgency,
};

/// A notice with these texts and no button.
fn notice(
    title: &str,
    body: &str,
) -> Notice {
    return Notice {
        title: title.to_string(),
        body: body.to_string(),
        urgency: Urgency::Normal,
        sound: Sound::Allowed,
        lifetime: Lifetime::GoesByItself,
        buttons: Vec::new(),
        after_press: AfterPress::Goes,
    };
}

#[test]
fn quotes_brackets_and_ampersands_are_entities() {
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
    assert!(xml.contains("<text>ééé…</text><text>👍👍👍…</text>"), "{xml}");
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
