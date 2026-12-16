//! Unit tests for the pure middle-cut search in `ui_deck_labels.rs`.
//!
//! What:
//! they drive `fit_shuffle_label_with` with a fixed per-character measure,
//! so every fit, balance and cluster-boundary rule is checked without a window.
//! Why:
//! the window tests prove the measured result on the real font,
//! and these tests prove the search itself for both uniform and uneven glyph widths.

use super::*;

/// What:
/// `unit_measure` counts characters, so each Latin character is one unit wide.
/// Why:
/// a uniform measure makes the expected head and tail lengths exact and easy to state.
fn unit_measure(fragment: &str) -> f32 {
    return fragment.chars().count() as f32;
}

/// What:
/// `uneven_measure` gives `W` width ten, `i` width two, space width three, the ellipsis width five and other characters width six.
/// Why:
/// an uneven measure checks balance by drawn width rather than by character count.
fn uneven_measure(fragment: &str) -> f32 {
    let mut width = 0.0_f32;
    for character in fragment.chars() {
        let advance = match character {
            'W' => 10.0_f32,
            'i' => 2.0_f32,
            ' ' => 3.0_f32,
            '…' => 5.0_f32,
            _ => 6.0_f32,
        };
        width += advance;
    }
    return width;
}

/// What:
/// `prefix` is the fixed Shuffle prefix used by every case.
/// Why:
/// the search measures the prefix with the candidate head,
/// so the tests name it once.
const PREFIX: &str = "Shuffle ";

#[test]
fn a_label_that_fits_is_never_cut() {
    let mut measure = unit_measure;
    let full_width = measure("Shuffle Camellia");
    assert_eq!(
        fit_shuffle_label_with("Camellia", PREFIX, full_width, &mut measure),
        ("Camellia".to_owned(), String::new(), false)
    );
    assert_eq!(
        fit_shuffle_label_with("", PREFIX, 20.0, &mut measure),
        (String::new(), String::new(), false)
    );
}

#[test]
fn a_label_one_pixel_wider_than_its_room_is_cut() {
    let mut measure = unit_measure;
    let full_width = measure("Shuffle Camellia");
    let (head, tail, cut) =
        fit_shuffle_label_with("Camellia", PREFIX, full_width - 1.0, &mut measure);
    assert!(cut, "the label is wider than its room, so it must be cut");
    assert!(head.len() + tail.len() < "Camellia".len());
}

#[test]
fn uniform_widths_split_the_folder_name_evenly_and_fill_the_room() {
    let mut measure = unit_measure;
    let (head, tail, cut) =
        fit_shuffle_label_with("abcdefghij", PREFIX, 15.0, &mut measure);
    assert!(cut);
    assert_eq!(head, "abc");
    assert_eq!(tail, "hij");
    let drawn = measure("Shuffle abc") + measure("…") + measure("hij");
    assert_eq!(drawn, 15.0, "the cut uses the whole label room");
}

#[test]
fn uneven_widths_balance_the_drawn_name_ends() {
    let mut measure = uneven_measure;
    let name = "WiWiWiWiWiWiWiWi";
    let room = 50.0_f32;
    let (head, tail, cut) = fit_shuffle_label_with(name, PREFIX, room, &mut measure);
    assert!(cut);
    let prefix_width = measure(PREFIX);
    let head_width = measure(&format!("{PREFIX}{head}")) - prefix_width;
    let tail_width = measure(&tail);
    let difference = (head_width - tail_width).abs();
    assert!(
        difference <= 6.0,
        "the drawn head width {head_width} and tail width {tail_width} differ by {difference}"
    );
    assert!(
        measure(&format!("{PREFIX}{head}")) + measure("…") + tail_width <= room,
        "the cut stays inside its label room"
    );
    assert!(
        measure(&format!("{PREFIX}{head}")) + measure("…") + tail_width > room - 6.0,
        "the balanced cut leaves less than one glyph of free room"
    );
}

#[test]
fn a_combining_mark_stays_with_its_letter_and_never_starts_the_tail() {
    let mut measure = unit_measure;
    let name = "Bjo\u{0308}rk Gudmundsdo\u{0301}ttir";
    let (head, tail, cut) = fit_shuffle_label_with(name, PREFIX, 17.0, &mut measure);
    assert!(cut);
    assert!(!tail.starts_with('\u{0308}'), "the combining accent stays in the head or is omitted");
    assert!(!head.ends_with('o'), "the head cannot end with a base letter whose accent is cut off");
}

#[test]
fn a_joined_emoji_and_hangul_jamo_never_split() {
    let mut measure = unit_measure;
    let emoji_name = "ab\u{1F469}\u{200D}\u{1F4BB}cd";
    let (emoji_head, emoji_tail, _) = fit_shuffle_label_with(emoji_name, PREFIX, 15.0, &mut measure);
    let emoji_head_tail = format!("{emoji_head}{emoji_tail}");
    assert!(
        !emoji_head_tail.contains('\u{200D}') || emoji_head_tail.contains("\u{1F469}\u{200D}\u{1F4BB}"),
        "the joined emoji is kept whole or omitted"
    );
    let hangul_name = "\u{1109}\u{1169}\u{1102}\u{1167}\u{11AB}\u{1103}\u{1161}\u{11AB}";
    let (hangul_head, hangul_tail, _) = fit_shuffle_label_with(hangul_name, PREFIX, 15.0, &mut measure);
    let hangul_head_tail = format!("{hangul_head}{hangul_tail}");
    assert!(
        !hangul_head_tail.contains('\u{1169}') || hangul_head_tail.contains("\u{1109}\u{1169}\u{1102}\u{1167}\u{11AB}"),
        "the Hangul syllable clusters stay whole or are omitted"
    );
}
