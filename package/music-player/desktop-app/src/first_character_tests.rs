//! The first character of a name,
//! as the round button shows it (D162).

/// What:
///     `use super::first_character` imports the function under test from the module this one sits in.
/// Why:
///     Every test here calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { firstCharacter } from './first-character';
/// ```
use super::first_character;

/// What:
///     `#[test]` marks a function the test runner calls.
/// Why:
///     A character of several code points must come out whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps a character of several code points whole', () => { ... });
/// ```
#[test]
fn keeps_a_character_of_several_code_points_whole() {
    // An accent after its letter, a Korean syllable of three parts, a family joined into one emoji, a flag, a skin tone.
    for character in [
        "e\u{301}",
        "\u{1112}\u{1161}\u{11AB}",
        "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}",
        "\u{1F1F0}\u{1F1F7}",
        "\u{1F44D}\u{1F3FD}",
    ] {
        let name: String = format!("{character} and more");
        assert_eq!(first_character(&name), character);
    }
}

/// A digit,
/// a quotation mark and a very wide character are characters like any other.
#[test]
fn takes_digits_quotation_marks_and_wide_characters_as_they_stand() {
    assert_eq!(first_character("01 Intro"), "0");
    assert_eq!(first_character("\"Quoted\""), "\"");
    assert_eq!(first_character("\u{300C}\u{96EA}\u{300D}"), "\u{300C}");
    assert_eq!(first_character("\u{FDFD}"), "\u{FDFD}");
    assert_eq!(first_character("é"), "é");
}

/// What shows nothing is passed over,
/// and a name of nothing but that has no first character.
#[test]
fn passes_over_what_shows_nothing() {
    assert_eq!(first_character("  \u{200B}\u{FEFF}Snow"), "S");
    assert_eq!(first_character(""), "");
    assert_eq!(first_character(" \t\n"), "");
}
