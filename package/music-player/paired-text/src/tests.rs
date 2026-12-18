use super::breaks::Breaks;

fn cells(text: &str) -> Vec<f32> {
    return vec![1.0; text.encode_utf16().count()];
}

#[test]
fn separators_case_changes_and_acronyms_are_breaks_without_changing_the_spelling() {
    for (left, right) in [
        ("summerNight", "Recordings"),
        ("RadioTransmission", "Archive"),
        ("XML", "Parser"),
        ("FM", "Radio"),
        ("mix_", "live"),
        ("first-", "light"),
        ("l’été", "Remix"),
    ] {
        let text = format!("{left}{right}");
        let candidates = Breaks::new(&text, &cells(&text));
        let starts = text[..left.len()].encode_utf16().count() as f32;
        assert_eq!(candidates.edge(true, starts, true), left);
        assert_eq!(
            candidates.edge(false, text.encode_utf16().count() as f32 - starts, true),
            right
        );
    }
}

#[test]
fn even_lines_never_justify_dividing_a_known_word() {
    let title = "Winter Garden Sessions in Osaka";
    let parts = Breaks::new(title, &cells(title));
    assert_eq!(parts.split(), Some(("Winter Garden", "Sessions in Osaka")));
    let joined = "RadioTransmissionArchive";
    let joined_parts = Breaks::new(joined, &cells(joined));
    assert_eq!(joined_parts.split(), Some(("RadioTransmission", "Archive")));
}

#[test]
fn indivisible_words_never_split_an_accent_a_flag_or_an_emoji_sequence() {
    for text in ["e\u{301}", "👩‍🎤", "🇯🇵", "か\u{3099}"] {
        let parts = Breaks::new(text, &cells(text));
        assert!(parts.split().is_none());
        assert_eq!(parts.first_grapheme(), text);
        assert_eq!(parts.last_grapheme(), text);
    }
    let packed = "👩‍🎤🇯🇵";
    assert_eq!(
        Breaks::new(packed, &cells(packed)).split(),
        Some(("👩‍🎤", "🇯🇵"))
    );
}
