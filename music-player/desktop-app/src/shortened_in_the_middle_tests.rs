//! Tests of the cut in the middle of a name that stands in a message.

use super::{
    SHOWN_NAME_MOST_CLUSTERS,
    shortened_in_the_middle,
};

#[test]
fn a_text_at_the_bound_stays_as_it_is() {
    let name = "a".repeat(SHOWN_NAME_MOST_CLUSTERS);
    assert_eq!(
        shortened_in_the_middle(&name, SHOWN_NAME_MOST_CLUSTERS),
        name
    );
}

#[test]
fn a_longer_text_keeps_its_start_and_its_end() {
    assert_eq!(
        shortened_in_the_middle("abcdefghij.flac", 8),
        "abcd\u{2026}lac"
    );
}

#[test]
fn a_letter_stays_with_its_accent_and_an_emoji_stays_whole() {
    // "e" with a combining acute accent, twice, then a joined family emoji.
    let family = "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}";
    let text = format!("e\u{301}xxxxxxe\u{301}{family}");
    assert_eq!(
        shortened_in_the_middle(&text, 4),
        format!("e\u{301}x\u{2026}{family}")
    );
}

#[test]
fn a_bound_of_one_leaves_the_ellipsis() {
    assert_eq!(shortened_in_the_middle("abc", 1), "\u{2026}");
}
